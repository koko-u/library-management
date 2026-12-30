use itertools::Itertools as _;
use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::IntoActiveValue as _;
use sea_orm::QueryFilter as _;
use sea_orm::QueryOrder;
use sea_orm::sea_query::Expr;
use shared::errors;

use crate::entity::authors;
use crate::entity::prelude::*;
use crate::rows;

pub async fn select_all(
    db: &impl sea_orm::ConnectionTrait,
) -> Result<Vec<rows::AuthorRow>, errors::ServerError> {
    let rows = Authors::find()
        .order_by_asc(authors::Column::Name)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(|row| row.into()).collect())
}

pub async fn select_by_id(
    db: &impl sea_orm::ConnectionTrait,
    author_id: uuid::Uuid,
) -> Result<Option<rows::AuthorRow>, errors::ServerError> {
    let row = Authors::find_by_id(author_id).one(db).await?;
    let author = row.map(|row| row.into());
    Ok(author)
}

/// 著者を登録する
pub async fn insert(
    db: &impl sea_orm::ConnectionTrait,
    name: impl Into<String>,
    birth_date: Option<time::Date>,
    death_date: Option<time::Date>,
    biography: Option<String>,
    website_url: Option<url::Url>,
) -> Result<rows::AuthorRow, errors::ServerError> {
    let author = authors::ActiveModel {
        name: sea_orm::Set(name.into()),
        birth_date: sea_orm::Set(birth_date),
        death_date: sea_orm::Set(death_date),
        biography: sea_orm::Set(biography),
        website_url: sea_orm::Set(website_url.map(|url| url.to_string())),
        ..Default::default()
    };
    let row = Authors::insert(author).exec_with_returning(db).await?;

    Ok(row.into())
}

pub async fn update_by_id(
    db: &impl sea_orm::ConnectionTrait,
    author_id: uuid::Uuid,
    name: Option<String>,
    birth_date: field_delta::Delta<time::Date>,
    death_date: field_delta::Delta<time::Date>,
    biography: field_delta::Delta<String>,
    website_url: field_delta::Delta<url::Url>,
) -> Result<Option<rows::AuthorRow>, errors::ServerError> {
    let model = authors::ActiveModel {
        name: match name {
            Some(name) => sea_orm::Set(name),
            None => sea_orm::NotSet,
        },
        birth_date: birth_date.into_active_value(),
        death_date: death_date.into_active_value(),
        biography: biography.into_active_value(),
        website_url: website_url.map(|url| url.to_string()).into_active_value(),
        ..Default::default()
    };

    let rows = Authors::update_many()
        .set(model)
        .filter(authors::Column::Id.eq(author_id))
        .exec_with_returning(db)
        .await?;
    let row = rows.into_iter().at_most_one()?;

    Ok(row.map(|row| row.into()))
}

pub async fn update_image_key(
    db: &impl sea_orm::ConnectionTrait,
    author_id: uuid::Uuid,
    image_key: impl Into<String>,
) -> Result<Option<rows::AuthorRow>, errors::ServerError> {
    let rows = Authors::update_many()
        .col_expr(authors::Column::ImageKey, Expr::value(image_key.into()))
        .filter(authors::Column::Id.eq(author_id))
        .exec_with_returning(db)
        .await?;
    let row = rows.into_iter().at_most_one()?;

    Ok(row.map(|row| row.into()))
}

pub async fn delete_by_id(
    db: &impl sea_orm::ConnectionTrait,
    author_id: uuid::Uuid,
) -> Result<Option<rows::AuthorRow>, errors::ServerError> {
    let rows = Authors::delete_many()
        .filter(authors::Column::Id.eq(author_id))
        .exec_with_returning(db)
        .await?;
    let row = rows.into_iter().at_most_one()?;

    Ok(row.map(|row| row.into()))
}
