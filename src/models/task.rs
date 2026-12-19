use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Task {
    pub id: i32,
    pub user_id: i64,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub completed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub fn update(user: &User, task: &Task) -> Access {
        owned_by(user, task)
    }

    pub fn delete(user: &User, task: &Task) -> Access {
        owned_by(user, task)
    }
}

fn owned_by(user: &User, task: &Task) -> Access {
    if user.id == task.user_id {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            user: User::factory(),
            title: fake.sentence(),
        })
    }

    pub fn completed(self) -> Self {
        self.state(|task, _| task.completed(true))
    }
}
