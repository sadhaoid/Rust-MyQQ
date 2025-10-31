use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(DeriveEntityModel, PartialEq, Clone, Debug)]
#[sea_orm(table_name = "chat_history")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub from_id: i64,
    pub to_id: i64,
    pub message: String,
    #[sea_orm(column_type = "Timestamp")]
    pub send_time: NaiveDateTime,
}
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
