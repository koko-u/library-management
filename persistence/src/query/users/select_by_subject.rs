use sea_orm::ColumnTrait as _;
use sea_orm::EntityTrait as _;
use sea_orm::QueryFilter as _;
use shared::errors;

use crate::entity::prelude::*;
use crate::entity::users;
use crate::rows;

/// JWTトークンから得られる issuer と subject を元に users テーブルから該当するユーザー情報を取得します
pub async fn select_by_subject(
    db: &impl sea_orm::ConnectionTrait,
    iss: impl AsRef<str>,
    sub: impl AsRef<str>,
) -> Result<Option<rows::UserRow>, errors::ServerError> {
    let user = Users::find()
        .filter(
            sea_orm::Condition::all()
                .add(users::Column::AuthIssuer.eq(iss.as_ref()))
                .add(users::Column::AuthSubject.eq(sub.as_ref())),
        )
        .one(db)
        .await?;

    Ok(user.map(|model| model.into()))
}
