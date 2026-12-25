#include <iostream>

#include <acyka/acyka.hpp>

void login(const std::string& client_id, const std::string& client_secret, const std::string& code) {
    // show
    const std::string redirect_uri = "https://example.com/callback";
    acyka::curl_transport http;

    // 1. before you send them: keep `pair.verifier` and `asked.state` in the session
    const auto pair = acyka::pkce();
    const auto asked = acyka::authorize_url(
        client_id, redirect_uri, {"profile", "lists:read", "lists:write", "offline_access"},
        pair.challenge);

    // 2. when they come back, and `state` is the one you kept
    const auto tokens = acyka::exchange_code(http, client_id, client_secret, code, redirect_uri,
                                             pair.verifier);
    // end
    std::cout << asked.url << tokens.scope;
}
