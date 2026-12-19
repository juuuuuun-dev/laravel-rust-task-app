use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{TrustedDevice, User, trusted_device};
use crate::services::two_factor;

#[laravel::input]
#[validate(authenticated)]
pub struct Disable {
    #[validate(required, current_password)]
    current_password: Password,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Page> {
    let enabled = user.has_two_factor_enabled();
    let pending_secret = match (&user.two_factor_secret, enabled) {
        (Some(secret), false) => Some(secret.to_string()),
        _ => None,
    };
    let qr_code = match &pending_secret {
        Some(secret) => Some(two_factor::qr_code_base64(secret, &user.email)?),
        None => None,
    };
    let recovery_codes: Option<Vec<String>> = session.get("recovery_codes");
    let trusted_devices = trusted_devices(&user, request.cookie(trusted_device::COOKIE).as_deref()).await?;

    Ok(inertia::render(
        "settings/TwoFactor",
        props! { enabled, secret => pending_secret, qr_code, recovery_codes, trusted_devices },
    ))
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_two_factor_enabled() {
        update!(user {
            two_factor_secret: two_factor::generate_secret(),
            two_factor_recovery_codes: two_factor::generate_recovery_codes(),
        })
        .await?;
    }

    Ok(redirect!(show))
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>, _form: Valid<Disable>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<laravel::time::Timestamp>,
        two_factor_last_used_step: None::<i64>,
    })
    .await?;

    TrustedDevice::query()
        .filter(TrustedDevice::user_id.eq(user.id))
        .delete()
        .await?;

    Ok(redirect!(show))
}

async fn trusted_devices(user: &User, current_token: Option<&str>) -> laravel::Result<Vec<serde_json::Value>> {
    let devices = TrustedDevice::query()
        .filter(TrustedDevice::user_id.eq(user.id))
        .filter(TrustedDevice::expires_at.gt(laravel::now().timestamp()))
        .order_by(TrustedDevice::last_used_at.desc())
        .get()
        .await?;

    Ok(devices
        .iter()
        .map(|device| {
            serde_json::json!({
                "id": device.id,
                "name": device.name,
                "last_used_at": device.last_used_at,
                "current": device.is_current(current_token),
            })
        })
        .collect())
}
