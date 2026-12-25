//! The half of the client a document cannot generate, against a real socket.
//!
//! wiremock rather than a mocked `reqwest`: what is being tested is what happens
//! to headers, statuses and a body on the way through, and a fake that stands in
//! for the HTTP layer is a fake that cannot get those wrong in the way a real one
//! can.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use acyka::auth::Auth;
use acyka::{Acyka, Error, Options, Tokens, UserToken, Variables};
use serde_json::{json, Value};
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A client pointed at a fake, with the retries a test wants.
async fn against(server: &MockServer, retries: u32) -> Acyka {
    Acyka::token("acya_test").options(Options {
        url: server.uri(),
        retries,
        max_wait: Duration::from_secs(5),
        ..Options::default()
    })
}

/// A server that says the same thing to everybody.
async fn saying(answer: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(answer))
        .mount(&server)
        .await;
    server
}

fn a_card(id: usize) -> Value {
    json!({
        "id": id.to_string(), "shikimoriId": 52991, "name": "Frieren",
        "url": "https://acyka.cc/anime/52991", "poster": null, "kind": "TV",
        "status": "RELEASED", "year": 2023, "episodes": 28,
        "adult": false, "originalName": null,
        "score": { "value": 9.1, "acyka": null, "votes": 0, "outside": 9.1 }
    })
}

fn catalog(rows: Vec<Value>, next: Option<usize>) -> Value {
    json!({ "data": { "catalog": { "nodes": rows, "next": next.map(|n| n.to_string()) } } })
}

/// What the API says when it will not, with the status it goes out under.
fn no(status: u16, code: &str, more: Value) -> ResponseTemplate {
    let mut extensions = more;
    extensions["code"] = json!(code);
    ResponseTemplate::new(status).set_body_json(
        json!({ "errors": [{ "message": "A sentence.", "extensions": extensions }] }),
    )
}

fn genres(list: &[&str]) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": { "genres": list } }))
}

fn body(request: &wiremock::Request) -> Value {
    serde_json::from_slice(&request.body).expect("json")
}

#[tokio::test]
async fn a_question_sends_the_token_and_parses_the_shape() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(header("authorization", "Bearer acya_test"))
        .and(header("accept", "application/json"))
        .and(body_partial_json(
            json!({ "variables": { "yearFrom": 2020, "genres": ["Drama"], "first": 0 } }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(catalog(vec![a_card(1)], None)))
        .expect(1)
        .mount(&server)
        .await;

    let acyka = against(&server, 0).await;
    let page = acyka
        .catalog()
        .year_from(2020)
        .genres(["Drama"])
        .first(0)
        .await
        .expect("a page");

    assert_eq!(page.next, None);
    assert_eq!(page.nodes[0].shikimori_id, 52991);
    // Null and zero are different answers, and a client must not collapse them.
    assert_eq!(page.nodes[0].poster, None);
    assert_eq!(page.nodes[0].score.acyka, None);

    // `first: 0` is an answer and is sent; `lang`, never given, is absent, and
    // the server uses its own default.
    let asked = &server.received_requests().await.expect("requests")[0];
    let variables = &body(asked)["variables"];
    assert_eq!(variables.as_object().expect("an object").len(), 3);
}

#[tokio::test]
async fn with_no_keys_it_goes_without_a_token_and_a_refusal_is_not_asked_about_twice() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(no(401, "UNAUTHENTICATED", json!({})))
        .mount(&server)
        .await;
    let acyka = Acyka::anonymous().options(Options {
        url: server.uri(),
        ..Options::default()
    });

    assert!(matches!(
        acyka.viewer().await,
        Err(Error::Unauthenticated(_))
    ));
    let asked = server.received_requests().await.expect("requests");
    assert_eq!(asked.len(), 1);
    assert!(!asked[0].headers.contains_key("authorization"));
}

#[tokio::test]
async fn a_none_that_means_something_is_sent() {
    let server = saying(json!({ "data": { "rate": null } })).await;
    let acyka = against(&server, 0).await;
    let _ = acyka.rate("a1", None).await;
    let _ = acyka.rate("a1", 9).await;
    let _ = acyka.set_status("a1", None).await;
    let _ = acyka.set_status("a1", "WATCHING").await;

    let asked = server.received_requests().await.expect("requests");
    let said: Vec<Value> = asked.iter().map(|r| body(r)["variables"].take()).collect();
    assert_eq!(
        said,
        [
            json!({ "animeId": "a1", "score": null }),
            json!({ "animeId": "a1", "score": 9 }),
            json!({ "animeId": "a1", "status": null }),
            json!({ "animeId": "a1", "status": "WATCHING" }),
        ]
    );
}

#[tokio::test]
async fn nothing_is_an_answer_only_where_it_may_be() {
    let server = saying(json!({ "data": { "viewer": { "anime": null } } })).await;
    let acyka = against(&server, 0).await;
    assert_eq!(acyka.viewer_entry("a1").await.expect("an answer"), None);
}

#[tokio::test]
async fn a_refusal_inside_an_answer_is_a_refusal() {
    let refused = |answer: Value| async move {
        let server = saying(answer).await;
        let acyka = against(&server, 0).await;
        acyka.create_post("hello").await.expect_err("refused")
    };
    // over the wire it is a 200: the question was fine, the change was not
    let why = |code: &str| {
        json!({ "data": { "createPost": null }, "errors": [{
            "message": "Because.", "path": ["createPost"],
            "extensions": { "code": code, "field": "text", "retryAfter": 12 }
        }] })
    };

    assert!(matches!(
        refused(why("UNAUTHENTICATED")).await,
        Error::Unauthenticated(_)
    ));
    assert!(matches!(
        refused(why("NOT_ALLOWED")).await,
        Error::NotAllowed(_)
    ));
    assert!(matches!(
        refused(why("NOT_FOUND")).await,
        Error::NotFound(_)
    ));
    match refused(why("INVALID")).await {
        Error::Invalid(refusal) => {
            assert_eq!(refusal.field("field"), Some("text"));
            assert_eq!(refusal.message, "Because.");
        }
        other => panic!("{other:?}"),
    }
    match refused(why("RATE_LIMITED")).await {
        Error::RateLimited { retry_after, .. } => assert_eq!(retry_after, 12),
        other => panic!("{other:?}"),
    }
    // Half of the answer is there, and handing it over as if it were all of it
    // would be a lie nobody can see.
    let half = json!({ "data": { "createPost": null }, "errors": [{ "message": "away" }] });
    assert!(matches!(refused(half).await, Error::Server(_)));
}

#[tokio::test]
async fn something_missing_and_something_hidden_are_told_apart() {
    let server = saying(json!({ "data": { "anime": null } })).await;
    let acyka = against(&server, 0).await;
    let err = acyka.anime_characters("a1").await.expect_err("refused");
    assert!(matches!(err, Error::NotFound(_)), "{err:?}");

    let server = saying(json!({ "data": { "anime": { "characters": null } } })).await;
    let acyka = against(&server, 0).await;
    match acyka.anime_characters("a1").await.expect_err("refused") {
        Error::NotAllowed(refusal) => {
            assert_eq!(refusal.field("field"), Some("anime.characters"));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_change_is_not_sent_twice_after_a_502() {
    // It may have been written, and nobody here can tell.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(no(502, "INTERNAL", json!({})))
        .expect(1)
        .mount(&server)
        .await;

    let acyka = against(&server, 3).await;
    let err = acyka.create_post("hello").await.expect_err("refused");
    assert!(matches!(err, Error::Server(_)));
}

#[tokio::test]
async fn a_question_of_your_own_comes_back_whole() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "count": 7 } })))
        .mount(&server)
        .await;
    let acyka = against(&server, 0).await;
    let data: Value = acyka
        .ask("{ count }", Variables::new())
        .await
        .expect("an answer");
    assert_eq!(data["count"], 7);
}

#[tokio::test]
async fn a_refusal_becomes_the_variant_that_says_what_to_do() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(no(403, "MISSING_SCOPE", json!({ "scope": "lists:read" })))
        .mount(&server)
        .await;

    let acyka = against(&server, 0).await;
    let err = acyka.viewer_lists().await.expect_err("refused");

    assert!(matches!(err, Error::MissingScope(_)));
    assert_eq!(err.code(), "MISSING_SCOPE");
    // The name alone would leave a caller unable to say *which* scope, which is
    // the one thing they need in order to ask for it.
    assert_eq!(err.scope(), Some("lists:read"));
    // and refreshing will not help, so it is not worth retrying
    assert!(!err.retryable());
}

#[tokio::test]
async fn an_answer_that_is_not_json_still_becomes_the_right_variant() {
    // A proxy's own 502 is html, and a parse error there would tell the caller
    // nothing about what happened.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>502</html>"))
        .mount(&server)
        .await;

    let acyka = against(&server, 0).await;
    let err = acyka.genres().await.expect_err("refused");
    assert!(matches!(err, Error::Server(ref r) if r.status == 502));
    assert!(err.retryable());
}

#[tokio::test]
async fn a_429_waits_as_long_as_retry_after_said_and_then_succeeds() {
    let server = MockServer::start().await;

    // wiremock has no scripted sequence, so the two answers are told apart by
    // how many have been served — which is also what proves the first was retried.
    let served = Arc::new(AtomicUsize::new(0));
    let count = served.clone();
    Mock::given(method("POST"))
        .respond_with(move |_: &wiremock::Request| {
            if count.fetch_add(1, Ordering::SeqCst) == 0 {
                no(429, "RATE_LIMITED", json!({}))
                    .insert_header("retry-after", "1")
                    .insert_header("x-ratelimit-remaining", "0")
            } else {
                genres(&["Drama"])
            }
        })
        .mount(&server)
        .await;

    let acyka = against(&server, 3).await;
    let started = Instant::now();
    let answer = acyka.genres().await.expect("a list");
    let took = started.elapsed();

    assert_eq!(answer, vec!["Drama".to_owned()]);
    assert_eq!(served.load(Ordering::SeqCst), 2);
    // The server's own number rather than a guess: too little and it is refused
    // again, too much and the client sleeps for nothing.
    assert!(took >= Duration::from_millis(900), "{took:?}");
    assert!(took < Duration::from_secs(3), "{took:?}");
}

#[tokio::test]
async fn a_wait_past_the_ceiling_is_raised_rather_than_slept_through() {
    // Sleeping a whole window inside one await looks exactly like a hang to
    // whoever is waiting on it.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(no(429, "RATE_LIMITED", json!({})).insert_header("retry-after", "60"))
        .expect(1)
        .mount(&server)
        .await;

    let acyka = against(&server, 3).await;
    let err = acyka.genres().await.expect_err("refused");
    match err {
        Error::RateLimited { retry_after, .. } => assert_eq!(retry_after, 60),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn the_pace_the_server_sets_is_readable_afterwards() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            genres(&[])
                .insert_header("x-ratelimit-limit", "60")
                .insert_header("x-ratelimit-remaining", "58")
                .insert_header("x-ratelimit-reset", "31")
                .insert_header("x-query-cost", "12"),
        )
        .mount(&server)
        .await;

    let acyka = against(&server, 0).await;
    acyka.genres().await.expect("a list");

    let pace = acyka.pace();
    assert_eq!(
        (pace.limit, pace.remaining, pace.reset, pace.cost),
        (Some(60), Some(58), Some(31), Some(12))
    );
}

/// An auth that hands out a new token each time it is forgotten.
#[derive(Debug)]
struct Renewing {
    n: AtomicUsize,
}

impl Auth for Renewing {
    fn fresh<'a>(
        &'a self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = acyka::Result<String>> + Send + 'a>>
    {
        Box::pin(async move { Ok(format!("acya_{}", self.n.load(Ordering::SeqCst))) })
    }

    fn forget(&self) {
        self.n.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn a_token_that_expired_mid_flight_is_refreshed_once_and_retried_once() {
    let server = MockServer::start().await;
    let served = Arc::new(AtomicUsize::new(0));
    let count = served.clone();
    Mock::given(method("POST"))
        .respond_with(move |_: &wiremock::Request| {
            if count.fetch_add(1, Ordering::SeqCst) == 0 {
                no(401, "UNAUTHENTICATED", json!({}))
            } else {
                genres(&[])
            }
        })
        .mount(&server)
        .await;

    let auth = Renewing {
        n: AtomicUsize::new(0),
    };
    let acyka = Acyka::with(auth).options(Options {
        url: server.uri(),
        retries: 0,
        ..Options::default()
    });

    acyka.genres().await.expect("a list");

    assert_eq!(served.load(Ordering::SeqCst), 2);
    let asked = server.received_requests().await.expect("requests");
    let tokens: Vec<_> = asked
        .iter()
        .map(|r| {
            r.headers
                .get("authorization")
                .expect("header")
                .to_str()
                .expect("ascii")
        })
        .collect();
    assert_eq!(tokens, vec!["Bearer acya_0", "Bearer acya_1"]);
}

#[tokio::test]
async fn and_a_second_401_is_raised_rather_than_refreshed_again() {
    // The credential is wrong rather than stale; refreshing produces the same
    // one and the loop would never end.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(no(401, "UNAUTHENTICATED", json!({})))
        .expect(2)
        .mount(&server)
        .await;

    let auth = Renewing {
        n: AtomicUsize::new(0),
    };
    let acyka = Acyka::with(auth).options(Options {
        url: server.uri(),
        retries: 0,
        ..Options::default()
    });

    let err = acyka.viewer().await.expect_err("refused");
    assert!(matches!(err, Error::Unauthenticated(_)));
}

/// A person's token runs out in the middle of a question, and they stay signed in:
/// what is thrown away is the token that was refused, and not the one that gets
/// another.
#[tokio::test]
async fn a_person_whose_token_was_refused_is_not_signed_out() {
    let server = MockServer::start().await;
    Mock::given(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "access_token": "acya_new", "refresh_token": "acyr_new", "expires_in": 3600 }),
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(header("authorization", "Bearer acya_old"))
        .respond_with(no(401, "UNAUTHENTICATED", json!({})))
        .mount(&server)
        .await;
    Mock::given(header("authorization", "Bearer acya_new"))
        .respond_with(genres(&["Drama"]))
        .mount(&server)
        .await;

    let tokens: Tokens = serde_json::from_value(
        json!({ "access_token": "acya_old", "refresh_token": "acyr_old", "expires_in": 3600 }),
    )
    .expect("tokens");
    let stored = Arc::new(std::sync::Mutex::new(None));
    let store = stored.clone();
    let auth = UserToken::new("acy_x", tokens)
        .endpoints(acyka::Endpoints {
            token: format!("{}/token", server.uri()),
            ..Default::default()
        })
        .keep(move |tokens| *store.lock().expect("lock") = tokens.refresh_token.clone());
    let acyka = Acyka::with(auth).options(Options {
        url: server.uri(),
        ..Options::default()
    });

    assert_eq!(acyka.genres().await.expect("a list"), ["Drama"]);
    assert_eq!(stored.lock().expect("lock").as_deref(), Some("acyr_new"));
}

#[tokio::test]
async fn paging_walks_every_row_and_stops_where_the_server_says() {
    use futures_util::TryStreamExt;

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(|request: &wiremock::Request| {
            let variables = body(request)["variables"].take();
            let first = variables["first"].as_u64().expect("first") as usize;
            let after = variables["after"].as_str().unwrap_or("0");
            let start: usize = after.parse().expect("a cursor");
            let rows = (start + 1..=20).take(first).map(a_card).collect();
            let end = start + first;
            ResponseTemplate::new(200).set_body_json(catalog(rows, (end < 20).then_some(end)))
        })
        .mount(&server)
        .await;

    let acyka = against(&server, 0).await;
    let mut rows = acyka.catalog().first(10).stream();

    let mut seen = Vec::new();
    while let Some(anime) = rows.try_next().await.expect("a row") {
        seen.push(anime.id);
    }

    let all: Vec<_> = (1..=20).map(|n: usize| n.to_string()).collect();
    assert_eq!(seen, all);
    // Two full pages and no third: a full last page is not a reason to ask again.
    assert_eq!(server.received_requests().await.expect("requests").len(), 2);
}
