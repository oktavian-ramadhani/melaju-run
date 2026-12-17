use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Registration, Tenant};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[default]
    pub role: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub city: Option<String>,
    pub phone: Option<String>,
    pub running_type: Option<String>,
    pub runner_bio: Option<String>,
    #[default]
    pub distance_preferences: String,
    #[default]
    pub terrain_preference: String,
    pub onboarding_completed_at: Option<Timestamp>,
    #[default]
    pub pref_reduce_motion: bool,
    #[default]
    pub pref_reduce_transparency: bool,
    #[default]
    pub notif_event_updates: bool,
    #[default]
    pub notif_reminders: bool,
    #[default]
    pub notif_rpc: bool,
    #[default]
    pub notif_results: bool,
    #[default]
    pub notif_promo: bool,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "owner_user_id")]
    pub tenants: HasMany<Tenant>,
    #[has_many]
    pub registrations: HasMany<Registration>,
}

impl User {
    pub fn is_organizer(&self) -> bool {
        self.role == "organizer" || self.role == "superadmin"
    }

    pub fn effective_display_name(&self) -> &str {
        self.display_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.name)
    }

    pub fn initials(&self) -> String {
        let label = self.effective_display_name();
        let chars: Vec<char> = label
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .collect();
        if chars.is_empty() {
            "ML".to_owned()
        } else {
            chars.into_iter().collect::<String>().to_uppercase()
        }
    }

    pub fn parsed_distances(&self) -> Vec<String> {
        serde_json::from_str::<Vec<String>>(&self.distance_preferences).unwrap_or_default()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            role: "participant",
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn organizer(self) -> Self {
        self.state(|user, _| user.role("organizer"))
    }
}
