use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::Blog;

pub async fn show() -> laravel::Result<Page> {
    let blogs = Blog::query()
        .with((Blog::authors, Blog::editors, Blog::updated_by))
        .order_by(Blog::created_at.desc())
        .order_by(Blog::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|blog| json!({
            "id": blog.id,
            "title": blog.title,
            "body": blog.body,
            "author": if blog.created_by_user_id.is_none() { Some(&blog.author) } else { None },
            "created_at": blog.created_at,
            "updated_at": blog.updated_at,
            "updated_by": blog.updated_by.as_ref().map(|user| &user.name),
            "authors": blog.authors.iter().map(|user| json!({ "id": user.id, "name": user.name })).collect::<Vec<_>>(),
            "editors": blog.editors.iter().map(|user| json!({ "id": user.id, "name": user.name })).collect::<Vec<_>>(),
        }))
        .collect::<Vec<_>>();

    Ok(inertia::render("BlogList_index", props! { blogs }))
}
