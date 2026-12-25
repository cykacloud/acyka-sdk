#pragma once

/// One type to a refusal, out of the closed list the server keeps.
///
/// Every refusal is a sentence somebody can read and a word a program can switch on:
/// `This token cannot read lists.` and `MISSING_SCOPE`. Catch the type you can do
/// something about; show the `message()` or log the `what()`; follow `docs()` when
/// neither is enough.

#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>

#include <nlohmann/json.hpp>

namespace acyka {

/// What the server said about the caller's minute.
struct pace {
    std::optional<std::int64_t> limit;
    std::optional<std::int64_t> remaining;
    /// seconds until the window turns
    std::optional<std::int64_t> reset;
    /// what the question cost
    std::optional<std::int64_t> cost;
};

namespace detail {

inline std::optional<std::string> text(const nlohmann::json& of, const char* name) {
    if (!of.is_object()) return std::nullopt;
    const auto found = of.find(name);
    if (found == of.end() || !found->is_string()) return std::nullopt;
    return found->get<std::string>();
}

/// The sentence with the word and the method after it, for a log.
inline std::string said(int status, const std::string& message, const nlohmann::json& detail,
                        const std::string& operation) {
    return message + " (" + text(detail, "code").value_or(std::to_string(status)) +
           ", asking for " + operation + ")";
}

}  // namespace detail

/// Anything the API refused, or could not be asked.
class error : public std::runtime_error {
 public:
    error(int status, std::string message, nlohmann::json detail, std::string operation)
        : std::runtime_error(detail::said(status, message, detail, operation)),
          status_(status),
          message_(std::move(message)),
          code_(detail::text(detail, "code").value_or("")),
          detail_(std::move(detail)),
          operation_(std::move(operation)) {}

    /// The sentence, in English.
    const std::string& message() const noexcept { return message_; }

    /// The word: `NOT_FOUND`, `MISSING_SCOPE`, `RATE_LIMITED`… Empty when whatever
    /// answered was not the API.
    const std::string& code() const noexcept { return code_; }

    /// The HTTP status that goes with it, 0 when nothing answered.
    int status() const noexcept { return status_; }

    /// What came beside the sentence: the scope, the field, the seconds.
    const nlohmann::json& detail() const noexcept { return detail_; }

    /// The method that was refused, for a log that has to be read six months later.
    const std::string& operation() const noexcept { return operation_; }

    /// The page on acyka.dev that explains this refusal.
    std::optional<std::string> docs() const { return field("docs"); }

    /// A named string out of `detail()`, where there is one.
    std::optional<std::string> field(const char* name) const { return detail::text(detail_, name); }

    /// Whether asking again could plausibly answer differently.
    virtual bool retryable() const noexcept { return false; }

 private:
    int status_;
    std::string message_;
    std::string code_;
    nlohmann::json detail_;
    std::string operation_;
};

/// No token, one that has expired, or one whose application was switched off.
class unauthenticated : public error {
 public:
    using error::error;
};

/// The person may not do this, or keeps what was asked for to themselves.
class not_allowed : public error {
 public:
    using error::error;
};

/// The token is good and does not carry what this needs.
///
/// **Refreshing will not help**: the new token carries the same permissions. Ask the
/// person again, with `scope()` added.
class missing_scope : public not_allowed {
 public:
    using not_allowed::not_allowed;

    /// The permission that was missing.
    std::optional<std::string> scope() const { return field("scope"); }
};

/// There is nothing there, or there is and it is not for whoever is asking.
class not_found : public error {
 public:
    using error::error;
};

/// The question is wrong or costs too much, or one of its values is wrong:
/// `field("field")` says which, where it is one.
class invalid : public error {
 public:
    using error::error;
};

/// The minute is spent.
///
/// The client waits by itself, so this arrives only when the retries have run out or
/// the wait is longer than `options::max_wait`.
class rate_limited : public error {
 public:
    rate_limited(int status, std::string message, nlohmann::json detail, std::string operation,
                 std::int64_t retry_after)
        : error(status, std::move(message), std::move(detail), std::move(operation)),
          retry_after_(retry_after) {}

    /// Seconds until it is worth asking again.
    std::int64_t retry_after() const noexcept { return retry_after_; }

    bool retryable() const noexcept override { return true; }

 private:
    std::int64_t retry_after_;
};

/// Something broke on our side, or in front of it.
class server_error : public error {
 public:
    using error::error;

    bool retryable() const noexcept override { return true; }
};

/// A status this client has no name for, which is a server that has grown one.
class unexpected : public error {
 public:
    using error::error;
};

/// Nothing answered: a socket, a timeout, a proxy.
class unreachable : public error {
 public:
    unreachable(std::string operation, std::string why)
        : error(0, "The API did not answer.",
                nlohmann::json{{"code", "UNREACHABLE"}, {"why", std::move(why)}},
                std::move(operation)) {}

    bool retryable() const noexcept override { return true; }
};

/// The answer arrived and was not the shape the schema says.
///
/// Its own type rather than folded into `unreachable`, because the two mean opposite
/// things about what to do next: a socket is worth retrying and a shape that does not
/// parse never will be.
class malformed : public error {
 public:
    malformed(std::string operation, std::string why)
        : error(0, "The API answered something this client could not read.",
                nlohmann::json{{"code", "MALFORMED"}, {"why", std::move(why)}},
                std::move(operation)) {}
};

/// The door that hands out tokens refused, as RFC 6749 names it.
class oauth_error : public std::runtime_error {
 public:
    oauth_error(std::string name, std::optional<std::string> description)
        : std::runtime_error(description ? name + ": " + *description : name),
          name_(std::move(name)),
          description_(std::move(description)) {}

    const std::string& name() const noexcept { return name_; }

    const std::optional<std::string>& description() const noexcept { return description_; }

 private:
    std::string name_;
    std::optional<std::string> description_;
};

namespace detail {

/// What a word stands for, and the answer's own status when there is no word.
inline int status_of(const nlohmann::json& why, int http) {
    const auto code = text(why, "code").value_or("");
    if (code == "UNAUTHENTICATED") return 401;
    if (code == "MISSING_SCOPE" || code == "NOT_ALLOWED") return 403;
    if (code == "NOT_FOUND") return 404;
    if (code == "INVALID" || code == "BAD_QUERY" || code == "TOO_EXPENSIVE") return 400;
    if (code == "RATE_LIMITED") return 429;
    if (code == "INTERNAL") return 500;
    return http >= 400 ? http : 502;
}

/// The refusal a status deserves, thrown by `core::ask`.
[[noreturn]] inline void refuse(int status, const std::string& message, const nlohmann::json& why,
                                const std::string& operation, std::int64_t retry_after) {
    switch (status) {
        case 400:
        case 422:
            throw invalid(status, message, why, operation);
        case 401:
            throw unauthenticated(status, message, why, operation);
        case 403:
            if (text(why, "code") == "MISSING_SCOPE") {
                throw missing_scope(status, message, why, operation);
            }
            throw not_allowed(status, message, why, operation);
        case 404:
            throw not_found(status, message, why, operation);
        case 429:
            throw rate_limited(status, message, why, operation, retry_after);
        default:
            if (status >= 500) throw server_error(status, message, why, operation);
            throw unexpected(status, message, why, operation);
    }
}

}  // namespace detail

}  // namespace acyka
