use topcoat::Result;
use topcoat::context::Cx;
use topcoat::router::{StatusCode, route};

topcoat::router::segment!(kind: CatchAll);

#[route(POST)]
async fn ignore_feedback(cx: &Cx) -> Result<StatusCode> {
    Ok(StatusCode::NO_CONTENT)
}
