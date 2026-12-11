use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Blog, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let members = members().await?;
    Ok(inertia::render(
        "BlogPost",
        props! { members, current_user_id => user.id, blog => Option::<serde_json::Value>::None },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, blog: Blog) -> laravel::Result<Page> {
    let authors = blog.authors().get().await?;
    let editors = blog.editors().get().await?;
    let members = members().await?;
    let blog = json!({
        "id": blog.id,
        "title": blog.title,
        "body": blog.body,
        "author_ids": authors.iter().map(|user| user.id).collect::<Vec<_>>(),
        "editor_ids": editors.iter().map(|user| user.id).collect::<Vec<_>>(),
    });
    Ok(inertia::render(
        "BlogPost",
        props! { members, current_user_id => user.id, blog },
    ))
}

async fn members() -> laravel::Result<Vec<serde_json::Value>> {
    Ok(User::query()
        .order_by(User::name)
        .order_by(User::id)
        .get()
        .await?
        .into_iter()
        .map(|user| json!({ "id": user.id, "name": user.name, "member_code": user.member_code }))
        .collect())
}
