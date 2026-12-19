use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Task, TaskPolicy, User};
use crate::services::weather;

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct StoreTask {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .order_by(Task::id.desc())
        .get()
        .await?;
    let weather = weather::tokyo().await;

    Ok(inertia::render("Tasks/Index", props! { tasks, weather }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTask>,
) -> laravel::Result<Redirect> {
    create!(Task {
        user_id: user.id,
        ..input
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn update(Authenticated(user): Authenticated<User>, mut task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::update, &task).await?;

    update!(task {
        completed: !task.completed,
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::delete, &task).await?;

    task.delete().await?;

    Ok(redirect!(index))
}
