use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use serde::Serialize;
use spatie_permission::{PermissionRegistrar, Role};

use crate::models::User;

#[derive(Serialize)]
struct UserRow {
    id: i64,
    name: String,
    email: String,
    roles: Vec<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let roles = Role::query()
        .filter(Role::guard_name.eq(registrar.config().default_guard.clone()))
        .order_by(Role::name)
        .get()
        .await?;

    let mut roles_by_user: HashMap<String, Vec<String>> = HashMap::new();
    for role in &roles {
        for subject in registrar.role(role).await?.models("user", None).await? {
            roles_by_user.entry(subject.id).or_default().push(role.name.clone());
        }
    }

    let users = User::query()
        .order_by(User::name)
        .order_by(User::id)
        .paginate(25)
        .await?
        .map(|user| UserRow {
            roles: roles_by_user.remove(&user.id.to_string()).unwrap_or_default(),
            id: user.id,
            name: user.name,
            email: user.email,
        });

    let roles: Vec<String> = roles.into_iter().map(|role| role.name).collect();

    Ok(inertia::render("admin/Users/Index", props! { users, roles }))
}
