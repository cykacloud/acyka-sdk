// Generated from the schema. Do not edit.

// Whom an anime is for.
//
// One of `G`, `PG`, `PG_13`, `R`, `R_PLUS`, `RX`.
//
// `G`: Everybody..
//
// `PG`: Children, with a parent..
//
// `PG_13`: 13 and older..
//
// `R`: 17 and older..
//
// `R_PLUS`: 17 and older, with nudity..
//
// `RX`: 18 and older..
global using AgeRating = string;

// Where an anime is in its run.
//
// One of `ANNOUNCED`, `ONGOING`, `RELEASED`.
global using AiringStatus = string;

// What kind of anime it is.
//
// One of `TV`, `MOVIE`, `OVA`, `ONA`, `SPECIAL`, `TV_SPECIAL`, `MUSIC`,
// `OTHER`.
global using AnimeKind = string;

// The order of the catalogue.
//
// One of `POPULAR`, `SCORE`, `NEWEST`, `TRENDING`.
//
// `POPULAR`: The most watched first..
//
// `SCORE`: The best scored first..
//
// `NEWEST`: The newest first..
//
// `TRENDING`: What people are watching now..
global using AnimeSort = string;

// What kind of file it is.
//
// One of `IMAGE`, `VIDEO`, `AUDIO`, `FILE`.
global using AttachmentKind = string;

// The language of a name or a text. What is missing in it comes in another.
//
// One of `EN`, `RU`, `UK`, `UZ`, `JA`.
global using Lang = string;

// The order of a list.
//
// One of `ARRANGED`, `NEWEST`, `OLDEST`, `SCORE`.
//
// `ARRANGED`: The way its owner arranged it..
//
// `NEWEST`: The latest added first..
//
// `OLDEST`: The first added first..
//
// `SCORE`: The best scored first..
global using ListSort = string;

// What an anime is under on somebody's list.
//
// One of `PLANNED`, `WATCHING`, `PAUSED`, `DONE`, `DROPPED`.
global using WatchStatus = string;
