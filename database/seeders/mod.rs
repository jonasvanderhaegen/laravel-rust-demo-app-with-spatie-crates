mod roles;

use laravel::db::seeder;
use laravel::model::create;
use spatie_permission::PermissionRegistrar;

use crate::models::User;
use crate::support::access;

pub use roles::roles;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    roles().await?;

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar.for_model(&user)?.assign_role(access::ADMIN).await?;

    Ok(())
}
