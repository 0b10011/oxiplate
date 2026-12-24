use axum_core_0_5::response::{IntoResponse, Response};
use http::header::CONTENT_TYPE;
use http::{HeaderValue, StatusCode};
use oxiplate_traits::Render;

use crate::Template;

impl<T> IntoResponse for Template<T>
where
    T: Render,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(body) => {
                let mut response = body.into_response();
                response.headers_mut().insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static(self.0.content_type()),
                );
                *response.status_mut() = StatusCode::OK;
                response
            }
            Err(_) => todo!(),
        }
    }
}
