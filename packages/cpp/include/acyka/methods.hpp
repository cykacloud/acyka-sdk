// Generated from the schema. Do not edit.
#pragma once

#include <cstdint>
#include <functional>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include <nlohmann/json.hpp>

#include "acyka/core.hpp"
#include "acyka/documents.hpp"
#include "acyka/models.hpp"

namespace acyka {

/// What `anime` can be given.
struct AnimeOptions {
    /// The thing's `id`, as an answer gave it.
    std::optional<std::string> id{};
    /// Its number on Shikimori, and in its address on acyka.cc.
    std::optional<std::int64_t> shikimori_id{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `catalog` can be given.
struct CatalogOptions {
    /// In any of its names.
    std::optional<std::string> text{};
    /// Any of these.
    std::optional<std::vector<AnimeKind>> kinds{};
    /// Any of these.
    std::optional<std::vector<AiringStatus>> statuses{};
    /// All of these, by the names `genres` gives.
    std::optional<std::vector<std::string>> genres{};
    /// Any of these.
    std::optional<std::vector<AgeRating>> age_ratings{};
    /// Scored this or better.
    std::optional<double> min_score{};
    /// From this year on.
    std::optional<std::int64_t> year_from{};
    /// Up to this year.
    std::optional<std::int64_t> year_to{};
    /// Only those with a poster.
    std::optional<bool> has_poster{};
    /// Leave out Chinese animation.
    std::optional<bool> hide_donghua{};
    /// Leave out 3D animation.
    std::optional<bool> hide_cgi{};
    /// What comes first. `POPULAR` when left out.
    std::optional<AnimeSort> sort{};
    /// How many, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `anime_count` can be given.
struct AnimeCountOptions {
    /// In any of its names.
    std::optional<std::string> text{};
    /// Any of these.
    std::optional<std::vector<AnimeKind>> kinds{};
    /// Any of these.
    std::optional<std::vector<AiringStatus>> statuses{};
    /// All of these, by the names `genres` gives.
    std::optional<std::vector<std::string>> genres{};
    /// Any of these.
    std::optional<std::vector<AgeRating>> age_ratings{};
    /// Scored this or better.
    std::optional<double> min_score{};
    /// From this year on.
    std::optional<std::int64_t> year_from{};
    /// Up to this year.
    std::optional<std::int64_t> year_to{};
    /// Only those with a poster.
    std::optional<bool> has_poster{};
    /// Leave out Chinese animation.
    std::optional<bool> hide_donghua{};
    /// Leave out 3D animation.
    std::optional<bool> hide_cgi{};
};

/// What `random_anime` can be given.
struct RandomAnimeOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `genres` can be given.
struct GenresOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `schedule` can be given.
struct ScheduleOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `search` can be given.
struct SearchOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `anime_characters` can be given.
struct AnimeCharactersOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `anime_staff` can be given.
struct AnimeStaffOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `anime_franchise` can be given.
struct AnimeFranchiseOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `similar_anime` can be given.
struct SimilarAnimeOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `character` can be given.
struct CharacterOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `character_anime` can be given.
struct CharacterAnimeOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `person` can be given.
struct PersonOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `person_anime` can be given.
struct PersonAnimeOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `person_roles` can be given.
struct PersonRolesOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `viewer` can be given.
struct ViewerOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `viewer_anime` can be given.
struct ViewerAnimeOptions {
    /// The status it is under.
    std::optional<WatchStatus> status{};
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `viewer_entry` can be given.
struct ViewerEntryOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `viewer_posts` can be given.
struct ViewerPostsOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `viewer_feed` can be given.
struct ViewerFeedOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `set_status` can be given.
struct SetStatusOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `set_progress` can be given.
struct SetProgressOptions {
    /// Whether they have seen it before.
    std::optional<bool> rewatching{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `rate` can be given.
struct RateOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `list_items` can be given.
struct ListItemsOptions {
    /// What comes first. `ARRANGED` when left out.
    std::optional<ListSort> sort{};
    /// Only what has this in any of its names.
    std::optional<std::string> text{};
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `list_comments` can be given.
struct ListCommentsOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `create_list` can be given.
struct CreateListOptions {
    /// Without one it is shown as its status.
    std::optional<std::string> name{};
    /// The status everything in it will have. Leave it out for a list of your own
    /// kind.
    std::optional<WatchStatus> status{};
    /// `#RRGGBB`. Without one it gets the colour of its status.
    std::optional<std::string> color{};
};

/// What `update_list` can be given.
struct UpdateListOptions {
    /// An empty text takes the name off.
    std::optional<std::string> name{};
    /// What it says about itself.
    std::optional<std::string> about{};
    /// `#RRGGBB`.
    std::optional<std::string> color{};
    /// Whether everybody may see it.
    std::optional<bool> public_{};
};

/// What `add_to_list` can be given.
struct AddToListOptions {
    /// A word about why it is there.
    std::optional<std::string> note{};
};

/// What `comment_on_list` can be given.
struct CommentOnListOptions {
    /// The anime's `id`, as an answer gave it.
    std::optional<std::string> anime_id{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `user` can be given.
struct UserOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `search_users` can be given.
struct SearchUsersOptions {
    /// How many on a page, up to 100. `4` when left out.
    std::optional<std::int64_t> first{};
};

/// What `user_lists` can be given.
struct UserListsOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
};

/// What `user_followers` can be given.
struct UserFollowersOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
};

/// What `user_following` can be given.
struct UserFollowingOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
};

/// What `posts` can be given.
struct PostsOptions {
    /// By any name they go by.
    std::optional<std::string> author{};
    /// The anime's `id`, as an answer gave it.
    std::optional<std::string> anime_id{};
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `post` can be given.
struct PostOptions {
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `replies` can be given.
struct RepliesOptions {
    /// How many on a page, up to 100. `30` when left out.
    std::optional<std::int64_t> first{};
    /// Where to go on from: the `next` of the page before.
    std::optional<std::string> after{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `search_posts` can be given.
struct SearchPostsOptions {
    /// How many on a page, up to 100. `3` when left out.
    std::optional<std::int64_t> first{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What `create_post` can be given.
struct CreatePostOptions {
    /// The anime it is about.
    std::optional<std::string> anime_id{};
    /// The episode it is about.
    std::optional<std::int64_t> episode{};
    /// The post it answers.
    std::optional<std::string> reply_to{};
    /// The language of names and texts. `EN` when left out.
    std::optional<Lang> lang{};
};

/// What can be asked, one method to a question.
class methods {
 public:
    explicit methods(std::shared_ptr<core> transport) : core_(std::move(transport)) {}

    /// One anime, by its `id` or by its number on Shikimori. Give one of the two.
    ///
    /// Needs `catalog:read`.
    Anime anime(const AnimeOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", more.id);
        detail::give(variables, "shikimoriId", more.shikimori_id);
        detail::give(variables, "lang", more.lang);
        return core_->read<Anime>(documents::anime, variables);
    }

    /// The catalogue, a page at a time. Every filter narrows; without any it is
    /// everything, the most watched first.
    ///
    /// Needs `catalog:read`.
    page<AnimeCard> catalog(const CatalogOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "text", more.text);
        detail::give(variables, "kinds", more.kinds);
        detail::give(variables, "statuses", more.statuses);
        detail::give(variables, "genres", more.genres);
        detail::give(variables, "ageRatings", more.age_ratings);
        detail::give(variables, "minScore", more.min_score);
        detail::give(variables, "yearFrom", more.year_from);
        detail::give(variables, "yearTo", more.year_to);
        detail::give(variables, "hasPoster", more.has_poster);
        detail::give(variables, "hideDonghua", more.hide_donghua);
        detail::give(variables, "hideCgi", more.hide_cgi);
        detail::give(variables, "sort", more.sort);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<AnimeCard>>(documents::catalog, variables);
    }

    /// Every row of `catalog`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<AnimeCard> catalog_all(
        CatalogOptions more = {},
        const std::function<bool(const page<AnimeCard>&)>& on_page = {}) const {
        std::vector<AnimeCard> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = catalog(more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// How many anime `catalog` would go through with the same filters.
    ///
    /// Needs `catalog:read`.
    std::int64_t anime_count(const AnimeCountOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "text", more.text);
        detail::give(variables, "kinds", more.kinds);
        detail::give(variables, "statuses", more.statuses);
        detail::give(variables, "genres", more.genres);
        detail::give(variables, "ageRatings", more.age_ratings);
        detail::give(variables, "minScore", more.min_score);
        detail::give(variables, "yearFrom", more.year_from);
        detail::give(variables, "yearTo", more.year_to);
        detail::give(variables, "hasPoster", more.has_poster);
        detail::give(variables, "hideDonghua", more.hide_donghua);
        detail::give(variables, "hideCgi", more.hide_cgi);
        return core_->read<std::int64_t>(documents::anime_count, variables);
    }

    /// Something to watch, picked at random. A new one every time.
    ///
    /// Needs `catalog:read`.
    Anime random_anime(const RandomAnimeOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "lang", more.lang);
        return core_->read<Anime>(documents::random_anime, variables);
    }

    /// Every genre the catalogue has, by the names `catalog` takes.
    ///
    /// Needs `catalog:read`.
    std::vector<std::string> genres(const GenresOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "lang", more.lang);
        return core_->read<std::vector<std::string>>(documents::genres, variables);
    }

    /// The episodes of the coming week, in the order they air.
    ///
    /// Needs `catalog:read`.
    std::vector<Airing> schedule(const ScheduleOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "lang", more.lang);
        return core_->read<std::vector<Airing>>(documents::schedule, variables);
    }

    /// One text, looked for among anime, characters and people at once. People with
    /// an account are `searchUsers`.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `catalog:read`.
    SearchResult search(const std::string& text, const SearchOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "text", text);
        detail::give(variables, "lang", more.lang);
        return core_->read<SearchResult>(documents::search, variables);
    }

    /// The characters of an anime, the main ones first, and who voiced them.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    page<CharacterCredit> anime_characters(
        const std::string& id,
        const AnimeCharactersOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<CharacterCredit>>(documents::anime_characters, variables);
    }

    /// Every row of `anime_characters`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<CharacterCredit> anime_characters_all(
        const std::string& id,
        AnimeCharactersOptions more = {},
        const std::function<bool(const page<CharacterCredit>&)>& on_page = {}) const {
        std::vector<CharacterCredit> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = anime_characters(id, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// Who made an anime, and what each of them did.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    page<StaffCredit> anime_staff(const std::string& id, const AnimeStaffOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<StaffCredit>>(documents::anime_staff, variables);
    }

    /// Every row of `anime_staff`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<StaffCredit> anime_staff_all(
        const std::string& id,
        AnimeStaffOptions more = {},
        const std::function<bool(const page<StaffCredit>&)>& on_page = {}) const {
        std::vector<StaffCredit> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = anime_staff(id, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// The whole franchise by year, this anime included.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    std::vector<FranchiseEntry> anime_franchise(
        const std::string& id,
        const AnimeFranchiseOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "lang", more.lang);
        return core_->read<std::vector<FranchiseEntry>>(documents::anime_franchise, variables);
    }

    /// Up to twelve anime like this one, the closest first.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    std::vector<AnimeCard> similar_anime(
        const std::string& id,
        const SimilarAnimeOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "lang", more.lang);
        return core_->read<std::vector<AnimeCard>>(documents::similar_anime, variables);
    }

    /// Frames from each episode. Episodes without any are left out.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    std::vector<EpisodeFrames> episode_frames(const std::string& id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        return core_->read<std::vector<EpisodeFrames>>(documents::episode_frames, variables);
    }

    /// One character, and everybody who voiced them.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    Character character(const std::string& id, const CharacterOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "lang", more.lang);
        return core_->read<Character>(documents::character, variables);
    }

    /// The anime a character is in, the most watched first.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    page<Appearance> character_anime(
        const std::string& id,
        const CharacterAnimeOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Appearance>>(documents::character_anime, variables);
    }

    /// Every row of `character_anime`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Appearance> character_anime_all(
        const std::string& id,
        CharacterAnimeOptions more = {},
        const std::function<bool(const page<Appearance>&)>& on_page = {}) const {
        std::vector<Appearance> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = character_anime(id, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// Somebody who made an anime or voiced a character.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    Person person(const std::string& id, const PersonOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "lang", more.lang);
        return core_->read<Person>(documents::person, variables);
    }

    /// The anime somebody worked on, the most watched first, and as what.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    page<Appearance> person_anime(
        const std::string& id,
        const PersonAnimeOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Appearance>>(documents::person_anime, variables);
    }

    /// Every row of `person_anime`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Appearance> person_anime_all(
        const std::string& id,
        PersonAnimeOptions more = {},
        const std::function<bool(const page<Appearance>&)>& on_page = {}) const {
        std::vector<Appearance> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = person_anime(id, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// The characters somebody voiced, and in what.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `catalog:read`.
    page<VoicedRole> person_roles(
        const std::string& id,
        const PersonRolesOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<VoicedRole>>(documents::person_roles, variables);
    }

    /// Every row of `person_roles`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<VoicedRole> person_roles_all(
        const std::string& id,
        PersonRolesOptions more = {},
        const std::function<bool(const page<VoicedRole>&)>& on_page = {}) const {
        std::vector<VoicedRole> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = person_roles(id, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// The person who signed in to your application.
    ///
    /// Needs `profile` or `social:read`.
    User viewer(const ViewerOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "lang", more.lang);
        return core_->read<User>(documents::viewer, variables);
    }

    /// Where to write to them, and whether they have shown that the address is
    /// theirs.
    ///
    /// Needs `email`.
    ViewerEmail viewer_email() const {
        return core_->read<ViewerEmail>(documents::viewer_email, nlohmann::json::object());
    }

    /// Every list they own or are a member of, the private ones too.
    ///
    /// Needs `lists:read`.
    std::vector<AnimeListCard> viewer_lists() const {
        return core_->read<std::vector<AnimeListCard>>(documents::viewer_lists, nlohmann::json::object());
    }

    /// Other people's lists they keep saved, the latest saved first.
    ///
    /// Needs `lists:read`.
    std::vector<AnimeListCard> viewer_saved_lists() const {
        return core_->read<std::vector<AnimeListCard>>(documents::viewer_saved_lists, nlohmann::json::object());
    }

    /// The anime they keep, the latest change first: everything, or one status.
    ///
    /// Needs `lists:read`.
    page<Entry> viewer_anime(const ViewerAnimeOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "status", more.status);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Entry>>(documents::viewer_anime, variables);
    }

    /// Every row of `viewer_anime`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Entry> viewer_anime_all(
        ViewerAnimeOptions more = {},
        const std::function<bool(const page<Entry>&)>& on_page = {}) const {
        std::vector<Entry> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = viewer_anime(more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// What they have about one anime: a status, an episode, a score. Nothing when
    /// there is none of it.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// Needs `lists:read`.
    std::optional<Entry> viewer_entry(
        const std::string& anime_id,
        const ViewerEntryOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "animeId", anime_id);
        detail::give(variables, "lang", more.lang);
        return core_->read<std::optional<Entry>>(documents::viewer_entry, variables);
    }

    /// What they wrote, the newest first.
    ///
    /// Needs `social:read`.
    page<Post> viewer_posts(const ViewerPostsOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Post>>(documents::viewer_posts, variables);
    }

    /// Every row of `viewer_posts`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Post> viewer_posts_all(
        ViewerPostsOptions more = {},
        const std::function<bool(const page<Post>&)>& on_page = {}) const {
        std::vector<Post> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = viewer_posts(more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// What the people they follow wrote, the newest first.
    ///
    /// Needs `social:read`.
    page<Post> viewer_feed(const ViewerFeedOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Post>>(documents::viewer_feed, variables);
    }

    /// Every row of `viewer_feed`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Post> viewer_feed_all(
        ViewerFeedOptions more = {},
        const std::function<bool(const page<Post>&)>& on_page = {}) const {
        std::vector<Post> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = viewer_feed(more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// How they voted on a post: 1, -1, or 0.
    ///
    /// `post_id`: The post's `id`.
    ///
    /// Needs `social:read`.
    std::int64_t viewer_vote(const std::string& post_id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "postId", post_id);
        return core_->read<std::int64_t>(documents::viewer_vote, variables);
    }

    /// Put an anime under a status, or take it out from under one with `null`. The
    /// episode and the score stay.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// `status`: It has to be written, even when it is `null`.
    ///
    /// Needs `lists:write`.
    Entry set_status(
        const std::string& anime_id,
        const std::optional<WatchStatus>& status,
        const SetStatusOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "animeId", anime_id);
        detail::write(variables, "status", status);
        detail::give(variables, "lang", more.lang);
        return core_->read<Entry>(documents::set_status, variables);
    }

    /// Say which episode the person has watched up to. The first episode of an
    /// anime with no status, or a planned one, makes it `WATCHING`.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// `episode`: The last episode watched.
    ///
    /// Needs `lists:write`.
    Entry set_progress(
        const std::string& anime_id,
        std::int64_t episode,
        const SetProgressOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "animeId", anime_id);
        detail::give(variables, "episode", episode);
        detail::give(variables, "rewatching", more.rewatching);
        detail::give(variables, "lang", more.lang);
        return core_->read<Entry>(documents::set_progress, variables);
    }

    /// Score an anime from 1 to 10, or take the score back with `null`.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// `score`: It has to be written, even when it is `null`.
    ///
    /// Needs `lists:write`.
    Entry rate(
        const std::string& anime_id,
        const std::optional<std::int64_t>& score,
        const RateOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "animeId", anime_id);
        detail::write(variables, "score", score);
        detail::give(variables, "lang", more.lang);
        return core_->read<Entry>(documents::rate, variables);
    }

    /// A list by its `code`, the last part of its address. One you may not see is
    /// like one that does not exist.
    ///
    /// `code`: The last part of the list's address.
    ///
    /// Needs `lists:read` or `people:read`.
    AnimeList list(const std::string& code) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "code", code);
        return core_->read<AnimeList>(documents::list, variables);
    }

    /// What is in a list.
    ///
    /// `code`: The last part of the list's address.
    ///
    /// Needs `lists:read` or `people:read`.
    page<ListItem> list_items(const std::string& code, const ListItemsOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "code", code);
        detail::give(variables, "sort", more.sort);
        detail::give(variables, "text", more.text);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<ListItem>>(documents::list_items, variables);
    }

    /// Every row of `list_items`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<ListItem> list_items_all(
        const std::string& code,
        ListItemsOptions more = {},
        const std::function<bool(const page<ListItem>&)>& on_page = {}) const {
        std::vector<ListItem> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = list_items(code, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// What is said under a list, the newest first.
    ///
    /// `code`: The last part of the list's address.
    ///
    /// Needs `people:read`.
    page<Post> list_comments(const std::string& code, const ListCommentsOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "code", code);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Post>>(documents::list_comments, variables);
    }

    /// Every row of `list_comments`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Post> list_comments_all(
        const std::string& code,
        ListCommentsOptions more = {},
        const std::function<bool(const page<Post>&)>& on_page = {}) const {
        std::vector<Post> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = list_comments(code, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// Make a list. It is private until it is made public.
    ///
    /// Needs `lists:write`.
    AnimeList create_list(const CreateListOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "name", more.name);
        detail::give(variables, "status", more.status);
        detail::give(variables, "color", more.color);
        return core_->read<AnimeList>(documents::create_list, variables);
    }

    /// Change what a list is called, says and looks like, and who sees it. What is
    /// left out stays.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    AnimeList update_list(const std::string& id, const UpdateListOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "name", more.name);
        detail::give(variables, "about", more.about);
        detail::give(variables, "color", more.color);
        detail::give(variables, "public", more.public_);
        return core_->read<AnimeList>(documents::update_list, variables);
    }

    /// Delete a list with everything in it. Answers with its `id`.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    std::string delete_list(const std::string& id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        return core_->read<std::string>(documents::delete_list, variables);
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
    AnimeList add_to_list(
        const std::string& list_id,
        const std::string& anime_id,
        const AddToListOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "listId", list_id);
        detail::give(variables, "animeId", anime_id);
        detail::give(variables, "note", more.note);
        return core_->read<AnimeList>(documents::add_to_list, variables);
    }

    /// Take an anime out of a list. One that is not there is not an error.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// `anime_id`: The anime's `id`, as an answer gave it.
    ///
    /// Needs `lists:write`.
    AnimeList remove_from_list(const std::string& list_id, const std::string& anime_id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "listId", list_id);
        detail::give(variables, "animeId", anime_id);
        return core_->read<AnimeList>(documents::remove_from_list, variables);
    }

    /// Keep somebody's list among the person's saved ones.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// Needs `lists:write`.
    AnimeList save_list(const std::string& list_id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "listId", list_id);
        return core_->read<AnimeList>(documents::save_list, variables);
    }

    /// Take a list out of the saved ones. One that is not there is not an error.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// Needs `lists:write`.
    AnimeList unsave_list(const std::string& list_id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "listId", list_id);
        return core_->read<AnimeList>(documents::unsave_list, variables);
    }

    /// Say something under a list, or about one anime in it. The owner may have
    /// closed it to answers.
    ///
    /// `list_id`: The list's `id`, not the `code` in its address.
    ///
    /// `text`: What to say.
    ///
    /// Needs `social:write`.
    Post comment_on_list(
        const std::string& list_id,
        const std::string& text,
        const CommentOnListOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "listId", list_id);
        detail::give(variables, "text", text);
        detail::give(variables, "animeId", more.anime_id);
        detail::give(variables, "lang", more.lang);
        return core_->read<Post>(documents::comment_on_list, variables);
    }

    /// Somebody's profile, by any name they go by.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    User user(const std::string& nickname, const UserOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "nickname", nickname);
        detail::give(variables, "lang", more.lang);
        return core_->read<User>(documents::user, variables);
    }

    /// People with an account whose name has this text in it.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `catalog:read` and `people:read`.
    std::vector<UserCard> search_users(
        const std::string& text,
        const SearchUsersOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "text", text);
        detail::give(variables, "first", more.first);
        return core_->read<std::vector<UserCard>>(documents::search_users, variables);
    }

    /// Somebody's lists in numbers. Nothing when they keep them to themselves.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    std::optional<ListStats> user_stats(const std::string& nickname) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "nickname", nickname);
        return core_->read<std::optional<ListStats>>(documents::user_stats, variables);
    }

    /// Somebody's lists that you may see, in the order they keep them.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    page<AnimeListCard> user_lists(
        const std::string& nickname,
        const UserListsOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "nickname", nickname);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        return core_->read<page<AnimeListCard>>(documents::user_lists, variables);
    }

    /// Every row of `user_lists`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<AnimeListCard> user_lists_all(
        const std::string& nickname,
        UserListsOptions more = {},
        const std::function<bool(const page<AnimeListCard>&)>& on_page = {}) const {
        std::vector<AnimeListCard> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = user_lists(nickname, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// Who follows somebody, the newest first. Refused when they hide it.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    page<UserCard> user_followers(
        const std::string& nickname,
        const UserFollowersOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "nickname", nickname);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        return core_->read<page<UserCard>>(documents::user_followers, variables);
    }

    /// Every row of `user_followers`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<UserCard> user_followers_all(
        const std::string& nickname,
        UserFollowersOptions more = {},
        const std::function<bool(const page<UserCard>&)>& on_page = {}) const {
        std::vector<UserCard> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = user_followers(nickname, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// Whom somebody follows, the newest first. Refused when they hide it.
    ///
    /// `nickname`: Any name they go by.
    ///
    /// Needs `people:read`.
    page<UserCard> user_following(
        const std::string& nickname,
        const UserFollowingOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "nickname", nickname);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        return core_->read<page<UserCard>>(documents::user_following, variables);
    }

    /// Every row of `user_following`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<UserCard> user_following_all(
        const std::string& nickname,
        UserFollowingOptions more = {},
        const std::function<bool(const page<UserCard>&)>& on_page = {}) const {
        std::vector<UserCard> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = user_following(nickname, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// What people wrote, the newest first: everybody, one person, or about one
    /// anime. Give at most one of the two. Answers are in `replies`.
    ///
    /// Needs `people:read` or `social:read`.
    page<Post> posts(const PostsOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "author", more.author);
        detail::give(variables, "animeId", more.anime_id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Post>>(documents::posts, variables);
    }

    /// Every row of `posts`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Post> posts_all(
        PostsOptions more = {},
        const std::function<bool(const page<Post>&)>& on_page = {}) const {
        std::vector<Post> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = posts(more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// One post. One that is gone, or that you may not see, is like one that never
    /// was.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `people:read` or `social:read`.
    Post post(const std::string& id, const PostOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        detail::give(variables, "lang", more.lang);
        return core_->read<Post>(documents::post, variables);
    }

    /// The answers under a post, the newest first.
    ///
    /// `post_id`: The post's `id`.
    ///
    /// Needs `people:read` or `social:read`.
    page<Post> replies(const std::string& post_id, const RepliesOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "postId", post_id);
        detail::give(variables, "first", more.first);
        detail::give(variables, "after", more.after);
        detail::give(variables, "lang", more.lang);
        return core_->read<page<Post>>(documents::replies, variables);
    }

    /// Every row of `replies`, gathered a page at a time.
    ///
    /// `on_page` is there for whoever cannot hold the whole list: it is shown each
    /// page as it arrives, and `false` from it stops the walk.
    std::vector<Post> replies_all(
        const std::string& post_id,
        RepliesOptions more = {},
        const std::function<bool(const page<Post>&)>& on_page = {}) const {
        std::vector<Post> all;
        more.first = more.first.value_or(50);
        for (;;) {
            const auto got = replies(post_id, more);
            if (on_page && !on_page(got)) return all;
            all.insert(all.end(), got.begin(), got.end());
            if (!got.next) return all;
            more.after = got.next;
        }
    }

    /// Posts that have this text in them, the newest first.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `catalog:read` and `people:read` or `catalog:read` and `social:read`.
    std::vector<Post> search_posts(
        const std::string& text,
        const SearchPostsOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "text", text);
        detail::give(variables, "first", more.first);
        detail::give(variables, "lang", more.lang);
        return core_->read<std::vector<Post>>(documents::search_posts, variables);
    }

    /// Write a post: on the person's timeline, about an anime, or under another
    /// post.
    ///
    /// `text`: What to look for.
    ///
    /// Needs `social:write`.
    Post create_post(const std::string& text, const CreatePostOptions& more = {}) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "text", text);
        detail::give(variables, "animeId", more.anime_id);
        detail::give(variables, "episode", more.episode);
        detail::give(variables, "replyTo", more.reply_to);
        detail::give(variables, "lang", more.lang);
        return core_->read<Post>(documents::create_post, variables);
    }

    /// Delete a post of the person's own. Answers with its `id`.
    ///
    /// `id`: The thing's `id`, as an answer gave it.
    ///
    /// Needs `social:write`.
    std::string delete_post(const std::string& id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "id", id);
        return core_->read<std::string>(documents::delete_post, variables);
    }

    /// Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
    /// vote.
    ///
    /// `post_id`: The post's `id`.
    ///
    /// `value`: 1, -1 or 0.
    ///
    /// Needs `social:write`.
    std::int64_t vote(const std::string& post_id, std::int64_t value) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "postId", post_id);
        detail::give(variables, "value", value);
        return core_->read<std::int64_t>(documents::vote, variables);
    }

    /// Follow somebody. Following them already is not an error.
    ///
    /// `user_id`: The person's `id`, not their nickname.
    ///
    /// Needs `social:write`.
    UserCard follow(const std::string& user_id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "userId", user_id);
        return core_->read<UserCard>(documents::follow, variables);
    }

    /// Stop following somebody. Not following them is not an error.
    ///
    /// `user_id`: The person's `id`, not their nickname.
    ///
    /// Needs `social:write`.
    UserCard unfollow(const std::string& user_id) const {
        auto variables = nlohmann::json::object();
        detail::give(variables, "userId", user_id);
        return core_->read<UserCard>(documents::unfollow, variables);
    }

 protected:
    std::shared_ptr<core> core_;
};

}  // namespace acyka
