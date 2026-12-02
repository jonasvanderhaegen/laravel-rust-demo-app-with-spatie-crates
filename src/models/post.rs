use laravel::auth::policy;
use laravel::db::{self, Builder, Condition, Json, col};
use laravel::model::{BelongsTo, Faker, Hooks, IntoCreate, Model, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};
use spatie_activitylog::{ActivityModel, LogOptions};
use spatie_medialibrary::{Collection, Conversion, HasMedia, MediaLibrary, OutputFormat};
use spatie_permission::PermissionRegistrar;
use spatie_tags::HasTags;
use spatie_translatable::HasTranslations;

use crate::models::User;
use crate::support::{access, locales};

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

/// URLs of a post's cover image and its conversions.
#[derive(Debug, Clone, Serialize)]
pub struct Cover {
    pub url: String,
    pub thumb: String,
    pub webp: String,
}

impl Post {
    pub const COVER: &'static str = "cover";

    /// Registers the cover collection and its conversions. The optimizer
    /// binaries are opt-in, so conversions skip them unless `optimize` is set.
    pub fn register_media(library: &mut MediaLibrary, optimize: bool) {
        let kind = Self::META.morph;
        let conversion = |conversion: Conversion| {
            let conversion = conversion.perform_on_collections([Self::COVER]).non_queued();
            if optimize {
                conversion
            } else {
                conversion.non_optimized()
            }
        };

        library
            .register_collection(
                kind,
                Collection::new(Self::COVER).single_file().accepts_mime_types([
                    "image/jpeg",
                    "image/png",
                    "image/webp",
                ]),
            )
            .register_conversion(kind, conversion(Conversion::new("thumb").width(320)))
            .register_conversion(
                kind,
                conversion(Conversion::new("webp").width(1200).format(OutputFormat::Webp)),
            );
    }

    pub async fn cover(&self, library: &MediaLibrary) -> laravel::Result<Option<Cover>> {
        let Some(media) = library.get_first_media(&self.media_owner()?, Self::COVER).await? else {
            return Ok(None);
        };

        Ok(Some(Cover {
            url: library.get_url(&media, "").await?,
            thumb: library.get_available_url(&media, &["thumb"]).await?,
            webp: library.get_available_url(&media, &["webp"]).await?,
        }))
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
}

impl Post {
    /// Posts readers may see.
    pub fn published() -> Builder<Post> {
        Post::query().filter(Self::live())
    }

    /// Published at a moment that is not in the future, matching [`Post::status`].
    /// Drafts have no date, so the comparison leaves them out.
    pub fn live() -> Condition {
        !Post::published_at.is_future()
    }

    pub fn status(&self) -> PostStatus {
        match self.published_at {
            None => PostStatus::Draft,
            Some(at) if at > laravel::now().timestamp() => PostStatus::Scheduled,
            Some(_) => PostStatus::Published,
        }
    }

    /// The column's text in `locale`, falling back to the default locale.
    pub fn translated(&self, column: &str, locale: &str) -> String {
        self.translation_attribute(column)
            .and_then(|value| value.get(locale).or_else(|| value.get(locales::DEFAULT)))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    pub fn is_published(&self) -> bool {
        self.status() == PostStatus::Published
    }

    /// Tag names in the default locale, which is where every tag is named.
    pub async fn tag_names(&self) -> laravel::Result<Vec<String>> {
        let tags = self.taggable().tags().get().await?;

        Ok(tags
            .iter()
            .filter_map(|tag| tag.name.0.get(locales::DEFAULT).and_then(Value::as_str))
            .map(str::to_owned)
            .collect())
    }

    /// Matches titles containing `search` in any supported locale, ignoring case.
    /// `%` and `_` in the search match themselves.
    pub fn title_contains(search: &str) -> Condition {
        let escaped = search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");

        db::any(
            locales::SUPPORTED
                .iter()
                .map(|locale| col(format!("title->{locale}")).like(format!("%{escaped}%"))),
        )
    }
}

/// What a user may do with posts, read from their permissions in one lookup.
pub struct PostAbilities {
    user_id: i64,
    create: bool,
    edit_any: bool,
    delete_any: bool,
    publish: bool,
}

impl PostAbilities {
    pub async fn of(user: &User) -> laravel::Result<Self> {
        let registrar = laravel::resolve::<PermissionRegistrar>().await?;
        let permissions = registrar.for_model(user)?.get_all_permissions().await?;
        let has = |name: &str| permissions.iter().any(|permission| permission.name == name);

        Ok(Self {
            user_id: user.id,
            create: has(access::CREATE_POSTS),
            edit_any: has(access::EDIT_ANY_POST),
            delete_any: has(access::DELETE_ANY_POST),
            publish: has(access::PUBLISH_POSTS),
        })
    }

    pub fn can_create(&self) -> bool {
        self.create
    }

    pub fn can_see_every_post(&self) -> bool {
        self.edit_any
    }

    pub fn can_update(&self, post: &Post) -> bool {
        self.edit_any || self.owns(post)
    }

    pub fn can_delete(&self, post: &Post) -> bool {
        self.delete_any || self.owns(post)
    }

    pub fn can_publish(&self) -> bool {
        self.publish
    }

    fn owns(&self, post: &Post) -> bool {
        self.create && post.user_id == self.user_id
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(PostAbilities::of(user).await?.can_create())
    }

    pub async fn update(user: &User, post: &Post) -> laravel::Result<bool> {
        Ok(PostAbilities::of(user).await?.can_update(post))
    }

    pub async fn delete(user: &User, post: &Post) -> laravel::Result<bool> {
        Ok(PostAbilities::of(user).await?.can_delete(post))
    }

    pub async fn publish(user: &User) -> laravel::Result<bool> {
        Ok(PostAbilities::of(user).await?.can_publish())
    }
}
