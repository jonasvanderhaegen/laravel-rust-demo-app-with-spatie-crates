use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, avatar, blog, dashboard, password, profile, registrations, sessions, welcome};
use crate::http::middleware::permission;
use crate::support::access;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/blog", blog::index);
    route.get("/blog/{post:slug}", blog::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

        route.get("/settings/profile", profile::edit);
        route.put("/settings/profile", profile::update);
        route.post("/settings/avatar", avatar::store);
        route.delete("/settings/avatar", avatar::destroy);
        route.get("/settings/password", password::edit);
        route.put("/settings/password", password::update);

        route.middleware(permission(access::MANAGE_USERS)).group(|route| {
            route.get("/admin/users", admin::users::index);
            route.put("/admin/users/{user}/roles", admin::user_roles::update);
        });

        route.middleware(permission(access::VIEW_ACTIVITY)).group(|route| {
            route.get("/admin/activity", admin::activity::index);
        });

        route.redirect("/admin", "/admin/posts");
        route.get("/admin/posts", admin::posts::index);
        route.get("/admin/posts/create", admin::posts::create);
        route.post("/admin/posts", admin::posts::store);
        route.get("/admin/posts/{post}/edit", admin::posts::edit);
        route.put("/admin/posts/{post}", admin::posts::update);
        route.delete("/admin/posts/{post}", admin::posts::destroy);
        route.put("/admin/posts/{post}/publication", admin::post_publication::update);
        route.delete("/admin/posts/{post}/publication", admin::post_publication::destroy);
        route.post("/admin/posts/{post}/cover", admin::post_covers::store);
        route.delete("/admin/posts/{post}/cover", admin::post_covers::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
