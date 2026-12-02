use laravel::http::{Middleware, Next, Request, Response};
use spatie_activitylog::{ModelRef, with_causer};

use crate::models::User;

/// Attributes model changes made during a request to the signed-in user.
pub struct ActivityCauser;

impl Middleware for ActivityCauser {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let causer = request.user::<User>().await?.map(|user| ModelRef::of(&user));

        Ok(with_causer(causer, next.run(request)).await)
    }
}
