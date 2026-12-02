mod inspire;

use laravel::container::Inject;
use laravel::schedule::{self, Schedule};
use spatie_suspicious_login::SuspiciousLogin;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("activitylog:clean --force").daily();
    schedule.call(prune_login_attempts).daily();
}

pub async fn prune_login_attempts(monitor: Inject<SuspiciousLogin>) -> laravel::Result<()> {
    let pruned = monitor.prune().await?;
    tracing::info!(pruned, "Pruned old login attempts");

    Ok(())
}
