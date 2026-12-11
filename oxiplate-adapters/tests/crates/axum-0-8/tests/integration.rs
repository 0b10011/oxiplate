use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use http_body_util::BodyExt;
use oxiplate::prelude::*;
use oxiplate_adapters::Template;
use tower::util::ServiceExt;

#[tokio::test]
async fn html() {
    #[derive(Oxiplate)]
    #[oxiplate = "page.html.oxip"]
    struct HelloWorld {
        name: &'static str,
    }

    async fn hello() -> impl IntoResponse {
        let template = Into::<Template<HelloWorld>>::into(HelloWorld { name: "world" });
        template.into_response()
    }

    let app = Router::new().route("/", get(hello));

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let headers = response.headers();
    assert_eq!(headers["Content-Type"], "text/html; charset=utf-8");

    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        str::from_utf8(&body[..]).unwrap(),
        "<!DOCTYPE html>\n<h1>Hello world</h1>\n"
    );
}

#[tokio::test]
async fn markdown() {
    #[derive(Oxiplate)]
    #[oxiplate = "page.md.oxip"]
    struct HelloWorld {
        name: &'static str,
    }

    async fn hello() -> impl IntoResponse {
        let template = Into::<Template<HelloWorld>>::into(HelloWorld { name: "world" });
        template.into_response()
    }

    let app = Router::new().route("/", get(hello));

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let headers = response.headers();
    assert_eq!(headers["Content-Type"], "text/markdown; charset=utf-8");

    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(str::from_utf8(&body[..]).unwrap(), "# Hello world\n");
}
