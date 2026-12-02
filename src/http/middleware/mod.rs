mod activity_causer;
mod handle_inertia_requests;
mod permission;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use activity_causer::ActivityCauser;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use permission::{RequirePermission, permission};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
