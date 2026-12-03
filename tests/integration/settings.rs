use app::http::handlers::{password, profile, sessions};
use app::models::User;
use laravel::hash::{self, Password};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn settings_pages_require_authentication(app: Application) -> laravel::Result<()> {
    app.get(route!(profile::edit)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.get(route!(password::edit)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_see_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(profile::edit)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Profile")
        .equals("name", &user.name)
        .equals("email", &user.email);

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(profile::update)?)
        .acting_as(&user)
        .form([("name", "Jane Doe"), ("email", "Jane@Example.com")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "name": "Jane Doe", "email": "jane@example.com" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_email_must_stay_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.put(route!(profile::update)?)
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "TAKEN@example.com")])
        .await
        .assert_invalid(&["email"]);

    app.assert_database_has("users", json!({ "id": user.id, "email": user.email }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_can_keep_their_own_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(profile::update)?)
        .acting_as(&user)
        .form([("name", "Renamed"), ("email", user.email.as_str())])
        .await
        .assert_redirect()
        .assert_valid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(password::update)?)
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "a-new-secret-phrase"),
            ("password_confirmation", "a-new-secret-phrase"),
        ])
        .await
        .assert_redirect()
        .assert_valid(&["current_password", "password"]);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(hash::check(&Password::from("a-new-secret-phrase"), &user.password).await);

    Ok(())
}

#[laravel::test]
async fn the_current_password_must_match(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(password::update)?)
        .acting_as(&user)
        .form([
            ("current_password", "not-my-password"),
            ("password", "a-new-secret-phrase"),
            ("password_confirmation", "a-new-secret-phrase"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    let user = User::find(user.id).await?.expect("the user exists");
    assert!(hash::check(&Password::from("password"), &user.password).await);

    Ok(())
}
