use laravel::inertia::{self, Page, props};

use crate::models::Blog;

pub async fn show() -> laravel::Result<Page> {
    let blogs = Blog::query()
        .order_by(Blog::created_at.desc())
        .order_by(Blog::id.desc())
        .get()
        .await?;

    Ok(inertia::render("BlogList_index", props! { blogs }))
}
