use std::env;

pub async fn get_access_token(
    client: &reqwest::Client,
    username: impl AsRef<str>,
    password: impl AsRef<str>,
) -> Result<String, reqwest::Error> {
    let keycloak_url = env!("KEYCLOAK_URL");
    let realm = env!("LIBRARY_MANAGEMENT_APP_REALM");

    let res = client
        .post(format!(
            "{keycloak_url}realms/{realm}/protocol/openid-connect/token"
        ))
        .form(&[
            ("grant_type", "password"),
            ("client_id", "library-management-web"),
            ("username", username.as_ref()),
            ("password", password.as_ref()),
        ])
        .send()
        .await?;

    let res = res.error_for_status()?;

    #[derive(serde::Deserialize)]
    struct TokenResponse {
        access_token: String,
    }
    let TokenResponse { access_token } = res.json::<TokenResponse>().await?;

    Ok(access_token)
}

mod test_response;
pub use test_response::TestResponse;

mod test_error;
pub use test_error::TestError;
