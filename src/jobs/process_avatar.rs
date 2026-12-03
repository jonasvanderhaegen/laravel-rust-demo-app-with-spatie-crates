use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::actions::avatars::{self, AvatarError};
use crate::models::User;

#[derive(Queueable)]
pub struct ProcessAvatar {
    pub user: User,
    pub upload: String,
}

#[job]
impl ProcessAvatar {
    pub async fn handle(self) -> laravel::Result<()> {
        let mut user = self.user;
        let uploads = storage::disk("local")?;
        let source = uploads.get(&self.upload).await?.to_vec();

        match avatars::replace(&mut user, source).await {
            Ok(()) => {}
            Err(AvatarError::Storage(error)) => return Err(error),
            // Retrying cannot fix a file that passed the header check but will not decode...
            Err(error) => tracing::warn!(upload = %self.upload, %error, "dropping an unreadable avatar"),
        }
        uploads.delete(&self.upload).await?;

        Ok(())
    }
}
