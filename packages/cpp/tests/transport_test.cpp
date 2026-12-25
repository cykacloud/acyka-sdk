/// The half of the client a document cannot generate.
///
/// A fake `http_transport` rather than a socket, which is the whole reason the
/// transport is a seam: what is being tested is what this code does with
/// headers, statuses and a body, and none of that needs a network.
///
/// No test framework, and deliberately — a header-only library should not make
/// its contributors install one to run three files, and `check` below is nine
/// lines.

#define ACYKA_NO_CURL
#include <chrono>
#include <deque>
#include <iostream>
#include <memory>
#include <string>

#include <acyka/acyka.hpp>

namespace {

int failures = 0;

void check(const char* what, bool passed, const std::string& detail = {}) {
    if (passed) {
        std::cout << "PASS  " << what << '\n';
    } else {
        failures += 1;
        std::cout << "FAIL  " << what << (detail.empty() ? "" : "  — " + detail) << '\n';
    }
}

/// A transport that answers a scripted list and remembers what it was asked.
class scripted : public acyka::http_transport {
 public:
    std::deque<acyka::http_response> answers;
    std::vector<acyka::http_request> asked;

    acyka::http_response send(const acyka::http_request& request) override {
        asked.push_back(request);
        if (answers.empty()) throw std::runtime_error("the script ran out of answers");
        auto next = answers.front();
        answers.pop_front();
        return next;
    }
};

acyka::http_response said(long status, std::string body,
                          std::map<std::string, std::string> headers = {}) {
    acyka::http_response out;
    out.status = status;
    out.body = std::move(body);
    out.headers = std::move(headers);
    return out;
}

/// An auth that hands out a new token each time it is forgotten.
class renewing : public acyka::auth {
 public:
    int refreshes = 0;

    std::string fresh() override { return "acya_" + std::to_string(n_); }

    void forget() override {
        n_ += 1;
        refreshes += 1;
    }

 private:
    int n_ = 0;
};

struct built {
    std::shared_ptr<scripted> http;
    std::shared_ptr<acyka::auth> holder;
    acyka::client acyka;
};

built client(std::deque<acyka::http_response> answers, int retries = 3,
             std::shared_ptr<acyka::auth> holder = nullptr,
             std::chrono::milliseconds max_wait = std::chrono::milliseconds{65000}) {
    auto http = std::make_shared<scripted>();
    http->answers = std::move(answers);
    if (!holder) holder = std::make_shared<acyka::bearer_token>("acya_test");

    acyka::options settings;
    settings.retries = retries;
    settings.max_wait = max_wait;
    return built{http, holder, acyka::client(holder, http, settings)};
}

acyka::http_response ok(const std::string& data, std::map<std::string, std::string> headers = {}) {
    return said(200, "{\"data\":" + data + "}", std::move(headers));
}

/// What the API says when it will not, with the status it goes out under.
acyka::http_response no(int status, const std::string& code, nlohmann::json more = nlohmann::json::object(),
                        std::map<std::string, std::string> headers = {}) {
    more["code"] = code;
    more["docs"] = "https://acyka.dev/" + code;
    const nlohmann::json one{{"message", "A sentence."}, {"extensions", more}};
    const nlohmann::json body{{"errors", nlohmann::json::array({one})}};
    return said(status, body.dump(), std::move(headers));
}

std::string catalog(int from, int to, const char* next = nullptr) {
    auto rows = nlohmann::json::array();
    for (int id = from; id <= to; ++id) {
        auto row = nlohmann::json::parse(
            R"({"shikimoriId":52991,"url":"https://acyka.cc/anime/52991","name":"Frieren","originalName":null,
                "poster":null,"kind":"TV","adult":false,"status":"RELEASED","year":2023,"episodes":28,
                "score":{"value":9.1,"acyka":null,"votes":0,"outside":9.1}})");
        row["id"] = std::to_string(id);
        rows.push_back(row);
    }
    const nlohmann::json at = next ? nlohmann::json(next) : nlohmann::json(nullptr);
    return nlohmann::json{{"catalog", {{"nodes", rows}, {"next", at}}}}.dump();
}

std::string variables(const acyka::http_request& request) {
    return nlohmann::json::parse(request.body).at("variables").dump();
}

/// Whether a call throws exactly the type it should.
template <typename E, typename F>
bool throws(F&& call) {
    try {
        call();
    } catch (const E&) {
        return true;
    } catch (const std::exception&) {
        return false;
    }
    return false;
}

}  // namespace

int main() {
    // --- one question --------------------------------------------------------
    {
        auto made = client({ok(catalog(1, 1))});
        const auto found = made.acyka.catalog();

        check("a question parses the shape", found.nodes.size() == 1 && found.nodes[0].shikimori_id == 52991);
        check("and the fields it was sent", found.nodes[0].name == "Frieren" && found.nodes[0].score.value == 9.1);
        // Null and zero are different answers, and a client must not collapse them.
        check("null stays absent", !found.nodes[0].score.acyka.has_value());
        check("the last page has no next", !found.next.has_value());

        const auto& request = made.http->asked[0];
        bool authorised = false;
        for (const auto& one : request.headers) {
            if (one.first == "Authorization" && one.second == "Bearer acya_test") authorised = true;
        }
        check("the token is sent", authorised);
        check("to the api", request.method == "POST" && request.url == "https://public-api.acyka.dev/graphql", request.url);
    }

    // --- what was not given --------------------------------------------------
    {
        auto made = client({ok(catalog(1, 0)), ok(R"({"rate":null})"), ok(R"({"setStatus":null})")});
        made.acyka.catalog({.genres = {{"Drama"}}, .year_from = 2020, .first = 0});
        // `0` is an answer and is sent; `lang`, never given, is absent, and the
        // server uses its own default.
        const auto sent = variables(made.http->asked[0]);
        check("only what was given is sent", sent == R"({"first":0,"genres":["Drama"],"yearFrom":2020})", sent);

        check("a null that means something", throws<acyka::not_found>([&] { made.acyka.rate("a1", std::nullopt); }) &&
                                                 throws<acyka::not_found>([&] { made.acyka.set_status("a1", {}); }));
        check("is sent", variables(made.http->asked[1]) == R"({"animeId":"a1","score":null})" &&
                             variables(made.http->asked[2]) == R"({"animeId":"a1","status":null})",
              variables(made.http->asked[1]));
    }

    // --- nothing, where it may be --------------------------------------------
    {
        auto made = client({ok(R"({"viewer":{"anime":null}})")});
        check("nothing is an answer only where it may be", !made.acyka.viewer_entry("a1").has_value());
    }

    // --- a refusal inside an answer ------------------------------------------
    {
        // over the wire it is a 200: the question was fine, the change was not
        const auto writes = [](const std::string& code) {
            return [code] {
                const auto why = said(200, R"({"data":{"createPost":null},"errors":[{"message":"Because.",)"
                                           R"("path":["createPost"],"extensions":{"code":")" + code +
                                               R"(","field":"text","retryAfter":12}}]})");
                // twice, because a 401 is worth one more go
                client({why, why}, 0).acyka.create_post("hello");
            };
        };
        check("UNAUTHENTICATED is an unauthenticated", throws<acyka::unauthenticated>(writes("UNAUTHENTICATED")));
        check("NOT_ALLOWED is a not_allowed", throws<acyka::not_allowed>(writes("NOT_ALLOWED")));
        check("NOT_FOUND is a not_found", throws<acyka::not_found>(writes("NOT_FOUND")));
        check("RATE_LIMITED is a rate_limited", throws<acyka::rate_limited>(writes("RATE_LIMITED")));
        try {
            writes("INVALID")();
            check("INVALID is an invalid", false);
        } catch (const acyka::invalid& why) {
            check("INVALID says which field, and a sentence",
                  why.field("field") == std::optional<std::string>("text") && why.message() == "Because.");
        }

        // Half of the answer is there, and handing it over as if it were all of
        // it would be a lie nobody can see.
        auto half = client({said(200, R"({"data":{"genres":null},"errors":[{"message":"away"}]})")}, 0);
        check("an entry in errors under a 200", throws<acyka::server_error>([&] { half.acyka.genres(); }));

        auto made = client({ok(R"({"anime":null})"), ok(R"({"anime":{"characters":null}})")});
        check("something missing", throws<acyka::not_found>([&] { made.acyka.anime_characters("a1"); }));
        check("something hidden", throws<acyka::not_allowed>([&] { made.acyka.anime_characters("a1"); }));

        // It may have been written, and nobody here can tell.
        auto away = client({no(502, "INTERNAL")});
        check("a change is not sent twice after a 502",
              throws<acyka::server_error>([&] { away.acyka.create_post("hello"); }) && away.http->asked.size() == 1);
    }

    // --- a question of your own ----------------------------------------------
    {
        auto made = client({ok(R"({"count":7})")});
        check("a question of your own comes back whole", made.acyka.ask("{ count }").at("count") == 7);
    }

    // --- a refusal becomes a type -------------------------------------------
    {
        auto made = client({no(403, "MISSING_SCOPE", {{"scope", "lists:read"}})}, 0);
        try {
            made.acyka.viewer_lists();
            check("a missing scope is thrown", false);
        } catch (const acyka::not_allowed& caught) {
            // whoever only cares that it was refused catches both
            const auto* refused = dynamic_cast<const acyka::missing_scope*>(&caught);
            check("a missing scope is a not_allowed of its own", refused != nullptr && refused->code() == "MISSING_SCOPE");
            // The word alone would leave a caller unable to say *which* scope,
            // which is the one thing they need in order to ask for it.
            check("and it names the scope", refused != nullptr && refused->scope() == std::optional<std::string>("lists:read"));
            check("a sentence to read, and a page to go to",
                  caught.message() == "A sentence." && caught.docs() == std::optional<std::string>("https://acyka.dev/MISSING_SCOPE"));
            check("and all of it in a log",
                  std::string(caught.what()) == "A sentence. (MISSING_SCOPE, asking for viewerLists)", caught.what());
            check("and is not worth retrying", !caught.retryable());
        }
    }

    // --- a body that is not json --------------------------------------------
    {
        // A proxy's own 502 is html, and a parse error there would tell the
        // caller nothing about what happened.
        auto made = client({said(502, "<html>502</html>")}, 0);
        try {
            made.acyka.genres();
            check("a 502 is thrown", false);
        } catch (const acyka::server_error& refused) {
            check("html on a 502 is still a server_error", refused.status() == 502);
            check("and is worth retrying", refused.retryable());
        }
    }

    // --- the pace the server sets -------------------------------------------
    {
        auto made = client({ok(R"({"genres":[]})",
                                 {{"x-ratelimit-limit", "60"},
                                  {"x-ratelimit-remaining", "58"},
                                  {"x-ratelimit-reset", "31"},
                                  {"x-query-cost", "12"}})});
        made.acyka.genres();
        const auto& seen = made.acyka.last_pace();
        check("the rate-limit headers are read",
              seen.limit == 60 && seen.remaining == 58 && seen.reset == 31 && seen.cost == 12);
    }

    // --- a 429 --------------------------------------------------------------
    {
        auto made = client({no(429, "RATE_LIMITED", nlohmann::json::object(), {{"retry-after", "1"}}),
                            ok(R"({"genres":["Drama"]})")});
        const auto started = std::chrono::steady_clock::now();
        const auto genres = made.acyka.genres();
        const auto took = std::chrono::steady_clock::now() - started;

        check("a 429 is retried after the wait the server asked for",
              genres.size() == 1 && made.http->asked.size() == 2);
        check("and the wait was the server's number",
              took >= std::chrono::milliseconds(900) && took < std::chrono::seconds(3));
    }

    // --- a wait past the ceiling --------------------------------------------
    {
        // Sleeping a whole window inside one call looks exactly like a hang to
        // whoever is waiting on it.
        auto made = client({no(429, "RATE_LIMITED", nlohmann::json::object(), {{"retry-after", "60"}})},
                           3, nullptr, std::chrono::milliseconds{1000});
        try {
            made.acyka.genres();
            check("a long wait is raised", false);
        } catch (const acyka::rate_limited& refused) {
            check("a wait past the ceiling is raised rather than slept through",
                  refused.retry_after() == 60 && made.http->asked.size() == 1);
        }
    }

    // --- a refusal on its merits --------------------------------------------
    {
        auto made = client({no(400, "TOO_EXPENSIVE")});
        try {
            made.acyka.genres();
            check("a 400 is thrown", false);
        } catch (const acyka::invalid&) {
            check("a refusal on its merits is not retried", made.http->asked.size() == 1);
        }
    }

    // --- a token that expired mid-flight ------------------------------------
    {
        auto holder = std::make_shared<renewing>();
        auto made = client({no(401, "UNAUTHENTICATED"), ok(R"({"genres":[]})")},
                           0, holder);
        made.acyka.genres();

        check("a 401 is refreshed once and retried once",
              holder->refreshes == 1 && made.http->asked.size() == 2);

        std::vector<std::string> sent;
        for (const auto& request : made.http->asked) {
            for (const auto& one : request.headers) {
                if (one.first == "Authorization") sent.push_back(one.second);
            }
        }
        check("and the retry carries the new token",
              sent.size() == 2 && sent[0] == "Bearer acya_0" && sent[1] == "Bearer acya_1");
    }

    // --- and a second 401 ----------------------------------------------------
    {
        // The credential is wrong rather than stale; refreshing produces the
        // same one and the loop would never end.
        auto holder = std::make_shared<renewing>();
        auto made = client({no(401, "UNAUTHENTICATED"),
                            no(401, "UNAUTHENTICATED")},
                           0, holder);
        try {
            made.acyka.genres();
            check("a second 401 is raised", false);
        } catch (const acyka::unauthenticated&) {
            check("a second 401 is raised rather than refreshed again",
                  holder->refreshes == 1 && made.http->asked.size() == 2);
        }
    }

    // --- a person whose token was refused ------------------------------------
    {
        // What is thrown away is the token that was refused, and not the one that
        // gets another: they stay signed in.
        auto oauth = std::make_shared<scripted>();
        oauth->answers = {said(200, R"({"access_token":"acya_new","refresh_token":"acyr_new"})")};
        acyka::tokens held;
        held.access_token = "acya_old";
        held.refresh_token = "acyr_old";
        std::string kept;
        auto holder = std::make_shared<acyka::user_token>(
            "acy_x", held, oauth, std::nullopt,
            [&](const acyka::tokens& got) { kept = got.refresh_token.value_or(""); });
        auto made = client({no(401, "UNAUTHENTICATED"), ok(R"({"genres":["Drama"]})")}, 0, holder);
        check("a person whose token was refused is not signed out",
              made.acyka.genres().size() == 1 && kept == "acyr_new" &&
                  oauth->asked.at(0).body.find("refresh_token=acyr_old") != std::string::npos);
    }

    // --- paging --------------------------------------------------------------
    {
        auto made = client({ok(catalog(1, 2, "b")), ok(catalog(3, 4))}, 0);
        const auto all = made.acyka.catalog_all({.first = 2});
        check("paging walks every row", all.size() == 4 && all[3].id == "4", std::to_string(all.size()));
        // A full last page is not a reason to ask again: the server said it is the last.
        check("and stops where the server says it ends",
              made.http->asked.size() == 2 && variables(made.http->asked[1]) == R"({"after":"b","first":2})");
    }

    // --- a socket that never answered ---------------------------------------
    {
        class dead : public acyka::http_transport {
         public:
            int tries = 0;
            acyka::http_response send(const acyka::http_request& request) override {
                tries += 1;
                throw acyka::unreachable(request.url, "connection refused");
            }
        };
        auto http = std::make_shared<dead>();
        acyka::options settings;
        settings.retries = 2;
        acyka::client made(std::make_shared<acyka::bearer_token>("acya_test"), http, settings);
        try {
            made.genres();
            check("an unreachable api is raised", false);
        } catch (const acyka::unreachable& refused) {
            // A dropped socket during a deploy is a gap, not a refusal, so it is
            // worth trying again — three attempts for two retries.
            check("a socket that never answered is retried and then raised",
                  http->tries == 3 && refused.retryable());
        }
    }

    {
        auto [http, holder, acyka] = client({ok(R"({"genres":["Drama"]})"), no(401, "UNAUTHENTICATED")}, 3,
                                            std::make_shared<acyka::anonymous>());
        acyka.genres();
        bool bare = true;
        for (const auto& [name, value] : http->asked[0].headers) bare = bare && name != "Authorization";
        check("with no keys it goes without a token", bare);
        try {
            acyka.viewer();
            check("nobody is not a person", false);
        } catch (const acyka::unauthenticated&) {
            check("and a refusal is not asked about twice", http->asked.size() == 2);
        }
    }

    if (failures > 0) {
        std::cout << failures << " failed\n";
        return 1;
    }
    std::cout << "all good\n";
    return 0;
}
