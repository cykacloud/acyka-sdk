//! One question, and everything that happens around it.
//!
//! The generated builders are thin on purpose — they name a document and its
//! variables, and hand all of the interesting decisions here:
//!
//! - **waiting exactly as long as the server asked.** Every answer carries
//!   `X-RateLimit-Remaining` and `X-RateLimit-Reset`, and a 429 carries
//!   `Retry-After`. A client that reads them sleeps the right amount; one that
//!   guesses either hammers the door or sleeps for no reason.
//! - **retrying only what is safe to retry.** A 429, and for a read a 5xx or a
//!   socket that never answered. A change is not sent twice when nobody can say
//!   whether the first one happened: that is how a post gets written twice.
//! - **refreshing once on a 401.** An access token lives an hour, so a
//!   long-running process will meet one expiring mid-request.
//! - **taking the answer out of its wrapping.** A caller asked for an anime's
//!   characters, not for `data.anime.characters`.
//! - **turning a refusal into the right variant**, by the word it carries, or by
//!   the status when whatever answered was not the API.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::auth::Auth;
use crate::error::{Error, Pace, Refusal, Result};

pub const URL: &str = "https://public-api.acyka.dev/graphql";

/// What a question is asked with, by the names the graph knows.
pub type Variables = Map<String, Value>;

/// One of the documents this client sends, and how to read its answer.
#[derive(Debug, Clone, Copy)]
pub struct Question<'a> {
    /// the operation's name, for whoever reads a log of these
    pub name: &'a str,
    pub text: &'a str,
    /// the way down from `data` to the answer
    pub at: &'a [&'a str],
    /// no answer is an answer: a `null` is handed over rather than refused
    pub maybe: bool,
    /// it changes something, so it is not sent again unless it was turned away
    pub change: bool,
}

pub(crate) fn give<T: Serialize>(into: &mut Variables, name: &str, value: &T) -> Result<()> {
    let value = serde_json::to_value(value).map_err(Error::Malformed)?;
    into.insert(name.to_owned(), value);
    Ok(())
}

/// The same, for what may not have been given: left out, the server uses its
/// own default, and a null is refused.
pub(crate) fn offer<T: Serialize>(
    into: &mut Variables,
    name: &str,
    value: &Option<T>,
) -> Result<()> {
    value
        .as_ref()
        .map_or(Ok(()), |value| give(into, name, value))
}

#[derive(Debug, Clone)]
pub struct Options {
    /// where to ask; nobody but us needs to change this
    pub url: String,
    pub timeout: Duration,
    /// how many times a retryable answer is retried; 0 turns it off entirely
    pub retries: u32,
    /// The longest this will ever sleep on a 429 before giving up.
    ///
    /// Without a ceiling, a client that has spent its minute and asked for a
    /// hundred pages sleeps the whole window inside one `await` — which looks
    /// exactly like a hang to whoever is waiting on it.
    pub max_wait: Duration,
    pub user_agent: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            url: URL.to_owned(),
            timeout: Duration::from_secs(30),
            retries: 3,
            max_wait: Duration::from_secs(65),
            user_agent: concat!("acyka-rs/", env!("CARGO_PKG_VERSION")).to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Core {
    http: reqwest::Client,
    auth: Arc<dyn Auth>,
    options: Options,
    /// What the last answer said about the caller's minute.
    ///
    /// Kept here rather than returned beside every answer, because it is a fact
    /// about the client and not about the call: a caller watching its own budget
    /// wants to ask, and forty methods each returning a tuple would make every one
    /// of them worse to read.
    last: Arc<Mutex<Pace>>,
}

fn number(headers: &reqwest::header::HeaderMap, name: &str) -> Option<i64> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

impl Core {
    /// # Panics
    ///
    /// When there is no TLS to be had, like `reqwest::Client::new` does.
    pub fn new(auth: Arc<dyn Auth>, options: Options) -> Self {
        let http = reqwest::Client::builder()
            .timeout(options.timeout)
            .build()
            .expect("a TLS backend");
        Self {
            http,
            auth,
            options,
            last: Arc::new(Mutex::new(Pace::default())),
        }
    }

    pub(crate) fn auth(&self) -> Arc<dyn Auth> {
        self.auth.clone()
    }

    /// What the caller's last answer said about their minute.
    pub fn pace(&self) -> Pace {
        *self.last.lock().expect("pace")
    }

    /// A question, and its answer parsed.
    pub async fn ask<T: DeserializeOwned>(
        &self,
        question: &Question<'_>,
        variables: Variables,
    ) -> Result<T> {
        let answer = unwrap(question, self.data(question, &variables).await?)?;
        serde_json::from_value(answer).map_err(Error::Malformed)
    }

    async fn once(&self, body: &Value) -> Result<reqwest::Response> {
        let token = self.auth.fresh().await?;
        let mut request = self.http.post(&self.options.url);
        if !token.is_empty() {
            request = request.bearer_auth(token);
        }
        request
            .header(reqwest::header::ACCEPT, "application/json")
            .header(reqwest::header::USER_AGENT, &self.options.user_agent)
            .json(body)
            .send()
            .await
            .map_err(Error::Unreachable)
    }

    /// The `data` of an answer with nothing wrong in it.
    async fn data(&self, question: &Question<'_>, variables: &Variables) -> Result<Value> {
        let body = serde_json::json!({ "query": question.text, "variables": variables });
        // a change that may have happened already may not happen twice
        let again = !question.change;
        let mut refreshed = false;
        let mut attempt = 0u32;

        loop {
            let response = match self.once(&body).await {
                Ok(response) => response,
                // Nothing answered. Worth one more go for the same reason a 5xx
                // is — a dropped socket during a deploy is a gap, not a refusal.
                Err(Error::Unreachable(_)) if again && attempt < self.options.retries => {
                    tokio::time::sleep(backoff(attempt)).await;
                    attempt += 1;
                    continue;
                }
                Err(err) => return Err(err),
            };

            let over_the_wire = response.status();
            let pace = Pace {
                limit: number(response.headers(), "x-ratelimit-limit"),
                remaining: number(response.headers(), "x-ratelimit-remaining"),
                reset: number(response.headers(), "x-ratelimit-reset"),
                cost: number(response.headers(), "x-query-cost"),
            };
            *self.last.lock().expect("pace") = pace;
            let asked = number(response.headers(), "retry-after");

            // A proxy's own 502 is html, and a parse error there would tell the
            // caller nothing about what happened.
            let said = response.text().await.unwrap_or_default();
            let mut answered: Value = serde_json::from_str(&said).unwrap_or_default();
            let wrong = Refusal::of(question.name, &answered);
            if over_the_wire.is_success() && wrong.is_none() && answered.is_object() {
                return Ok(answered["data"].take());
            }

            let refusal = wrong
                .unwrap_or_else(|| Refusal::named(question.name, "", String::new()))
                .under(over_the_wire.as_u16());
            let status = refusal.status;

            if status == 401 && !refreshed {
                refreshed = true;
                self.auth.forget();
                // A second 401 after this is the server saying the credential is
                // wrong rather than stale, and refreshing again would produce
                // the same one.
                if self.auth.fresh().await.is_ok_and(|token| !token.is_empty()) {
                    continue;
                }
                return Err(Error::Unauthenticated(refusal));
            }

            let asked = asked
                .or_else(|| refusal.number("retryAfter"))
                .or(pace.reset)
                .unwrap_or(0)
                .max(0) as u64;
            if (status == 429 || (again && status >= 500)) && attempt < self.options.retries {
                let wait = if status == 429 {
                    // The server's own number rather than a guess: too little
                    // and it is refused again, too much and the client sleeps
                    // for nothing.
                    Duration::from_secs(asked.max(1))
                } else {
                    backoff(attempt)
                };
                if wait <= self.options.max_wait {
                    tokio::time::sleep(wait).await;
                    attempt += 1;
                    continue;
                }
            }

            return Err(Error::of(refusal, asked));
        }
    }
}

/// The answer, out of the wrapping it came in.
fn unwrap(question: &Question<'_>, data: Value) -> Result<Value> {
    let mut here = data;
    for (depth, step) in question.at.iter().enumerate() {
        here = here.get_mut(step).map(Value::take).unwrap_or_default();
        if !here.is_null() {
            continue;
        }
        if question.maybe {
            return Ok(Value::Null);
        }
        if depth == 0 {
            let said = "There is nothing by that name, or it is not for you to see.";
            let refusal = Refusal::named(question.name, "NOT_FOUND", said.to_owned());
            return Err(Error::of(refusal.under(200), 0));
        }
        // further in: something that is there and is not shown to whoever is asking
        let said = "They keep this to themselves.";
        let mut refusal = Refusal::named(question.name, "NOT_ALLOWED", said.to_owned());
        let field = question.at[..=depth].join(".");
        refusal.detail.insert("field".into(), field.into());
        return Err(Error::of(refusal.under(200), 0));
    }
    Ok(here)
}

fn backoff(attempt: u32) -> Duration {
    Duration::from_millis((250u64 << attempt.min(4)).min(4000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backoff_climbs_and_then_holds() {
        let waits: Vec<u128> = (0..8).map(|n| backoff(n).as_millis()).collect();
        assert_eq!(waits[0], 250);
        for pair in waits.windows(2) {
            assert!(pair[1] >= pair[0], "the wait got shorter: {pair:?}");
        }
        assert_eq!(*waits.last().expect("some"), 4000);
    }
}
