use laravel::db::seeder;
use laravel::model::create;
use serde::Deserialize;

use crate::models::{Blog, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        member_code: "test-user",
    })
    .await?;

    Ok(())
}

#[derive(Deserialize)]
struct DebugData {
    users: Vec<DebugUser>,
    blogs: Vec<DebugBlog>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DebugUser {
    name: String,
    member_code: String,
    password: String,
}

#[derive(Deserialize)]
struct DebugBlog {
    id: String,
    title: String,
    body: String,
    author: String,
}

#[seeder(without_events)]
pub async fn debug() -> laravel::Result<()> {
    if !matches!(laravel::config().app.env.as_str(), "local" | "testing") {
        return Err(laravel::Error::msg(
            "Debug seed data is only available in local and testing environments.",
        ));
    }

    let data: DebugData =
        serde_json::from_str(include_str!("debug.json")).map_err(|error| laravel::Error::msg(error.to_string()))?;

    for user in data.users {
        if User::query()
            .filter(User::member_code.eq(&user.member_code))
            .exists()
            .await?
        {
            continue;
        }
        create!(User {
            name: &user.name,
            member_code: &user.member_code,
            password: user.password.as_str(),
            is_admin: false,
        })
        .await?;
    }

    for blog in data.blogs {
        if Blog::find(&blog.id).await?.is_some() {
            continue;
        }
        create!(Blog {
            id: &blog.id,
            title: &blog.title,
            body: &blog.body,
            author: &blog.author,
        })
        .await?;
    }

    Ok(())
}
