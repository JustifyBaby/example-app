use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_administrators_post_uses_the_authenticated_users_name(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "投稿者", is_admin: true }).await?;

    app.acting_as(&user)
        .post("/post-blog")
        .form([
            ("title", "記事タイトル"),
            ("body", "これはテスト用のブログ本文です。"),
            ("author", "別のユーザー"),
        ])
        .await
        .assert_redirect_to("/");

    app.assert_database_has(
        "blogs",
        json!({
            "title": "記事タイトル",
            "body": "これはテスト用のブログ本文です。",
            "author": "投稿者",
        }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn guests_cannot_create_a_blog(app: Application) {
    app.post("/post-blog")
        .form([("title", "記事タイトル"), ("body", "これはテスト用のブログ本文です。")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("blogs", 0).await;
}

#[laravel::test]
async fn members_cannot_create_a_blog(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.acting_as(&user)
        .post("/post-blog")
        .form([("title", "記事タイトル"), ("body", "これはテスト用のブログ本文です。")])
        .await
        .assert_forbidden();

    app.assert_database_count("blogs", 0).await;
    Ok(())
}

#[laravel::test]
async fn invalid_blog_input_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { is_admin: true }).await?;

    app.acting_as(&user)
        .post("/post-blog")
        .form([("title", "記事タイトル"), ("body", "短い")])
        .await
        .assert_invalid(&["body"]);

    app.assert_database_count("blogs", 0).await;
    Ok(())
}

#[laravel::test]
async fn selected_authors_and_editors_are_saved_with_the_session_creator(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let author = User::factory().create().await?;
    let editor = User::factory().create().await?;

    app.acting_as(&admin)
        .post("/post-blog")
        .json(json!({
            "title": "共同記事",
            "body": "複数のメンバーで作ったブログの記事です。",
            "author_ids": [author.id],
            "editor_ids": [editor.id],
            "created_by_user_id": author.id,
        }))
        .await
        .assert_redirect_to("/");

    let blog = app::models::Blog::query()
        .filter(app::models::Blog::title.eq("共同記事"))
        .first()
        .await?
        .unwrap();
    assert_eq!(blog.created_by_user_id, Some(admin.id));
    assert_eq!(blog.updated_by_user_id, Some(admin.id));
    app.assert_database_has("blog_authors", json!({ "blog_id": blog.id, "user_id": author.id }))
        .await;
    app.assert_database_has("blog_editors", json!({ "blog_id": blog.id, "user_id": editor.id }))
        .await;
    Ok(())
}
