use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registration_requires_the_organization_key(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Example"),
            ("member_code", "example"),
            ("password", "secret"),
            ("password_confirmation", "secret"),
            ("organization_key", "wrong-key"),
        ])
        .await
        .assert_invalid(&["organization_key"])
        .assert_guest();

    app.assert_database_missing("users", json!({ "member_code": "example" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn registration_creates_a_member_and_signs_them_in(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Example"),
            ("member_code", "example"),
            ("password", "secret"),
            ("password_confirmation", "secret"),
            ("organization_key", "test-organization-key"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "member_code": "example", "is_admin": false }))
        .await;

    Ok(())
}

#[laravel::test]
async fn members_can_log_in_with_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { member_code: "example", password: "secret" }).await?;

    app.post("/login")
        .form([("member_code", "example"), ("password", "secret")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn incorrect_password_does_not_log_in(app: Application) -> laravel::Result<()> {
    create!(User::factory() { member_code: "example", password: "secret" }).await?;

    app.post("/login")
        .form([("member_code", "example"), ("password", "wrong")])
        .await
        .assert_invalid(&["member_code"])
        .assert_guest();
    Ok(())
}
