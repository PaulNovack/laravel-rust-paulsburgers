use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::config::admin::AdminBootstrap;
use crate::models::User;

/// Create or promote the environment-configured administrator.
#[command("admin:bootstrap")]
pub async fn bootstrap_admin(config: Section<AdminBootstrap>, console: &mut Console) -> laravel::Result<()> {
    let email = config
        .email
        .as_deref()
        .ok_or_else(|| std::io::Error::other("Set ADMIN_EMAIL before bootstrapping the administrator."))?
        .trim()
        .to_lowercase();
    let password = config
        .password
        .as_deref()
        .ok_or_else(|| std::io::Error::other("Set ADMIN_PASSWORD before bootstrapping the administrator."))?;

    if !email.contains('@') {
        return Err(std::io::Error::other("ADMIN_EMAIL must be a valid email address.").into());
    }
    if !(12..=72).contains(&password.len()) {
        return Err(std::io::Error::other("ADMIN_PASSWORD must be between 12 and 72 bytes.").into());
    }

    if let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? {
        if !user.is_admin {
            update!(user { is_admin: true }).await?;
        }
    } else {
        create!(User {
            name: &config.name,
            email: &email,
            email_verified_at: None::<laravel::time::Timestamp>,
            password,
            is_admin: true,
        })
        .await?;
    }

    console.success(format!("Administrator `{email}` is ready."));
    Ok(())
}
