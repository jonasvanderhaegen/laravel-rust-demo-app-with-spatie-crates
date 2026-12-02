use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;
use spatie_permission::{PermissionRegistrar, Role};

use crate::actions::audit;
use crate::models::User;
use crate::support::access;

#[laravel::input]
#[validate(authenticated)]
pub struct RoleAssignment {
    #[serde(default)]
    pub roles: Vec<String>,
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    user: User,
    Valid(form): Valid<RoleAssignment>,
) -> laravel::Result<Redirect> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let known: Vec<String> = Role::query()
        .filter(Role::guard_name.eq(registrar.config().default_guard.clone()))
        .pluck(Role::name)
        .await?;

    if let Some(role) = form.roles.iter().find(|role| !known.contains(role)) {
        invalid!(roles => format!("The role \"{role}\" does not exist."));
    }

    if admin.id == user.id && !form.roles.iter().any(|role| role == access::ADMIN) {
        invalid!(roles => "You cannot remove your own admin role.");
    }

    let assignments = registrar.for_model(&user)?;
    let old = assignments.get_role_names().await?;

    assignments.sync_roles(form.roles.iter().map(String::as_str)).await?;
    audit::roles_changed(&admin, &user, &old, &form.roles).await?;

    Ok(Redirect::back().with("status", format!("Roles updated for {}.", user.name)))
}
