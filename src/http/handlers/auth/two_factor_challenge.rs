use std::time::{SystemTime, UNIX_EPOCH};

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::{auth::session, tasks};
use crate::models::{TrustedDevice, User, trusted_device};
use crate::services::two_factor;

const PENDING_LOGIN_SECONDS: u64 = 600;

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    #[validate(max_length(16))]
    code: Option<String>,
    #[validate(max_length(32))]
    recovery_code: Option<String>,
    #[serde(default)]
    remember_device: bool,
}

pub async fn create(session: Session) -> Result<Page, Redirect> {
    if pending_login_id(&session).is_none() {
        return Err(redirect!(session::create));
    }

    Ok(inertia::render("auth/TwoFactorChallenge", props! {}))
}

pub async fn store(auth: Auth<User>, session: Session, form: ValidRequest<Challenge>) -> laravel::Result<Redirect> {
    let Some(user_id) = pending_login_id(&session) else {
        return Ok(redirect!(session::create));
    };

    let per_ip = Limit::per_minute(5);
    let per_user = Limit::per_minute(10);
    let ip_key = format!("two-factor:{user_id}|{}", form.request().ip());
    let user_key = format!("two-factor:{user_id}");

    rate_limit::check(&ip_key, per_ip).await??;
    rate_limit::check(&user_key, per_user).await??;

    let mut user = User::find_or_fail(user_id).await?;

    if !passes_challenge(&mut user, &form).await? {
        rate_limit::hit(&ip_key, per_ip).await?;
        rate_limit::hit(&user_key, per_user).await?;
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    rate_limit::clear(&ip_key).await?;
    rate_limit::clear(&user_key).await?;

    let remember = session.get::<bool>("login.remember").unwrap_or(false);
    session.forget("login");

    auth.login(&user).remember(remember).await?;

    let redirect = Redirect::intended(tasks::index, ());

    if !form.remember_device {
        return Ok(redirect);
    }

    let previous = form.request().cookie(trusted_device::COOKIE);
    let cookie = TrustedDevice::issue(&user, form.request().header("user-agent"), previous.as_deref()).await?;

    Ok(redirect.with_cookie(cookie))
}

fn pending_login_id(session: &Session) -> Option<i64> {
    let started_at = session.get::<u64>("login.at")?;

    if unix_now().saturating_sub(started_at) > PENDING_LOGIN_SECONDS {
        session.forget("login");
        return None;
    }

    session.get("login.id")
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

async fn passes_challenge(user: &mut User, form: &Challenge) -> laravel::Result<bool> {
    if !user.has_two_factor_enabled() {
        return Ok(false);
    }

    if let (Some(code), Some(secret)) = (form.code.as_deref(), user.two_factor_secret.as_deref())
        && let Some(step) = two_factor::verify(secret, code, user.two_factor_last_used_step)
    {
        update!(user {
            two_factor_last_used_step: step
        })
        .await?;

        return Ok(true);
    }

    let Some(recovery_code) = form.recovery_code.as_deref().map(str::trim) else {
        return Ok(false);
    };

    let mut codes: Vec<String> = user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default();

    let Some(position) = codes.iter().position(|code| two_factor::matches(code, recovery_code)) else {
        return Ok(false);
    };

    codes.remove(position);
    update!(user {
        two_factor_recovery_codes: codes
    })
    .await?;

    Ok(true)
}
