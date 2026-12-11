use app::models::User;
use app::seeders;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn debug_data_is_seeded_without_granting_administrator_access(app: Application) -> laravel::Result<()> {
    app.seed(seeders::debug).await;

    app.assert_database_has("users", json!({ "member_code": "debug-user", "is_admin": false }))
        .await;
    app.assert_database_has("blogs", json!({ "id": "debug-welcome" })).await;

    let mut user = User::query()
        .filter(User::member_code.eq("debug-user"))
        .first()
        .await?
        .unwrap();
    update!(user { is_admin: true }).await?;
    app.seed(seeders::debug).await;

    assert!(User::find_or_fail(user.id).await?.is_admin);
    app.assert_database_count("users", 1).await;
    app.assert_database_count("blogs", 1).await;
    Ok(())
}

#[laravel::test]
async fn debug_seeding_does_not_change_existing_members(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { member_code: "debug-user", is_admin: true }).await?;

    app.seed(seeders::debug).await;

    assert!(User::find_or_fail(user.id).await?.is_admin);
    Ok(())
}
