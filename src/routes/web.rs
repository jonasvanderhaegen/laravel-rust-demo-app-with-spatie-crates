use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, dashboard, registrations, sessions, welcome};
use crate::http::middleware::permission;
use crate::support::access;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

        route.middleware(permission(access::MANAGE_USERS)).group(|route| {
            route.get("/admin/users", admin::users::index);
            route.put("/admin/users/{user}/roles", admin::user_roles::update);
        });
    });

    route.fallback(async || laravel::abort(404));
}
