use app::models::User;
use spatie_permission::PermissionRegistrar;

pub async fn user_with_role(role: &str) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar.for_model(&user)?.assign_role(role).await?;

    Ok(user)
}
