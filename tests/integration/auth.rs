use app::http::handlers::{dashboard, registrations, sessions, welcome};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_page(app: Application) -> laravel::Result<()> {
    app.get(route!(sessions::create)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    app.get(route!(dashboard::show)?)
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn emails_are_matched_case_insensitively(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com", password: "password" }).await?;

    app.post(route!(sessions::store)?)
        .form([("email", "Ada@Example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_remember_checkbox_is_accepted_as_inertia_submits_it(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post(route!(sessions::store)?)
        .header("X-Inertia", "true")
        .json(json!({ "email": user.email, "password": "password", "remember": "true" }))
        .await
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post(route!(sessions::store)?)
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_can_register(app: Application) -> laravel::Result<()> {
    app.post(route!(registrations::store)?)
        .form([
            ("name", "Grace Hopper"),
            ("email", "Grace@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has("users", json!({ "email": "grace@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(registrations::store)?)
        .form([
            ("name", "Copycat"),
            ("email", user.email.as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_dashboard_requires_authentication(app: Application) -> laravel::Result<()> {
    app.get(route!(dashboard::show)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn signed_in_users_are_sent_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(sessions::create)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::destroy)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(welcome::show)?)
        .assert_guest();

    Ok(())
}
