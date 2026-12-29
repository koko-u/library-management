use std::sync;

use shared::errors;

use crate::s3_config;

#[derive(Debug, Clone)]
pub struct AwsStorage {
    client: aws_sdk_s3::Client,
    config: sync::Arc<s3_config::S3Config>,
}

const PUBLIC_ASSETS: &str = "public-assets";
const PRIVATE_ASSETS: &str = "private-assets";

impl AwsStorage {
    pub async fn new(s3_config: &s3_config::S3Config) -> Self {
        let config = s3_config.config().await;
        let client = aws_sdk_s3::Client::from_conf(config);

        Self {
            client,
            config: sync::Arc::new(s3_config.clone()),
        }
    }

    pub async fn exists(
        &self,
        bucket: impl Into<String>,
        key: impl AsRef<str>,
    ) -> Result<bool, errors::ServerError> {
        let key = key.as_ref().to_string();
        let res = self
            .client
            .head_object()
            .bucket(bucket.into())
            .key(key)
            .send()
            .await;
        match res {
            Ok(_) => Ok(true),
            Err(aws_sdk_s3::error::SdkError::ServiceError(err)) if err.err().is_not_found() => Ok(false),
            Err(e) => Err(errors::ServerError::from(e)),
        }
    }

    pub async fn get_public_url(
        &self,
        key: impl AsRef<str>,
    ) -> Result<Option<url::Url>, errors::ServerError> {
        let key = key.as_ref().to_string();
        let exists = self.exists(PUBLIC_ASSETS, &key).await?;
        if !exists {
            return Ok(None);
        }

        let url = self
            .config
            .base_url()
            .join(&format!("{}/{}", PUBLIC_ASSETS, &key))?;

        Ok(Some(url))
    }

    pub async fn put_public_data(
        &self,
        key: impl AsRef<str>,
        content_type: impl AsRef<str>,
        data: bytes::Bytes,
    ) -> Result<(), errors::ServerError> {
        use aws_sdk_s3::primitives::ByteStream;
        use aws_sdk_s3::primitives::SdkBody;

        let body = ByteStream::new(SdkBody::from(data));
        let res = self
            .client
            .put_object()
            .bucket(PUBLIC_ASSETS)
            .key(key.as_ref())
            .content_type(content_type.as_ref())
            .body(body)
            .send()
            .await?;

        Ok(())
    }

    pub async fn delete_public_data(&self, key: impl AsRef<str>) -> Result<(), errors::ServerError> {
        self.client
            .delete_object()
            .bucket(PUBLIC_ASSETS)
            .key(key.as_ref())
            .send()
            .await?;

        Ok(())
    }
}
