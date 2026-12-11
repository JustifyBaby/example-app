use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Blog, User};

#[laravel::input]
#[validate(authenticated)]
pub struct BlogForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, min_length(10))]
    pub body: String,
    #[serde(default)]
    #[validate(bail, max_items(100), each(exists(User::id)))]
    pub author_ids: Vec<i64>,
    #[serde(default)]
    #[validate(bail, max_items(100), each(exists(User::id)))]
    pub editor_ids: Vec<i64>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<BlogForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let blog = create!(Blog {
            id: laravel::str::uuid7().to_string(),
            title: &form.title,
            body: &form.body,
            author: &user.name,
            created_by_user_id: user.id,
            updated_by_user_id: user.id,
        })
        .await?;
        let authors = if form.author_ids.is_empty() {
            vec![user.id]
        } else {
            form.author_ids.clone()
        };
        blog.authors().sync(&authors).await?;
        blog.editors().sync(&form.editor_ids).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/"))
}
