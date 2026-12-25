#include <iostream>

#include <acyka/acyka.hpp>

void desktop(const std::string& client_id, bool has_acyka) {
    // show
    // your program listens here, and the console has the same address, port and all
    const std::string redirect_uri = "http://127.0.0.1:8400/callback";

    // the app where there is one, a browser where there is not
    const auto where = has_acyka ? acyka::endpoints::native() : acyka::endpoints{};

    const auto pair = acyka::pkce();
    const auto asked = acyka::authorize_url(client_id, redirect_uri, {"profile", "lists:read"},
                                            pair.challenge, {}, where);
    // end
    std::cout << asked.url;
}
