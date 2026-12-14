use laravel::testing::prelude::*;
use std::path::Path;

#[tokio::test]
async fn examples_match_the_full_laravel_stack() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let trace = specctl::check(root).unwrap();
    let app = app::configure().for_testing(root).create();

    for op in trace.operations {
        for case in op.cases {
            let response = app
                .post(&op.path)
                .header("Accept", "application/json")
                .header("Content-Type", &case.media_type)
                .body(case.body())
                .await;
            case.compare(
                response.status().as_u16(),
                response.header("content-type").unwrap_or_default(),
                &response.json(),
            )
            .unwrap();
        }
    }
}

#[tokio::test]
async fn registered_routes_match_the_contract_and_known_framework_routes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let app = app::configure().for_testing(root).create();
    app.boot().await.unwrap();
    let mut expected: Vec<_> = specctl::check(root)
        .unwrap()
        .operations
        .into_iter()
        .map(|op| (op.path, vec!["POST".to_owned()]))
        .collect();
    let mut actual: Vec<_> = app
        .routes()
        .iter()
        .filter(|route| {
            !matches!(
                (route.uri.as_str(), route.handler.as_str()),
                ("/_workflow/resume", "laravel::workflow::url::accept")
                    | ("/api/{fallback}", "laravel::routing::table::not_found")
            )
        })
        .map(|r| (r.uri.clone(), r.methods.clone()))
        .collect();
    for path in ["/", "/simulator.css", "/simulator.js"] {
        expected.push((path.to_owned(), vec!["GET".to_owned(), "HEAD".to_owned()]));
    }
    expected.sort();
    actual.sort();
    assert_eq!(actual, expected);
}

#[tokio::test]
async fn an_axum_host_can_serve_the_same_application() {
    use laravel::axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let trace = specctl::check(root).unwrap();
    let operation = &trace.operations[0];
    let case = operation
        .cases
        .iter()
        .find(|c| c.id == "independent-work")
        .unwrap();
    let app = app::configure().for_testing(root).create();
    app.boot().await.unwrap();
    let request = Request::post(&operation.path)
        .header("Content-Type", "application/json; charset=utf-8")
        .body(Body::from(case.body()))
        .unwrap();
    let response = app.into_router().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, 1024).await.unwrap();
    case.compare(
        parts.status.as_u16(),
        parts.headers["content-type"].to_str().unwrap(),
        &serde_json::from_slice(&bytes).unwrap(),
    )
    .unwrap();
}

#[tokio::test]
async fn the_simulator_is_served_from_the_same_app() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let app = app::configure().for_testing(root).create();
    for (path, media) in [
        ("/", "text/html"),
        ("/simulator.css", "text/css"),
        ("/simulator.js", "text/javascript"),
    ] {
        let response = app.get(path).await;
        assert_eq!(response.status().as_u16(), 200, "{path}");
        assert!(response.header("content-type").unwrap().starts_with(media));
    }
}
