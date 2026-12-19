use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::{auth::two_factor_challenge, tasks};
use crate::models::{TrustedDevice, User, trusted_device};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    if user.has_two_factor_enabled() && !trusts_this_browser(&user, &login).await? {
        session.put("login.id", user.id);
        session.put("login.remember", login.remember);
        session.put("login.at", two_factor_challenge::unix_now());

        return Ok(redirect!(two_factor_challenge::create));
    }

    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(tasks::index, ()))
}

async fn trusts_this_browser(user: &User, login: &ValidRequest<Login>) -> laravel::Result<bool> {
    let Some(token) = login.request().cookie(trusted_device::COOKIE) else {
        return Ok(false);
    };

    let Some(device) = TrustedDevice::find_valid(user.id, &token).await? else {
        return Ok(false);
    };

    device.touch().await?;

    Ok(true)
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
