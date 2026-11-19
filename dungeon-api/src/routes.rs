//! Endpoints of the web API, compatible with `controller.py` of the Python generator.
//!
//! | Endpoint | Floor |
//! |---|---|
//! | `GET /gen` | floor id 0 and a random seed |
//! | `GET /gen/{floor_id}` | the floor id and a random seed |
//! | `GET /gen/{floor_id}/{seed}` | the floor id and seed |
//!
//! Invalid floor ids are answered with 422 and the error format of FastAPI.

use std::time::Duration;

use axum::Router;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use dungeon_generator::Generator;
use dungeon_generator::utils::constants::{DEFAULT_FLOOR_NAME, JSON_SUFFIX};
use serde_json::{Value, json};
use tower::Layer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::normalize_path::{NormalizePath, NormalizePathLayer};

/// Creates a random seed of 32 hex characters, like `secrets.token_hex(16)` in Python.
fn random_seed() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the operating system provides random numbers");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The API with all endpoints. A trailing slash is ignored, like FastAPI does
/// by redirecting to the path without it.
pub fn app() -> NormalizePath<Router> {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .max_age(Duration::from_secs(600));
    let router = Router::new()
        .route("/", get(root))
        .route("/gen", get(generate))
        .route("/gen/{floor_id}", get(generate_with_id))
        .route("/gen/{floor_id}/{seed}", get(generate_with_id_and_seed))
        .fallback(not_found)
        .layer(cors);
    NormalizePathLayer::trim_trailing_slash().layer(router)
}

/// JSON response with the status code.
fn json_response(status: StatusCode, body: Value) -> Response {
    (
        status,
        [(CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
        .into_response()
}

async fn root() -> Response {
    json_response(StatusCode::OK, json!({"message": "Test"}))
}

async fn not_found() -> Response {
    json_response(StatusCode::NOT_FOUND, json!({"detail": "Not Found"}))
}

async fn generate() -> Response {
    floor_response(&random_seed(), 0)
}

async fn generate_with_id(Path(floor_id): Path<String>) -> Result<Response, InvalidFloorId> {
    Ok(floor_response(&random_seed(), parse_floor_id(&floor_id)?))
}

async fn generate_with_id_and_seed(
    Path((floor_id, seed)): Path<(String, String)>,
) -> Result<Response, InvalidFloorId> {
    Ok(floor_response(&seed, parse_floor_id(&floor_id)?))
}

/// Generates the floor and returns it as json file, without writing it to disk.
/// The generation takes some microseconds, so it runs directly on the async runtime.
fn floor_response(seed: &str, floor_id: u32) -> Response {
    let mut generator = Generator::new(seed, floor_id);
    generator.generate();
    let disposition = format!("attachment; filename=\"{DEFAULT_FLOOR_NAME}{JSON_SUFFIX}\"");
    (
        [
            (CONTENT_TYPE, "application/json".to_owned()),
            (CONTENT_DISPOSITION, disposition),
        ],
        generator.to_json(),
    )
        .into_response()
}

/// A floor id that is not a whole number from 0 to `u32::MAX`.
#[derive(Debug, PartialEq)]
enum InvalidFloorId {
    NotANumber(String),
    Negative(String),
    TooLarge(String),
}

fn parse_floor_id(value: &str) -> Result<u32, InvalidFloorId> {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(InvalidFloorId::NotANumber(value.to_owned()));
    }
    if value.starts_with('-') && digits.bytes().any(|byte| byte != b'0') {
        return Err(InvalidFloorId::Negative(value.to_owned()));
    }
    digits
        .parse()
        .map_err(|_| InvalidFloorId::TooLarge(value.to_owned()))
}

impl IntoResponse for InvalidFloorId {
    /// The validation error of FastAPI for the path parameter `floor_id`.
    fn into_response(self) -> Response {
        let location = json!(["path", "floor_id"]);
        let error = match self {
            Self::NotANumber(input) => json!({
                "type": "int_parsing",
                "loc": location,
                "msg": "Input should be a valid integer, unable to parse string as an integer",
                "input": input,
            }),
            Self::Negative(input) => json!({
                "type": "greater_than_equal",
                "loc": location,
                "msg": "Input should be greater than or equal to 0",
                "input": input,
                "ctx": {"ge": 0},
            }),
            // Python accepts any size, the Rust generator uses 32 bit floor ids
            Self::TooLarge(input) => json!({
                "type": "less_than_equal",
                "loc": location,
                "msg": format!("Input should be less than or equal to {}", u32::MAX),
                "input": input,
                "ctx": {"le": u32::MAX},
            }),
        };
        json_response(StatusCode::UNPROCESSABLE_ENTITY, json!({"detail": [error]}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request};
    use dungeon_generator::Floor;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    struct Answer {
        status: StatusCode,
        headers: axum::http::HeaderMap,
        body: String,
    }

    async fn send(request: Request<Body>) -> Answer {
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Answer {
            status,
            headers,
            body: String::from_utf8(bytes.to_vec()).unwrap(),
        }
    }

    async fn get(uri: &str) -> Answer {
        let request = Request::get(uri)
            .header("Origin", "https://example.com")
            .body(Body::empty())
            .unwrap();
        send(request).await
    }

    fn json(answer: &Answer) -> Value {
        serde_json::from_str(&answer.body).unwrap()
    }

    #[tokio::test]
    async fn generate_returns_the_floor_as_json_file() {
        let answer = get("/gen/2/abc").await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.headers[CONTENT_TYPE], "application/json");
        assert_eq!(
            answer.headers[CONTENT_DISPOSITION],
            "attachment; filename=\"floor.json\""
        );
        let floor = Floor::from_json(&answer.body).unwrap();
        let expected = Generator::new("abc", 2).generate().clone();
        assert_eq!(floor.rooms(), expected.rooms());
        assert_eq!(floor.seed(), "abc");
        assert_eq!(floor.floor_id(), Some(2));
    }

    #[tokio::test]
    async fn endpoints_without_seed_use_a_random_seed() {
        let first = Floor::from_json(&get("/gen").await.body).unwrap();
        let second = Floor::from_json(&get("/gen").await.body).unwrap();
        assert_eq!(first.floor_id(), Some(0));
        assert_eq!(first.seed().len(), 32);
        assert_ne!(first.seed(), second.seed());

        let floor = Floor::from_json(&get("/gen/3").await.body).unwrap();
        assert_eq!(floor.floor_id(), Some(3));
        assert!(floor.seed().bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    #[tokio::test]
    async fn a_trailing_slash_is_ignored() {
        let floor = Floor::from_json(&get("/gen/4/").await.body).unwrap();
        assert_eq!(floor.floor_id(), Some(4));
        assert_eq!(get("/gen/2/abc/").await.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn invalid_floor_ids_are_rejected_like_fastapi() {
        // Bodies from the Python API
        let negative = r#"{"detail":[{"type":"greater_than_equal","loc":["path","floor_id"],"msg":"Input should be greater than or equal to 0","input":"-1","ctx":{"ge":0}}]}"#;
        let not_a_number = r#"{"detail":[{"type":"int_parsing","loc":["path","floor_id"],"msg":"Input should be a valid integer, unable to parse string as an integer","input":"abc"}]}"#;
        for (uri, body) in [
            ("/gen/-1", negative),
            ("/gen/-1/abc", negative),
            ("/gen/abc", not_a_number),
        ] {
            let answer = get(uri).await;
            assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
            assert_eq!(answer.headers[CONTENT_TYPE], "application/json");
            assert_eq!(
                json(&answer),
                serde_json::from_str::<Value>(body).unwrap(),
                "{uri}"
            );
        }
        assert_eq!(
            get("/gen/1.5").await.status,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let too_large = get("/gen/4294967296/x").await;
        assert_eq!(too_large.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(json(&too_large)["detail"][0]["type"], "less_than_equal");
    }

    #[test]
    fn parses_floor_ids_like_python() {
        assert_eq!(parse_floor_id("0"), Ok(0));
        assert_eq!(parse_floor_id("+7"), Ok(7));
        assert_eq!(parse_floor_id("007"), Ok(7));
        assert_eq!(parse_floor_id("-0"), Ok(0));
        assert_eq!(parse_floor_id("4294967295"), Ok(u32::MAX));
        assert!(matches!(
            parse_floor_id("-3"),
            Err(InvalidFloorId::Negative(_))
        ));
        assert!(matches!(
            parse_floor_id(""),
            Err(InvalidFloorId::NotANumber(_))
        ));
        assert!(matches!(
            parse_floor_id("1e3"),
            Err(InvalidFloorId::NotANumber(_))
        ));
        assert!(matches!(
            parse_floor_id("99999999999999999999999999999999999999999"),
            Err(InvalidFloorId::TooLarge(_))
        ));
    }

    #[tokio::test]
    async fn root_and_unknown_paths() {
        let root = get("/").await;
        assert_eq!(root.status, StatusCode::OK);
        assert_eq!(json(&root), json!({"message": "Test"}));
        let unknown = get("/nope").await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        assert_eq!(json(&unknown), json!({"detail": "Not Found"}));
    }

    #[tokio::test]
    async fn cors_allows_any_origin_without_credentials() {
        let answer = get("/").await;
        assert_eq!(answer.headers["access-control-allow-origin"], "*");
        assert!(
            !answer
                .headers
                .contains_key("access-control-allow-credentials")
        );

        let preflight = Request::builder()
            .method(Method::OPTIONS)
            .uri("/gen/2/abc")
            .header("Origin", "https://example.com")
            .header("Access-Control-Request-Method", "GET")
            .header("Access-Control-Request-Headers", "x-test")
            .body(Body::empty())
            .unwrap();
        let answer = send(preflight).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.headers["access-control-allow-origin"], "*");
        assert_eq!(answer.headers["access-control-max-age"], "600");
    }
}
