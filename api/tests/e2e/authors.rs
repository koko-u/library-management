use asserting::prelude::*;
use axum::http;
use serde_json::json;

use crate::utils;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
struct AuthorResponse {
    pub id: uuid::Uuid,
    pub name: String,
    pub birth_date: Option<time::Date>,
    pub death_date: Option<time::Date>,
    pub biography: Option<String>,
    pub website_url: Option<url::Url>,
    pub image_url: Option<url::Url>,
}

#[tokio::test]
async fn e2e_authors() -> Result<(), utils::TestError> {
    let client = reqwest::Client::new();
    let token = utils::get_access_token(&client, "baba", env!("BABA_PASSWORD")).await?;
    let authors_url = "http://localhost:3000/api/authors";

    // #1 Create Author A
    let res = client
        .post(authors_url)
        .bearer_auth(token.clone())
        .json(&json!({
            "name": "Author A",
            "birth_date": "1970-1-1",
            "death_date": "2010-5-20",
            "biography": "He is ...",
            "website_url": "https://example.com/authora"
        }))
        .send()
        .await?;
    let res = utils::TestResponse::from_response(res).await?;
    verify_that!(res.status).is_equal_to(http::StatusCode::CREATED);

    let author_a = res.json::<AuthorResponse>()?;
    let birth_date = time::Date::from_calendar_date(1971, time::Month::January, 1).expect("valid date");
    let death_date = time::Date::from_calendar_date(2010, time::Month::May, 20).expect("valid date");
    let website_url = url::Url::parse("https://example.com/authora").expect("it should be valid URL");
    verify_that!(&author_a)
        .satisfies(|author| author.name == "Author A")
        .satisfies(|author| author.birth_date == Some(birth_date))
        .satisfies(|author| author.death_date == Some(death_date))
        .satisfies(|author| author.biography == Some(String::from("He is ...")))
        .satisfies(|author| author.website_url == Some(website_url.clone()));

    // Create Author B and its cover image
    let res = client
        .post(authors_url)
        .bearer_auth(token.clone())
        .json(&json!({ "name": "Author B" }))
        .send()
        .await?;
    let res = utils::TestResponse::from_response(res).await?;
    verify_that!(res.status).is_equal_to(http::StatusCode::CREATED);

    let author_b = res.json::<AuthorResponse>()?;
    verify_that!(&author_b)
        .satisfies(|author| author.name == "Author B")
        .satisfies(|author| author.birth_date.is_none())
        .satisfies(|author| author.death_date.is_none())
        .satisfies(|author| author.biography.is_none())
        .satisfies(|author| author.website_url.is_none());

    // upload image
    let image = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/author-b.jpg")).to_vec();
    let part = reqwest::multipart::Part::bytes(image)
        .file_name("author-b.jpg")
        .mime_str("image/jpeg")?;
    let res = client
        .put(format!(
            "{authors_url}/{author_id}/cover",
            author_id = author_b.id
        ))
        .bearer_auth(token.clone())
        .multipart(reqwest::multipart::Form::new().part("file", part))
        .send()
        .await?;
    let res = utils::TestResponse::from_response(res).await?;
    verify_that!(res.status).is_equal_to(http::StatusCode::OK);

    let author_b = res.json::<AuthorResponse>()?;
    verify_that!(&author_b)
        .satisfies(|author| author.name == "Author B")
        .satisfies(|author| author.birth_date.is_none())
        .satisfies(|author| author.death_date.is_none())
        .satisfies(|author| author.biography.is_none())
        .satisfies(|author| author.website_url.is_none())
        .satisfies(|author| {
            author
                .image_url
                .as_ref()
                .map(|url| url.path() == "/public-assets/authors/author-b.jpg")
                .unwrap_or_default()
        });

    // #2 get author by id
    let res = client
        .get(format!("{authors_url}/{author_id}", author_id = author_a.id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    let res = utils::TestResponse::from_response(res).await?;
    verify_that!(res.status).is_equal_to(http::StatusCode::OK);
    let author = res.json::<AuthorResponse>()?;
    verify_that!(&author).is_equal_to(&author_a);

    // #3 get authors
    let res = client.get(authors_url).bearer_auth(token.clone()).send().await?;
    let res = utils::TestResponse::from_response(res).await?;
    verify_that!(res.status).is_equal_to(http::StatusCode::OK);
    let authors = res.json::<Vec<AuthorResponse>>()?;
    verify_that!(&authors).any_satisfies(|&author| author == &author_a);

    // #4 update author
    let res = client
        .patch(format!("{authors_url}/{author_id}", author_id = author_b.id))
        .bearer_auth(token.clone())
        .json(&json!({ "biography": "AAA", "website_url": "https://example.com/authorb" }))
        .send()
        .await?;
    let res = utils::TestResponse::from_response(res).await?;
    verify_that!(res.status).is_equal_to(http::StatusCode::OK);
    let author = res.json::<AuthorResponse>()?;
    let website_url = url::Url::parse("https://example.com/authorb").expect("valid URL");
    verify_that!(&author)
        .satisfies(|author| author.name == "Author B")
        .satisfies(|author| author.birth_date.is_none())
        .satisfies(|author| author.death_date.is_none())
        .satisfies(|author| author.biography == Some(String::from("AAA")))
        .satisfies(|author| author.website_url == Some(website_url.clone()));

    // #5 delete author
    let res_a = client
        .delete(format!("{authors_url}/{author_id}", author_id = author_a.id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    let res_b = client
        .delete(format!("{authors_url}/{author_id}", author_id = author_b.id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    let res_a = utils::TestResponse::from_response(res_a).await?;
    let res_b = utils::TestResponse::from_response(res_b).await?;
    verify_that!(res_a.status).is_equal_to(http::StatusCode::NO_CONTENT);
    verify_that!(res_b.status).is_equal_to(http::StatusCode::NO_CONTENT);

    Ok(())
}
