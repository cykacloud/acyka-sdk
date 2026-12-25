#pragma once

/// One question, and everything that happens around it.
///
/// The generated methods are thin on purpose — they name a document and its
/// variables, and hand all of the interesting decisions here:
///
/// - **waiting exactly as long as the server asked.** Every answer carries
///   `X-RateLimit-Remaining` and `X-RateLimit-Reset`, and a 429 carries
///   `Retry-After`.
/// - **retrying only what is safe to retry.** A 429, and for a read a 5xx or a
///   socket that never answered. A change is not sent twice when nobody can say
///   whether the first one happened: that is how a post gets written twice.
/// - **refreshing once on a 401.**
/// - **taking the answer out of its wrapping.** A caller asked for a title's
///   characters, not for `data.title.characters.nodes`.
/// - **turning a refusal into the right exception**, whichever of the three ways
///   it was said: a status, an entry in `errors`, or a change that answered with
///   `NotAllowed` instead of what it was asked to make.
///
/// ## The transport is a seam
///
/// `http_transport` is an interface and libcurl is one implementation of it.
/// That is not abstraction for its own sake: a C++ project has already chosen
/// its HTTP client, and a library that insists on a second one is a library
/// that either will not link or drags a duplicate TLS stack into the binary.
/// It is also what makes the tests below possible without a socket.

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <functional>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <string_view>
#include <thread>
#include <utility>
#include <vector>

#include <nlohmann/json.hpp>

#include "acyka/errors.hpp"

namespace acyka {

/// What a transport hands back.
struct http_response {
    long status = 0;
    std::string body;
    /// lowercased names, because a header name is case-insensitive and half the
    /// world's proxies rewrite the casing
    std::map<std::string, std::string> headers;
};

struct http_request {
    std::string method;
    std::string url;
    std::vector<std::pair<std::string, std::string>> headers;
    std::string body;
};

/// Somewhere to send a request.
///
/// Implement it to use the HTTP client a project already has. `curl_transport`
/// in `acyka/transport/curl.hpp` is the one this library ships.
class http_transport {
 public:
    virtual ~http_transport() = default;

    /// Answers, or throws `unreachable`.
    virtual http_response send(const http_request& request) = 0;
};

namespace detail {

/// A value in a form or a query string, escaped.
inline std::string urlencode(std::string_view value) {
    static constexpr char digits[] = "0123456789ABCDEF";
    std::string out;
    out.reserve(value.size());
    for (const unsigned char c : value) {
        const bool safe = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
                          (c >= '0' && c <= '9') || c == '-' || c == '_' || c == '.' || c == '~';
        if (safe) {
            out.push_back(static_cast<char>(c));
        } else {
            out.push_back('%');
            out.push_back(digits[c >> 4]);
            out.push_back(digits[c & 0x0f]);
        }
    }
    return out;
}

inline std::string lowered(std::string text) {
    for (auto& c : text) {
        c = static_cast<char>(c >= 'A' && c <= 'Z' ? c - 'A' + 'a' : c);
    }
    return text;
}

inline std::optional<std::int64_t> number(const std::map<std::string, std::string>& headers,
                                          const char* name) {
    const auto found = headers.find(name);
    if (found == headers.end()) return std::nullopt;
    try {
        return std::stoll(found->second);
    } catch (const std::exception&) {
        return std::nullopt;
    }
}

/// One value of a question. What was not given is left out rather than sent as
/// `null`: the server then uses its own default.
template <typename T>
inline void give(nlohmann::json& into, const char* key, const T& value) {
    into[key] = value;
}
template <typename T>
inline void give(nlohmann::json& into, const char* key, const std::optional<T>& value) {
    if (value) into[key] = *value;
}

/// The same, for what has a null that means something.
template <typename T>
inline void write(nlohmann::json& into, const char* key, const std::optional<T>& value) {
    into[key] = value ? nlohmann::json(*value) : nlohmann::json(nullptr);
}

/// `std::optional<T>`, which nlohmann/json reads by itself only from 3.12 on.
template <typename T>
struct reads {
    static T from(const nlohmann::json& raw) { return raw.get<T>(); }
};
template <typename T>
struct reads<std::optional<T>> {
    static std::optional<T> from(const nlohmann::json& raw) {
        return raw.is_null() ? std::nullopt : std::optional<T>(raw.get<T>());
    }
};

}  // namespace acyka::detail

/// One of the documents this client sends, and how to read its answer.
struct question {
    /// the operation's name, which is what an exception says was asked
    std::string name;
    std::string text;
    /// the way down from `data` to the answer
    std::vector<std::string> at;
    /// no answer is an answer: a null is handed over rather than thrown
    bool maybe = false;
    /// it changes something, so it is not sent again unless it was turned away
    bool change = false;
};

/// What a token is, as far as the transport cares.
class auth {
 public:
    virtual ~auth() = default;

    /// A live access token, refreshed or minted if the held one has run out. An empty
    /// one is not sent.
    virtual std::string fresh() = 0;

    /// Throw away what is held, so the next call mints or refreshes.
    virtual void forget() = 0;

    virtual std::vector<std::string> scopes() const { return {}; }
};

struct options {
    /// where to ask; nobody but us needs to change this
    std::string url = "https://public-api.acyka.dev/graphql";
    std::chrono::milliseconds timeout{30000};
    /// how many times a retryable answer is retried; 0 turns it off entirely
    int retries = 3;
    /// The longest this will ever sleep on a 429 before giving up.
    ///
    /// Without a ceiling, a client that has spent its minute and asked for a
    /// hundred pages sleeps the whole window inside one call — which looks
    /// exactly like a hang to whoever is waiting on it.
    std::chrono::milliseconds max_wait{65000};
    std::string user_agent = "acyka-cpp/1";
    /// told after every answer, so a caller can watch its own budget
    std::function<void(const pace&)> on_pace;
};

class core {
 public:
    core(std::shared_ptr<auth> holder, std::shared_ptr<http_transport> transport, options settings)
        : auth_(std::move(holder)), http_(std::move(transport)), options_(std::move(settings)) {}

    /// What the last answer said about this client's minute.
    const pace& last_pace() const noexcept { return pace_; }

    const options& settings() const noexcept { return options_; }

    /// A question, and its answer as a shape.
    template <typename T>
    T read(const question& what, const nlohmann::json& variables) {
        const auto answer = ask(what, variables);
        try {
            return detail::reads<T>::from(answer);
        } catch (const nlohmann::json::exception& cause) {
            throw malformed(what.name, cause.what());
        }
    }

    /// A question, and its answer as it came.
    nlohmann::json ask(const question& what, const nlohmann::json& variables) {
        const auto body = nlohmann::json{{"query", what.text}, {"variables", variables}}.dump();
        // a change that may have happened already may not happen twice
        const bool again = !what.change;
        bool refreshed = false;
        int attempt = 0;

        for (;;) {
            http_request request;
            request.method = "POST";
            request.url = options_.url;
            if (const auto token = auth_->fresh(); !token.empty()) {
                request.headers.emplace_back("Authorization", "Bearer " + token);
            }
            request.headers.emplace_back("Accept", "application/json");
            request.headers.emplace_back("Content-Type", "application/json");
            request.headers.emplace_back("User-Agent", options_.user_agent);
            request.body = body;

            http_response response;
            try {
                response = http_->send(request);
            } catch (const unreachable& gone) {
                // Nothing answered. Worth one more go for the same reason a 5xx
                // is — a dropped socket during a deploy is a gap, not a refusal.
                if (again && attempt < options_.retries) {
                    std::this_thread::sleep_for(backoff(attempt));
                    attempt += 1;
                    continue;
                }
                // the transport knows an address and not what was asked
                throw unreachable(what.name, gone.field("why").value_or(""));
            }

            pace_ = pace{detail::number(response.headers, "x-ratelimit-limit"),
                         detail::number(response.headers, "x-ratelimit-remaining"),
                         detail::number(response.headers, "x-ratelimit-reset"),
                         detail::number(response.headers, "x-query-cost")};
            if (options_.on_pace) options_.on_pace(pace_);

            // A proxy's own 502 is html, and a parse error there would tell the
            // caller nothing about what happened.
            const auto answered = nlohmann::json::parse(response.body, nullptr, false);
            const auto wrong = refused(answered);
            const bool arrived = response.status >= 200 && response.status < 300;
            if (arrived && !wrong && answered.is_object()) {
                return unwrap(what, answered.value("data", nlohmann::json{}));
            }

            const int http = static_cast<int>(response.status);
            const auto why = wrong ? wrong->second : nlohmann::json::object();
            const auto message = wrong && !wrong->first.empty()
                                     ? wrong->first
                                     : "The API answered with HTTP " + std::to_string(http) + ".";
            const int status = detail::status_of(why, http);

            if (status == 401 && !refreshed) {
                refreshed = true;
                auth_->forget();
                // A second 401 after this is the server saying the credential is
                // wrong rather than stale, and refreshing again would produce
                // the same one.
                std::string next;
                try {
                    next = auth_->fresh();
                } catch (const std::exception&) {
                    // nothing to try again with, which is what the next line says
                }
                if (!next.empty()) continue;
                throw unauthenticated(401, message, why, what.name);
            }

            auto asked = detail::number(response.headers, "retry-after");
            if (!asked) asked = whole(why, "retryAfter");
            if (!asked) asked = pace_.reset;
            const auto seconds = asked.value_or(0);
            if ((status == 429 || (again && status >= 500)) && attempt < options_.retries) {
                const auto wait =
                    status == 429
                        // The server's own number rather than a guess: too little
                        // and it is refused again, too much and the client
                        // sleeps for nothing.
                        ? std::chrono::milliseconds(std::max<std::int64_t>(seconds, 1) * 1000)
                        : backoff(attempt);
                if (wait <= options_.max_wait) {
                    std::this_thread::sleep_for(wait);
                    attempt += 1;
                    continue;
                }
            }

            detail::refuse(status, message, why, what.name, seconds);
        }
    }

 private:
    static std::optional<std::int64_t> whole(const nlohmann::json& of, const char* name) {
        if (!of.is_object() || !of.contains(name) || !of.at(name).is_number_integer()) {
            return std::nullopt;
        }
        return of.at(name).get<std::int64_t>();
    }

    /// What a body says went wrong, a sentence and what came beside it, or nothing if
    /// nothing did.
    static std::optional<std::pair<std::string, nlohmann::json>> refused(const nlohmann::json& body) {
        if (!body.is_object() || !body.contains("errors")) return std::nullopt;
        const auto& errors = body.at("errors");
        if (!errors.is_array() || errors.empty()) return std::nullopt;
        const auto& first = errors.front();
        auto why = first.is_object() ? first.value("extensions", nlohmann::json::object())
                                     : nlohmann::json::object();
        return std::pair{detail::text(first, "message").value_or(""), std::move(why)};
    }

    /// The answer, out of the wrapping it came in.
    static nlohmann::json unwrap(const question& what, nlohmann::json here) {
        std::string field;
        for (std::size_t depth = 0; depth < what.at.size(); ++depth) {
            const auto& step = what.at[depth];
            field += (depth ? "." : "") + step;
            nlohmann::json next = here.is_object() ? here.value(step, nlohmann::json{}) : nlohmann::json{};
            here = std::move(next);
            if (!here.is_null()) continue;
            if (what.maybe) return nullptr;
            if (depth == 0) {
                throw not_found(404, "There is nothing by that name, or it is not for you to see.",
                                nlohmann::json{{"code", "NOT_FOUND"}}, what.name);
            }
            // further in: something that is there and is not shown to whoever is asking
            throw not_allowed(403, "They keep this to themselves.",
                              nlohmann::json{{"code", "NOT_ALLOWED"}, {"field", field}}, what.name);
        }
        return here;
    }

    static std::chrono::milliseconds backoff(int attempt) {
        const auto shift = attempt < 4 ? attempt : 4;
        return std::chrono::milliseconds(std::min<long>(250L << shift, 4000L));
    }

    std::shared_ptr<auth> auth_;
    std::shared_ptr<http_transport> http_;
    options options_;
    pace pace_{};
};

}  // namespace acyka
