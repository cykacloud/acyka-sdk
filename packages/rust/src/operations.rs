//! Generated from the schema. Do not edit.
//!
//! What each question can be given. They are started from [`Acyka`](crate::Acyka)
//! and asked by awaiting them.

use std::future::{Future, IntoFuture};
use std::pin::Pin;

use futures_util::TryStreamExt;

use crate::core::{give, offer, Core, Variables};
use crate::error::Result;
use crate::{documents, models};

/// A question on its way.
pub type Asked<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// One anime, by its `id` or by its number on Shikimori. Give one of the two.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Anime<'a> {
    core: &'a Core,
    id: Option<String>,
    shikimori_id: Option<i64>,
    lang: Option<models::Lang>,
}

impl<'a> Anime<'a> {
    /// The thing's `id`, as an answer gave it.
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Its number on Shikimori, and in its address on acyka.cc.
    pub fn shikimori_id(mut self, value: i64) -> Self {
        self.shikimori_id = Some(value);
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Anime<'a> {
    type Output = Result<models::Anime>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "id", &self.id)?;
            offer(&mut variables, "shikimoriId", &self.shikimori_id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::ANIME, variables).await
        })
    }
}

/// The catalogue, a page at a time. Every filter narrows; without any it is
/// everything, the most watched first.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Catalog<'a> {
    core: &'a Core,
    text: Option<String>,
    kinds: Option<Vec<models::AnimeKind>>,
    statuses: Option<Vec<models::AiringStatus>>,
    genres: Option<Vec<String>>,
    age_ratings: Option<Vec<models::AgeRating>>,
    min_score: Option<f64>,
    year_from: Option<i64>,
    year_to: Option<i64>,
    has_poster: Option<bool>,
    hide_donghua: Option<bool>,
    hide_cgi: Option<bool>,
    sort: Option<models::AnimeSort>,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> Catalog<'a> {
    /// In any of its names.
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Any of these.
    pub fn kinds(mut self, value: impl IntoIterator<Item = impl Into<models::AnimeKind>>) -> Self {
        self.kinds = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Any of these.
    pub fn statuses(mut self, value: impl IntoIterator<Item = impl Into<models::AiringStatus>>) -> Self {
        self.statuses = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// All of these, by the names `genres` gives.
    pub fn genres(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.genres = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Any of these.
    pub fn age_ratings(mut self, value: impl IntoIterator<Item = impl Into<models::AgeRating>>) -> Self {
        self.age_ratings = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Scored this or better.
    pub fn min_score(mut self, value: f64) -> Self {
        self.min_score = Some(value);
        self
    }

    /// From this year on.
    pub fn year_from(mut self, value: i64) -> Self {
        self.year_from = Some(value);
        self
    }

    /// Up to this year.
    pub fn year_to(mut self, value: i64) -> Self {
        self.year_to = Some(value);
        self
    }

    /// Only those with a poster.
    pub fn has_poster(mut self, value: bool) -> Self {
        self.has_poster = Some(value);
        self
    }

    /// Leave out Chinese animation.
    pub fn hide_donghua(mut self, value: bool) -> Self {
        self.hide_donghua = Some(value);
        self
    }

    /// Leave out 3D animation.
    pub fn hide_cgi(mut self, value: bool) -> Self {
        self.hide_cgi = Some(value);
        self
    }

    /// What comes first. `POPULAR` when left out.
    pub fn sort(mut self, value: impl Into<models::AnimeSort>) -> Self {
        self.sort = Some(value.into());
        self
    }

    /// How many, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::AnimeCard>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for Catalog<'a> {
    type Output = Result<models::Page<models::AnimeCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "text", &self.text)?;
            offer(&mut variables, "kinds", &self.kinds)?;
            offer(&mut variables, "statuses", &self.statuses)?;
            offer(&mut variables, "genres", &self.genres)?;
            offer(&mut variables, "ageRatings", &self.age_ratings)?;
            offer(&mut variables, "minScore", &self.min_score)?;
            offer(&mut variables, "yearFrom", &self.year_from)?;
            offer(&mut variables, "yearTo", &self.year_to)?;
            offer(&mut variables, "hasPoster", &self.has_poster)?;
            offer(&mut variables, "hideDonghua", &self.hide_donghua)?;
            offer(&mut variables, "hideCgi", &self.hide_cgi)?;
            offer(&mut variables, "sort", &self.sort)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::CATALOG, variables).await
        })
    }
}

/// How many anime `catalog` would go through with the same filters.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct AnimeCount<'a> {
    core: &'a Core,
    text: Option<String>,
    kinds: Option<Vec<models::AnimeKind>>,
    statuses: Option<Vec<models::AiringStatus>>,
    genres: Option<Vec<String>>,
    age_ratings: Option<Vec<models::AgeRating>>,
    min_score: Option<f64>,
    year_from: Option<i64>,
    year_to: Option<i64>,
    has_poster: Option<bool>,
    hide_donghua: Option<bool>,
    hide_cgi: Option<bool>,
}

impl<'a> AnimeCount<'a> {
    /// In any of its names.
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Any of these.
    pub fn kinds(mut self, value: impl IntoIterator<Item = impl Into<models::AnimeKind>>) -> Self {
        self.kinds = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Any of these.
    pub fn statuses(mut self, value: impl IntoIterator<Item = impl Into<models::AiringStatus>>) -> Self {
        self.statuses = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// All of these, by the names `genres` gives.
    pub fn genres(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.genres = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Any of these.
    pub fn age_ratings(mut self, value: impl IntoIterator<Item = impl Into<models::AgeRating>>) -> Self {
        self.age_ratings = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Scored this or better.
    pub fn min_score(mut self, value: f64) -> Self {
        self.min_score = Some(value);
        self
    }

    /// From this year on.
    pub fn year_from(mut self, value: i64) -> Self {
        self.year_from = Some(value);
        self
    }

    /// Up to this year.
    pub fn year_to(mut self, value: i64) -> Self {
        self.year_to = Some(value);
        self
    }

    /// Only those with a poster.
    pub fn has_poster(mut self, value: bool) -> Self {
        self.has_poster = Some(value);
        self
    }

    /// Leave out Chinese animation.
    pub fn hide_donghua(mut self, value: bool) -> Self {
        self.hide_donghua = Some(value);
        self
    }

    /// Leave out 3D animation.
    pub fn hide_cgi(mut self, value: bool) -> Self {
        self.hide_cgi = Some(value);
        self
    }
}

impl<'a> IntoFuture for AnimeCount<'a> {
    type Output = Result<i64>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "text", &self.text)?;
            offer(&mut variables, "kinds", &self.kinds)?;
            offer(&mut variables, "statuses", &self.statuses)?;
            offer(&mut variables, "genres", &self.genres)?;
            offer(&mut variables, "ageRatings", &self.age_ratings)?;
            offer(&mut variables, "minScore", &self.min_score)?;
            offer(&mut variables, "yearFrom", &self.year_from)?;
            offer(&mut variables, "yearTo", &self.year_to)?;
            offer(&mut variables, "hasPoster", &self.has_poster)?;
            offer(&mut variables, "hideDonghua", &self.hide_donghua)?;
            offer(&mut variables, "hideCgi", &self.hide_cgi)?;
            self.core.ask(&documents::ANIME_COUNT, variables).await
        })
    }
}

/// Something to watch, picked at random. A new one every time.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct RandomAnime<'a> {
    core: &'a Core,
    lang: Option<models::Lang>,
}

impl<'a> RandomAnime<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for RandomAnime<'a> {
    type Output = Result<models::Anime>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::RANDOM_ANIME, variables).await
        })
    }
}

/// Every genre the catalogue has, by the names `catalog` takes.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Genres<'a> {
    core: &'a Core,
    lang: Option<models::Lang>,
}

impl<'a> Genres<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Genres<'a> {
    type Output = Result<Vec<String>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::GENRES, variables).await
        })
    }
}

/// The episodes of the coming week, in the order they air.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Schedule<'a> {
    core: &'a Core,
    lang: Option<models::Lang>,
}

impl<'a> Schedule<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Schedule<'a> {
    type Output = Result<Vec<models::Airing>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::SCHEDULE, variables).await
        })
    }
}

/// One text, looked for among anime, characters and people at once. People with
/// an account are `searchUsers`.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Search<'a> {
    core: &'a Core,
    text: String,
    lang: Option<models::Lang>,
}

impl<'a> Search<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Search<'a> {
    type Output = Result<models::SearchResult>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "text", &self.text)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::SEARCH, variables).await
        })
    }
}

/// The characters of an anime, the main ones first, and who voiced them.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct AnimeCharacters<'a> {
    core: &'a Core,
    id: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> AnimeCharacters<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::CharacterCredit>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for AnimeCharacters<'a> {
    type Output = Result<models::Page<models::CharacterCredit>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::ANIME_CHARACTERS, variables).await
        })
    }
}

/// Who made an anime, and what each of them did.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct AnimeStaff<'a> {
    core: &'a Core,
    id: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> AnimeStaff<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::StaffCredit>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for AnimeStaff<'a> {
    type Output = Result<models::Page<models::StaffCredit>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::ANIME_STAFF, variables).await
        })
    }
}

/// The whole franchise by year, this anime included.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct AnimeFranchise<'a> {
    core: &'a Core,
    id: String,
    lang: Option<models::Lang>,
}

impl<'a> AnimeFranchise<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for AnimeFranchise<'a> {
    type Output = Result<Vec<models::FranchiseEntry>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::ANIME_FRANCHISE, variables).await
        })
    }
}

/// Up to twelve anime like this one, the closest first.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct SimilarAnime<'a> {
    core: &'a Core,
    id: String,
    lang: Option<models::Lang>,
}

impl<'a> SimilarAnime<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for SimilarAnime<'a> {
    type Output = Result<Vec<models::AnimeCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::SIMILAR_ANIME, variables).await
        })
    }
}

/// Frames from each episode. Episodes without any are left out.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct EpisodeFrames<'a> {
    core: &'a Core,
    id: String,
}

impl<'a> IntoFuture for EpisodeFrames<'a> {
    type Output = Result<Vec<models::EpisodeFrames>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            self.core.ask(&documents::EPISODE_FRAMES, variables).await
        })
    }
}

/// One character, and everybody who voiced them.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Character<'a> {
    core: &'a Core,
    id: String,
    lang: Option<models::Lang>,
}

impl<'a> Character<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Character<'a> {
    type Output = Result<models::Character>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::CHARACTER, variables).await
        })
    }
}

/// The anime a character is in, the most watched first.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct CharacterAnime<'a> {
    core: &'a Core,
    id: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> CharacterAnime<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Appearance>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for CharacterAnime<'a> {
    type Output = Result<models::Page<models::Appearance>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::CHARACTER_ANIME, variables).await
        })
    }
}

/// Somebody who made an anime or voiced a character.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Person<'a> {
    core: &'a Core,
    id: String,
    lang: Option<models::Lang>,
}

impl<'a> Person<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Person<'a> {
    type Output = Result<models::Person>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::PERSON, variables).await
        })
    }
}

/// The anime somebody worked on, the most watched first, and as what.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct PersonAnime<'a> {
    core: &'a Core,
    id: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> PersonAnime<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Appearance>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for PersonAnime<'a> {
    type Output = Result<models::Page<models::Appearance>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::PERSON_ANIME, variables).await
        })
    }
}

/// The characters somebody voiced, and in what.
///
/// Needs `catalog:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct PersonRoles<'a> {
    core: &'a Core,
    id: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> PersonRoles<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::VoicedRole>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for PersonRoles<'a> {
    type Output = Result<models::Page<models::VoicedRole>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::PERSON_ROLES, variables).await
        })
    }
}

/// The person who signed in to your application.
///
/// Needs `profile` or `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Viewer<'a> {
    core: &'a Core,
    lang: Option<models::Lang>,
}

impl<'a> Viewer<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Viewer<'a> {
    type Output = Result<models::User>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::VIEWER, variables).await
        })
    }
}

/// Where to write to them, and whether they have shown that the address is
/// theirs.
///
/// Needs `email`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerEmail<'a> {
    core: &'a Core,
}

impl<'a> IntoFuture for ViewerEmail<'a> {
    type Output = Result<models::ViewerEmail>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let variables = Variables::new();
            self.core.ask(&documents::VIEWER_EMAIL, variables).await
        })
    }
}

/// Every list they own or are a member of, the private ones too.
///
/// Needs `lists:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerLists<'a> {
    core: &'a Core,
}

impl<'a> IntoFuture for ViewerLists<'a> {
    type Output = Result<Vec<models::AnimeListCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let variables = Variables::new();
            self.core.ask(&documents::VIEWER_LISTS, variables).await
        })
    }
}

/// Other people's lists they keep saved, the latest saved first.
///
/// Needs `lists:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerSavedLists<'a> {
    core: &'a Core,
}

impl<'a> IntoFuture for ViewerSavedLists<'a> {
    type Output = Result<Vec<models::AnimeListCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let variables = Variables::new();
            self.core.ask(&documents::VIEWER_SAVED_LISTS, variables).await
        })
    }
}

/// The anime they keep, the latest change first: everything, or one status.
///
/// Needs `lists:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerAnime<'a> {
    core: &'a Core,
    status: Option<models::WatchStatus>,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> ViewerAnime<'a> {
    /// The status it is under.
    pub fn status(mut self, value: impl Into<models::WatchStatus>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Entry>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for ViewerAnime<'a> {
    type Output = Result<models::Page<models::Entry>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "status", &self.status)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::VIEWER_ANIME, variables).await
        })
    }
}

/// What they have about one anime: a status, an episode, a score. Nothing when
/// there is none of it.
///
/// Needs `lists:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerEntry<'a> {
    core: &'a Core,
    anime_id: String,
    lang: Option<models::Lang>,
}

impl<'a> ViewerEntry<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for ViewerEntry<'a> {
    type Output = Result<Option<models::Entry>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "animeId", &self.anime_id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::VIEWER_ENTRY, variables).await
        })
    }
}

/// What they wrote, the newest first.
///
/// Needs `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerPosts<'a> {
    core: &'a Core,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> ViewerPosts<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Post>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for ViewerPosts<'a> {
    type Output = Result<models::Page<models::Post>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::VIEWER_POSTS, variables).await
        })
    }
}

/// What the people they follow wrote, the newest first.
///
/// Needs `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerFeed<'a> {
    core: &'a Core,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> ViewerFeed<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Post>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for ViewerFeed<'a> {
    type Output = Result<models::Page<models::Post>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::VIEWER_FEED, variables).await
        })
    }
}

/// How they voted on a post: 1, -1, or 0.
///
/// Needs `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ViewerVote<'a> {
    core: &'a Core,
    post_id: String,
}

impl<'a> IntoFuture for ViewerVote<'a> {
    type Output = Result<i64>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "postId", &self.post_id)?;
            self.core.ask(&documents::VIEWER_VOTE, variables).await
        })
    }
}

/// Put an anime under a status, or take it out from under one with `null`. The
/// episode and the score stay.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct SetStatus<'a> {
    core: &'a Core,
    anime_id: String,
    status: Option<models::WatchStatus>,
    lang: Option<models::Lang>,
}

impl<'a> SetStatus<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for SetStatus<'a> {
    type Output = Result<models::Entry>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "animeId", &self.anime_id)?;
            give(&mut variables, "status", &self.status)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::SET_STATUS, variables).await
        })
    }
}

/// Say which episode the person has watched up to. The first episode of an
/// anime with no status, or a planned one, makes it `WATCHING`.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct SetProgress<'a> {
    core: &'a Core,
    anime_id: String,
    episode: i64,
    rewatching: Option<bool>,
    lang: Option<models::Lang>,
}

impl<'a> SetProgress<'a> {
    /// Whether they have seen it before.
    pub fn rewatching(mut self, value: bool) -> Self {
        self.rewatching = Some(value);
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for SetProgress<'a> {
    type Output = Result<models::Entry>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "animeId", &self.anime_id)?;
            give(&mut variables, "episode", &self.episode)?;
            offer(&mut variables, "rewatching", &self.rewatching)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::SET_PROGRESS, variables).await
        })
    }
}

/// Score an anime from 1 to 10, or take the score back with `null`.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Rate<'a> {
    core: &'a Core,
    anime_id: String,
    score: Option<i64>,
    lang: Option<models::Lang>,
}

impl<'a> Rate<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Rate<'a> {
    type Output = Result<models::Entry>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "animeId", &self.anime_id)?;
            give(&mut variables, "score", &self.score)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::RATE, variables).await
        })
    }
}

/// A list by its `code`, the last part of its address. One you may not see is
/// like one that does not exist.
///
/// Needs `lists:read` or `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct List<'a> {
    core: &'a Core,
    code: String,
}

impl<'a> IntoFuture for List<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "code", &self.code)?;
            self.core.ask(&documents::LIST, variables).await
        })
    }
}

/// What is in a list.
///
/// Needs `lists:read` or `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ListItems<'a> {
    core: &'a Core,
    code: String,
    sort: Option<models::ListSort>,
    text: Option<String>,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> ListItems<'a> {
    /// What comes first. `ARRANGED` when left out.
    pub fn sort(mut self, value: impl Into<models::ListSort>) -> Self {
        self.sort = Some(value.into());
        self
    }

    /// Only what has this in any of its names.
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::ListItem>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for ListItems<'a> {
    type Output = Result<models::Page<models::ListItem>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "code", &self.code)?;
            offer(&mut variables, "sort", &self.sort)?;
            offer(&mut variables, "text", &self.text)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::LIST_ITEMS, variables).await
        })
    }
}

/// What is said under a list, the newest first.
///
/// Needs `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct ListComments<'a> {
    core: &'a Core,
    code: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> ListComments<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Post>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for ListComments<'a> {
    type Output = Result<models::Page<models::Post>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "code", &self.code)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::LIST_COMMENTS, variables).await
        })
    }
}

/// Make a list. It is private until it is made public.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct CreateList<'a> {
    core: &'a Core,
    name: Option<String>,
    status: Option<models::WatchStatus>,
    color: Option<String>,
}

impl<'a> CreateList<'a> {
    /// Without one it is shown as its status.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// The status everything in it will have. Leave it out for a list of your own
    /// kind.
    pub fn status(mut self, value: impl Into<models::WatchStatus>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// `#RRGGBB`. Without one it gets the colour of its status.
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for CreateList<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "name", &self.name)?;
            offer(&mut variables, "status", &self.status)?;
            offer(&mut variables, "color", &self.color)?;
            self.core.ask(&documents::CREATE_LIST, variables).await
        })
    }
}

/// Change what a list is called, says and looks like, and who sees it. What is
/// left out stays.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct UpdateList<'a> {
    core: &'a Core,
    id: String,
    name: Option<String>,
    about: Option<String>,
    color: Option<String>,
    public: Option<bool>,
}

impl<'a> UpdateList<'a> {
    /// An empty text takes the name off.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// What it says about itself.
    pub fn about(mut self, value: impl Into<String>) -> Self {
        self.about = Some(value.into());
        self
    }

    /// `#RRGGBB`.
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    /// Whether everybody may see it.
    pub fn public(mut self, value: bool) -> Self {
        self.public = Some(value);
        self
    }
}

impl<'a> IntoFuture for UpdateList<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "name", &self.name)?;
            offer(&mut variables, "about", &self.about)?;
            offer(&mut variables, "color", &self.color)?;
            offer(&mut variables, "public", &self.public)?;
            self.core.ask(&documents::UPDATE_LIST, variables).await
        })
    }
}

/// Delete a list with everything in it. Answers with its `id`.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct DeleteList<'a> {
    core: &'a Core,
    id: String,
}

impl<'a> IntoFuture for DeleteList<'a> {
    type Output = Result<String>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            self.core.ask(&documents::DELETE_LIST, variables).await
        })
    }
}

/// Put an anime in a list. When it is there already, only the note changes. An
/// anime has one status, so putting it in a status list takes it out of the
/// others.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct AddToList<'a> {
    core: &'a Core,
    list_id: String,
    anime_id: String,
    note: Option<String>,
}

impl<'a> AddToList<'a> {
    /// A word about why it is there.
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for AddToList<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "listId", &self.list_id)?;
            give(&mut variables, "animeId", &self.anime_id)?;
            offer(&mut variables, "note", &self.note)?;
            self.core.ask(&documents::ADD_TO_LIST, variables).await
        })
    }
}

/// Take an anime out of a list. One that is not there is not an error.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct RemoveFromList<'a> {
    core: &'a Core,
    list_id: String,
    anime_id: String,
}

impl<'a> IntoFuture for RemoveFromList<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "listId", &self.list_id)?;
            give(&mut variables, "animeId", &self.anime_id)?;
            self.core.ask(&documents::REMOVE_FROM_LIST, variables).await
        })
    }
}

/// Keep somebody's list among the person's saved ones.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct SaveList<'a> {
    core: &'a Core,
    list_id: String,
}

impl<'a> IntoFuture for SaveList<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "listId", &self.list_id)?;
            self.core.ask(&documents::SAVE_LIST, variables).await
        })
    }
}

/// Take a list out of the saved ones. One that is not there is not an error.
///
/// Needs `lists:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct UnsaveList<'a> {
    core: &'a Core,
    list_id: String,
}

impl<'a> IntoFuture for UnsaveList<'a> {
    type Output = Result<models::AnimeList>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "listId", &self.list_id)?;
            self.core.ask(&documents::UNSAVE_LIST, variables).await
        })
    }
}

/// Say something under a list, or about one anime in it. The owner may have
/// closed it to answers.
///
/// Needs `social:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct CommentOnList<'a> {
    core: &'a Core,
    list_id: String,
    text: String,
    anime_id: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> CommentOnList<'a> {
    /// The anime's `id`, as an answer gave it.
    pub fn anime_id(mut self, value: impl Into<String>) -> Self {
        self.anime_id = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for CommentOnList<'a> {
    type Output = Result<models::Post>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "listId", &self.list_id)?;
            give(&mut variables, "text", &self.text)?;
            offer(&mut variables, "animeId", &self.anime_id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::COMMENT_ON_LIST, variables).await
        })
    }
}

/// Somebody's profile, by any name they go by.
///
/// Needs `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct User<'a> {
    core: &'a Core,
    nickname: String,
    lang: Option<models::Lang>,
}

impl<'a> User<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for User<'a> {
    type Output = Result<models::User>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "nickname", &self.nickname)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::USER, variables).await
        })
    }
}

/// People with an account whose name has this text in it.
///
/// Needs `catalog:read` and `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct SearchUsers<'a> {
    core: &'a Core,
    text: String,
    first: Option<i64>,
}

impl<'a> SearchUsers<'a> {
    /// How many on a page, up to 100. `4` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }
}

impl<'a> IntoFuture for SearchUsers<'a> {
    type Output = Result<Vec<models::UserCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "text", &self.text)?;
            offer(&mut variables, "first", &self.first)?;
            self.core.ask(&documents::SEARCH_USERS, variables).await
        })
    }
}

/// Somebody's lists in numbers. Nothing when they keep them to themselves.
///
/// Needs `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct UserStats<'a> {
    core: &'a Core,
    nickname: String,
}

impl<'a> IntoFuture for UserStats<'a> {
    type Output = Result<Option<models::ListStats>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "nickname", &self.nickname)?;
            self.core.ask(&documents::USER_STATS, variables).await
        })
    }
}

/// Somebody's lists that you may see, in the order they keep them.
///
/// Needs `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct UserLists<'a> {
    core: &'a Core,
    nickname: String,
    first: Option<i64>,
    after: Option<String>,
}

impl<'a> UserLists<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::AnimeListCard>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for UserLists<'a> {
    type Output = Result<models::Page<models::AnimeListCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "nickname", &self.nickname)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            self.core.ask(&documents::USER_LISTS, variables).await
        })
    }
}

/// Who follows somebody, the newest first. Refused when they hide it.
///
/// Needs `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct UserFollowers<'a> {
    core: &'a Core,
    nickname: String,
    first: Option<i64>,
    after: Option<String>,
}

impl<'a> UserFollowers<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::UserCard>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for UserFollowers<'a> {
    type Output = Result<models::Page<models::UserCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "nickname", &self.nickname)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            self.core.ask(&documents::USER_FOLLOWERS, variables).await
        })
    }
}

/// Whom somebody follows, the newest first. Refused when they hide it.
///
/// Needs `people:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct UserFollowing<'a> {
    core: &'a Core,
    nickname: String,
    first: Option<i64>,
    after: Option<String>,
}

impl<'a> UserFollowing<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::UserCard>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for UserFollowing<'a> {
    type Output = Result<models::Page<models::UserCard>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "nickname", &self.nickname)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            self.core.ask(&documents::USER_FOLLOWING, variables).await
        })
    }
}

/// What people wrote, the newest first: everybody, one person, or about one
/// anime. Give at most one of the two. Answers are in `replies`.
///
/// Needs `people:read` or `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Posts<'a> {
    core: &'a Core,
    author: Option<String>,
    anime_id: Option<String>,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> Posts<'a> {
    /// By any name they go by.
    pub fn author(mut self, value: impl Into<String>) -> Self {
        self.author = Some(value.into());
        self
    }

    /// The anime's `id`, as an answer gave it.
    pub fn anime_id(mut self, value: impl Into<String>) -> Self {
        self.anime_id = Some(value.into());
        self
    }

    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Post>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for Posts<'a> {
    type Output = Result<models::Page<models::Post>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            offer(&mut variables, "author", &self.author)?;
            offer(&mut variables, "animeId", &self.anime_id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::POSTS, variables).await
        })
    }
}

/// One post. One that is gone, or that you may not see, is like one that never
/// was.
///
/// Needs `people:read` or `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Post<'a> {
    core: &'a Core,
    id: String,
    lang: Option<models::Lang>,
}

impl<'a> Post<'a> {
    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for Post<'a> {
    type Output = Result<models::Post>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::POST, variables).await
        })
    }
}

/// The answers under a post, the newest first.
///
/// Needs `people:read` or `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Replies<'a> {
    core: &'a Core,
    post_id: String,
    first: Option<i64>,
    after: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> Replies<'a> {
    /// How many on a page, up to 100. `30` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// Where to go on from: the `next` of the page before.
    pub fn after(mut self, value: impl Into<String>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }

    /// Every row, a page at a time.
    pub fn stream(mut self) -> impl futures_core::Stream<Item = Result<models::Post>> + Unpin + 'a {
        self.first = self.first.or(Some(50));
        Box::pin(
            futures_util::stream::try_unfold(Some(self), |ask| async move {
                let Some(ask) = ask else {
                    return Ok(None);
                };
                let page = ask.clone().await?;
                let more = page.next.map(|at| ask.after(at));
                Ok(Some((page.nodes, more)))
            })
            .map_ok(|rows| futures_util::stream::iter(rows.into_iter().map(Ok)))
            .try_flatten(),
        )
    }
}

impl<'a> IntoFuture for Replies<'a> {
    type Output = Result<models::Page<models::Post>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "postId", &self.post_id)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "after", &self.after)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::REPLIES, variables).await
        })
    }
}

/// Posts that have this text in them, the newest first.
///
/// Needs `catalog:read` and `people:read` or `catalog:read` and `social:read`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct SearchPosts<'a> {
    core: &'a Core,
    text: String,
    first: Option<i64>,
    lang: Option<models::Lang>,
}

impl<'a> SearchPosts<'a> {
    /// How many on a page, up to 100. `3` when left out.
    pub fn first(mut self, value: i64) -> Self {
        self.first = Some(value);
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for SearchPosts<'a> {
    type Output = Result<Vec<models::Post>>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "text", &self.text)?;
            offer(&mut variables, "first", &self.first)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::SEARCH_POSTS, variables).await
        })
    }
}

/// Write a post: on the person's timeline, about an anime, or under another
/// post.
///
/// Needs `social:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct CreatePost<'a> {
    core: &'a Core,
    text: String,
    anime_id: Option<String>,
    episode: Option<i64>,
    reply_to: Option<String>,
    lang: Option<models::Lang>,
}

impl<'a> CreatePost<'a> {
    /// The anime it is about.
    pub fn anime_id(mut self, value: impl Into<String>) -> Self {
        self.anime_id = Some(value.into());
        self
    }

    /// The episode it is about.
    pub fn episode(mut self, value: i64) -> Self {
        self.episode = Some(value);
        self
    }

    /// The post it answers.
    pub fn reply_to(mut self, value: impl Into<String>) -> Self {
        self.reply_to = Some(value.into());
        self
    }

    /// The language of names and texts. `EN` when left out.
    pub fn lang(mut self, value: impl Into<models::Lang>) -> Self {
        self.lang = Some(value.into());
        self
    }
}

impl<'a> IntoFuture for CreatePost<'a> {
    type Output = Result<models::Post>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "text", &self.text)?;
            offer(&mut variables, "animeId", &self.anime_id)?;
            offer(&mut variables, "episode", &self.episode)?;
            offer(&mut variables, "replyTo", &self.reply_to)?;
            offer(&mut variables, "lang", &self.lang)?;
            self.core.ask(&documents::CREATE_POST, variables).await
        })
    }
}

/// Delete a post of the person's own. Answers with its `id`.
///
/// Needs `social:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct DeletePost<'a> {
    core: &'a Core,
    id: String,
}

impl<'a> IntoFuture for DeletePost<'a> {
    type Output = Result<String>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "id", &self.id)?;
            self.core.ask(&documents::DELETE_POST, variables).await
        })
    }
}

/// Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
/// vote.
///
/// Needs `social:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Vote<'a> {
    core: &'a Core,
    post_id: String,
    value: i64,
}

impl<'a> IntoFuture for Vote<'a> {
    type Output = Result<i64>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "postId", &self.post_id)?;
            give(&mut variables, "value", &self.value)?;
            self.core.ask(&documents::VOTE, variables).await
        })
    }
}

/// Follow somebody. Following them already is not an error.
///
/// Needs `social:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Follow<'a> {
    core: &'a Core,
    user_id: String,
}

impl<'a> IntoFuture for Follow<'a> {
    type Output = Result<models::UserCard>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "userId", &self.user_id)?;
            self.core.ask(&documents::FOLLOW, variables).await
        })
    }
}

/// Stop following somebody. Not following them is not an error.
///
/// Needs `social:write`.
#[derive(Debug, Clone)]
#[must_use = "nothing is asked until it is awaited"]
pub struct Unfollow<'a> {
    core: &'a Core,
    user_id: String,
}

impl<'a> IntoFuture for Unfollow<'a> {
    type Output = Result<models::UserCard>;
    type IntoFuture = Asked<'a, Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut variables = Variables::new();
            give(&mut variables, "userId", &self.user_id)?;
            self.core.ask(&documents::UNFOLLOW, variables).await
        })
    }
}

/// What can be asked, one method to a question.
impl crate::Acyka {
    /// One anime, by its `id` or by its number on Shikimori. Give one of the two.
    ///
    /// Needs `catalog:read`.
    pub fn anime(&self) -> Anime<'_> {
        Anime {
            core: &self.core,
            id: None,
            shikimori_id: None,
            lang: None,
        }
    }

    /// The catalogue, a page at a time. Every filter narrows; without any it is
    /// everything, the most watched first.
    ///
    /// Needs `catalog:read`.
    pub fn catalog(&self) -> Catalog<'_> {
        Catalog {
            core: &self.core,
            text: None,
            kinds: None,
            statuses: None,
            genres: None,
            age_ratings: None,
            min_score: None,
            year_from: None,
            year_to: None,
            has_poster: None,
            hide_donghua: None,
            hide_cgi: None,
            sort: None,
            first: None,
            after: None,
            lang: None,
        }
    }

    /// How many anime `catalog` would go through with the same filters.
    ///
    /// Needs `catalog:read`.
    pub fn anime_count(&self) -> AnimeCount<'_> {
        AnimeCount {
            core: &self.core,
            text: None,
            kinds: None,
            statuses: None,
            genres: None,
            age_ratings: None,
            min_score: None,
            year_from: None,
            year_to: None,
            has_poster: None,
            hide_donghua: None,
            hide_cgi: None,
        }
    }

    /// Something to watch, picked at random. A new one every time.
    ///
    /// Needs `catalog:read`.
    pub fn random_anime(&self) -> RandomAnime<'_> {
        RandomAnime {
            core: &self.core,
            lang: None,
        }
    }

    /// Every genre the catalogue has, by the names `catalog` takes.
    ///
    /// Needs `catalog:read`.
    pub fn genres(&self) -> Genres<'_> {
        Genres {
            core: &self.core,
            lang: None,
        }
    }

    /// The episodes of the coming week, in the order they air.
    ///
    /// Needs `catalog:read`.
    pub fn schedule(&self) -> Schedule<'_> {
        Schedule {
            core: &self.core,
            lang: None,
        }
    }

    /// One text, looked for among anime, characters and people at once. People with
    /// an account are `searchUsers`.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `catalog:read`.
    pub fn search(&self, text: impl Into<String>) -> Search<'_> {
        Search {
            core: &self.core,
            text: text.into(),
            lang: None,
        }
    }

    /// The characters of an anime, the main ones first, and who voiced them.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn anime_characters(&self, id: impl Into<String>) -> AnimeCharacters<'_> {
        AnimeCharacters {
            core: &self.core,
            id: id.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// Who made an anime, and what each of them did.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn anime_staff(&self, id: impl Into<String>) -> AnimeStaff<'_> {
        AnimeStaff {
            core: &self.core,
            id: id.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// The whole franchise by year, this anime included.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn anime_franchise(&self, id: impl Into<String>) -> AnimeFranchise<'_> {
        AnimeFranchise {
            core: &self.core,
            id: id.into(),
            lang: None,
        }
    }

    /// Up to twelve anime like this one, the closest first.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn similar_anime(&self, id: impl Into<String>) -> SimilarAnime<'_> {
        SimilarAnime {
            core: &self.core,
            id: id.into(),
            lang: None,
        }
    }

    /// Frames from each episode. Episodes without any are left out.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn episode_frames(&self, id: impl Into<String>) -> EpisodeFrames<'_> {
        EpisodeFrames {
            core: &self.core,
            id: id.into(),
        }
    }

    /// One character, and everybody who voiced them.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn character(&self, id: impl Into<String>) -> Character<'_> {
        Character {
            core: &self.core,
            id: id.into(),
            lang: None,
        }
    }

    /// The anime a character is in, the most watched first.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn character_anime(&self, id: impl Into<String>) -> CharacterAnime<'_> {
        CharacterAnime {
            core: &self.core,
            id: id.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// Somebody who made an anime or voiced a character.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn person(&self, id: impl Into<String>) -> Person<'_> {
        Person {
            core: &self.core,
            id: id.into(),
            lang: None,
        }
    }

    /// The anime somebody worked on, the most watched first, and as what.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn person_anime(&self, id: impl Into<String>) -> PersonAnime<'_> {
        PersonAnime {
            core: &self.core,
            id: id.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// The characters somebody voiced, and in what.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    pub fn person_roles(&self, id: impl Into<String>) -> PersonRoles<'_> {
        PersonRoles {
            core: &self.core,
            id: id.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// The person who signed in to your application.
    ///
    /// Needs `profile` or `social:read`.
    pub fn viewer(&self) -> Viewer<'_> {
        Viewer {
            core: &self.core,
            lang: None,
        }
    }

    /// Where to write to them, and whether they have shown that the address is
    /// theirs.
    ///
    /// Needs `email`.
    pub fn viewer_email(&self) -> ViewerEmail<'_> {
        ViewerEmail {
            core: &self.core,
        }
    }

    /// Every list they own or are a member of, the private ones too.
    ///
    /// Needs `lists:read`.
    pub fn viewer_lists(&self) -> ViewerLists<'_> {
        ViewerLists {
            core: &self.core,
        }
    }

    /// Other people's lists they keep saved, the latest saved first.
    ///
    /// Needs `lists:read`.
    pub fn viewer_saved_lists(&self) -> ViewerSavedLists<'_> {
        ViewerSavedLists {
            core: &self.core,
        }
    }

    /// The anime they keep, the latest change first: everything, or one status.
    ///
    /// Needs `lists:read`.
    pub fn viewer_anime(&self) -> ViewerAnime<'_> {
        ViewerAnime {
            core: &self.core,
            status: None,
            first: None,
            after: None,
            lang: None,
        }
    }

    /// What they have about one anime: a status, an episode, a score. Nothing when
    /// there is none of it.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// Needs `lists:read`.
    pub fn viewer_entry(&self, anime_id: impl Into<String>) -> ViewerEntry<'_> {
        ViewerEntry {
            core: &self.core,
            anime_id: anime_id.into(),
            lang: None,
        }
    }

    /// What they wrote, the newest first.
    ///
    /// Needs `social:read`.
    pub fn viewer_posts(&self) -> ViewerPosts<'_> {
        ViewerPosts {
            core: &self.core,
            first: None,
            after: None,
            lang: None,
        }
    }

    /// What the people they follow wrote, the newest first.
    ///
    /// Needs `social:read`.
    pub fn viewer_feed(&self) -> ViewerFeed<'_> {
        ViewerFeed {
            core: &self.core,
            first: None,
            after: None,
            lang: None,
        }
    }

    /// How they voted on a post: 1, -1, or 0.
    ///
    /// `post_id`: The post's `id`.
    ///
    /// Needs `social:read`.
    pub fn viewer_vote(&self, post_id: impl Into<String>) -> ViewerVote<'_> {
        ViewerVote {
            core: &self.core,
            post_id: post_id.into(),
        }
    }

    /// Put an anime under a status, or take it out from under one with `null`. The
    /// episode and the score stay.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// `status`: It has to be written, even when it is `null`.
    ///
    /// Needs `lists:write`.
    pub fn set_status<'s>(&self, anime_id: impl Into<String>, status: impl Into<Option<&'s str>>) -> SetStatus<'_> {
        SetStatus {
            core: &self.core,
            anime_id: anime_id.into(),
            status: status.into().map(str::to_owned),
            lang: None,
        }
    }

    /// Say which episode the person has watched up to. The first episode of an
    /// anime with no status, or a planned one, makes it `WATCHING`.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// `episode`: The last episode watched.
    ///
    /// Needs `lists:write`.
    pub fn set_progress(&self, anime_id: impl Into<String>, episode: i64) -> SetProgress<'_> {
        SetProgress {
            core: &self.core,
            anime_id: anime_id.into(),
            episode,
            rewatching: None,
            lang: None,
        }
    }

    /// Score an anime from 1 to 10, or take the score back with `null`.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// `score`: It has to be written, even when it is `null`.
    ///
    /// Needs `lists:write`.
    pub fn rate(&self, anime_id: impl Into<String>, score: impl Into<Option<i64>>) -> Rate<'_> {
        Rate {
            core: &self.core,
            anime_id: anime_id.into(),
            score: score.into(),
            lang: None,
        }
    }

    /// A list by its `code`, the last part of its address. One you may not see is
    /// like one that does not exist.
    ///
    /// `code`: The last part of the list's address.
    ///
    /// Needs `lists:read` or `people:read`.
    pub fn list(&self, code: impl Into<String>) -> List<'_> {
        List {
            core: &self.core,
            code: code.into(),
        }
    }

    /// What is in a list.
    ///
    /// `code`: The last part of the list's address.
    ///
    /// Needs `lists:read` or `people:read`.
    pub fn list_items(&self, code: impl Into<String>) -> ListItems<'_> {
        ListItems {
            core: &self.core,
            code: code.into(),
            sort: None,
            text: None,
            first: None,
            after: None,
            lang: None,
        }
    }

    /// What is said under a list, the newest first.
    ///
    /// `code`: The last part of the list's address.
    ///
    /// Needs `people:read`.
    pub fn list_comments(&self, code: impl Into<String>) -> ListComments<'_> {
        ListComments {
            core: &self.core,
            code: code.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// Make a list. It is private until it is made public.
    ///
    /// Needs `lists:write`.
    pub fn create_list(&self) -> CreateList<'_> {
        CreateList {
            core: &self.core,
            name: None,
            status: None,
            color: None,
        }
    }

    /// Change what a list is called, says and looks like, and who sees it. What is
    /// left out stays.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    pub fn update_list(&self, id: impl Into<String>) -> UpdateList<'_> {
        UpdateList {
            core: &self.core,
            id: id.into(),
            name: None,
            about: None,
            color: None,
            public: None,
        }
    }

    /// Delete a list with everything in it. Answers with its `id`.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    pub fn delete_list(&self, id: impl Into<String>) -> DeleteList<'_> {
        DeleteList {
            core: &self.core,
            id: id.into(),
        }
    }

    /// Put an anime in a list. When it is there already, only the note changes. An
    /// anime has one status, so putting it in a status list takes it out of the
    /// others.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    pub fn add_to_list(&self, list_id: impl Into<String>, anime_id: impl Into<String>) -> AddToList<'_> {
        AddToList {
            core: &self.core,
            list_id: list_id.into(),
            anime_id: anime_id.into(),
            note: None,
        }
    }

    /// Take an anime out of a list. One that is not there is not an error.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    pub fn remove_from_list(&self, list_id: impl Into<String>, anime_id: impl Into<String>) -> RemoveFromList<'_> {
        RemoveFromList {
            core: &self.core,
            list_id: list_id.into(),
            anime_id: anime_id.into(),
        }
    }

    /// Keep somebody's list among the person's saved ones.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// Needs `lists:write`.
    pub fn save_list(&self, list_id: impl Into<String>) -> SaveList<'_> {
        SaveList {
            core: &self.core,
            list_id: list_id.into(),
        }
    }

    /// Take a list out of the saved ones. One that is not there is not an error.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// Needs `lists:write`.
    pub fn unsave_list(&self, list_id: impl Into<String>) -> UnsaveList<'_> {
        UnsaveList {
            core: &self.core,
            list_id: list_id.into(),
        }
    }

    /// Say something under a list, or about one anime in it. The owner may have
    /// closed it to answers.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// `text`: What to say.
    ///
    /// Needs `social:write`.
    pub fn comment_on_list(&self, list_id: impl Into<String>, text: impl Into<String>) -> CommentOnList<'_> {
        CommentOnList {
            core: &self.core,
            list_id: list_id.into(),
            text: text.into(),
            anime_id: None,
            lang: None,
        }
    }

    /// Somebody's profile, by any name they go by.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    pub fn user(&self, nickname: impl Into<String>) -> User<'_> {
        User {
            core: &self.core,
            nickname: nickname.into(),
            lang: None,
        }
    }

    /// People with an account whose name has this text in it.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `catalog:read` and `people:read`.
    pub fn search_users(&self, text: impl Into<String>) -> SearchUsers<'_> {
        SearchUsers {
            core: &self.core,
            text: text.into(),
            first: None,
        }
    }

    /// Somebody's lists in numbers. Nothing when they keep them to themselves.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    pub fn user_stats(&self, nickname: impl Into<String>) -> UserStats<'_> {
        UserStats {
            core: &self.core,
            nickname: nickname.into(),
        }
    }

    /// Somebody's lists that you may see, in the order they keep them.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    pub fn user_lists(&self, nickname: impl Into<String>) -> UserLists<'_> {
        UserLists {
            core: &self.core,
            nickname: nickname.into(),
            first: None,
            after: None,
        }
    }

    /// Who follows somebody, the newest first. Refused when they hide it.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    pub fn user_followers(&self, nickname: impl Into<String>) -> UserFollowers<'_> {
        UserFollowers {
            core: &self.core,
            nickname: nickname.into(),
            first: None,
            after: None,
        }
    }

    /// Whom somebody follows, the newest first. Refused when they hide it.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    pub fn user_following(&self, nickname: impl Into<String>) -> UserFollowing<'_> {
        UserFollowing {
            core: &self.core,
            nickname: nickname.into(),
            first: None,
            after: None,
        }
    }

    /// What people wrote, the newest first: everybody, one person, or about one
    /// anime. Give at most one of the two. Answers are in `replies`.
    ///
    /// Needs `people:read` or `social:read`.
    pub fn posts(&self) -> Posts<'_> {
        Posts {
            core: &self.core,
            author: None,
            anime_id: None,
            first: None,
            after: None,
            lang: None,
        }
    }

    /// One post. One that is gone, or that you may not see, is like one that never
    /// was.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `people:read` or `social:read`.
    pub fn post(&self, id: impl Into<String>) -> Post<'_> {
        Post {
            core: &self.core,
            id: id.into(),
            lang: None,
        }
    }

    /// The answers under a post, the newest first.
    ///
    /// `post_id`: The post's `id`.
    ///
    /// Needs `people:read` or `social:read`.
    pub fn replies(&self, post_id: impl Into<String>) -> Replies<'_> {
        Replies {
            core: &self.core,
            post_id: post_id.into(),
            first: None,
            after: None,
            lang: None,
        }
    }

    /// Posts that have this text in them, the newest first.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `catalog:read` and `people:read` or `catalog:read` and `social:read`.
    pub fn search_posts(&self, text: impl Into<String>) -> SearchPosts<'_> {
        SearchPosts {
            core: &self.core,
            text: text.into(),
            first: None,
            lang: None,
        }
    }

    /// Write a post: on the person's timeline, about an anime, or under another
    /// post.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `social:write`.
    pub fn create_post(&self, text: impl Into<String>) -> CreatePost<'_> {
        CreatePost {
            core: &self.core,
            text: text.into(),
            anime_id: None,
            episode: None,
            reply_to: None,
            lang: None,
        }
    }

    /// Delete a post of the person's own. Answers with its `id`.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `social:write`.
    pub fn delete_post(&self, id: impl Into<String>) -> DeletePost<'_> {
        DeletePost {
            core: &self.core,
            id: id.into(),
        }
    }

    /// Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
    /// vote.
    ///
    /// `post_id`: The post's `id`.
    ///
    /// `value`: 1, -1 or 0.
    ///
    /// Needs `social:write`.
    pub fn vote(&self, post_id: impl Into<String>, value: i64) -> Vote<'_> {
        Vote {
            core: &self.core,
            post_id: post_id.into(),
            value,
        }
    }

    /// Follow somebody. Following them already is not an error.
    ///
    /// `user_id`: The person's `id`, not their nickname.
    ///
    /// Needs `social:write`.
    pub fn follow(&self, user_id: impl Into<String>) -> Follow<'_> {
        Follow {
            core: &self.core,
            user_id: user_id.into(),
        }
    }

    /// Stop following somebody. Not following them is not an error.
    ///
    /// `user_id`: The person's `id`, not their nickname.
    ///
    /// Needs `social:write`.
    pub fn unfollow(&self, user_id: impl Into<String>) -> Unfollow<'_> {
        Unfollow {
            core: &self.core,
            user_id: user_id.into(),
        }
    }
}
