pub async fn login(client_id: &str, client_secret: &str, code: &str) -> acyka::Result<()> {
    // show
    use acyka::auth::{authorize_url, exchange_code, pkce, Endpoints};

    let redirect_uri = "https://example.com/callback";
    let acyka = Endpoints::default();

    // 1. before you send them: keep `pair.verifier` and `state` in the session
    let pair = pkce();
    let scopes = ["profile", "lists:read", "lists:write", "offline_access"];
    let (url, state) = authorize_url(
        client_id,
        redirect_uri,
        &scopes,
        &pair.challenge,
        None,
        &acyka,
    );

    // 2. when they come back, and `state` is the one you kept
    let secret = Some(client_secret);
    let tokens = exchange_code(
        client_id,
        secret,
        code,
        redirect_uri,
        &pair.verifier,
        &acyka,
    )
    .await?;
    // end
    println!("{url} {state} {}", tokens.scope);
    Ok(())
}
