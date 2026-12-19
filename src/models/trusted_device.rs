use laravel::auth::{Access, policy};
use laravel::cookie::Cookie;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

pub const COOKIE: &str = "trusted_device";
const TRUST_DAYS: i64 = 30;

#[model]
pub struct TrustedDevice {
    pub id: i64,
    pub user_id: i64,
    #[serde(skip)]
    pub token_hash: String,
    pub name: String,
    pub last_used_at: Timestamp,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl TrustedDevice {
    /// Returns the cookie to send; only the token's hash is stored.
    pub async fn issue(user: &User, user_agent: Option<&str>, previous_token: Option<&str>) -> laravel::Result<Cookie> {
        TrustedDevice::query()
            .filter(TrustedDevice::user_id.eq(user.id))
            .filter(
                TrustedDevice::expires_at.le(laravel::now().timestamp())
                    | TrustedDevice::token_hash.eq(previous_token.map(hash).unwrap_or_default()),
            )
            .delete()
            .await?;

        let token = str::random(40);

        create!(TrustedDevice {
            user_id: user.id,
            token_hash: hash(&token),
            name: describe(user_agent),
            last_used_at: laravel::now(),
            expires_at: laravel::now().plus(TRUST_DAYS.days()),
        })
        .await?;

        Ok(Cookie::new(COOKIE, token).max_age(TRUST_DAYS.days()))
    }

    pub async fn find_valid(user_id: i64, token: &str) -> laravel::Result<Option<TrustedDevice>> {
        TrustedDevice::query()
            .filter(TrustedDevice::user_id.eq(user_id))
            .filter(TrustedDevice::token_hash.eq(hash(token)))
            .filter(TrustedDevice::expires_at.gt(laravel::now().timestamp()))
            .first()
            .await
    }

    pub async fn touch(self) -> laravel::Result<()> {
        let mut device = self;

        update!(device {
            last_used_at: laravel::now(),
        })
        .await?;

        Ok(())
    }

    pub fn is_current(&self, token: Option<&str>) -> bool {
        token.is_some_and(|token| self.token_hash == hash(token))
    }
}

pub struct TrustedDevicePolicy;

#[policy]
impl TrustedDevicePolicy {
    pub fn delete(user: &User, device: &TrustedDevice) -> Access {
        if user.id == device.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

fn describe(user_agent: Option<&str>) -> String {
    let Some(agent) = user_agent else {
        return "Unknown device".to_owned();
    };

    let os = [
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Android", "Android"),
        ("Windows", "Windows"),
        ("Mac OS X", "Mac"),
        ("Linux", "Linux"),
    ]
    .iter()
    .find(|(needle, _)| agent.contains(needle))
    .map(|(_, name)| *name);

    // Order matters: Edge and Chrome both include "Safari", and Edge includes "Chrome".
    let browser = [
        ("Edg/", "Edge"),
        ("Firefox/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ]
    .iter()
    .find(|(needle, _)| agent.contains(needle))
    .map(|(_, name)| *name);

    match (os, browser) {
        (Some(os), Some(browser)) => format!("{os} / {browser}"),
        (Some(name), None) | (None, Some(name)) => name.to_owned(),
        (None, None) => "Unknown device".to_owned(),
    }
}

#[factory(TrustedDevice)]
pub struct TrustedDeviceFactory;

impl TrustedDeviceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TrustedDevice> {
        create!(TrustedDevice {
            user: User::factory(),
            token_hash: hash(&fake.sentence()),
            name: "Mac / Chrome",
            last_used_at: laravel::now(),
            expires_at: laravel::now().plus(TRUST_DAYS.days()),
        })
    }

    pub fn with_token(self, token: &str) -> Self {
        let token_hash = hash(token);
        self.state(move |device, _| device.token_hash(token_hash.clone()))
    }

    pub fn expired(self) -> Self {
        self.state(|device, _| device.expires_at(laravel::now().minus(1.days())))
    }
}
