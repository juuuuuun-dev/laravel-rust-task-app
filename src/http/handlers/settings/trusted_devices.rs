use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::settings::two_factor;
use crate::models::{TrustedDevice, TrustedDevicePolicy, User};

pub async fn destroy(Authenticated(user): Authenticated<User>, device: TrustedDevice) -> laravel::Result<Redirect> {
    user.authorize(TrustedDevicePolicy::delete, &device).await?;

    device.delete().await?;

    Ok(redirect!(two_factor::show))
}
