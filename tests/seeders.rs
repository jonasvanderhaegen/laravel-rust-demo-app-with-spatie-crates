use app::models::User;
use app::seeders;
use app::support::access;
use laravel::testing::prelude::*;
use spatie_permission::PermissionRegistrar;

#[laravel::test]
async fn the_default_seeder_creates_an_admin_test_user(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let user = User::first_where(User::email.eq("test@example.com"))
        .await?
        .expect("the test user is seeded");
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;

    assert_eq!(registrar.for_model(&user)?.get_role_names().await?, [access::ADMIN]);

    Ok(())
}
