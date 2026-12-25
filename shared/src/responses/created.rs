// use axum::http;
// use axum::response;

#[derive(Debug, Clone)]
pub struct Created<T> {
    location: String,
    body: T,
}

pub fn created<T>(location: impl Into<String>, body: T) -> Created<T> {
    Created {
        location: location.into(),
        body,
    }
}

#[cfg(feature = "api")]
impl<T> axum::response::IntoResponse for Created<T>
where
    T: serde::Serialize,
{
    fn into_response(self) -> axum::response::Response {
        use axum::http::StatusCode;
        use axum::http::header;
        (
            StatusCode::CREATED,
            [
                (header::LOCATION, self.location),
                (header::CONTENT_TYPE, "application/json".into()),
            ],
            axum::Json(self.body),
        )
            .into_response()
    }
}
