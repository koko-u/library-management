use itertools::Itertools;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::ExprTrait as _;
use sea_orm::QueryFilter as _;
use sea_orm::QueryOrder as _;
use sea_orm::sea_query::Expr;
use shared::errors;

use crate::entity::categories;
use crate::entity::prelude::*;
use crate::rows;

/// すべてのカテゴリデータを取得します(並び順は name)
pub async fn select_all(
    db: &impl sea_orm::ConnectionTrait,
) -> Result<Vec<rows::CategoryRow>, errors::ServerError> {
    let categories = Categories::find()
        .order_by_asc(categories::Column::Name)
        .all(db)
        .await?;
    let rows = categories.into_iter().map(|cat| cat.into()).collect();

    Ok(rows)
}

/// カテゴリID でカテゴリを取得します
pub async fn select_by_id(
    db: &impl sea_orm::ConnectionTrait,
    category_id: uuid::Uuid,
) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
    let category = Categories::find_by_id(category_id).one(db).await?;
    Ok(category.map(|cat| cat.into()))
}

/// カテゴリ名でカテゴリを取得します
pub async fn select_by_name(
    db: &impl sea_orm::ConnectionTrait,
    name: impl AsRef<str>,
) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
    let name_col = Expr::col(categories::Column::Name);
    let name = Expr::val(name.as_ref()).cast_as("citext");
    let category = Categories::find().filter(name_col.eq(name)).one(db).await?;

    Ok(category.map(|cat| cat.into()))
}

/// カテゴリ名を登録する
pub async fn insert(
    db: &impl sea_orm::ConnectionTrait,
    name: impl Into<String>,
) -> Result<rows::CategoryRow, errors::ServerError> {
    let cat = categories::ActiveModel {
        name: sea_orm::Set(name.into()),
        ..Default::default()
    };
    let category = Categories::insert(cat).exec_with_returning(db).await?;

    Ok(category.into())
}

/// カテゴリ名を更新する
pub async fn update_by_id(
    db: &impl sea_orm::ConnectionTrait,
    category_id: uuid::Uuid,
    name: impl Into<String>,
) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
    let categories = Categories::update_many()
        .col_expr(categories::Column::Name, Expr::val(name.into()))
        .filter(categories::Column::Id.eq(category_id))
        .exec_with_returning(db)
        .await?;

    let category = categories.into_iter().at_most_one()?;

    Ok(category.map(|cat| cat.into()))
}

/// カテゴリを削除する
pub async fn delete_by_id(
    db: &impl sea_orm::ConnectionTrait,
    category_id: uuid::Uuid,
) -> Result<Option<rows::CategoryRow>, errors::ServerError> {
    let categories = Categories::delete_many()
        .filter(categories::Column::Id.eq(category_id))
        .exec_with_returning(db)
        .await?;

    let category = categories.into_iter().at_most_one()?;

    Ok(category.map(|cat| cat.into()))
}
