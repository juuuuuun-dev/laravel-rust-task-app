use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::settings::two_factor;
use crate::models::User;
use crate::services::two_factor as totp;

#[laravel::input]
#[validate(authenticated)]
pub struct Confirm {
    #[validate(required, max_length(16))]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    session: Session,
    Valid(form): Valid<Confirm>,
) -> laravel::Result<Redirect> {
    let Some(secret) = user
        .two_factor_secret
        .as_deref()
        .filter(|_| !user.has_two_factor_enabled())
    else {
        return Ok(redirect!(two_factor::show));
    };

    let Some(step) = totp::verify(secret, &form.code, None) else {
        invalid!(code => "The provided two factor authentication code was invalid.");
    };

    let recovery_codes = user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default();

    update!(user {
        two_factor_confirmed_at: laravel::now(),
        two_factor_last_used_step: step,
    })
    .await?;
    session.flash("recovery_codes", recovery_codes);

    Ok(redirect!(two_factor::show))
}
