use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Task, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    for _ in 0..3 {
        create!(Task::factory() { user: &user }).await?;
    }

    Ok(())
}
