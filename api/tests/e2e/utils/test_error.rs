#[derive(Debug, derive_more::Display, derive_more::From, derive_more::Error)]
pub enum TestError {
    #[display("Reqwest Error: {:?}", _0)]
    Reqwest(#[error(source)] reqwest::Error),
    #[display("Serialize/Deserialize Error: {:?}", _0)]
    Serde(#[error(source)] serde_json::Error),
}
