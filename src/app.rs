use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use spatie_medialibrary::MediaLibrary;
use spatie_permission::Role;
use spatie_suspicious_login::DeviceCookie;
use spatie_suspicious_login::drivers::Geolocation;

use crate::config::media::Media;

use crate::http::middleware::{ActivityCauser, HandleInertiaRequests, example_middleware};
use crate::models::{Post, User};
use crate::routes;
use crate::support::locales;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, Role>());
            providers.add(spatie_activitylog::service_provider());
            providers.add(spatie_suspicious_login::service_provider());
            providers.add(spatie_translatable::service_provider());
            providers.add(spatie_tags::service_provider());
            providers.add(spatie_markdown::service_provider());
            providers.add(spatie_medialibrary::service_provider());
            providers.add(spatie_query_builder::service_provider());
            #[cfg(feature = "debugbar")]
            providers.add(debugbar::DebugbarServiceProvider);
        })
        .with_config(|config, env| {
            // The package defaults to ipinfo.io lookups; only send login IPs out when asked to.
            let geolocation = env.get::<String>("SUSPICIOUS_LOGIN_GEOLOCATION");
            if geolocation.is_none_or(|driver| driver.is_empty()) {
                config.section_mut::<spatie_suspicious_login::Config>().geolocation = Geolocation::disabled();
            }

            let translatable = config.section_mut::<spatie_translatable::Translatable>();
            translatable.locales = locales::SUPPORTED.map(String::from).to_vec();
            translatable.fallback_locale = Some(locales::DEFAULT.to_owned());

            // Raw HTML stays escaped: authors are not trusted with markup.
            let markdown = config.section_mut::<spatie_markdown::MarkdownConfig>();
            markdown.renderer = markdown
                .renderer
                .clone()
                .github_flavored(true)
                .render_anchors_as_links(true);
        })
        .with_services(|services| {
            let mut library = MediaLibrary::from_config(services.config());
            Post::register_media(&mut library, services.config().section::<Media>().optimize_images);
            services.instance(library);
        })
        .with_events(|events, _| {
            spatie_activitylog::observe::<User>(events);
            spatie_activitylog::observe::<Post>(events);
            spatie_tags::listen::<Post>(events);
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
