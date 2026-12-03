use std::collections::HashMap;
use std::collections::hash_map::Entry;

use laravel::auth::{Access, policy};
use laravel::db::{self, Builder, Condition, Json, col};
use laravel::model::{BelongsTo, Faker, Hooks, IntoCreate, Model, create, factory, model};
use laravel::pagination::Paginator;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};
use spatie_activitylog::{ActivityModel, LogOptions};
use spatie_medialibrary::{Collection, Conversion, HasMedia, Media, MediaLibrary, MediaRecord, OutputFormat};
use spatie_permission::PermissionRegistrar;
use spatie_query_builder::AllowedFilter;
use spatie_tags::{HasTags, Tag, TagQuery, Tags};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
}

impl Post {
    pub const COVER: &'static str = "cover";

    pub fn published() -> Builder<Post> {
        Post::query().filter(Self::live())
    }

    // Drafts have a NULL date, which the comparison leaves out...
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

    pub fn is_published(&self) -> bool {
        self.status() == PostStatus::Published
    }

    pub fn translated(&self, column: &str, locale: &str) -> String {
        self.translation_attribute(column)
            .and_then(|value| value.get(locale).or_else(|| value.get(locales::DEFAULT)))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    // Escaped so that `%` and `_` in the search match themselves...
    pub fn title_contains(search: &str) -> Condition {
        let escaped = search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");

        db::any(
            locales::SUPPORTED
                .iter()
                .map(|locale| col(format!("title->{locale}")).like(format!("%{escaped}%"))),
        )
    }

    pub fn title_filter(name: &str) -> AllowedFilter<Post> {
        AllowedFilter::callback(name, |query, value| {
            Ok(match filter_text(value) {
                Some(search) => query.filter(Self::title_contains(&search)),
                None => query,
            })
        })
        .delimiter("")
    }

    pub fn status_filter(name: &str) -> AllowedFilter<Post> {
        AllowedFilter::callback(name, |query, value| {
            Ok(match filter_text(value).as_deref() {
                Some("draft") => query.filter(Post::published_at.is_null()),
                Some("scheduled") => query.filter(Post::published_at.is_future()),
                Some("published") => query.filter(Self::live()),
                _ => query,
            })
        })
    }

    pub fn tag_filter(name: &str) -> laravel::Result<AllowedFilter<Post>> {
        let tags = Tags::new(locales::DEFAULT)?;

        Ok(AllowedFilter::callback(name, move |query, value| {
            let names = filter_texts(value);
            if names.is_empty() {
                return Ok(query);
            }
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            Ok(query.with_any_tag_names(&tags, &names, None))
        }))
    }

    pub async fn tag_names(&self) -> laravel::Result<Vec<String>> {
        let tags = self.taggable().tags().get().await?;

        Ok(tags.iter().filter_map(|tag| tag_name(&tag.name.0)).collect())
    }

    pub async fn cover(&self, library: &MediaLibrary) -> laravel::Result<Option<Cover>> {
        match library.get_first_media(&self.media_owner()?, Self::COVER).await? {
            Some(media) => Ok(Some(Cover::of(&media, library).await?)),
            None => Ok(None),
        }
    }

    // Conversions run on the queue, so a large upload never holds the request...
    pub fn register_media(library: &mut MediaLibrary, optimize: bool) {
        let kind = Self::META.morph;
        let conversion = |conversion: Conversion| {
            let conversion = conversion.perform_on_collections([Self::COVER]).queued();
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
    type Tag = Tag;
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

#[derive(Debug, Clone, Serialize)]
pub struct Cover {
    pub url: String,
    pub thumb: String,
    pub webp: String,
}

impl Cover {
    async fn of(media: &Media, library: &MediaLibrary) -> laravel::Result<Self> {
        Ok(Self {
            url: library.get_url(media, "").await?,
            thumb: library.get_available_url(media, &["thumb"]).await?,
            webp: library.get_available_url(media, &["webp"]).await?,
        })
    }
}

#[derive(Serialize)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub published_at: Option<Timestamp>,
    pub tags: Vec<String>,
    pub cover: Option<Cover>,
}

impl PostSummary {
    pub async fn of(post: &Post, locale: &str, library: &MediaLibrary) -> laravel::Result<Self> {
        Ok(Self::new(
            post,
            locale,
            post.tag_names().await?,
            post.cover(library).await?,
        ))
    }

    pub async fn page(
        posts: Paginator<Post>,
        locale: &str,
        library: &MediaLibrary,
    ) -> laravel::Result<Paginator<Self>> {
        let mut tags = tag_names_by_post(posts.items()).await?;
        let mut covers = covers_by_post(posts.items(), library).await?;

        Ok(posts.map(|post| {
            let tags = tags.remove(&post.id).unwrap_or_default();
            let cover = covers.remove(&post.id);
            Self::new(&post, locale, tags, cover)
        }))
    }

    fn new(post: &Post, locale: &str, tags: Vec<String>, cover: Option<Cover>) -> Self {
        Self {
            slug: post.slug.clone(),
            title: post.translated("title", locale),
            excerpt: post.translated("excerpt", locale),
            published_at: post.published_at,
            tags,
            cover,
        }
    }
}

async fn tag_names_by_post(posts: &[Post]) -> laravel::Result<HashMap<i64, Vec<String>>> {
    let ids: Vec<i64> = posts.iter().map(|post| post.id).collect();
    let config = laravel::config()
        .get::<spatie_tags::Config>()
        .cloned()
        .unwrap_or_default();
    let (pivot, owner, tags) = (&config.table, &config.morph_name, Tag::META.table);

    let rows: Vec<(i64, Json<Value>)> = db::table(pivot.as_str())
        .join(tags, col(format!("{tags}.id")).eq(col(format!("{pivot}.tag_id"))))
        .filter(col(format!("{pivot}.{owner}_type")).eq(Post::META.morph))
        .filter(col(format!("{pivot}.{owner}_id")).is_in(&ids))
        .order_by(col(format!("{tags}.order_column")).asc())
        .order_by(col(format!("{tags}.id")).asc())
        .select([format!("{pivot}.{owner}_id"), format!("{tags}.name")])
        .get()
        .await?;

    let mut names: HashMap<i64, Vec<String>> = HashMap::new();
    for (post_id, name) in rows {
        if let Some(name) = tag_name(&name.0) {
            names.entry(post_id).or_default().push(name);
        }
    }
    Ok(names)
}

async fn covers_by_post(posts: &[Post], library: &MediaLibrary) -> laravel::Result<HashMap<i64, Cover>> {
    // medialibrary stores an integer owner key as its JSON text...
    let owners: HashMap<String, i64> = posts.iter().map(|post| (post.id.to_string(), post.id)).collect();
    let owner_ids: Vec<&String> = owners.keys().collect();

    let mut records = MediaRecord::query()
        .filter(MediaRecord::owner_kind.eq(Post::META.morph))
        .filter(MediaRecord::owner_id.is_in(owner_ids))
        .filter(MediaRecord::collection_name.eq(Post::COVER))
        .get()
        .await?;
    records.sort_by_key(|record| (record.data.order_column, record.id));

    let mut covers = HashMap::new();
    for record in records {
        let Some(&post_id) = owners.get(&record.owner_id) else {
            continue;
        };
        if let Entry::Vacant(entry) = covers.entry(post_id) {
            entry.insert(Cover::of(&record.data, library).await?);
        }
    }
    Ok(covers)
}

// Every tag is named in the default locale...
fn tag_name(names: &Value) -> Option<String> {
    names.get(locales::DEFAULT).and_then(Value::as_str).map(str::to_owned)
}

// The query builder turns `true` and `false` into booleans, so read them back as text...
fn filter_text(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!text.is_empty()).then_some(text)
}

fn filter_texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(values) => values.iter().filter_map(filter_text).collect(),
        value => filter_text(value).into_iter().collect(),
    }
}

// Permissions are read once per request instead of once per ability...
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

    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(Self::hidden_unless(PostAbilities::of(user).await?.can_update(post)))
    }

    pub async fn delete(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(Self::hidden_unless(PostAbilities::of(user).await?.can_delete(post)))
    }

    pub async fn publish(user: &User, post: &Post) -> laravel::Result<Access> {
        let abilities = PostAbilities::of(user).await?;
        if !abilities.can_update(post) {
            return Ok(Access::deny_as_not_found());
        }

        Ok(abilities.can_publish().into())
    }
}

impl PostPolicy {
    // A 404 rather than a 403, so authors cannot learn which post ids exist...
    fn hidden_unless(allowed: bool) -> Access {
        if allowed {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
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
