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
async fn e2e_authors() -> Result<(), reqwest::Error> {
    let client = reqwest::Client::new();
    let token = utils::get_access_token(&client, "baba", env!("BABA_PASSWORD")).await?;
    let authors_url = "http://localhost:3000/api/authors";

    // #1 Create Author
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
    assert_that!(res.status()).is_equal_to(http::StatusCode::CREATED);
    //let body = res.text().await?;

    let author_a = res.json::<AuthorResponse>().await?;
    let birth_date = time::Date::from_calendar_date(1971, time::Month::January, 1).expect("valid date");
    let death_date = time::Date::from_calendar_date(2010, time::Month::May, 20).expect("valid date");
    let website_url = url::Url::parse("https://example.com/authora").expect("it should be valid URL");
    verify_that!(&author_a)
        .satisfies(|author| author.name == "Author A")
        .satisfies(|author| author.birth_date == Some(birth_date))
        .satisfies(|author| author.death_date == Some(death_date))
        .satisfies(|author| author.biography == Some(String::from("He is ...")))
        .satisfies(|author| author.website_url == Some(website_url.clone()));

    let res = client
        .post(authors_url)
        .bearer_auth(token.clone())
        .json(&json!({ "name": "Author B" }))
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::CREATED);

    let author_b = res.json::<AuthorResponse>().await?;
    verify_that!(&author_b)
        .satisfies(|author| author.name == "Author B")
        .satisfies(|author| author.birth_date.is_none())
        .satisfies(|author| author.death_date.is_none())
        .satisfies(|author| author.biography.is_none())
        .satisfies(|author| author.website_url.is_none());

    // #2 get author by id
    let res = client
        .get(format!("{authors_url}/{author_id}", author_id = author_a.id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::OK);
    let author = res.json::<AuthorResponse>().await?;
    assert_that!(&author).is_equal_to(&author_a);

    // #3 get authors
    let res = client.get(authors_url).bearer_auth(token.clone()).send().await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::OK);
    let authors = res.json::<Vec<AuthorResponse>>().await?;
    assert_that!(&authors).any_satisfies(|&author| author == &author_a);

    // #4 update author
    let res = client
        .patch(format!("{authors_url}/{author_id}", author_id = author_b.id))
        .bearer_auth(token.clone())
        .json(&json!({ "biography": "AAA", "website_url": "https://example.com/authorb" }))
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::OK);
    let author = res.json::<AuthorResponse>().await?;
    let website_url = url::Url::parse("https://example.com/authorb").expect("valid URL");
    verify_that!(&author)
        .satisfies(|author| author.name == "Author B")
        .satisfies(|author| author.birth_date.is_none())
        .satisfies(|author| author.death_date.is_none())
        .satisfies(|author| author.biography == Some(String::from("AAA")))
        .satisfies(|author| author.website_url == Some(website_url.clone()));

    // #5 delete author
    let res = client
        .delete(format!("{authors_url}/{author_id}", author_id = author_a.id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    let res = client
        .delete(format!("{authors_url}/{author_id}", author_id = author_b.id))
        .bearer_auth(token.clone())
        .send()
        .await?;
    assert_that!(res.status()).is_equal_to(http::StatusCode::NO_CONTENT);

    Ok(())
}
