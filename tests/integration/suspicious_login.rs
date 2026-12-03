use app::http::handlers::{dashboard, sessions};
use app::models::User;
use laravel::mail;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use spatie_activitylog::Activity;
use spatie_suspicious_login::SuspiciousLoginMail;
use spatie_suspicious_login::drivers::LocationDriver;

const BROWSER: &str = "Mozilla/5.0 (Macintosh) AppleWebKit/537.36 Chrome/141.0 Safari/537.36";

fn log_in(app: &Application, ip: [u8; 4], email: &str, password: &str) -> TestRequest {
    app.post(route!(sessions::store).expect("the login route"))
        .with_ip(ip)
        .header("user-agent", BROWSER)
        .form([("email", email), ("password", password)])
}

async fn flagged() -> laravel::Result<Vec<Activity>> {
    Activity::query()
        .filter(Activity::event.eq("suspicious_login"))
        .get()
        .await
}

#[laravel::test]
async fn an_unusual_login_warns_the_account_owner(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    log_in(&app, [81, 82, 83, 84], &user.email, "password")
        .await
        .assert_redirect_to(route!(dashboard::show)?);
    for _ in 0..5 {
        log_in(&app, [9, 9, 9, 9], &user.email, "wrong")
            .await
            .assert_invalid(&["email"]);
    }
    log_in(&app, [5, 6, 7, 8], &user.email, "password")
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    mail.assert_queued_where::<SuspiciousLoginMail>(|queued| queued.has_to(&user.email));

    let flagged = flagged().await?;
    assert_eq!(flagged.len(), 1);
    assert_eq!(flagged[0].get_property("risk_score"), Some(&json!(65)));
    assert_eq!(
        flagged[0].get_property("reasons"),
        Some(&json!(["NewDevice", "NewIp", "FailedAttempts"]))
    );

    Ok(())
}

#[laravel::test]
async fn a_returning_device_is_not_flagged(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    let first = log_in(&app, [81, 82, 83, 84], &user.email, "password").await;
    first.assert_redirect_to(route!(dashboard::show)?);
    let device = first
        .cookie("suspicious_login_device")
        .expect("a device cookie is issued");

    log_in(&app, [81, 82, 83, 84], &user.email, "password")
        .cookie("suspicious_login_device", device)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    mail.assert_queued_times::<SuspiciousLoginMail>(0);
    assert!(flagged().await?.is_empty());

    Ok(())
}

fn geolocation_driver() -> LocationDriver {
    let config = laravel::config::config();

    config
        .section::<spatie_suspicious_login::Config>()
        .geolocation
        .driver
        .clone()
}

fn with_geolocation(driver: &'static str) -> Application {
    app::testing::configure()
        .with_envs([("SUSPICIOUS_LOGIN_GEOLOCATION", driver)])
        .create()
}

fn empty_geolocation() -> Application {
    with_geolocation("")
}

fn ipinfo_geolocation() -> Application {
    with_geolocation("ipinfo")
}

#[laravel::test]
async fn login_ips_stay_local_unless_geolocation_is_configured(_app: Application) {
    assert!(matches!(geolocation_driver(), LocationDriver::Null));
}

#[laravel::test(app = empty_geolocation)]
async fn an_empty_geolocation_setting_keeps_ips_local(_app: Application) {
    assert!(matches!(geolocation_driver(), LocationDriver::Null));
}

#[laravel::test(app = ipinfo_geolocation)]
async fn a_configured_geolocation_driver_is_used(_app: Application) {
    assert!(matches!(geolocation_driver(), LocationDriver::Ipinfo(_)));
}
