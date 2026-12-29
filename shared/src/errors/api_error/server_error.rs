use crate::errors;

#[derive(Debug, derive_more::Display, derive_more::Error, derive_more::From)]
#[display("Internal Server Error: {:?}", _0)]
#[from(sea_orm::DbErr, std::io::Error, url::ParseError, uuid::Error)]
pub struct ServerError(Box<dyn std::error::Error + Send + Sync + 'static>);

#[cfg(feature = "api")]
impl From<axum::http::header::InvalidHeaderValue> for ServerError {
    fn from(err: axum::http::header::InvalidHeaderValue) -> Self {
        ServerError(Box::new(err))
    }
}

#[cfg(feature = "aws")]
impl<E, R> From<aws_sdk_s3::error::SdkError<E, R>> for ServerError
where
    E: std::error::Error + Send + Sync + 'static,
    R: std::fmt::Debug + Send + Sync + 'static,
{
    fn from(err: aws_sdk_s3::error::SdkError<E, R>) -> Self {
        ServerError(Box::new(err))
    }
}

impl<I> From<itertools::ExactlyOneError<I>> for ServerError
where
    I: Iterator + Send + Sync + 'static,
    I::Item: std::fmt::Debug + Send + Sync + 'static,
{
    fn from(err: itertools::ExactlyOneError<I>) -> Self {
        ServerError(Box::new(err))
    }
}

impl<E> From<sea_orm::TransactionError<E>> for ServerError
where
    E: Into<ServerError>,
{
    fn from(error: sea_orm::TransactionError<E>) -> Self {
        match error {
            sea_orm::TransactionError::Connection(err) => err.into(),
            sea_orm::TransactionError::Transaction(e) => e.into(),
        }
    }
}

impl ServerError {
    pub fn is_unique_violation(&self) -> bool {
        match self.0.downcast_ref::<sea_orm::DbErr>() {
            Some(err) => matches!(
                err.sql_err(),
                Some(sea_orm::error::SqlErr::UniqueConstraintViolation(_))
            ),
            _ => false,
        }
    }

    pub fn not_yet_implemented() -> Self {
        ServerError(Box::new(errors::NotYetImplemented))
    }
}

#[cfg(feature = "api")]
impl axum::response::IntoResponse for ServerError {
    fn into_response(self) -> axum::response::Response {
        use axum::http::StatusCode;

        use crate::responses::ProblemDetails;

        tracing::error!(error = %self);

        let problem_details =
            ProblemDetails::simple("Internal Server Error", StatusCode::INTERNAL_SERVER_ERROR);
        (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(problem_details)).into_response()
    }
}
