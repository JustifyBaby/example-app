use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_the_blog_editor(app: Application) {
    app.get("/post").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn members_cannot_access_the_blog_editor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.acting_as(&user).get("/post").await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn administrators_can_access_the_blog_editor(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { is_admin: true }).await?;

    app.acting_as(&user).get("/post").await.assert_ok();

    Ok(())
}
