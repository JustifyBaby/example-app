use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Blog {
    pub id: String,
    pub title: String,
    pub body: String,
    pub author: String,
    pub created_by_user_id: Option<i64>,
    pub updated_by_user_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "updated_by_user_id")]
    pub updated_by: BelongsTo<Option<User>>,
    #[belongs_to_many(table = "blog_authors", foreign_join_key = "blog_id", related_join_key = "user_id")]
    pub authors: BelongsToMany<User>,
    #[belongs_to_many(table = "blog_editors", foreign_join_key = "blog_id", related_join_key = "user_id")]
    pub editors: BelongsToMany<User>,
}
