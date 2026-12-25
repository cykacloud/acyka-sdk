"""Generated from the schema. Do not edit."""

from __future__ import annotations

import builtins
from collections.abc import AsyncIterator, Iterator

from . import documents
from ._core import AsyncCore, Core
from .models import (
    AgeRating,
    Airing,
    AiringStatus,
    Anime,
    AnimeCard,
    AnimeKind,
    AnimeList,
    AnimeListCard,
    AnimeSort,
    Appearance,
    Character,
    CharacterCredit,
    Entry,
    EpisodeFrames,
    FranchiseEntry,
    Lang,
    ListItem,
    ListSort,
    ListStats,
    Page,
    Person,
    Post,
    SearchResult,
    StaffCredit,
    User,
    UserCard,
    ViewerEmail,
    VoicedRole,
    WatchStatus,
)


class Methods:
    """What can be asked, one method to a question."""

    def __init__(self, core: Core) -> None:
        self._core = core

    def anime(
        self,
        *,
        id: str | None = None,
        shikimori_id: int | None = None,
        lang: Lang | None = None,
    ) -> Anime:
        """One anime, by its ``id`` or by its number on Shikimori. Give one of the two.

        ``id``: The thing's ``id``, as an answer gave it.

        ``shikimori_id``: Its number on Shikimori, and in its address on acyka.cc.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.anime,
            {
                "id": id,
                "shikimoriId": shikimori_id,
                "lang": lang,
            },
        )
        return Anime._parse(raw)

    def catalog(
        self,
        *,
        text: str | None = None,
        kinds: builtins.list[AnimeKind] | None = None,
        statuses: builtins.list[AiringStatus] | None = None,
        genres: builtins.list[str] | None = None,
        age_ratings: builtins.list[AgeRating] | None = None,
        min_score: float | None = None,
        year_from: int | None = None,
        year_to: int | None = None,
        has_poster: bool | None = None,
        hide_donghua: bool | None = None,
        hide_cgi: bool | None = None,
        sort: AnimeSort | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[AnimeCard]:
        """The catalogue, a page at a time. Every filter narrows; without any it is
        everything, the most watched first.

        ``text``: In any of its names.

        ``kinds``: Any of these.

        ``statuses``: Any of these.

        ``genres``: All of these, by the names ``genres`` gives.

        ``age_ratings``: Any of these.

        ``min_score``: Scored this or better.

        ``year_from``: From this year on.

        ``year_to``: Up to this year.

        ``has_poster``: Only those with a poster.

        ``hide_donghua``: Leave out Chinese animation.

        ``hide_cgi``: Leave out 3D animation.

        ``sort``: What comes first. ``POPULAR`` when left out.

        ``first``: How many, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.catalog,
            {
                "text": text,
                "kinds": kinds,
                "statuses": statuses,
                "genres": genres,
                "ageRatings": age_ratings,
                "minScore": min_score,
                "yearFrom": year_from,
                "yearTo": year_to,
                "hasPoster": has_poster,
                "hideDonghua": hide_donghua,
                "hideCgi": hide_cgi,
                "sort": sort,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, AnimeCard._parse)

    def catalog_all(
        self,
        *,
        text: str | None = None,
        kinds: builtins.list[AnimeKind] | None = None,
        statuses: builtins.list[AiringStatus] | None = None,
        genres: builtins.list[str] | None = None,
        age_ratings: builtins.list[AgeRating] | None = None,
        min_score: float | None = None,
        year_from: int | None = None,
        year_to: int | None = None,
        has_poster: bool | None = None,
        hide_donghua: bool | None = None,
        hide_cgi: bool | None = None,
        sort: AnimeSort | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[AnimeCard]:
        """Every row of :meth:`catalog`, a page at a time."""
        while True:
            page = self.catalog(
                text=text,
                kinds=kinds,
                statuses=statuses,
                genres=genres,
                age_ratings=age_ratings,
                min_score=min_score,
                year_from=year_from,
                year_to=year_to,
                has_poster=has_poster,
                hide_donghua=hide_donghua,
                hide_cgi=hide_cgi,
                sort=sort,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def anime_count(
        self,
        *,
        text: str | None = None,
        kinds: builtins.list[AnimeKind] | None = None,
        statuses: builtins.list[AiringStatus] | None = None,
        genres: builtins.list[str] | None = None,
        age_ratings: builtins.list[AgeRating] | None = None,
        min_score: float | None = None,
        year_from: int | None = None,
        year_to: int | None = None,
        has_poster: bool | None = None,
        hide_donghua: bool | None = None,
        hide_cgi: bool | None = None,
    ) -> int:
        """How many anime ``catalog`` would go through with the same filters.

        ``text``: In any of its names.

        ``kinds``: Any of these.

        ``statuses``: Any of these.

        ``genres``: All of these, by the names ``genres`` gives.

        ``age_ratings``: Any of these.

        ``min_score``: Scored this or better.

        ``year_from``: From this year on.

        ``year_to``: Up to this year.

        ``has_poster``: Only those with a poster.

        ``hide_donghua``: Leave out Chinese animation.

        ``hide_cgi``: Leave out 3D animation.

        Needs ``catalog:read``.
        """
        said: int = self._core.ask(
            documents.anime_count,
            {
                "text": text,
                "kinds": kinds,
                "statuses": statuses,
                "genres": genres,
                "ageRatings": age_ratings,
                "minScore": min_score,
                "yearFrom": year_from,
                "yearTo": year_to,
                "hasPoster": has_poster,
                "hideDonghua": hide_donghua,
                "hideCgi": hide_cgi,
            },
        )
        return said

    def random_anime(self, *, lang: Lang | None = None) -> Anime:
        """Something to watch, picked at random. A new one every time.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.random_anime,
            {
                "lang": lang,
            },
        )
        return Anime._parse(raw)

    def genres(self, *, lang: Lang | None = None) -> builtins.list[str]:
        """Every genre the catalogue has, by the names ``catalog`` takes.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        said: builtins.list[str] = self._core.ask(
            documents.genres,
            {
                "lang": lang,
            },
        )
        return said

    def schedule(self, *, lang: Lang | None = None) -> builtins.list[Airing]:
        """The episodes of the coming week, in the order they air.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.schedule,
            {
                "lang": lang,
            },
        )
        return [Airing._parse(x) for x in raw]

    def search(self, *, text: str, lang: Lang | None = None) -> SearchResult:
        """One text, looked for among anime, characters and people at once. People with
        an account are ``searchUsers``.

        ``text``: What to look for.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.search,
            {
                "text": text,
                "lang": lang,
            },
        )
        return SearchResult._parse(raw)

    def anime_characters(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[CharacterCredit]:
        """The characters of an anime, the main ones first, and who voiced them.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.anime_characters,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, CharacterCredit._parse)

    def anime_characters_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[CharacterCredit]:
        """Every row of :meth:`anime_characters`, a page at a time."""
        while True:
            page = self.anime_characters(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def anime_staff(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[StaffCredit]:
        """Who made an anime, and what each of them did.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.anime_staff,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, StaffCredit._parse)

    def anime_staff_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[StaffCredit]:
        """Every row of :meth:`anime_staff`, a page at a time."""
        while True:
            page = self.anime_staff(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def anime_franchise(
        self,
        *,
        id: str,
        lang: Lang | None = None,
    ) -> builtins.list[FranchiseEntry]:
        """The whole franchise by year, this anime included.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.anime_franchise,
            {
                "id": id,
                "lang": lang,
            },
        )
        return [FranchiseEntry._parse(x) for x in raw]

    def similar_anime(self, *, id: str, lang: Lang | None = None) -> builtins.list[AnimeCard]:
        """Up to twelve anime like this one, the closest first.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.similar_anime,
            {
                "id": id,
                "lang": lang,
            },
        )
        return [AnimeCard._parse(x) for x in raw]

    def episode_frames(self, *, id: str) -> builtins.list[EpisodeFrames]:
        """Frames from each episode. Episodes without any are left out.

        ``id``: The thing's ``id``, as an answer gave it.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.episode_frames,
            {
                "id": id,
            },
        )
        return [EpisodeFrames._parse(x) for x in raw]

    def character(self, *, id: str, lang: Lang | None = None) -> Character:
        """One character, and everybody who voiced them.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.character,
            {
                "id": id,
                "lang": lang,
            },
        )
        return Character._parse(raw)

    def character_anime(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Appearance]:
        """The anime a character is in, the most watched first.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.character_anime,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Appearance._parse)

    def character_anime_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Appearance]:
        """Every row of :meth:`character_anime`, a page at a time."""
        while True:
            page = self.character_anime(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def person(self, *, id: str, lang: Lang | None = None) -> Person:
        """Somebody who made an anime or voiced a character.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.person,
            {
                "id": id,
                "lang": lang,
            },
        )
        return Person._parse(raw)

    def person_anime(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Appearance]:
        """The anime somebody worked on, the most watched first, and as what.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.person_anime,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Appearance._parse)

    def person_anime_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Appearance]:
        """Every row of :meth:`person_anime`, a page at a time."""
        while True:
            page = self.person_anime(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def person_roles(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[VoicedRole]:
        """The characters somebody voiced, and in what.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = self._core.ask(
            documents.person_roles,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, VoicedRole._parse)

    def person_roles_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[VoicedRole]:
        """Every row of :meth:`person_roles`, a page at a time."""
        while True:
            page = self.person_roles(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def viewer(self, *, lang: Lang | None = None) -> User:
        """The person who signed in to your application.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``profile`` or ``social:read``.
        """
        raw = self._core.ask(
            documents.viewer,
            {
                "lang": lang,
            },
        )
        return User._parse(raw)

    def viewer_email(self) -> ViewerEmail:
        """Where to write to them, and whether they have shown that the address is
        theirs.

        Needs ``email``.
        """
        raw = self._core.ask(documents.viewer_email)
        return ViewerEmail._parse(raw)

    def viewer_lists(self) -> builtins.list[AnimeListCard]:
        """Every list they own or are a member of, the private ones too.

        Needs ``lists:read``.
        """
        raw = self._core.ask(documents.viewer_lists)
        return [AnimeListCard._parse(x) for x in raw]

    def viewer_saved_lists(self) -> builtins.list[AnimeListCard]:
        """Other people's lists they keep saved, the latest saved first.

        Needs ``lists:read``.
        """
        raw = self._core.ask(documents.viewer_saved_lists)
        return [AnimeListCard._parse(x) for x in raw]

    def viewer_anime(
        self,
        *,
        status: WatchStatus | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Entry]:
        """The anime they keep, the latest change first: everything, or one status.

        ``status``: The status it is under.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:read``.
        """
        raw = self._core.ask(
            documents.viewer_anime,
            {
                "status": status,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Entry._parse)

    def viewer_anime_all(
        self,
        *,
        status: WatchStatus | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Entry]:
        """Every row of :meth:`viewer_anime`, a page at a time."""
        while True:
            page = self.viewer_anime(
                status=status,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def viewer_entry(self, *, anime_id: str, lang: Lang | None = None) -> Entry | None:
        """What they have about one anime: a status, an episode, a score. Nothing when
        there is none of it.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:read``.
        """
        raw = self._core.ask(
            documents.viewer_entry,
            {
                "animeId": anime_id,
                "lang": lang,
            },
        )
        return Entry._parse(raw) if raw is not None else None

    def viewer_posts(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What they wrote, the newest first.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:read``.
        """
        raw = self._core.ask(
            documents.viewer_posts,
            {
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    def viewer_posts_all(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Post]:
        """Every row of :meth:`viewer_posts`, a page at a time."""
        while True:
            page = self.viewer_posts(
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def viewer_feed(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What the people they follow wrote, the newest first.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:read``.
        """
        raw = self._core.ask(
            documents.viewer_feed,
            {
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    def viewer_feed_all(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Post]:
        """Every row of :meth:`viewer_feed`, a page at a time."""
        while True:
            page = self.viewer_feed(
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def viewer_vote(self, *, post_id: str) -> int:
        """How they voted on a post: 1, -1, or 0.

        ``post_id``: The post's ``id``.

        Needs ``social:read``.
        """
        said: int = self._core.ask(
            documents.viewer_vote,
            {
                "postId": post_id,
            },
        )
        return said

    def set_status(
        self,
        *,
        anime_id: str,
        status: WatchStatus | None,
        lang: Lang | None = None,
    ) -> Entry:
        """Put an anime under a status, or take it out from under one with ``null``.
        The episode and the score stay.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``status``: It has to be written, even when it is ``null``.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.set_status,
            {
                "animeId": anime_id,
                "status": status,
                "lang": lang,
            },
        )
        return Entry._parse(raw)

    def set_progress(
        self,
        *,
        anime_id: str,
        episode: int,
        rewatching: bool | None = None,
        lang: Lang | None = None,
    ) -> Entry:
        """Say which episode the person has watched up to. The first episode of an
        anime with no status, or a planned one, makes it ``WATCHING``.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``episode``: The last episode watched.

        ``rewatching``: Whether they have seen it before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.set_progress,
            {
                "animeId": anime_id,
                "episode": episode,
                "rewatching": rewatching,
                "lang": lang,
            },
        )
        return Entry._parse(raw)

    def rate(self, *, anime_id: str, score: int | None, lang: Lang | None = None) -> Entry:
        """Score an anime from 1 to 10, or take the score back with ``null``.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``score``: It has to be written, even when it is ``null``.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.rate,
            {
                "animeId": anime_id,
                "score": score,
                "lang": lang,
            },
        )
        return Entry._parse(raw)

    def list(self, *, code: str) -> AnimeList:
        """A list by its ``code``, the last part of its address. One you may not see is
        like one that does not exist.

        ``code``: The last part of the list's address.

        Needs ``lists:read`` or ``people:read``.
        """
        raw = self._core.ask(
            documents.list,
            {
                "code": code,
            },
        )
        return AnimeList._parse(raw)

    def list_items(
        self,
        *,
        code: str,
        sort: ListSort | None = None,
        text: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[ListItem]:
        """What is in a list.

        ``code``: The last part of the list's address.

        ``sort``: What comes first. ``ARRANGED`` when left out.

        ``text``: Only what has this in any of its names.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:read`` or ``people:read``.
        """
        raw = self._core.ask(
            documents.list_items,
            {
                "code": code,
                "sort": sort,
                "text": text,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, ListItem._parse)

    def list_items_all(
        self,
        *,
        code: str,
        sort: ListSort | None = None,
        text: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[ListItem]:
        """Every row of :meth:`list_items`, a page at a time."""
        while True:
            page = self.list_items(
                code=code,
                sort=sort,
                text=text,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def list_comments(
        self,
        *,
        code: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What is said under a list, the newest first.

        ``code``: The last part of the list's address.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read``.
        """
        raw = self._core.ask(
            documents.list_comments,
            {
                "code": code,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    def list_comments_all(
        self,
        *,
        code: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Post]:
        """Every row of :meth:`list_comments`, a page at a time."""
        while True:
            page = self.list_comments(
                code=code,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def create_list(
        self,
        *,
        name: str | None = None,
        status: WatchStatus | None = None,
        color: str | None = None,
    ) -> AnimeList:
        """Make a list. It is private until it is made public.

        ``name``: Without one it is shown as its status.

        ``status``: The status everything in it will have. Leave it out for a list
        of your own kind.

        ``color``: ``#RRGGBB``. Without one it gets the colour of its status.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.create_list,
            {
                "name": name,
                "status": status,
                "color": color,
            },
        )
        return AnimeList._parse(raw)

    def update_list(
        self,
        *,
        id: str,
        name: str | None = None,
        about: str | None = None,
        color: str | None = None,
        public: bool | None = None,
    ) -> AnimeList:
        """Change what a list is called, says and looks like, and who sees it. What is
        left out stays.

        ``id``: The thing's ``id``, as an answer gave it.

        ``name``: An empty text takes the name off.

        ``about``: What it says about itself.

        ``color``: ``#RRGGBB``.

        ``public``: Whether everybody may see it.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.update_list,
            {
                "id": id,
                "name": name,
                "about": about,
                "color": color,
                "public": public,
            },
        )
        return AnimeList._parse(raw)

    def delete_list(self, *, id: str) -> str:
        """Delete a list with everything in it. Answers with its ``id``.

        ``id``: The thing's ``id``, as an answer gave it.

        Needs ``lists:write``.
        """
        said: str = self._core.ask(
            documents.delete_list,
            {
                "id": id,
            },
        )
        return said

    def add_to_list(self, *, list_id: str, anime_id: str, note: str | None = None) -> AnimeList:
        """Put an anime in a list. When it is there already, only the note changes. An
        anime has one status, so putting it in a status list takes it out of the
        others.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``note``: A word about why it is there.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.add_to_list,
            {
                "listId": list_id,
                "animeId": anime_id,
                "note": note,
            },
        )
        return AnimeList._parse(raw)

    def remove_from_list(self, *, list_id: str, anime_id: str) -> AnimeList:
        """Take an anime out of a list. One that is not there is not an error.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.remove_from_list,
            {
                "listId": list_id,
                "animeId": anime_id,
            },
        )
        return AnimeList._parse(raw)

    def save_list(self, *, list_id: str) -> AnimeList:
        """Keep somebody's list among the person's saved ones.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.save_list,
            {
                "listId": list_id,
            },
        )
        return AnimeList._parse(raw)

    def unsave_list(self, *, list_id: str) -> AnimeList:
        """Take a list out of the saved ones. One that is not there is not an error.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        Needs ``lists:write``.
        """
        raw = self._core.ask(
            documents.unsave_list,
            {
                "listId": list_id,
            },
        )
        return AnimeList._parse(raw)

    def comment_on_list(
        self,
        *,
        list_id: str,
        text: str,
        anime_id: str | None = None,
        lang: Lang | None = None,
    ) -> Post:
        """Say something under a list, or about one anime in it. The owner may have
        closed it to answers.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        ``text``: What to say.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:write``.
        """
        raw = self._core.ask(
            documents.comment_on_list,
            {
                "listId": list_id,
                "text": text,
                "animeId": anime_id,
                "lang": lang,
            },
        )
        return Post._parse(raw)

    def user(self, *, nickname: str, lang: Lang | None = None) -> User:
        """Somebody's profile, by any name they go by.

        ``nickname``: Any name they go by.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read``.
        """
        raw = self._core.ask(
            documents.user,
            {
                "nickname": nickname,
                "lang": lang,
            },
        )
        return User._parse(raw)

    def search_users(self, *, text: str, first: int | None = None) -> builtins.list[UserCard]:
        """People with an account whose name has this text in it.

        ``text``: What to look for.

        ``first``: How many on a page, up to 100. ``4`` when left out.

        Needs ``catalog:read`` and ``people:read``.
        """
        raw = self._core.ask(
            documents.search_users,
            {
                "text": text,
                "first": first,
            },
        )
        return [UserCard._parse(x) for x in raw]

    def user_stats(self, *, nickname: str) -> ListStats | None:
        """Somebody's lists in numbers. Nothing when they keep them to themselves.

        ``nickname``: Any name they go by.

        Needs ``people:read``.
        """
        raw = self._core.ask(
            documents.user_stats,
            {
                "nickname": nickname,
            },
        )
        return ListStats._parse(raw) if raw is not None else None

    def user_lists(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Page[AnimeListCard]:
        """Somebody's lists that you may see, in the order they keep them.

        ``nickname``: Any name they go by.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        Needs ``people:read``.
        """
        raw = self._core.ask(
            documents.user_lists,
            {
                "nickname": nickname,
                "first": first,
                "after": after,
            },
        )
        return Page._parse(raw, AnimeListCard._parse)

    def user_lists_all(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Iterator[AnimeListCard]:
        """Every row of :meth:`user_lists`, a page at a time."""
        while True:
            page = self.user_lists(
                nickname=nickname,
                first=first or 50,
                after=after,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def user_followers(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Page[UserCard]:
        """Who follows somebody, the newest first. Refused when they hide it.

        ``nickname``: Any name they go by.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        Needs ``people:read``.
        """
        raw = self._core.ask(
            documents.user_followers,
            {
                "nickname": nickname,
                "first": first,
                "after": after,
            },
        )
        return Page._parse(raw, UserCard._parse)

    def user_followers_all(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Iterator[UserCard]:
        """Every row of :meth:`user_followers`, a page at a time."""
        while True:
            page = self.user_followers(
                nickname=nickname,
                first=first or 50,
                after=after,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def user_following(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Page[UserCard]:
        """Whom somebody follows, the newest first. Refused when they hide it.

        ``nickname``: Any name they go by.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        Needs ``people:read``.
        """
        raw = self._core.ask(
            documents.user_following,
            {
                "nickname": nickname,
                "first": first,
                "after": after,
            },
        )
        return Page._parse(raw, UserCard._parse)

    def user_following_all(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Iterator[UserCard]:
        """Every row of :meth:`user_following`, a page at a time."""
        while True:
            page = self.user_following(
                nickname=nickname,
                first=first or 50,
                after=after,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def posts(
        self,
        *,
        author: str | None = None,
        anime_id: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What people wrote, the newest first: everybody, one person, or about one
        anime. Give at most one of the two. Answers are in ``replies``.

        ``author``: By any name they go by.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read`` or ``social:read``.
        """
        raw = self._core.ask(
            documents.posts,
            {
                "author": author,
                "animeId": anime_id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    def posts_all(
        self,
        *,
        author: str | None = None,
        anime_id: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Post]:
        """Every row of :meth:`posts`, a page at a time."""
        while True:
            page = self.posts(
                author=author,
                anime_id=anime_id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def post(self, *, id: str, lang: Lang | None = None) -> Post:
        """One post. One that is gone, or that you may not see, is like one that never
        was.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read`` or ``social:read``.
        """
        raw = self._core.ask(
            documents.post,
            {
                "id": id,
                "lang": lang,
            },
        )
        return Post._parse(raw)

    def replies(
        self,
        *,
        post_id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """The answers under a post, the newest first.

        ``post_id``: The post's ``id``.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read`` or ``social:read``.
        """
        raw = self._core.ask(
            documents.replies,
            {
                "postId": post_id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    def replies_all(
        self,
        *,
        post_id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Iterator[Post]:
        """Every row of :meth:`replies`, a page at a time."""
        while True:
            page = self.replies(
                post_id=post_id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            yield from page.nodes
            if page.next is None:
                return
            after = page.next

    def search_posts(
        self,
        *,
        text: str,
        first: int | None = None,
        lang: Lang | None = None,
    ) -> builtins.list[Post]:
        """Posts that have this text in them, the newest first.

        ``text``: What to look for.

        ``first``: How many on a page, up to 100. ``3`` when left out.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read`` and ``people:read`` or ``catalog:read`` and
        ``social:read``.
        """
        raw = self._core.ask(
            documents.search_posts,
            {
                "text": text,
                "first": first,
                "lang": lang,
            },
        )
        return [Post._parse(x) for x in raw]

    def create_post(
        self,
        *,
        text: str,
        anime_id: str | None = None,
        episode: int | None = None,
        reply_to: str | None = None,
        lang: Lang | None = None,
    ) -> Post:
        """Write a post: on the person's timeline, about an anime, or under another
        post.

        ``text``: What to look for.

        ``anime_id``: The anime it is about.

        ``episode``: The episode it is about.

        ``reply_to``: The post it answers.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:write``.
        """
        raw = self._core.ask(
            documents.create_post,
            {
                "text": text,
                "animeId": anime_id,
                "episode": episode,
                "replyTo": reply_to,
                "lang": lang,
            },
        )
        return Post._parse(raw)

    def delete_post(self, *, id: str) -> str:
        """Delete a post of the person's own. Answers with its ``id``.

        ``id``: The thing's ``id``, as an answer gave it.

        Needs ``social:write``.
        """
        said: str = self._core.ask(
            documents.delete_post,
            {
                "id": id,
            },
        )
        return said

    def vote(self, *, post_id: str, value: int) -> int:
        """Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
        vote.

        ``post_id``: The post's ``id``.

        ``value``: 1, -1 or 0.

        Needs ``social:write``.
        """
        said: int = self._core.ask(
            documents.vote,
            {
                "postId": post_id,
                "value": value,
            },
        )
        return said

    def follow(self, *, user_id: str) -> UserCard:
        """Follow somebody. Following them already is not an error.

        ``user_id``: The person's ``id``, not their nickname.

        Needs ``social:write``.
        """
        raw = self._core.ask(
            documents.follow,
            {
                "userId": user_id,
            },
        )
        return UserCard._parse(raw)

    def unfollow(self, *, user_id: str) -> UserCard:
        """Stop following somebody. Not following them is not an error.

        ``user_id``: The person's ``id``, not their nickname.

        Needs ``social:write``.
        """
        raw = self._core.ask(
            documents.unfollow,
            {
                "userId": user_id,
            },
        )
        return UserCard._parse(raw)


class AsyncMethods:
    """What can be asked, one method to a question, awaited."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def anime(
        self,
        *,
        id: str | None = None,
        shikimori_id: int | None = None,
        lang: Lang | None = None,
    ) -> Anime:
        """One anime, by its ``id`` or by its number on Shikimori. Give one of the two.

        ``id``: The thing's ``id``, as an answer gave it.

        ``shikimori_id``: Its number on Shikimori, and in its address on acyka.cc.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.anime,
            {
                "id": id,
                "shikimoriId": shikimori_id,
                "lang": lang,
            },
        )
        return Anime._parse(raw)

    async def catalog(
        self,
        *,
        text: str | None = None,
        kinds: builtins.list[AnimeKind] | None = None,
        statuses: builtins.list[AiringStatus] | None = None,
        genres: builtins.list[str] | None = None,
        age_ratings: builtins.list[AgeRating] | None = None,
        min_score: float | None = None,
        year_from: int | None = None,
        year_to: int | None = None,
        has_poster: bool | None = None,
        hide_donghua: bool | None = None,
        hide_cgi: bool | None = None,
        sort: AnimeSort | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[AnimeCard]:
        """The catalogue, a page at a time. Every filter narrows; without any it is
        everything, the most watched first.

        ``text``: In any of its names.

        ``kinds``: Any of these.

        ``statuses``: Any of these.

        ``genres``: All of these, by the names ``genres`` gives.

        ``age_ratings``: Any of these.

        ``min_score``: Scored this or better.

        ``year_from``: From this year on.

        ``year_to``: Up to this year.

        ``has_poster``: Only those with a poster.

        ``hide_donghua``: Leave out Chinese animation.

        ``hide_cgi``: Leave out 3D animation.

        ``sort``: What comes first. ``POPULAR`` when left out.

        ``first``: How many, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.catalog,
            {
                "text": text,
                "kinds": kinds,
                "statuses": statuses,
                "genres": genres,
                "ageRatings": age_ratings,
                "minScore": min_score,
                "yearFrom": year_from,
                "yearTo": year_to,
                "hasPoster": has_poster,
                "hideDonghua": hide_donghua,
                "hideCgi": hide_cgi,
                "sort": sort,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, AnimeCard._parse)

    async def catalog_all(
        self,
        *,
        text: str | None = None,
        kinds: builtins.list[AnimeKind] | None = None,
        statuses: builtins.list[AiringStatus] | None = None,
        genres: builtins.list[str] | None = None,
        age_ratings: builtins.list[AgeRating] | None = None,
        min_score: float | None = None,
        year_from: int | None = None,
        year_to: int | None = None,
        has_poster: bool | None = None,
        hide_donghua: bool | None = None,
        hide_cgi: bool | None = None,
        sort: AnimeSort | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[AnimeCard]:
        """Every row of :meth:`catalog`, a page at a time."""
        while True:
            page = await self.catalog(
                text=text,
                kinds=kinds,
                statuses=statuses,
                genres=genres,
                age_ratings=age_ratings,
                min_score=min_score,
                year_from=year_from,
                year_to=year_to,
                has_poster=has_poster,
                hide_donghua=hide_donghua,
                hide_cgi=hide_cgi,
                sort=sort,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def anime_count(
        self,
        *,
        text: str | None = None,
        kinds: builtins.list[AnimeKind] | None = None,
        statuses: builtins.list[AiringStatus] | None = None,
        genres: builtins.list[str] | None = None,
        age_ratings: builtins.list[AgeRating] | None = None,
        min_score: float | None = None,
        year_from: int | None = None,
        year_to: int | None = None,
        has_poster: bool | None = None,
        hide_donghua: bool | None = None,
        hide_cgi: bool | None = None,
    ) -> int:
        """How many anime ``catalog`` would go through with the same filters.

        ``text``: In any of its names.

        ``kinds``: Any of these.

        ``statuses``: Any of these.

        ``genres``: All of these, by the names ``genres`` gives.

        ``age_ratings``: Any of these.

        ``min_score``: Scored this or better.

        ``year_from``: From this year on.

        ``year_to``: Up to this year.

        ``has_poster``: Only those with a poster.

        ``hide_donghua``: Leave out Chinese animation.

        ``hide_cgi``: Leave out 3D animation.

        Needs ``catalog:read``.
        """
        said: int = await self._core.ask(
            documents.anime_count,
            {
                "text": text,
                "kinds": kinds,
                "statuses": statuses,
                "genres": genres,
                "ageRatings": age_ratings,
                "minScore": min_score,
                "yearFrom": year_from,
                "yearTo": year_to,
                "hasPoster": has_poster,
                "hideDonghua": hide_donghua,
                "hideCgi": hide_cgi,
            },
        )
        return said

    async def random_anime(self, *, lang: Lang | None = None) -> Anime:
        """Something to watch, picked at random. A new one every time.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.random_anime,
            {
                "lang": lang,
            },
        )
        return Anime._parse(raw)

    async def genres(self, *, lang: Lang | None = None) -> builtins.list[str]:
        """Every genre the catalogue has, by the names ``catalog`` takes.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        said: builtins.list[str] = await self._core.ask(
            documents.genres,
            {
                "lang": lang,
            },
        )
        return said

    async def schedule(self, *, lang: Lang | None = None) -> builtins.list[Airing]:
        """The episodes of the coming week, in the order they air.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.schedule,
            {
                "lang": lang,
            },
        )
        return [Airing._parse(x) for x in raw]

    async def search(self, *, text: str, lang: Lang | None = None) -> SearchResult:
        """One text, looked for among anime, characters and people at once. People with
        an account are ``searchUsers``.

        ``text``: What to look for.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.search,
            {
                "text": text,
                "lang": lang,
            },
        )
        return SearchResult._parse(raw)

    async def anime_characters(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[CharacterCredit]:
        """The characters of an anime, the main ones first, and who voiced them.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.anime_characters,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, CharacterCredit._parse)

    async def anime_characters_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[CharacterCredit]:
        """Every row of :meth:`anime_characters`, a page at a time."""
        while True:
            page = await self.anime_characters(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def anime_staff(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[StaffCredit]:
        """Who made an anime, and what each of them did.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.anime_staff,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, StaffCredit._parse)

    async def anime_staff_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[StaffCredit]:
        """Every row of :meth:`anime_staff`, a page at a time."""
        while True:
            page = await self.anime_staff(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def anime_franchise(
        self,
        *,
        id: str,
        lang: Lang | None = None,
    ) -> builtins.list[FranchiseEntry]:
        """The whole franchise by year, this anime included.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.anime_franchise,
            {
                "id": id,
                "lang": lang,
            },
        )
        return [FranchiseEntry._parse(x) for x in raw]

    async def similar_anime(self, *, id: str, lang: Lang | None = None) -> builtins.list[AnimeCard]:
        """Up to twelve anime like this one, the closest first.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.similar_anime,
            {
                "id": id,
                "lang": lang,
            },
        )
        return [AnimeCard._parse(x) for x in raw]

    async def episode_frames(self, *, id: str) -> builtins.list[EpisodeFrames]:
        """Frames from each episode. Episodes without any are left out.

        ``id``: The thing's ``id``, as an answer gave it.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.episode_frames,
            {
                "id": id,
            },
        )
        return [EpisodeFrames._parse(x) for x in raw]

    async def character(self, *, id: str, lang: Lang | None = None) -> Character:
        """One character, and everybody who voiced them.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.character,
            {
                "id": id,
                "lang": lang,
            },
        )
        return Character._parse(raw)

    async def character_anime(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Appearance]:
        """The anime a character is in, the most watched first.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.character_anime,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Appearance._parse)

    async def character_anime_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Appearance]:
        """Every row of :meth:`character_anime`, a page at a time."""
        while True:
            page = await self.character_anime(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def person(self, *, id: str, lang: Lang | None = None) -> Person:
        """Somebody who made an anime or voiced a character.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.person,
            {
                "id": id,
                "lang": lang,
            },
        )
        return Person._parse(raw)

    async def person_anime(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Appearance]:
        """The anime somebody worked on, the most watched first, and as what.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.person_anime,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Appearance._parse)

    async def person_anime_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Appearance]:
        """Every row of :meth:`person_anime`, a page at a time."""
        while True:
            page = await self.person_anime(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def person_roles(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[VoicedRole]:
        """The characters somebody voiced, and in what.

        ``id``: The thing's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read``.
        """
        raw = await self._core.ask(
            documents.person_roles,
            {
                "id": id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, VoicedRole._parse)

    async def person_roles_all(
        self,
        *,
        id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[VoicedRole]:
        """Every row of :meth:`person_roles`, a page at a time."""
        while True:
            page = await self.person_roles(
                id=id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def viewer(self, *, lang: Lang | None = None) -> User:
        """The person who signed in to your application.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``profile`` or ``social:read``.
        """
        raw = await self._core.ask(
            documents.viewer,
            {
                "lang": lang,
            },
        )
        return User._parse(raw)

    async def viewer_email(self) -> ViewerEmail:
        """Where to write to them, and whether they have shown that the address is
        theirs.

        Needs ``email``.
        """
        raw = await self._core.ask(documents.viewer_email)
        return ViewerEmail._parse(raw)

    async def viewer_lists(self) -> builtins.list[AnimeListCard]:
        """Every list they own or are a member of, the private ones too.

        Needs ``lists:read``.
        """
        raw = await self._core.ask(documents.viewer_lists)
        return [AnimeListCard._parse(x) for x in raw]

    async def viewer_saved_lists(self) -> builtins.list[AnimeListCard]:
        """Other people's lists they keep saved, the latest saved first.

        Needs ``lists:read``.
        """
        raw = await self._core.ask(documents.viewer_saved_lists)
        return [AnimeListCard._parse(x) for x in raw]

    async def viewer_anime(
        self,
        *,
        status: WatchStatus | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Entry]:
        """The anime they keep, the latest change first: everything, or one status.

        ``status``: The status it is under.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:read``.
        """
        raw = await self._core.ask(
            documents.viewer_anime,
            {
                "status": status,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Entry._parse)

    async def viewer_anime_all(
        self,
        *,
        status: WatchStatus | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Entry]:
        """Every row of :meth:`viewer_anime`, a page at a time."""
        while True:
            page = await self.viewer_anime(
                status=status,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def viewer_entry(self, *, anime_id: str, lang: Lang | None = None) -> Entry | None:
        """What they have about one anime: a status, an episode, a score. Nothing when
        there is none of it.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:read``.
        """
        raw = await self._core.ask(
            documents.viewer_entry,
            {
                "animeId": anime_id,
                "lang": lang,
            },
        )
        return Entry._parse(raw) if raw is not None else None

    async def viewer_posts(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What they wrote, the newest first.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:read``.
        """
        raw = await self._core.ask(
            documents.viewer_posts,
            {
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    async def viewer_posts_all(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Post]:
        """Every row of :meth:`viewer_posts`, a page at a time."""
        while True:
            page = await self.viewer_posts(
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def viewer_feed(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What the people they follow wrote, the newest first.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:read``.
        """
        raw = await self._core.ask(
            documents.viewer_feed,
            {
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    async def viewer_feed_all(
        self,
        *,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Post]:
        """Every row of :meth:`viewer_feed`, a page at a time."""
        while True:
            page = await self.viewer_feed(
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def viewer_vote(self, *, post_id: str) -> int:
        """How they voted on a post: 1, -1, or 0.

        ``post_id``: The post's ``id``.

        Needs ``social:read``.
        """
        said: int = await self._core.ask(
            documents.viewer_vote,
            {
                "postId": post_id,
            },
        )
        return said

    async def set_status(
        self,
        *,
        anime_id: str,
        status: WatchStatus | None,
        lang: Lang | None = None,
    ) -> Entry:
        """Put an anime under a status, or take it out from under one with ``null``.
        The episode and the score stay.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``status``: It has to be written, even when it is ``null``.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.set_status,
            {
                "animeId": anime_id,
                "status": status,
                "lang": lang,
            },
        )
        return Entry._parse(raw)

    async def set_progress(
        self,
        *,
        anime_id: str,
        episode: int,
        rewatching: bool | None = None,
        lang: Lang | None = None,
    ) -> Entry:
        """Say which episode the person has watched up to. The first episode of an
        anime with no status, or a planned one, makes it ``WATCHING``.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``episode``: The last episode watched.

        ``rewatching``: Whether they have seen it before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.set_progress,
            {
                "animeId": anime_id,
                "episode": episode,
                "rewatching": rewatching,
                "lang": lang,
            },
        )
        return Entry._parse(raw)

    async def rate(self, *, anime_id: str, score: int | None, lang: Lang | None = None) -> Entry:
        """Score an anime from 1 to 10, or take the score back with ``null``.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``score``: It has to be written, even when it is ``null``.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.rate,
            {
                "animeId": anime_id,
                "score": score,
                "lang": lang,
            },
        )
        return Entry._parse(raw)

    async def list(self, *, code: str) -> AnimeList:
        """A list by its ``code``, the last part of its address. One you may not see is
        like one that does not exist.

        ``code``: The last part of the list's address.

        Needs ``lists:read`` or ``people:read``.
        """
        raw = await self._core.ask(
            documents.list,
            {
                "code": code,
            },
        )
        return AnimeList._parse(raw)

    async def list_items(
        self,
        *,
        code: str,
        sort: ListSort | None = None,
        text: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[ListItem]:
        """What is in a list.

        ``code``: The last part of the list's address.

        ``sort``: What comes first. ``ARRANGED`` when left out.

        ``text``: Only what has this in any of its names.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``lists:read`` or ``people:read``.
        """
        raw = await self._core.ask(
            documents.list_items,
            {
                "code": code,
                "sort": sort,
                "text": text,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, ListItem._parse)

    async def list_items_all(
        self,
        *,
        code: str,
        sort: ListSort | None = None,
        text: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[ListItem]:
        """Every row of :meth:`list_items`, a page at a time."""
        while True:
            page = await self.list_items(
                code=code,
                sort=sort,
                text=text,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def list_comments(
        self,
        *,
        code: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What is said under a list, the newest first.

        ``code``: The last part of the list's address.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read``.
        """
        raw = await self._core.ask(
            documents.list_comments,
            {
                "code": code,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    async def list_comments_all(
        self,
        *,
        code: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Post]:
        """Every row of :meth:`list_comments`, a page at a time."""
        while True:
            page = await self.list_comments(
                code=code,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def create_list(
        self,
        *,
        name: str | None = None,
        status: WatchStatus | None = None,
        color: str | None = None,
    ) -> AnimeList:
        """Make a list. It is private until it is made public.

        ``name``: Without one it is shown as its status.

        ``status``: The status everything in it will have. Leave it out for a list
        of your own kind.

        ``color``: ``#RRGGBB``. Without one it gets the colour of its status.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.create_list,
            {
                "name": name,
                "status": status,
                "color": color,
            },
        )
        return AnimeList._parse(raw)

    async def update_list(
        self,
        *,
        id: str,
        name: str | None = None,
        about: str | None = None,
        color: str | None = None,
        public: bool | None = None,
    ) -> AnimeList:
        """Change what a list is called, says and looks like, and who sees it. What is
        left out stays.

        ``id``: The thing's ``id``, as an answer gave it.

        ``name``: An empty text takes the name off.

        ``about``: What it says about itself.

        ``color``: ``#RRGGBB``.

        ``public``: Whether everybody may see it.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.update_list,
            {
                "id": id,
                "name": name,
                "about": about,
                "color": color,
                "public": public,
            },
        )
        return AnimeList._parse(raw)

    async def delete_list(self, *, id: str) -> str:
        """Delete a list with everything in it. Answers with its ``id``.

        ``id``: The thing's ``id``, as an answer gave it.

        Needs ``lists:write``.
        """
        said: str = await self._core.ask(
            documents.delete_list,
            {
                "id": id,
            },
        )
        return said

    async def add_to_list(
        self,
        *,
        list_id: str,
        anime_id: str,
        note: str | None = None,
    ) -> AnimeList:
        """Put an anime in a list. When it is there already, only the note changes. An
        anime has one status, so putting it in a status list takes it out of the
        others.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``note``: A word about why it is there.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.add_to_list,
            {
                "listId": list_id,
                "animeId": anime_id,
                "note": note,
            },
        )
        return AnimeList._parse(raw)

    async def remove_from_list(self, *, list_id: str, anime_id: str) -> AnimeList:
        """Take an anime out of a list. One that is not there is not an error.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.remove_from_list,
            {
                "listId": list_id,
                "animeId": anime_id,
            },
        )
        return AnimeList._parse(raw)

    async def save_list(self, *, list_id: str) -> AnimeList:
        """Keep somebody's list among the person's saved ones.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.save_list,
            {
                "listId": list_id,
            },
        )
        return AnimeList._parse(raw)

    async def unsave_list(self, *, list_id: str) -> AnimeList:
        """Take a list out of the saved ones. One that is not there is not an error.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        Needs ``lists:write``.
        """
        raw = await self._core.ask(
            documents.unsave_list,
            {
                "listId": list_id,
            },
        )
        return AnimeList._parse(raw)

    async def comment_on_list(
        self,
        *,
        list_id: str,
        text: str,
        anime_id: str | None = None,
        lang: Lang | None = None,
    ) -> Post:
        """Say something under a list, or about one anime in it. The owner may have
        closed it to answers.

        ``list_id``: The list's ``id``, not the ``code`` in its address.

        ``text``: What to say.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:write``.
        """
        raw = await self._core.ask(
            documents.comment_on_list,
            {
                "listId": list_id,
                "text": text,
                "animeId": anime_id,
                "lang": lang,
            },
        )
        return Post._parse(raw)

    async def user(self, *, nickname: str, lang: Lang | None = None) -> User:
        """Somebody's profile, by any name they go by.

        ``nickname``: Any name they go by.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read``.
        """
        raw = await self._core.ask(
            documents.user,
            {
                "nickname": nickname,
                "lang": lang,
            },
        )
        return User._parse(raw)

    async def search_users(self, *, text: str, first: int | None = None) -> builtins.list[UserCard]:
        """People with an account whose name has this text in it.

        ``text``: What to look for.

        ``first``: How many on a page, up to 100. ``4`` when left out.

        Needs ``catalog:read`` and ``people:read``.
        """
        raw = await self._core.ask(
            documents.search_users,
            {
                "text": text,
                "first": first,
            },
        )
        return [UserCard._parse(x) for x in raw]

    async def user_stats(self, *, nickname: str) -> ListStats | None:
        """Somebody's lists in numbers. Nothing when they keep them to themselves.

        ``nickname``: Any name they go by.

        Needs ``people:read``.
        """
        raw = await self._core.ask(
            documents.user_stats,
            {
                "nickname": nickname,
            },
        )
        return ListStats._parse(raw) if raw is not None else None

    async def user_lists(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Page[AnimeListCard]:
        """Somebody's lists that you may see, in the order they keep them.

        ``nickname``: Any name they go by.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        Needs ``people:read``.
        """
        raw = await self._core.ask(
            documents.user_lists,
            {
                "nickname": nickname,
                "first": first,
                "after": after,
            },
        )
        return Page._parse(raw, AnimeListCard._parse)

    async def user_lists_all(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> AsyncIterator[AnimeListCard]:
        """Every row of :meth:`user_lists`, a page at a time."""
        while True:
            page = await self.user_lists(
                nickname=nickname,
                first=first or 50,
                after=after,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def user_followers(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Page[UserCard]:
        """Who follows somebody, the newest first. Refused when they hide it.

        ``nickname``: Any name they go by.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        Needs ``people:read``.
        """
        raw = await self._core.ask(
            documents.user_followers,
            {
                "nickname": nickname,
                "first": first,
                "after": after,
            },
        )
        return Page._parse(raw, UserCard._parse)

    async def user_followers_all(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> AsyncIterator[UserCard]:
        """Every row of :meth:`user_followers`, a page at a time."""
        while True:
            page = await self.user_followers(
                nickname=nickname,
                first=first or 50,
                after=after,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def user_following(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> Page[UserCard]:
        """Whom somebody follows, the newest first. Refused when they hide it.

        ``nickname``: Any name they go by.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        Needs ``people:read``.
        """
        raw = await self._core.ask(
            documents.user_following,
            {
                "nickname": nickname,
                "first": first,
                "after": after,
            },
        )
        return Page._parse(raw, UserCard._parse)

    async def user_following_all(
        self,
        *,
        nickname: str,
        first: int | None = None,
        after: str | None = None,
    ) -> AsyncIterator[UserCard]:
        """Every row of :meth:`user_following`, a page at a time."""
        while True:
            page = await self.user_following(
                nickname=nickname,
                first=first or 50,
                after=after,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def posts(
        self,
        *,
        author: str | None = None,
        anime_id: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """What people wrote, the newest first: everybody, one person, or about one
        anime. Give at most one of the two. Answers are in ``replies``.

        ``author``: By any name they go by.

        ``anime_id``: The anime's ``id``, as an answer gave it.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read`` or ``social:read``.
        """
        raw = await self._core.ask(
            documents.posts,
            {
                "author": author,
                "animeId": anime_id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    async def posts_all(
        self,
        *,
        author: str | None = None,
        anime_id: str | None = None,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Post]:
        """Every row of :meth:`posts`, a page at a time."""
        while True:
            page = await self.posts(
                author=author,
                anime_id=anime_id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def post(self, *, id: str, lang: Lang | None = None) -> Post:
        """One post. One that is gone, or that you may not see, is like one that never
        was.

        ``id``: The thing's ``id``, as an answer gave it.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read`` or ``social:read``.
        """
        raw = await self._core.ask(
            documents.post,
            {
                "id": id,
                "lang": lang,
            },
        )
        return Post._parse(raw)

    async def replies(
        self,
        *,
        post_id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> Page[Post]:
        """The answers under a post, the newest first.

        ``post_id``: The post's ``id``.

        ``first``: How many on a page, up to 100. ``30`` when left out.

        ``after``: Where to go on from: the ``next`` of the page before.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``people:read`` or ``social:read``.
        """
        raw = await self._core.ask(
            documents.replies,
            {
                "postId": post_id,
                "first": first,
                "after": after,
                "lang": lang,
            },
        )
        return Page._parse(raw, Post._parse)

    async def replies_all(
        self,
        *,
        post_id: str,
        first: int | None = None,
        after: str | None = None,
        lang: Lang | None = None,
    ) -> AsyncIterator[Post]:
        """Every row of :meth:`replies`, a page at a time."""
        while True:
            page = await self.replies(
                post_id=post_id,
                first=first or 50,
                after=after,
                lang=lang,
            )
            for row in page.nodes:
                yield row
            if page.next is None:
                return
            after = page.next

    async def search_posts(
        self,
        *,
        text: str,
        first: int | None = None,
        lang: Lang | None = None,
    ) -> builtins.list[Post]:
        """Posts that have this text in them, the newest first.

        ``text``: What to look for.

        ``first``: How many on a page, up to 100. ``3`` when left out.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``catalog:read`` and ``people:read`` or ``catalog:read`` and
        ``social:read``.
        """
        raw = await self._core.ask(
            documents.search_posts,
            {
                "text": text,
                "first": first,
                "lang": lang,
            },
        )
        return [Post._parse(x) for x in raw]

    async def create_post(
        self,
        *,
        text: str,
        anime_id: str | None = None,
        episode: int | None = None,
        reply_to: str | None = None,
        lang: Lang | None = None,
    ) -> Post:
        """Write a post: on the person's timeline, about an anime, or under another
        post.

        ``text``: What to look for.

        ``anime_id``: The anime it is about.

        ``episode``: The episode it is about.

        ``reply_to``: The post it answers.

        ``lang``: The language of names and texts. ``EN`` when left out.

        Needs ``social:write``.
        """
        raw = await self._core.ask(
            documents.create_post,
            {
                "text": text,
                "animeId": anime_id,
                "episode": episode,
                "replyTo": reply_to,
                "lang": lang,
            },
        )
        return Post._parse(raw)

    async def delete_post(self, *, id: str) -> str:
        """Delete a post of the person's own. Answers with its ``id``.

        ``id``: The thing's ``id``, as an answer gave it.

        Needs ``social:write``.
        """
        said: str = await self._core.ask(
            documents.delete_post,
            {
                "id": id,
            },
        )
        return said

    async def vote(self, *, post_id: str, value: int) -> int:
        """Vote on a post: 1 is up, -1 is down, 0 takes the vote back. Answers with the
        vote.

        ``post_id``: The post's ``id``.

        ``value``: 1, -1 or 0.

        Needs ``social:write``.
        """
        said: int = await self._core.ask(
            documents.vote,
            {
                "postId": post_id,
                "value": value,
            },
        )
        return said

    async def follow(self, *, user_id: str) -> UserCard:
        """Follow somebody. Following them already is not an error.

        ``user_id``: The person's ``id``, not their nickname.

        Needs ``social:write``.
        """
        raw = await self._core.ask(
            documents.follow,
            {
                "userId": user_id,
            },
        )
        return UserCard._parse(raw)

    async def unfollow(self, *, user_id: str) -> UserCard:
        """Stop following somebody. Not following them is not an error.

        ``user_id``: The person's ``id``, not their nickname.

        Needs ``social:write``.
        """
        raw = await self._core.ask(
            documents.unfollow,
            {
                "userId": user_id,
            },
        )
        return UserCard._parse(raw)
