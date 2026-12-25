//! One variant to a refusal, out of the closed list the server keeps.
//!
//! Every refusal is a sentence somebody can read and a word a program can switch
//! on: `This token cannot read lists.` and `MISSING_SCOPE`. Match on the variant you
//! can do something about; show or log the sentence; follow [`Error::docs`] when
//! neither is enough.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::Value;

pub type Result<T> = std::result::Result<T, Error>;

/// Why something was refused.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Refusal {
    /// the sentence, in English
    pub message: String,
    /// the word: `NOT_FOUND`, `MISSING_SCOPE`, `RATE_LIMITED`… Empty when whatever
    /// answered was not the API.
    pub code: String,
    /// the HTTP status that goes with it
    pub status: u16,
    /// what was asked, for a log that has to be read six months later
    pub operation: String,
    /// what came beside the sentence: the scope, the field, the seconds
    pub detail: BTreeMap<String, Value>,
}

impl Refusal {
    pub(crate) fn named(operation: &str, code: &str, message: String) -> Self {
        Self {
            message,
            code: code.to_owned(),
            status: 0,
            operation: operation.to_owned(),
            detail: BTreeMap::new(),
        }
    }

    /// What a body says went wrong, or nothing if nothing did.
    pub(crate) fn of(operation: &str, body: &Value) -> Option<Self> {
        let first = body["errors"].get(0)?;
        let message = first["message"].as_str().unwrap_or_default().to_owned();
        let more = &first["extensions"];
        let mut refusal = Self::named(
            operation,
            more["code"].as_str().unwrap_or_default(),
            message,
        );
        if let Some(more) = more.as_object() {
            refusal.detail.extend(more.clone());
        }
        Some(refusal)
    }

    /// The same, with the status it stands for: the word's own, and the answer's
    /// when there is no word.
    pub(crate) fn under(mut self, http: u16) -> Self {
        self.status = match self.code.as_str() {
            "UNAUTHENTICATED" => 401,
            "MISSING_SCOPE" | "NOT_ALLOWED" => 403,
            "NOT_FOUND" => 404,
            "INVALID" | "BAD_QUERY" | "TOO_EXPENSIVE" => 400,
            "RATE_LIMITED" => 429,
            "INTERNAL" => 500,
            _ if http >= 400 => http,
            _ => 502,
        };
        if self.message.is_empty() {
            self.message = format!("The API answered with HTTP {http}.");
        }
        self
    }

    pub(crate) fn number(&self, name: &str) -> Option<i64> {
        self.detail.get(name)?.as_i64()
    }

    /// A named string out of the extra fields, where there is one.
    pub fn field(&self, name: &str) -> Option<&str> {
        self.detail.get(name)?.as_str()
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (", self.message)?;
        if self.code.is_empty() {
            write!(f, "{}", self.status)?;
        } else {
            f.write_str(&self.code)?;
        }
        write!(f, ", asking for {})", self.operation)
    }
}

/// What the caller's minute looks like, off the headers every answer carries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pace {
    pub limit: Option<i64>,
    pub remaining: Option<i64>,
    /// seconds until the window turns
    pub reset: Option<i64>,
    /// what the question cost
    pub cost: Option<i64>,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No token, one that has expired, or one whose application was switched off.
    #[error("{0}")]
    Unauthenticated(Refusal),

    /// The token is good and does not carry what this needs; [`Error::scope`] says
    /// what that is.
    ///
    /// **Refreshing will not help**: the new token carries the same permissions. Ask
    /// the person again, with the scope added.
    #[error("{0}")]
    MissingScope(Refusal),

    /// The person may not do this, or keeps what was asked for to themselves.
    #[error("{0}")]
    NotAllowed(Refusal),

    /// There is nothing there, or there is and it is not for whoever is asking.
    #[error("{0}")]
    NotFound(Refusal),

    /// The question is wrong or costs too much, or one of its values is wrong:
    /// `refusal.field("field")` says which, where it is one.
    #[error("{0}")]
    Invalid(Refusal),

    /// The minute is spent. `retry_after` is seconds.
    ///
    /// The client waits by itself, so this arrives only when the retries have run
    /// out or the wait is longer than [`Options::max_wait`](crate::Options::max_wait).
    #[error("{refusal}, retry in {retry_after}s")]
    RateLimited { refusal: Refusal, retry_after: u64 },

    /// Something broke on our side, or in front of it.
    #[error("{0}")]
    Server(Refusal),

    /// A status this client has no name for, which is a server that has grown one.
    #[error("{0}")]
    Unexpected(Refusal),

    /// Nothing answered: a socket, a timeout, a proxy.
    #[error("the API did not answer")]
    Unreachable(#[source] reqwest::Error),

    /// The answer arrived and was not the shape the schema says.
    ///
    /// Its own variant rather than folded into `Unreachable`, because the two mean
    /// opposite things about what to do next: a socket is worth retrying and a shape
    /// that does not parse never will be.
    #[error("the API answered something this client could not read")]
    Malformed(#[source] serde_json::Error),

    /// The door that hands out tokens refused.
    #[error("no token: {error}{}", .description.as_ref().map(|d| format!(" ({d})")).unwrap_or_default())]
    Oauth {
        /// as RFC 6749 names it: `invalid_grant`, `invalid_scope`, and the rest
        error: String,
        description: Option<String>,
    },
}

impl Error {
    /// What the API said, where it was the API that refused.
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Unauthenticated(r)
            | Self::MissingScope(r)
            | Self::NotAllowed(r)
            | Self::NotFound(r)
            | Self::Invalid(r)
            | Self::Server(r)
            | Self::Unexpected(r) => Some(r),
            Self::RateLimited { refusal, .. } => Some(refusal),
            Self::Unreachable(_) | Self::Malformed(_) | Self::Oauth { .. } => None,
        }
    }

    /// The word to switch on: `NOT_FOUND`, `MISSING_SCOPE`, `UNREACHABLE`…
    pub fn code(&self) -> &str {
        match self {
            Self::Unreachable(_) => "UNREACHABLE",
            Self::Malformed(_) => "MALFORMED",
            Self::Oauth { error, .. } => error,
            refused => refused.refusal().map_or("", |r| &r.code),
        }
    }

    /// The page on acyka.dev that explains this refusal.
    pub fn docs(&self) -> Option<&str> {
        self.refusal()?.field("docs")
    }

    /// The permission that was missing.
    pub fn scope(&self) -> Option<&str> {
        match self {
            Self::MissingScope(r) => r.field("scope"),
            _ => None,
        }
    }

    /// Whether asking again could plausibly answer differently.
    pub fn retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited { .. } | Self::Server(_) | Self::Unreachable(_)
        )
    }

    pub(crate) fn of(refusal: Refusal, retry_after: u64) -> Self {
        match refusal.status {
            400 | 422 => Self::Invalid(refusal),
            401 => Self::Unauthenticated(refusal),
            403 if refusal.code == "MISSING_SCOPE" => Self::MissingScope(refusal),
            403 => Self::NotAllowed(refusal),
            404 => Self::NotFound(refusal),
            429 => Self::RateLimited {
                refusal,
                retry_after,
            },
            500..=599 => Self::Server(refusal),
            _ => Self::Unexpected(refusal),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(http: u16, code: &str) -> Error {
        let body = serde_json::json!({ "errors": [{
            "message": "A sentence.",
            "extensions": { "code": code, "docs": "https://acyka.dev/x", "scope": "lists:write" }
        }] });
        Error::of(Refusal::of("genres", &body).expect("one").under(http), 0)
    }

    #[test]
    fn the_variant_is_the_words_and_not_the_statuses() {
        // over the wire a change that was refused is a 200
        assert!(matches!(said(200, "NOT_ALLOWED"), Error::NotAllowed(_)));
        assert!(matches!(said(200, "NOT_FOUND"), Error::NotFound(_)));
        assert!(matches!(said(400, "BAD_QUERY"), Error::Invalid(_)));
        assert!(matches!(said(400, "TOO_EXPENSIVE"), Error::Invalid(_)));
        assert!(matches!(said(200, "INTERNAL"), Error::Server(_)));

        let err = said(403, "MISSING_SCOPE");
        assert!(matches!(err, Error::MissingScope(_)));
        // The word alone would leave a caller unable to say *which* scope, which is
        // the one thing they need in order to ask for it.
        assert_eq!(err.scope(), Some("lists:write"));
        assert_eq!(err.docs(), Some("https://acyka.dev/x"));
        assert_eq!(
            err.to_string(),
            "A sentence. (MISSING_SCOPE, asking for genres)"
        );
        assert!(!err.retryable());
    }

    #[test]
    fn an_answer_with_no_word_goes_by_its_status() {
        let bare = |http| Error::of(Refusal::named("genres", "", String::new()).under(http), 0);
        let err = bare(503);
        assert!(matches!(&err, Error::Server(r) if r.status == 503));
        assert!(err.retryable());
        assert!(matches!(bare(200), Error::Server(_)));
        // A status nobody wrote a variant for is handed over rather than panicked
        // on: it means the server grew one, which is not the client's to refuse.
        assert!(matches!(bare(418), Error::Unexpected(r) if r.status == 418));
    }
}
