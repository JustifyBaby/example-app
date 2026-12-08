use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Grant administrator access to an existing member.
#[command("user:make-admin")]
async fn make_admin(
    /// The member's login ID.
    member_code: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::query().filter(User::member_code.eq(&member_code)).first().await? else {
        console.error(format!("Member `{member_code}` was not found."));
        return Ok(1);
    };

    if user.is_admin {
        console.info(format!("Member `{member_code}` is already an administrator."));
        return Ok(0);
    }

    update!(user { is_admin: true }).await?;
    console.success(format!("Member `{member_code}` is now an administrator."));
    Ok(0)
}
