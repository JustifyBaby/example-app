use app::models::{Blog, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn administrators_can_update_contributors_and_the_last_editor(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let first = User::factory().create().await?;
    let retained = User::factory().create().await?;
    let added = User::factory().create().await?;
    let blog = create!(Blog {
        id: "test-blog",
        title: "前のタイトル",
        body: "前の記事の本文です。十分な長さです。",
        author: "以前の著者"
    })
    .await?;
    blog.authors().attach([first.id, retained.id]).await?;
    blog.editors().attach([first.id]).await?;

    app.acting_as(&admin)
        .put("/blogs/test-blog")
        .json(json!({
            "title": "新しいタイトル",
            "body": "更新された記事の本文です。",
            "author_ids": [retained.id, added.id],
            "editor_ids": [added.id],
            "updated_by_user_id": first.id,
        }))
        .await
        .assert_redirect_to("/");

    app.assert_database_has(
        "blogs",
        json!({ "id": "test-blog", "title": "新しいタイトル", "updated_by_user_id": admin.id }),
    )
    .await;
    app.assert_database_missing("blog_authors", json!({ "blog_id": "test-blog", "user_id": first.id }))
        .await;
    app.assert_database_has(
        "blog_authors",
        json!({ "blog_id": "test-blog", "user_id": retained.id }),
    )
    .await;
    app.assert_database_has("blog_authors", json!({ "blog_id": "test-blog", "user_id": added.id }))
        .await;
    app.assert_database_missing("blog_editors", json!({ "blog_id": "test-blog", "user_id": first.id }))
        .await;
    app.assert_database_has("blog_editors", json!({ "blog_id": "test-blog", "user_id": added.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_non_admin_cannot_update_a_blog(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Blog {
        id: "test-blog",
        title: "元の記事",
        body: "これは変更前のブログ本文です。",
        author: "著者"
    })
    .await?;

    app.acting_as(&user)
        .put("/blogs/test-blog")
        .json(json!({ "title": "変更", "body": "これは変更後のブログ本文です。", "author_ids": [], "editor_ids": [] }))
        .await
        .assert_forbidden();
    app.assert_database_has("blogs", json!({ "id": "test-blog", "title": "元の記事" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn guests_cannot_update_a_blog(app: Application) -> laravel::Result<()> {
    create!(Blog {
        id: "test-blog",
        title: "元の記事",
        body: "これは変更前のブログ本文です。",
        author: "著者"
    })
    .await?;
    app.put("/blogs/test-blog")
        .form([("title", "変更"), ("body", "これは変更後のブログ本文です。")])
        .await
        .assert_redirect_to("/login");
    app.assert_database_has("blogs", json!({ "id": "test-blog", "title": "元の記事" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn invalid_contributors_cannot_update_a_blog(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    create!(Blog {
        id: "test-blog",
        title: "元の記事",
        body: "これは変更前のブログ本文です。",
        author: "著者"
    })
    .await?;

    app.acting_as(&admin)
        .put("/blogs/test-blog")
        .json(json!({ "title": "変更", "body": "これは変更後のブログ本文です。", "author_ids": [i64::MAX], "editor_ids": [] }))
        .await
        .assert_invalid(&["author_ids.0"]);
    app.assert_database_has("blogs", json!({ "id": "test-blog", "title": "元の記事" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn an_update_cannot_omit_the_contributor_lists(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { is_admin: true }).await?;
    let blog = create!(Blog {
        id: "test-blog",
        title: "元の記事",
        body: "これは変更前のブログ本文です。",
        author: "著者"
    })
    .await?;
    blog.authors().attach([admin.id]).await?;

    app.acting_as(&admin)
        .put("/blogs/test-blog")
        .json(json!({ "title": "変更", "body": "これは変更後のブログ本文です。" }))
        .await
        .assert_invalid(&["author_ids", "editor_ids"]);

    app.assert_database_has("blog_authors", json!({ "blog_id": "test-blog", "user_id": admin.id }))
        .await;
    Ok(())
}
