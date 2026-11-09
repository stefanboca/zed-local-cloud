mod callback;

use rsa::PublicKey;
use topcoat::Result;
use topcoat::context::{Cx, context};
use topcoat::cookie::{Cookies as _, SameSite, cookie_store, private_cookies};
use url::Url;

use crate::config::Config;
use crate::oidc::{Oidc, OidcFlow};

pub(crate) async fn begin_oidc_flow(
    cx: &Cx,
    native_app_port: u16,
    native_app_public_key: PublicKey,
) -> Result<Url> {
    let config = context::<Config>(cx);
    let authorization = context::<Oidc>(cx).begin_authorization(&config.oidc.scopes);
    cookie_store::<OidcFlow, _>(
        private_cookies(cx)
            .default_http_only(true)
            .default_same_site(SameSite::Lax)
            .default_path("/"),
        "oidc-flow",
    )
    .set(OidcFlow {
        state: authorization.state,
        nonce: authorization.nonce,
        pkce_verifier: authorization.pkce_verifier,
        native_app_port,
        native_app_public_key,
    })
    .commit()?;

    Ok(authorization.url)
}
