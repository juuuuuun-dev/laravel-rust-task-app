use app::http::handlers::auth::{registration, session};
use app::http::handlers::tasks;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post(route!(session::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(tasks::index)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn login_fails_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post(route!(session::store)?)
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_is_throttled_after_repeated_failures(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post(route!(session::store)?)
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post(route!(session::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_redirected_away_from_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(session::create)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    Ok(())
}

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    app.post(route!(registration::store)?)
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has("users", json!({ "name": "Taylor", "email": "taylor@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(registration::store)?)
        .form([
            ("name", "Taylor"),
            ("email", user.email.as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(session::destroy)?)
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_redirected_away_from_register(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(registration::create)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_matching_password_confirmation(app: Application) -> laravel::Result<()> {
    app.post(route!(registration::store)?)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_guest();

    Ok(())
}
