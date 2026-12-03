use app::actions::audit;
use app::console::prune_login_attempts;
use app::http::handlers::{dashboard, sessions};
use app::models::User;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use spatie_activitylog::Activity;
use spatie_suspicious_login::{AttemptRecord, SuspiciousLogin};

#[laravel::test]
async fn activity_older_than_a_year_is_cleaned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.travel(366.days());
    audit::logged_out(&user).await?;

    app.command("activitylog:clean --force").await.assert_successful();

    let remaining: Vec<_> = Activity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.event)
        .collect();
    assert_eq!(remaining, [Some("logout".to_owned())]);

    Ok(())
}

#[laravel::test]
async fn login_attempts_older_than_a_year_are_pruned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?);
    assert_eq!(AttemptRecord::query().get().await?.len(), 1);

    app.travel(366.days());
    prune_login_attempts(laravel::resolve::<SuspiciousLogin>().await?).await?;

    assert!(AttemptRecord::query().get().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn every_scheduled_task_is_registered(app: Application) {
    app.command("schedule:list").await.assert_successful();
}
