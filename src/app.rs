use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use spatie_permission::Role;
use spatie_suspicious_login::DeviceCookie;
use spatie_suspicious_login::drivers::Geolocation;

use crate::http::middleware::{ActivityCauser, HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, Role>());
            providers.add(spatie_activitylog::service_provider());
            providers.add(spatie_suspicious_login::service_provider());
        })
        .with_config(|config, env| {
            // The package defaults to ipinfo.io lookups; only send login IPs out when asked to.
            let geolocation = env.get::<String>("SUSPICIOUS_LOGIN_GEOLOCATION");
            if geolocation.is_none_or(|driver| driver.is_empty()) {
                config.section_mut::<spatie_suspicious_login::Config>().geolocation = Geolocation::disabled();
            }
        })
        .with_events(|events, _| {
            spatie_activitylog::observe::<User>(events);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(DeviceCookie)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(ActivityCauser)
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
