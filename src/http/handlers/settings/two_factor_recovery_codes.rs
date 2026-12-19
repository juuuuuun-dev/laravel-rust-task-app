use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::settings::two_factor;
use crate::models::{TrustedDevice, User};
use crate::services::two_factor as totp;

#[laravel::input]
#[validate(authenticated)]
pub struct Regenerate {
    #[validate(required, current_password)]
    current_password: Password,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    session: Session,
    _form: Valid<Regenerate>,
) -> laravel::Result<Redirect> {
    if user.has_two_factor_enabled() {
        let codes = totp::generate_recovery_codes();

        update!(user {
            two_factor_recovery_codes: codes.clone()
        })
        .await?;
        session.flash("recovery_codes", codes);

        TrustedDevice::query()
            .filter(TrustedDevice::user_id.eq(user.id))
            .delete()
            .await?;
    }

    Ok(redirect!(two_factor::show))
}
