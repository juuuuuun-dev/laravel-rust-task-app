use app::http::handlers::auth::session;
use app::http::handlers::tasks;
use app::models::{Task, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    app.get(route!(tasks::index)?)
        .await
        .assert_redirect_to(route!(session::create)?);

    app.post(route!(tasks::store)?)
        .form([("title", "Write Laravel Rust post")])
        .await
        .assert_redirect_to(route!(session::create)?);

    let task = Task::factory().create().await?;

    app.patch(route!(tasks::update, &task)?)
        .await
        .assert_redirect_to(route!(session::create)?);

    app.delete(route!(tasks::destroy, &task)?)
        .await
        .assert_redirect_to(route!(session::create)?);

    Ok(())
}

#[laravel::test]
async fn tasks_index_renders_only_the_users_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user, title: "Write Laravel Rust post" }).await?;
    Task::factory().create().await?;

    app.get(route!(tasks::index)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .has_count("tasks", 1)
        .equals("tasks.0.id", task.id)
        .equals("tasks.0.title", "Write Laravel Rust post")
        .equals("tasks.0.completed", false);

    Ok(())
}

#[laravel::test]
async fn users_can_create_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(tasks::store)?)
        .acting_as(&user)
        .form([("title", "Write Laravel Rust post")])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has(
        "tasks",
        json!({ "title": "Write Laravel Rust post", "completed": false, "user_id": user.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_task_requires_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(tasks::store)?)
        .acting_as(&user)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    Ok(())
}

#[laravel::test]
async fn users_can_create_tasks_with_a_description(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(tasks::store)?)
        .acting_as(&user)
        .form([("title", "Write post"), ("description", "Cover factories")])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has(
        "tasks",
        json!({ "title": "Write post", "description": "Cover factories" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_blank_description_is_stored_as_null(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(tasks::store)?)
        .acting_as(&user)
        .form([("title", "Write post"), ("description", "")])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has("tasks", json!({ "title": "Write post", "description": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_can_toggle_and_delete_their_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user }).await?;

    app.patch(route!(tasks::update, &task)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    let updated = Task::find_or_fail(task.id).await?;
    assert!(updated.completed);

    app.delete(route!(tasks::destroy, &task)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_model_missing(&task).await;
    Ok(())
}

#[laravel::test]
async fn users_cannot_modify_other_users_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().create().await?;

    app.patch(route!(tasks::update, &task)?)
        .acting_as(&user)
        .await
        .assert_not_found();

    app.delete(route!(tasks::destroy, &task)?)
        .acting_as(&user)
        .await
        .assert_not_found();

    let unchanged = Task::find_or_fail(task.id).await?;
    assert!(!unchanged.completed);
    Ok(())
}

#[laravel::test]
async fn tasks_index_includes_todays_tokyo_weather(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake().with(
        "api.open-meteo.com/*",
        json!({
            "current": { "temperature_2m": 12.3, "weather_code": 1 },
            "daily": { "temperature_2m_max": [15.0], "temperature_2m_min": [8.0] },
        }),
    );

    app.get(route!(tasks::index)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .has("weather")
        .equals("weather.temperature", 12.3)
        .equals("weather.high", 15.0)
        .equals("weather.low", 8.0)
        .equals("weather.description", "Partly cloudy");

    Ok(())
}

#[laravel::test]
async fn tasks_index_still_renders_when_the_weather_api_is_unreachable(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake().with("api.open-meteo.com/*", client::failed_connection());

    app.get(route!(tasks::index)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .equals("weather", serde_json::Value::Null);

    Ok(())
}
