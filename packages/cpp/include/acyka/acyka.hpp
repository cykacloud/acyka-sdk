#pragma once

/// The [Acyka](https://acyka.cc) API for C++: the anime catalogue, public profiles,
/// and the lists and posts of whoever signed in to your application.
///
/// ```cpp
/// #include <acyka/acyka.hpp>
///
/// // your application by itself: the catalogue and public profiles
/// acyka::client client{client_id, client_secret};
/// const auto anime = client.anime({.shikimori_id = 52991});
///
/// for (const auto& found : client.catalog_all({.genres = {{"Drama"}}, .min_score = 8})) {
///     std::cout << found.name << '\n';
/// }
///
/// // a person who signed in, with a token that renews itself
/// acyka::client theirs{client_id, tokens, client_secret, save};
/// theirs.set_status(anime.id, "WATCHING");
/// ```
///
/// The methods are generated from the public schema and called what it calls them;
/// `ask` sends a question of your own. The rest is written by hand: the token that
/// renews itself, the waiting the server asks for, the walk through the pages, one
/// exception to a refusal, and the check of a webhook.
///
/// Documentation: <https://acyka.dev>
///
/// ## Header-only, and the transport is a seam
///
/// One include and a `FetchContent` block is the whole integration. libcurl is what
/// ships, behind `http_transport`, because a C++ project has already chosen its HTTP
/// client and a library that insists on a second one either will not link or drags a
/// duplicate TLS stack into the binary. Define `ACYKA_NO_CURL` to leave it out and pass
/// your own.

#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "acyka/auth.hpp"
#include "acyka/core.hpp"
#include "acyka/errors.hpp"
#include "acyka/methods.hpp"
#include "acyka/models.hpp"
#include "acyka/webhooks.hpp"

#ifndef ACYKA_NO_CURL
#include "acyka/transport/curl.hpp"
#endif

namespace acyka {

/// The Acyka API, asked by somebody.
class client : public methods {
 public:
    /// Your own way to hold a token, and your own way to send a request.
    client(std::shared_ptr<auth> holder, std::shared_ptr<http_transport> transport,
           options settings = {})
        : methods(std::make_shared<core>(std::move(holder), std::move(transport),
                                         std::move(settings))) {}

#ifndef ACYKA_NO_CURL
    /// Nobody in particular: the catalogue and public profiles with no application and no
    /// token, 60 questions a minute from one address.
    client() : client(std::make_shared<anonymous>(), std::make_shared<curl_transport>(options{}.timeout)) {}

    /// Your application by itself, for a bot, a script, anything with no person in it.
    ///
    /// It can hold `catalog:read` and `people:read`, and asks for both unless `scopes`
    /// says otherwise; the rest is about somebody.
    client(std::string client_id, std::string client_secret, std::vector<std::string> scopes = {},
           options settings = {})
        : client(std::move(client_id), std::move(client_secret), std::move(scopes),
                 std::make_shared<curl_transport>(settings.timeout), std::move(settings)) {}

    /// A person who signed in. The token is renewed when it runs out, and `keep` is
    /// told: **store what it is handed**, because the refresh token changes each time
    /// and an old one signs the person out.
    client(std::string client_id, tokens held,
           std::optional<std::string> client_secret = std::nullopt, keeper keep = {},
           options settings = {})
        : client(std::move(client_id), std::move(held), std::move(client_secret), std::move(keep),
                 std::make_shared<curl_transport>(settings.timeout), std::move(settings)) {}

    /// A token you got some other way. When it runs out, it has run out.
    explicit client(std::string token, options settings = {})
        : client(std::make_shared<bearer_token>(std::move(token)),
                 std::make_shared<curl_transport>(settings.timeout), std::move(settings)) {}
#endif

    /// What the last answer said about this client's minute.
    const pace& last_pace() const { return core_->last_pace(); }

    /// A question of your own: any GraphQL the schema allows, answered with its whole
    /// `data`. An answer with an error in it is thrown, not returned.
    nlohmann::json ask(const std::string& text,
                       const nlohmann::json& variables = nlohmann::json::object()) const {
        // anything that mentions a mutation is taken for one, and not sent twice
        const bool change = text.find("mutation") != std::string::npos;
        return core_->ask(question{"ask", text, {}, false, change}, variables);
    }

#ifndef ACYKA_NO_CURL
 private:
    // one transport for the questions and for the tokens
    client(std::string client_id, std::string client_secret, std::vector<std::string> scopes,
           std::shared_ptr<http_transport> transport, options settings)
        : client(std::make_shared<app_only>(std::move(client_id), std::move(client_secret),
                                            transport, std::move(scopes)),
                 transport, std::move(settings)) {}

    client(std::string client_id, tokens held, std::optional<std::string> client_secret,
           keeper keep, std::shared_ptr<http_transport> transport, options settings)
        : client(std::make_shared<user_token>(std::move(client_id), std::move(held), transport,
                                              std::move(client_secret), std::move(keep)),
                 transport, std::move(settings)) {}
#endif
};

}  // namespace acyka
