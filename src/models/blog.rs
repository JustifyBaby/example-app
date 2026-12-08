use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Blog {
    pub id: String,
    pub title: String,
    pub body: String,
    pub author: String, // middleware+sessionで自動設定
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
