use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;
use spatie_activitylog::Activity;

use crate::models::User;

#[derive(Serialize)]
struct ActivityRow {
    id: i64,
    log_name: Option<String>,
    event: Option<String>,
    description: String,
    causer: Option<String>,
    subject: Option<String>,
    changes: Value,
    properties: Value,
    created_at: Timestamp,
}

pub async fn index() -> laravel::Result<Page> {
    let activities = Activity::query().order_by(Activity::id.desc()).paginate(30).await?;

    let causer_ids: Vec<i64> = activities
        .items()
        .iter()
        .filter_map(|activity| activity.causer())
        .filter(|causer| causer.kind == "user")
        .filter_map(|causer| causer.id.parse().ok())
        .collect();
    let names: HashMap<String, String> = if causer_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(causer_ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id.to_string(), user.name))
            .collect()
    };

    let activities = activities.map(|activity| ActivityRow {
        causer: activity.causer().map(|causer| {
            names
                .get(&causer.id)
                .cloned()
                .unwrap_or(format!("{} #{}", causer.kind, causer.id))
        }),
        subject: activity
            .subject()
            .map(|subject| format!("{} #{}", subject.kind, subject.id)),
        id: activity.id,
        log_name: activity.log_name,
        event: activity.event,
        description: activity.description,
        changes: activity.attribute_changes,
        properties: activity.properties,
        created_at: activity.created_at,
    });

    Ok(inertia::render("admin/Activity/Index", props! { activities }))
}
