use app::models::User;
use app::seeders;
use app::support::access;
use laravel::testing::prelude::*;
use spatie_permission::PermissionRegistrar;

async fn user_with_role(role: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar.for_model(&user)?.assign_role(role).await?;

    Ok(user)
}

async fn roles_of(user: &User) -> laravel::Result<Vec<String>> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let mut roles = registrar.for_model(user)?.get_role_names().await?;
    roles.sort();

    Ok(roles)
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/admin/users").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_without_the_permission_are_forbidden(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;

    app.get("/admin/users").acting_as(&author).await.assert_status(403);

    Ok(())
}

#[laravel::test]
async fn admins_see_every_user_with_their_roles(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let admin = user_with_role(access::ADMIN).await?;
    let editor = user_with_role(access::EDITOR).await?;

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Users/Index")
        .equals("roles", json!([access::ADMIN, access::AUTHOR, access::EDITOR]))
        .equals("users.total", 2)
        .has_count("users.data", 2)
        .has("users.links")
        .satisfies::<Vec<serde_json::Value>>("users.data", |rows| {
            rows.iter()
                .any(|row| row["id"] == editor.id && row["roles"] == json!([access::EDITOR]))
        })
        .equals("auth.user.permissions", json!(access::PERMISSIONS));

    assert_eq!(roles_of(&editor).await?, [access::EDITOR]);

    Ok(())
}

#[laravel::test]
async fn admins_can_change_a_users_roles(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let admin = user_with_role(access::ADMIN).await?;
    let author = user_with_role(access::AUTHOR).await?;

    app.put(format!("/admin/users/{}/roles", author.id))
        .acting_as(&admin)
        .json(json!({ "roles": [access::EDITOR, access::AUTHOR] }))
        .await
        .assert_redirect();

    assert_eq!(roles_of(&author).await?, [access::AUTHOR, access::EDITOR]);

    Ok(())
}

#[laravel::test]
async fn unknown_roles_are_rejected(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let admin = user_with_role(access::ADMIN).await?;
    let author = user_with_role(access::AUTHOR).await?;

    app.put(format!("/admin/users/{}/roles", author.id))
        .acting_as(&admin)
        .json(json!({ "roles": ["superuser"] }))
        .await
        .assert_invalid(&["roles"]);

    assert_eq!(roles_of(&author).await?, [access::AUTHOR]);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_remove_their_own_admin_role(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let admin = user_with_role(access::ADMIN).await?;

    app.put(format!("/admin/users/{}/roles", admin.id))
        .acting_as(&admin)
        .json(json!({ "roles": [access::EDITOR] }))
        .await
        .assert_invalid(&["roles"]);

    assert_eq!(roles_of(&admin).await?, [access::ADMIN]);

    Ok(())
}

#[laravel::test]
async fn editors_cannot_change_roles(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;

    app.put(format!("/admin/users/{}/roles", editor.id))
        .acting_as(&editor)
        .json(json!({ "roles": [access::ADMIN] }))
        .await
        .assert_status(403);

    assert_eq!(roles_of(&editor).await?, [access::EDITOR]);

    Ok(())
}

#[laravel::test]
async fn the_roles_seeder_is_idempotent(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    app.seed(seeders::roles).await;

    app.assert_database_count("roles", access::ROLES.len() as u64).await;
    app.assert_database_count("permissions", access::PERMISSIONS.len() as u64)
        .await;

    Ok(())
}
