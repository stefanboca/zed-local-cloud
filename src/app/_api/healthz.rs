use topcoat::Result;
use topcoat::context::Cx;
use topcoat::router::{StatusCode, route};

#[route(GET)]
async fn health(cx: &Cx) -> Result<StatusCode> {
    Ok(StatusCode::NO_CONTENT)
}
