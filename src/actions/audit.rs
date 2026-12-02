//! Security-relevant actions that are not model changes, recorded in the activity log.

use std::net::IpAddr;

use serde_json::{Value, json};
use spatie_activitylog::ActivityLog;

use crate::models::User;

pub const AUTH_LOG: &str = "auth";
pub const ACCESS_LOG: &str = "access";

pub async fn logged_in(user: &User, ip: IpAddr) -> laravel::Result<()> {
    record(AUTH_LOG, "login", "Logged in", user, user, [("ip", json!(ip))]).await
}

pub async fn logged_out(user: &User) -> laravel::Result<()> {
    record(AUTH_LOG, "logout", "Logged out", user, user, []).await
}

pub async fn roles_changed(admin: &User, user: &User, old: &[String], new: &[String]) -> laravel::Result<()> {
    let properties = [("old", json!(old)), ("new", json!(new))];

    record(
        ACCESS_LOG,
        "roles_updated",
        "Updated the roles of :subject.name",
        admin,
        user,
        properties,
    )
    .await
}

async fn record<const N: usize>(
    log_name: &str,
    event: &str,
    description: &str,
    causer: &User,
    subject: &User,
    properties: [(&str, Value); N],
) -> laravel::Result<()> {
    let log = laravel::resolve::<ActivityLog>().await?;

    log.activity()
        .in_log(log_name)
        .event(event)
        .caused_by_model(causer)?
        .performed_on_model(subject)?
        .with_properties(
            properties
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
        .log(description)
        .await?;

    Ok(())
}
