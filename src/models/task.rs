use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub completed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task { title: fake.sentence() })
    }

    pub fn completed(self) -> Self {
        self.state(|task, _| task.completed(true))
    }
}
