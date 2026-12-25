//! The [Acyka](https://acyka.cc) API for Rust: the anime catalogue, public
//! profiles, and the lists and posts of whoever signed in to your application.
//!
//! ```no_run
//! use acyka::Acyka;
//!
//! # async fn run() -> acyka::Result<()> {
//! // your application by itself: the catalogue and public profiles
//! let acyka = Acyka::new("acy_…", "…");
//!
//! let anime = acyka.anime().shikimori_id(52991).await?;
//! println!("{}, {:?}", anime.name, anime.year);
//! # Ok(())
//! # }
//! ```
//!
//! What a question needs is an argument, what it can be given besides is a method,
//! and nothing is asked until it is awaited. A list has a `stream` as well, which
//! turns the pages by itself:
//!
//! ```no_run
//! # use acyka::Acyka;
//! use futures_util::TryStreamExt;
//!
//! # async fn run() -> acyka::Result<()> {
//! # let acyka = Acyka::new("acy_…", "…");
//! let mut dramas = acyka.catalog().genres(["Drama"]).min_score(8.0).stream();
//! while let Some(anime) = dramas.try_next().await? {
//!     println!("{}", anime.name);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! For a person who signed in, with a token that renews itself:
//!
//! ```no_run
//! # use acyka::{Acyka, Tokens, UserToken};
//! # fn save(_: &Tokens) {}
//! # async fn run(tokens: Tokens, anime_id: &str) -> acyka::Result<()> {
//! let theirs = Acyka::with(UserToken::new("acy_…", tokens).secret("…").keep(save));
//! theirs.set_status(anime_id, "WATCHING").await?;
//! theirs.rate(anime_id, 9).await?;
//! # Ok(())
//! # }
//! ```
//!
//! The methods are generated from the public schema and called what it calls them,
//! in Rust's own case. [`Acyka::ask`] sends a question of your own. The rest is
//! written by hand: the token that renews itself, the waiting the server asks for,
//! the walk through the pages, one [`Error`] variant to a refusal, and the check of a
//! webhook.
//!
//! Documentation: <https://acyka.dev>

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod auth;
pub mod core;
mod documents;
pub mod error;
pub mod models;
pub mod operations;
pub mod webhooks;

use std::sync::Arc;

pub use auth::{Anonymous, AppOnly, Auth, BearerToken, Endpoints, Tokens, UserToken};
pub use core::{Core, Options, Question, Variables};
pub use error::{Error, Pace, Refusal, Result};
pub use models::*;

/// The Acyka API, asked by somebody.
#[derive(Debug, Clone)]
pub struct Acyka {
    pub(crate) core: Core,
}

impl Acyka {
    /// Your application by itself, for a bot, a script, anything with no person in
    /// it.
    ///
    /// It can hold `catalog:read` and `people:read`; the rest is about somebody.
    pub fn new(client_id: impl Into<String>, client_secret: impl Into<String>) -> Self {
        Self::with(AppOnly::new(client_id, client_secret))
    }

    /// Nobody in particular: the catalogue and public profiles with no application
    /// and no token, 60 questions a minute from one address.
    pub fn anonymous() -> Self {
        Self::with(Anonymous)
    }

    /// A token you got some other way. When it runs out, it has run out.
    pub fn token(access_token: impl Into<String>) -> Self {
        Self::with(BearerToken::new(access_token))
    }

    /// Anything that holds a token: a [`UserToken`] for a person who signed in, an
    /// [`AppOnly`] with fewer permissions, or an [`Auth`] of your own.
    pub fn with(auth: impl Auth + 'static) -> Self {
        Self {
            core: Core::new(Arc::new(auth), Options::default()),
        }
    }

    /// The same client with its waiting and retrying set otherwise.
    pub fn options(self, options: Options) -> Self {
        Self {
            core: Core::new(self.core.auth(), options),
        }
    }

    /// A question of your own: any GraphQL the schema allows, answered with its
    /// whole `data`, read into whatever you ask for. An answer with an error in it is
    /// an `Err`, not half of an `Ok`.
    pub async fn ask<T: serde::de::DeserializeOwned>(
        &self,
        text: &str,
        variables: Variables,
    ) -> Result<T> {
        let question = Question {
            name: "ask",
            text,
            at: &[],
            maybe: false,
            // anything that mentions a mutation is taken for one, and not sent twice
            change: text.contains("mutation"),
        };
        self.core.ask(&question, variables).await
    }

    /// What the last answer said about this client's minute.
    pub fn pace(&self) -> Pace {
        self.core.pace()
    }
}
