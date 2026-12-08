use app::models::Blog;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_blogs(app: Application) -> laravel::Result<()> {
    create!(Blog {
        id: "first-post",
        title: "はじめまして",
        body: "ブログの本文です。",
        author: "メンバー",
    })
    .await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("BlogList_index")
        .has_count("blogs", 1)
        .equals("blogs.0.id", "first-post")
        .equals("blogs.0.title", "はじめまして")
        .equals("blogs.0.body", "ブログの本文です。")
        .equals("blogs.0.author", "メンバー")
        .has("blogs.0.created_at")
        .has("blogs.0.updated_at");

    Ok(())
}

#[laravel::test]
async fn the_blog_list_can_be_empty(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("BlogList_index")
        .has_count("blogs", 0);
}
