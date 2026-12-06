use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Task;
use crate::services::weather;

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct StoreTask {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let tasks = Task::query().order_by(Task::id.desc()).get().await?;
    let weather = weather::tokyo().await;

    Ok(inertia::render("Tasks/Index", props! { tasks, weather }))
}

pub async fn store(Valid(input): Valid<StoreTask>) -> laravel::Result<Redirect> {
    create!(Task { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn update(mut task: Task) -> laravel::Result<Redirect> {
    update!(task {
        completed: !task.completed,
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    Ok(redirect!(index))
}
