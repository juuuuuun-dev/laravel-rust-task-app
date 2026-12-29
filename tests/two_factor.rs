use app::http::handlers::auth::{session, two_factor_challenge};
use app::http::handlers::settings::{two_factor, two_factor_confirmation, two_factor_recovery_codes};
use app::http::handlers::tasks;
use app::models::User;
use app::services::two_factor as totp;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

fn current_code(secret: &str) -> String {
    totp_rs::Builder::new()
        .with_secret(totp_rs::Secret::try_from_base32(secret).unwrap())
        .build()
        .unwrap()
        .generate_current()
        .to_string()
}

fn pending_login(user_id: i64) -> serde_json::Value {
    json!({ "login": { "id": user_id, "remember": false, "at": now() } })
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[laravel::test]
async fn users_without_two_factor_log_in_directly(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post(route!(session::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_with_two_factor_are_sent_to_the_challenge(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor(&totp::generate_secret()) { password: "password" }).await?;

    app.post(route!(session::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(two_factor_challenge::create)?)
        .assert_session_has("login.id", user.id)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_challenge_requires_a_pending_login(app: Application) -> laravel::Result<()> {
    app.get(route!(two_factor_challenge::create)?)
        .await
        .assert_redirect_to(route!(session::create)?);

    Ok(())
}

#[laravel::test]
async fn a_valid_code_completes_the_login(app: Application) -> laravel::Result<()> {
    let secret = totp::generate_secret();
    let user = User::factory().with_two_factor(&secret).create().await?;

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .form([("code", current_code(&secret).as_str())])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user)
        .assert_session_missing("login");

    Ok(())
}

#[laravel::test]
async fn an_invalid_code_does_not_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .with_two_factor(&totp::generate_secret())
        .create()
        .await?;

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_logs_in_once(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .with_two_factor(&totp::generate_secret())
        .create()
        .await?;
    let pending = pending_login(user.id);

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending.clone())
        .form([("recovery_code", "aaaaa-bbbbb")])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user);

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending)
        .form([("recovery_code", "aaaaa-bbbbb")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_challenge_is_throttled_after_repeated_failures(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .with_two_factor(&totp::generate_secret())
        .create()
        .await?;

    for _ in 0..5 {
        app.post(route!(two_factor_challenge::store)?)
            .with_session(pending_login(user.id))
            .form([("code", "000000")])
            .await
            .assert_invalid(&["code"]);
    }

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .form([("code", "000000")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_enable_and_confirm_two_factor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(two_factor::store)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(two_factor::show)?);

    let user = User::find_or_fail(user.id).await?;
    let secret = user.two_factor_secret.as_deref().cloned().expect("secret is stored");
    assert!(user.two_factor_confirmed_at.is_none());

    app.post(route!(two_factor_confirmation::store)?)
        .acting_as(&user)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"]);

    app.post(route!(two_factor_confirmation::store)?)
        .acting_as(&user)
        .form([("code", current_code(&secret).as_str())])
        .await
        .assert_redirect_to(route!(two_factor::show)?)
        .assert_session_present("recovery_codes");

    assert!(User::find_or_fail(user.id).await?.has_two_factor_enabled());

    Ok(())
}

#[laravel::test]
async fn the_setup_page_shows_a_qr_code_until_two_factor_is_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post(route!(two_factor::store)?).acting_as(&user).await;

    let mut user = User::find_or_fail(user.id).await?;
    let secret = user.two_factor_secret.as_deref().cloned().expect("secret is stored");

    app.get(route!(two_factor::show)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/TwoFactor")
        .equals("secret", secret.as_str())
        .equals("qr_code", totp::qr_code_base64(&secret, &user.email)?);

    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;

    app.get(route!(two_factor::show)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("secret", json!(null))
        .equals("qr_code", json!(null));

    Ok(())
}

#[laravel::test]
async fn recovery_codes_can_be_regenerated_with_the_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor(&totp::generate_secret()) { password: "password" }).await?;

    app.post(route!(two_factor_recovery_codes::store)?)
        .acting_as(&user)
        .form([("current_password", "wrong-password")])
        .await
        .assert_invalid(&["current_password"]);

    app.post(route!(two_factor_recovery_codes::store)?)
        .acting_as(&user)
        .form([("current_password", "password")])
        .await
        .assert_redirect_to(route!(two_factor::show)?)
        .assert_session_present("recovery_codes");

    let codes = User::find_or_fail(user.id)
        .await?
        .two_factor_recovery_codes
        .as_deref()
        .cloned()
        .unwrap();
    assert_eq!(codes.len(), 8);
    assert!(!codes.contains(&"aaaaa-bbbbb".to_owned()));

    Ok(())
}

#[laravel::test]
async fn a_used_code_cannot_be_replayed(app: Application) -> laravel::Result<()> {
    let secret = totp::generate_secret();
    let user = User::factory().with_two_factor(&secret).create().await?;
    let code = current_code(&secret);

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .form([("code", code.as_str())])
        .await
        .assert_authenticated_as(&user);

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_expired_pending_login_is_rejected(app: Application) -> laravel::Result<()> {
    let secret = totp::generate_secret();
    let user = User::factory().with_two_factor(&secret).create().await?;
    let expired = json!({ "login": { "id": user.id, "remember": false, "at": now() - 3600 } });

    app.post(route!(two_factor_challenge::store)?)
        .with_session(expired)
        .form([("code", current_code(&secret).as_str())])
        .await
        .assert_redirect_to(route!(session::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn unconfirmed_setup_does_not_require_a_challenge(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post(route!(two_factor::store)?).acting_as(&user).await;

    app.post(route!(session::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn enabling_twice_keeps_the_existing_secret(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .with_two_factor(&totp::generate_secret())
        .create()
        .await?;
    let secret = user.two_factor_secret.as_deref().cloned();

    app.post(route!(two_factor::store)?).acting_as(&user).await;

    assert_eq!(
        User::find_or_fail(user.id).await?.two_factor_secret.as_deref().cloned(),
        secret
    );

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_two_factor(app: Application) -> laravel::Result<()> {
    app.post(route!(two_factor::store)?)
        .await
        .assert_redirect_to(route!(session::create)?);
    app.delete(route!(two_factor::destroy)?)
        .await
        .assert_redirect_to(route!(session::create)?);
    app.post(route!(two_factor_confirmation::store)?)
        .await
        .assert_redirect_to(route!(session::create)?);
    app.post(route!(two_factor_recovery_codes::store)?)
        .await
        .assert_redirect_to(route!(session::create)?);

    Ok(())
}

#[test]
fn recovery_codes_are_unique_and_well_formed() {
    let codes = totp::generate_recovery_codes();
    let unique: std::collections::HashSet<_> = codes.iter().collect();

    assert_eq!(codes.len(), 8);
    assert_eq!(unique.len(), 8);
    assert!(codes.iter().all(|code| code.len() == 11 && code.as_bytes()[5] == b'-'));
}

#[laravel::test]
async fn disabling_two_factor_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor(&totp::generate_secret()) { password: "password" }).await?;

    app.delete(route!(two_factor::destroy)?)
        .acting_as(&user)
        .form([("current_password", "wrong-password")])
        .await
        .assert_invalid(&["current_password"]);
    assert!(User::find_or_fail(user.id).await?.has_two_factor_enabled());

    app.delete(route!(two_factor::destroy)?)
        .acting_as(&user)
        .form([("current_password", "password")])
        .await
        .assert_redirect_to(route!(two_factor::show)?);
    assert!(!User::find_or_fail(user.id).await?.has_two_factor_enabled());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_manage_two_factor(app: Application) -> laravel::Result<()> {
    app.get(route!(two_factor::show)?)
        .await
        .assert_redirect_to(route!(session::create)?);

    Ok(())
}
