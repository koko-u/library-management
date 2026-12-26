use asserting::prelude::*;
use axum::http;
use serde_json::json;

use crate::utils;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct CategoryResponse {
    pub id: uuid::Uuid,
    pub name: String,
}

#[tokio::test]
async fn e2e_categories() -> Result<(), reqwest::Error> {
    let client = reqwest::Client::new();
    let token = utils::get_access_token(&client, "aoki", env!("AOKI_PASSWORD")).await?;
    let categories_url = "http://localhost:3000/api/categories";

    // #1 Create Category
    let res = client
        .post(categories_url)
        .bearer_auth(token.clone())
        .json(&json!({ "name": "cat test"}))
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::CREATED);

    let CategoryResponse { id, name } = res.json::<CategoryResponse>().await?;
    assert_that!(name).is_equal_to("cat test");

    // #2 get category by id
    let res = client
        .get(format!("{categories_url}/{category_id}", category_id = id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::OK);
    let CategoryResponse { id, name } = res.json::<CategoryResponse>().await?;
    assert_that!(name).is_equal_to("cat test");

    // #3 get categories
    let res = client
        .get(categories_url)
        .bearer_auth(token.clone())
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::OK);
    let categories = res.json::<Vec<CategoryResponse>>().await?;
    assert_that!(categories).any_satisfies(|cat| cat.name == "cat test");

    // #4 update category
    let res = client
        .put(format!("{categories_url}/{category_id}", category_id = id))
        .bearer_auth(token.clone())
        .json(&json!({ "name": "cat updated" }))
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::OK);
    let CategoryResponse { id, name } = res.json::<CategoryResponse>().await?;
    assert_that!(name).is_equal_to("cat updated");

    // #5 delete category
    let res = client
        .delete(format!("{categories_url}/{category_id}", category_id = id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::NO_CONTENT);

    Ok(())
}
