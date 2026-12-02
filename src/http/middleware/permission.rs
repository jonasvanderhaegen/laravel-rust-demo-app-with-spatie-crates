use laravel::http::{Middleware, Next, Request, Response};
use spatie_permission::{MiddlewareKind, PermissionMiddleware, PermissionRegistrar};

use crate::models::User;

/// Lets through only users holding the permission, directly or through a role. Install inside `Authenticate`.
pub fn permission(name: &'static str) -> RequirePermission {
    RequirePermission(name)
}

pub struct RequirePermission(&'static str);

impl Middleware for RequirePermission {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let registrar = laravel::resolve::<PermissionRegistrar>().await?;

        PermissionMiddleware::<User>::new((*registrar).clone(), MiddlewareKind::Permission, [self.0])
            .handle(request, next)
            .await
    }
}
