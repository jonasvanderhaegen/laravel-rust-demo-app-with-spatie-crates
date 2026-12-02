use std::collections::HashMap;

use laravel::db::seeder;
use spatie_permission::{Permission, PermissionRegistrar};

use crate::support::access;

#[seeder]
pub async fn roles() -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let guard = registrar.config().default_guard.clone();

    let mut catalog = HashMap::new();
    for name in access::PERMISSIONS {
        let permission = registrar.find_or_create_permission(name, &guard).await?;
        catalog.insert(name, permission);
    }

    for (name, grants) in access::ROLES {
        let role = registrar.find_or_create_role(name, &guard, None).await?;
        let permissions: Vec<Permission> = grants.iter().map(|grant| catalog[grant].clone()).collect();

        role.sync_permissions(&permissions).await?;
    }

    Ok(())
}
