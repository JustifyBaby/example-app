use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_existing_member_can_be_made_an_administrator(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { member_code: "member-one" }).await?;

    app.command("user:make-admin member-one")
        .await
        .assert_successful()
        .assert_error_output_contains("is now an administrator");

    let user = User::find_or_fail(user.id).await?;
    assert!(user.is_admin);
    Ok(())
}

#[laravel::test]
async fn an_existing_administrator_is_left_unchanged(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { member_code: "admin-one", is_admin: true }).await?;

    app.command("user:make-admin admin-one")
        .await
        .assert_successful()
        .assert_error_output_contains("already an administrator");

    let user = User::find_or_fail(user.id).await?;
    assert!(user.is_admin);
    Ok(())
}

#[laravel::test]
async fn a_missing_member_cannot_be_made_an_administrator(app: Application) {
    app.command("user:make-admin missing-member")
        .await
        .assert_failed()
        .assert_error_output_contains("was not found");
}

#[laravel::test]
async fn administrator_access_can_be_removed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { member_code: "admin-one", is_admin: true }).await?;

    app.command("user:remove-admin admin-one")
        .await
        .assert_successful()
        .assert_error_output_contains("was removed");

    assert!(!User::find_or_fail(user.id).await?.is_admin);
    Ok(())
}

#[laravel::test]
async fn removing_admin_from_a_member_is_safe_to_repeat(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { member_code: "member-one" }).await?;

    app.command("user:remove-admin member-one")
        .await
        .assert_successful()
        .assert_error_output_contains("is not an administrator");

    assert!(!User::find_or_fail(user.id).await?.is_admin);
    Ok(())
}

#[laravel::test]
async fn removing_admin_from_a_missing_member_fails(app: Application) {
    app.command("user:remove-admin missing-member")
        .await
        .assert_failed()
        .assert_error_output_contains("was not found");
}
