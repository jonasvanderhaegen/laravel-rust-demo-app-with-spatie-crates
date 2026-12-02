use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::{Value, json};
use spatie_activitylog::{ActivityModel, LogOptions};
use spatie_medialibrary::{HasMedia, MediaLibrary};
use spatie_tags::HasTags;
use spatie_translatable::HasTranslations;

use crate::models::User;
use crate::support::access;

#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub slug: String,
    pub title: Json<Value>,
    pub excerpt: Json<Value>,
    pub body: Json<Value>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl HasTranslations for Post {
    const TRANSLATABLE: &'static [&'static str] = &["title", "excerpt", "body"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "title" => Some(&self.title.0),
            "excerpt" => Some(&self.excerpt.0),
            "body" => Some(&self.body.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> spatie_translatable::Result<&mut Value> {
        match column {
            "title" => Ok(&mut self.title.0),
            "excerpt" => Ok(&mut self.excerpt.0),
            "body" => Ok(&mut self.body.0),
            _ => Err(spatie_translatable::Error::UnknownColumn(column.into())),
        }
    }
}

impl HasTags for Post {
    type Tag = spatie_tags::Tag;
}

impl HasMedia for Post {}

impl ActivityModel for Post {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["slug", "title", "excerpt", "published_at"])
            .log_only_dirty()
            .dont_log_empty_changes()
            .use_log_name("posts")
    }
}

impl Hooks for Post {
    async fn deleting(&self) -> laravel::Result<()> {
        let library = laravel::resolve::<MediaLibrary>().await?;
        library.delete_owner(&self.media_owner()?, false).await?;

        Ok(())
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        let title = fake.sentence();

        create!(Post {
            user: User::factory(),
            slug: fake.unique().slug(),
            title: Json(json!({ "en": title, "nl": format!("{title} (nl)") })),
            excerpt: Json(json!({ "en": fake.sentence() })),
            body: Json(json!({ "en": fake.paragraph() })),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published_at(laravel::now().timestamp()))
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        access::allows(user, access::CREATE_POSTS).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        access::allows(user, access::CREATE_POSTS).await
    }

    pub async fn update(user: &User, post: &Post) -> laravel::Result<bool> {
        if access::allows(user, access::EDIT_ANY_POST).await? {
            return Ok(true);
        }

        Ok(post.user_id == user.id && access::allows(user, access::CREATE_POSTS).await?)
    }

    pub async fn delete(user: &User, post: &Post) -> laravel::Result<bool> {
        if access::allows(user, access::DELETE_ANY_POST).await? {
            return Ok(true);
        }

        Ok(post.user_id == user.id && access::allows(user, access::CREATE_POSTS).await?)
    }

    pub async fn publish(user: &User) -> laravel::Result<bool> {
        access::allows(user, access::PUBLISH_POSTS).await
    }
}
