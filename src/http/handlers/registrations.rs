use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::config::organization::Organization;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(255), unique(User::member_code))]
    member_code: String,
    #[validate(required, confirmed)]
    password: Password, // create! で User.password に保存する際に自動でハッシュ化される
    #[validate(required, max_length(255))]
    organization_key: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn store(
    auth: Auth<User>,
    organization: Section<Organization>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let matches = organization
        .certificate_belong_organize_key
        .as_deref()
        .filter(|key| !key.is_empty())
        .is_some_and(|key| key == form.organization_key);

    if !matches {
        invalid!(organization_key => "組織キーが正しくありません。");
    }

    let user = create!(User {
        name: &form.name,
        member_code: &form.member_code,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;
    Ok(Redirect::to("/"))
}
