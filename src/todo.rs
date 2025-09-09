use sea_orm::prelude::*;
use serde::Serialize;
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Default , Serialize)]
#[sea_orm(table_name = "todos")]
pub struct Model{
    #[sea_orm(primary_key)]
    id: i32,
    content: String,
}

#[derive(Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {

}

impl ActiveModelBehavior for ActiveModel {}