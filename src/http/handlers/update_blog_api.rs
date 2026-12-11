use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Blog, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBlog {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, min_length(10))]
    body: String,
    #[validate(bail, max_items(100), each(exists(User::id)))]
    author_ids: Vec<i64>,
    #[validate(bail, max_items(100), each(exists(User::id)))]
    editor_ids: Vec<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut blog: Blog,
    Valid(form): Valid<UpdateBlog>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        update!(blog {
            title: &form.title,
            body: &form.body,
            updated_by_user_id: user.id,
        })
        .await?;
        blog.authors().sync(&form.author_ids).await?;
        blog.editors().sync(&form.editor_ids).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/"))
}
