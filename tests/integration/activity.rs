use crate::support::user_with_role;
use app::actions::audit;
use app::http::handlers::{admin, dashboard, password, profile, registrations, sessions, welcome};
use app::models::User;
use app::seeders;
use app::support::access;
use laravel::model::create;
use laravel::testing::prelude::*;
use spatie_activitylog::{Activity, ModelRef};
use spatie_suspicious_login::AttemptRecord;

async fn activities(event: &str) -> laravel::Result<Vec<Activity>> {
    Activity::query()
        .filter(Activity::event.eq(event))
        .order_by(Activity::id)
        .get()
        .await
}

#[laravel::test]
async fn logging_in_is_recorded_with_the_ip(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    let logins = activities("login").await?;
    assert_eq!(logins.len(), 1);
    assert_eq!(logins[0].log_name.as_deref(), Some(audit::AUTH_LOG));
    assert_eq!(logins[0].causer(), Some(ModelRef::of(&user)));
    assert!(logins[0].get_property("ip").is_some());

    Ok(())
}

#[laravel::test]
async fn failed_logins_are_not_recorded_as_logins(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"]);

    assert!(activities("login").await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn logging_out_is_recorded(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::destroy)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(welcome::show)?);

    let logouts = activities("logout").await?;
    assert_eq!(logouts.len(), 1);
    assert_eq!(logouts[0].causer(), Some(ModelRef::of(&user)));

    Ok(())
}

#[laravel::test]
async fn profile_changes_are_attributed_to_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Old Name" }).await?;

    app.put(route!(profile::update)?)
        .acting_as(&user)
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect();

    let updates = activities("updated").await?;
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].log_name.as_deref(), Some("users"));
    assert_eq!(updates[0].causer(), Some(ModelRef::of(&user)));
    assert_eq!(updates[0].subject(), Some(ModelRef::of(&user)));
    assert_eq!(
        updates[0].attribute_changes,
        json!({ "attributes": { "name": "New Name" }, "old": { "name": "Old Name" } })
    );

    Ok(())
}

#[laravel::test]
async fn role_changes_record_who_changed_what(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let admin = user_with_role(access::ADMIN).await?;
    let author = user_with_role(access::AUTHOR).await?;

    app.put(route!(admin::user_roles::update, &author)?)
        .acting_as(&admin)
        .json(json!({ "roles": [access::EDITOR] }))
        .await
        .assert_redirect();

    let changes = activities("roles_updated").await?;
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].log_name.as_deref(), Some(audit::ACCESS_LOG));
    assert_eq!(changes[0].causer(), Some(ModelRef::of(&admin)));
    assert_eq!(changes[0].subject(), Some(ModelRef::of(&author)));
    assert_eq!(changes[0].get_property("old"), Some(&json!([access::AUTHOR])));
    assert_eq!(changes[0].get_property("new"), Some(&json!([access::EDITOR])));

    Ok(())
}

#[laravel::test]
async fn credentials_never_reach_the_activity_log(app: Application) -> laravel::Result<()> {
    app.post(route!(registrations::store)?)
        .form([
            ("name", "Jane"),
            ("email", "jane@example.com"),
            ("password", "first-secret-phrase"),
            ("password_confirmation", "first-secret-phrase"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?);
    let user = User::first_where(User::email.eq("jane@example.com"))
        .await?
        .expect("the user registered");

    app.post(route!(sessions::store)?)
        .json(json!({ "email": "jane@example.com", "password": "first-secret-phrase", "remember": true }))
        .await
        .assert_redirect_to(route!(dashboard::show)?);
    app.put(route!(password::update)?)
        .acting_as(&user)
        .form([
            ("current_password", "first-secret-phrase"),
            ("password", "second-secret-phrase"),
            ("password_confirmation", "second-secret-phrase"),
        ])
        .await
        .assert_redirect();

    let logged: Vec<_> = Activity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| json!([activity.attribute_changes, activity.properties]))
        .collect();
    let logged = json!(logged).to_string();

    assert!(logged.contains("jane@example.com"), "the registration is logged");
    assert!(!logged.contains("password"), "{logged}");
    assert!(!logged.contains("remember_token"), "{logged}");
    assert!(activities("updated").await?.is_empty());

    let password_changes = activities("password_changed").await?;
    assert_eq!(password_changes.len(), 1);
    assert_eq!(password_changes[0].causer(), Some(ModelRef::of(&user)));

    Ok(())
}

#[laravel::test]
async fn registering_records_the_first_login(app: Application) -> laravel::Result<()> {
    app.post(route!(registrations::store)?)
        .form([
            ("name", "Jane"),
            ("email", "jane@example.com"),
            ("password", "a-secret-phrase"),
            ("password_confirmation", "a-secret-phrase"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?);
    let user = User::first_where(User::email.eq("jane@example.com"))
        .await?
        .expect("the user registered");

    let logins = activities("login").await?;
    assert_eq!(logins.len(), 1);
    assert_eq!(logins[0].causer(), Some(ModelRef::of(&user)));
    assert_eq!(AttemptRecord::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn the_activity_page_handles_entries_without_a_causer(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;

    app.get(route!(admin::activity::index)?)
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("activities.data", 1)
        .equals("activities.data.0.event", "created")
        .equals("activities.data.0.causer", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_activity_page_requires_the_view_activity_permission(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;

    app.get(route!(admin::activity::index)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.get(route!(admin::activity::index)?)
        .acting_as(&author)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn editors_can_browse_the_activity_log(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    audit::logged_out(&editor).await?;

    app.get(route!(admin::activity::index)?)
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Activity/Index")
        .has("activities.links")
        .satisfies::<Vec<serde_json::Value>>("activities.data", |rows| {
            rows.first().is_some_and(|row| {
                row["event"] == "logout" && row["causer"] == editor.name && row["log_name"] == audit::AUTH_LOG
            })
        });

    Ok(())
}
