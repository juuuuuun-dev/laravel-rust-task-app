use app::http::handlers::tasks;
use app::models::Task;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tasks_index_renders_existing_tasks(app: Application) -> laravel::Result<()> {
    let task = Task::factory()
        .state(|t, _| t.title("Write Laravel Rust post"))
        .create()
        .await?;

    app.get(route!(tasks::index)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .has("tasks")
        .equals("tasks.0.id", task.id)
        .equals("tasks.0.title", "Write Laravel Rust post")
        .equals("tasks.0.completed", false);

    Ok(())
}

#[laravel::test]
async fn users_can_create_tasks(app: Application) -> laravel::Result<()> {
    app.post(route!(tasks::store)?)
        .form([("title", "Write Laravel Rust post")])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has(
        "tasks",
        json!({ "title": "Write Laravel Rust post", "completed": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_task_requires_title(app: Application) -> laravel::Result<()> {
    app.post(route!(tasks::store)?)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    Ok(())
}

#[laravel::test]
async fn users_can_toggle_and_delete_tasks(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.patch(route!(tasks::update, &task)?)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    let updated = Task::find_or_fail(task.id).await?;
    assert!(updated.completed);

    app.delete(route!(tasks::destroy, &task)?)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_model_missing(&task).await;
    Ok(())
}
#[laravel::test]
async fn users_can_create_tasks_with_a_description(app: Application) -> laravel::Result<()> {
    app.post(route!(tasks::store)?)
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
    app.post(route!(tasks::store)?)
        .form([("title", "Write post"), ("description", "")])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has("tasks", json!({ "title": "Write post", "description": null }))
        .await;

    Ok(())
}
