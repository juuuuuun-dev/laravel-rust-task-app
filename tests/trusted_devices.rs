use app::http::handlers::auth::{session, two_factor_challenge};
use app::http::handlers::settings::{trusted_devices, two_factor, two_factor_recovery_codes};
use app::http::handlers::tasks;
use app::models::{TrustedDevice, User};
use app::services::two_factor as totp;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn current_code(secret: &str) -> String {
    let bytes = totp_rs::Secret::Encoded(secret.to_owned()).to_bytes().unwrap();

    totp_rs::TOTP::new(totp_rs::Algorithm::SHA1, 6, 1, 30, bytes, None, String::new())
        .unwrap()
        .generate_current()
        .unwrap()
}

fn pending_login(user_id: i64) -> serde_json::Value {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    json!({ "login": { "id": user_id, "remember": false, "at": now } })
}

async fn user_with_two_factor() -> laravel::Result<(User, String)> {
    let secret = totp::generate_secret();
    let user = create!(User::factory().with_two_factor(&secret) { password: "password" }).await?;

    Ok((user, secret))
}

#[laravel::test]
async fn a_trusted_browser_skips_the_challenge(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    create!(TrustedDevice::factory().with_token("known-token") { user: &user }).await?;

    app.post(route!(session::store)?)
        .cookie("trusted_device", "known-token")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_untrusted_browser_is_sent_to_the_challenge(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    let other = User::factory().create().await?;
    create!(TrustedDevice::factory().with_token("their-token") { user: &other }).await?;
    create!(TrustedDevice::factory().with_token("old-token").expired() { user: &user }).await?;

    for cookie in [None, Some("their-token"), Some("old-token"), Some("made-up")] {
        let mut request = app.post(route!(session::store)?);

        if let Some(value) = cookie {
            request = request.cookie("trusted_device", value);
        }

        request
            .form([("email", user.email.as_str()), ("password", "password")])
            .await
            .assert_redirect_to(route!(two_factor_challenge::create)?)
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn passing_the_challenge_can_trust_the_browser(app: Application) -> laravel::Result<()> {
    let (user, secret) = user_with_two_factor().await?;

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .header(
            "user-agent",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Chrome/131.0 Safari/537.36",
        )
        .form([("code", current_code(&secret).as_str()), ("remember_device", "true")])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user)
        .assert_cookie_present("trusted_device");

    let devices = TrustedDevice::query().get().await?;

    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].user_id, user.id);
    assert_eq!(devices[0].name, "Mac / Chrome");

    Ok(())
}

#[laravel::test]
async fn the_browser_is_not_trusted_unless_asked(app: Application) -> laravel::Result<()> {
    let (user, secret) = user_with_two_factor().await?;

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .form([("code", current_code(&secret).as_str())])
        .await
        .assert_authenticated_as(&user);

    assert!(TrustedDevice::query().get().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn users_can_remove_only_their_own_trusted_devices(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    let mine = create!(TrustedDevice::factory() { user: &user }).await?;
    let theirs = TrustedDevice::factory().create().await?;

    app.delete(route!(trusted_devices::destroy, &theirs)?)
        .acting_as(&user)
        .await
        .assert_not_found();
    assert_eq!(TrustedDevice::query().get().await?.len(), 2);

    app.delete(route!(trusted_devices::destroy, &mine)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(two_factor::show)?);
    assert_eq!(TrustedDevice::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn disabling_two_factor_forgets_trusted_devices(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    create!(TrustedDevice::factory() { user: &user }).await?;
    let other = TrustedDevice::factory().create().await?;

    app.delete(route!(two_factor::destroy)?)
        .acting_as(&user)
        .form([("current_password", "password")])
        .await
        .assert_redirect_to(route!(two_factor::show)?);

    let remaining = TrustedDevice::query().get().await?;

    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, other.id);

    Ok(())
}

#[laravel::test]
async fn the_settings_page_lists_trusted_devices(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    create!(TrustedDevice::factory().with_token("known-token") { user: &user, name: "Mac / Chrome" }).await?;
    create!(TrustedDevice::factory().expired() { user: &user }).await?;

    app.get(route!(two_factor::show)?)
        .acting_as(&user)
        .cookie("trusted_device", "known-token")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("trusted_devices", 1)
        .equals("trusted_devices.0.name", "Mac / Chrome")
        .equals("trusted_devices.0.current", true);

    Ok(())
}

#[laravel::test]
async fn regenerating_recovery_codes_forgets_trusted_devices(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    create!(TrustedDevice::factory() { user: &user }).await?;

    app.post(route!(two_factor_recovery_codes::store)?)
        .acting_as(&user)
        .form([("current_password", "password")])
        .await
        .assert_redirect_to(route!(two_factor::show)?);

    assert!(TrustedDevice::query().get().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn trusting_the_browser_again_replaces_the_old_device(app: Application) -> laravel::Result<()> {
    let (user, secret) = user_with_two_factor().await?;
    create!(TrustedDevice::factory().with_token("old-token") { user: &user }).await?;
    create!(TrustedDevice::factory().expired() { user: &user }).await?;

    app.post(route!(two_factor_challenge::store)?)
        .with_session(pending_login(user.id))
        .cookie("trusted_device", "old-token")
        .form([("code", current_code(&secret).as_str()), ("remember_device", "true")])
        .await
        .assert_authenticated_as(&user);

    assert_eq!(TrustedDevice::query().get().await?.len(), 1);

    Ok(())
}
