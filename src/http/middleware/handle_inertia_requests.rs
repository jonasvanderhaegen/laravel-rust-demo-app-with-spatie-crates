use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use spatie_permission::PermissionRegistrar;

use crate::actions::avatars;
use crate::models::User;

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct AuthUser {
    id: i64,
    name: String,
    email: String,
    avatar: Option<String>,
    permissions: Vec<String>,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = match request.user::<User>().await? {
            Some(user) => Some(auth_user(user).await?),
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => serde_json::json!({ "user": user }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

async fn auth_user(user: User) -> laravel::Result<AuthUser> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let permissions = registrar
        .for_model(&user)?
        .get_all_permissions()
        .await?
        .into_iter()
        .map(|permission| permission.name)
        .collect();

    Ok(AuthUser {
        avatar: avatars::url(&user).await?,
        id: user.id,
        name: user.name,
        email: user.email,
        permissions,
    })
}
