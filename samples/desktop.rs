pub fn desktop(client_id: &str, has_acyka: bool) {
    // show
    use acyka::auth::{authorize_url, pkce, Endpoints};

    // your program listens here, and the console has the same address, port and all
    let redirect_uri = "http://127.0.0.1:8400/callback";

    // the app where there is one, a browser where there is not
    let endpoints = if has_acyka {
        Endpoints::native()
    } else {
        Endpoints::default()
    };

    let pair = pkce();
    let scopes = ["profile", "lists:read"];
    let (url, state) = authorize_url(
        client_id,
        redirect_uri,
        &scopes,
        &pair.challenge,
        None,
        &endpoints,
    );
    // end
    println!("{url} {state}");
}
