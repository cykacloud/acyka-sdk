"""The half of the client a document cannot generate: waiting the right amount,
retrying the right things, and refreshing exactly once."""

from __future__ import annotations

import json
import time

import httpx
import pytest

from acyka import (
    Acyka,
    AcykaError,
    Invalid,
    MissingScope,
    NotAllowed,
    NotFound,
    Options,
    Pace,
    RateLimited,
    ServerError,
    Unauthenticated,
    Unreachable,
)
from acyka._core import Core, Question
from acyka.auth import BearerToken


def scripted(answers: list[httpx.Response]):
    """A transport that answers a list, and remembers what it was asked."""
    asked: list[httpx.Request] = []

    def handle(request: httpx.Request) -> httpx.Response:
        asked.append(request)
        if not answers:
            raise AssertionError("the script ran out of answers")
        return answers.pop(0)

    return httpx.MockTransport(handle), asked


GENRES = Question(name="genres", at=("genres",), text="{genres}")
CAST = Question(name="animeCharacters", at=("anime", "characters"), text="query{anime}")
ENTRY = Question(name="viewerEntry", at=("viewer", "anime"), maybe=True, text="query{viewer}")
RATE = Question(name="rate", at=("rate",), change=True, written=("score",), text="mutation{}")
POST = Question(name="createPost", at=("createPost",), change=True, text="mutation{}")


def core(answers, **options):
    transport, asked = scripted(answers)
    http = httpx.Client(transport=transport)
    return Core(BearerToken("acya_test"), Options(**{"retries": 3, **options}), http), asked


def said(status: int, body, headers=None) -> httpx.Response:
    return httpx.Response(status, json=body, headers=headers or {})


def no(status: int, code: str, headers=None, **more) -> httpx.Response:
    """What the API says when it will not, with the status it goes out under."""
    docs = f"https://acyka.dev/en/api/errors#{code}"
    error = {"message": "A sentence.", "extensions": {"code": code, "docs": docs, **more}}
    return said(status, {"errors": [error]}, headers)


class TestOneQuestion:
    def test_is_posted_to_the_graph_with_the_token(self):
        c, asked = core([said(200, {"data": {"genres": ["Drama"]}})])
        assert c.ask(GENRES) == ["Drama"]

        assert str(asked[0].url) == "https://public-api.acyka.dev/graphql"
        assert asked[0].method == "POST"
        assert asked[0].headers["authorization"] == "Bearer acya_test"
        assert json.loads(asked[0].content)["query"] == "{genres}"

    def test_leaves_out_a_variable_that_was_not_given(self):
        c, asked = core([said(200, {"data": {"genres": []}})])
        c.ask(GENRES, {"lang": None, "first": 0})
        # Left out, the server uses its own default; ``0`` is an answer and is sent.
        assert json.loads(asked[0].content)["variables"] == {"first": 0}

    def test_sends_a_none_that_means_something(self):
        c, asked = core([said(200, {"data": {"rate": {}}})])
        c.ask(RATE, {"score": None, "lang": None})
        assert json.loads(asked[0].content)["variables"] == {"score": None}

    def test_nothing_is_an_answer_only_where_it_may_be(self):
        c, _ = core([said(200, {"data": {"viewer": {"anime": None}}})])
        assert c.ask(ENTRY) is None


class TestARefusalInsideAnAnswer:
    def refused(self, question, body):
        c, asked = core([said(200, body)], retries=0)
        with pytest.raises(AcykaError) as raised:
            c.ask(question)
        assert len(asked) == 1
        return raised.value

    def test_nothing_of_that_name(self):
        assert isinstance(self.refused(CAST, {"data": {"anime": None}}), NotFound)

    def test_something_that_is_there_and_not_shown(self):
        err = self.refused(CAST, {"data": {"anime": {"characters": None}}})
        assert isinstance(err, NotAllowed)
        assert err.detail["field"] == "anime.characters"

    @staticmethod
    def why(code, **more):
        # over the wire it is a 200: the question was fine, the change was not
        extensions = {"code": code, **more}
        error = {"message": "Because.", "path": ["createPost"], "extensions": extensions}
        return {"data": {"createPost": None}, "errors": [error]}

    @pytest.mark.parametrize(
        "code,raised",
        [
            ("UNAUTHENTICATED", Unauthenticated),
            ("NOT_ALLOWED", NotAllowed),
            ("NOT_FOUND", NotFound),
            ("INVALID", Invalid),
        ],
    )
    def test_a_change_that_was_refused(self, code, raised):
        err = self.refused(POST, self.why(code, field="text"))
        assert isinstance(err, raised)
        assert (err.message, err.code, err.detail["field"]) == ("Because.", code, "text")

    def test_a_change_made_too_soon_after_the_last_one(self):
        err = self.refused(POST, self.why("RATE_LIMITED", retryAfter=12))
        assert isinstance(err, RateLimited)
        assert err.retry_after == 12

    def test_an_entry_in_errors_under_a_200(self):
        # Half of the answer is there, and handing it over as if it were all of
        # it would be a lie nobody can see.
        body = {"data": {"genres": None}, "errors": [{"message": "a service is away"}]}
        assert isinstance(self.refused(GENRES, body), ServerError)


class TestAChangeIsNotSentTwice:
    def test_when_nothing_answered(self):
        asked = []

        def handle(request):
            asked.append(request)
            raise httpx.ConnectError("socket")

        http = httpx.Client(transport=httpx.MockTransport(handle))
        c = Core(BearerToken("acya_test"), Options(retries=3), http)
        # it may have been written, and nobody here can tell
        with pytest.raises(Unreachable):
            c.ask(POST)
        assert len(asked) == 1

    def test_nor_after_a_502_but_it_is_after_a_429_which_did_nothing(self):
        c, asked = core([no(502, "INTERNAL")])
        with pytest.raises(ServerError):
            c.ask(POST)
        assert len(asked) == 1

        made = {"data": {"createPost": {"id": "7"}}}
        c, asked = core([no(429, "RATE_LIMITED", {"retry-after": "1"}), said(200, made)])
        assert c.ask(POST)["id"] == "7"
        assert len(asked) == 2


class TestARefusalBecomesAType:
    @pytest.mark.parametrize(
        "status,code,kind",
        [
            (400, "BAD_QUERY", Invalid),
            (400, "TOO_EXPENSIVE", Invalid),
            (401, "UNAUTHENTICATED", Unauthenticated),
            (403, "NOT_ALLOWED", NotAllowed),
            (403, "MISSING_SCOPE", MissingScope),
            (404, "NOT_FOUND", NotFound),
            (500, "INTERNAL", ServerError),
        ],
    )
    def test_by_the_word_it_carries(self, status, code, kind):
        c, _ = core([no(status, code)], retries=0)
        with pytest.raises(kind) as raised:
            c.ask(GENRES)
        # a word to switch on, a sentence to read, and a page to go to
        assert (raised.value.code, raised.value.message) == (code, "A sentence.")
        assert raised.value.docs.endswith(code)
        assert raised.value.operation == "genres"

    def test_a_missing_permission_says_which(self):
        c, _ = core([no(403, "MISSING_SCOPE", scope="lists:write")], retries=0)
        # whoever only cares that it was refused catches both
        with pytest.raises(NotAllowed) as raised:
            c.ask(GENRES)
        assert raised.value.scope == "lists:write"

    def test_an_answer_with_no_json_still_becomes_the_right_type(self):
        # A proxy's own 502 is html, and raising a JSON error there tells the
        # caller nothing about what happened.
        c, _ = core([httpx.Response(502, text="<html>502</html>")], retries=0)
        with pytest.raises(ServerError) as raised:
            c.ask(GENRES)
        assert raised.value.status == 502


class TestThePaceTheServerSets:
    def test_a_429_waits_as_long_as_retry_after_said(self):
        c, asked = core(
            [
                no(429, "RATE_LIMITED", {"retry-after": "1"}),
                said(200, {"data": {"genres": ["Drama"]}}),
            ]
        )
        started = time.monotonic()
        out = c.ask(GENRES)
        took = time.monotonic() - started

        assert out == ["Drama"]
        assert len(asked) == 2
        assert 0.9 <= took < 2.5

    def test_a_wait_past_the_ceiling_is_raised_rather_than_slept_through(self):
        # Sleeping a whole window inside one call looks exactly like a hang to
        # whoever is waiting on it.
        c, asked = core(
            [no(429, "RATE_LIMITED", {"retry-after": "60"})],
            max_wait=1.0,
        )
        with pytest.raises(RateLimited) as raised:
            c.ask(GENRES)
        assert raised.value.retry_after == 60
        assert len(asked) == 1

    def test_the_headers_reach_a_caller_watching_its_own_budget(self):
        seen = []
        c, _ = core(
            [
                said(
                    200,
                    {"data": {"genres": []}},
                    {
                        "x-ratelimit-limit": "60",
                        "x-ratelimit-remaining": "58",
                        "x-ratelimit-reset": "31",
                        "x-query-cost": "12",
                    },
                )
            ],
            on_pace=seen.append,
        )
        c.ask(GENRES)
        assert seen == [Pace(limit=60, remaining=58, reset=31, cost=12)]

    def test_a_refusal_on_its_merits_is_not_retried(self):
        c, asked = core([no(400, "TOO_EXPENSIVE", cost=20201)])
        with pytest.raises(Invalid):
            c.ask(GENRES)
        assert len(asked) == 1


class TestATokenThatExpiresMidFlight:
    class Renewing:
        """An auth that hands out a new token each time it is forgotten."""

        def __init__(self):
            self.n = 0
            self.refreshes = 0

        def fresh(self):
            return f"acya_{self.n}"

        async def afresh(self):
            return self.fresh()

        def forget(self):
            self.n += 1
            self.refreshes += 1

        def scopes(self):
            return []

    def test_is_refreshed_once_and_retried_once(self):
        auth = self.Renewing()
        transport, asked = scripted(
            [no(401, "UNAUTHENTICATED"), said(200, {"data": {"genres": []}})]
        )
        c = Core(auth, Options(retries=0), httpx.Client(transport=transport))

        c.ask(GENRES)

        assert auth.refreshes == 1
        assert [r.headers["authorization"] for r in asked] == ["Bearer acya_0", "Bearer acya_1"]

    def test_and_a_second_401_is_raised_rather_than_refreshed_again(self):
        # The credential is wrong rather than stale; refreshing produces the
        # same one and the loop would never end.
        auth = self.Renewing()
        transport, asked = scripted(
            [
                no(401, "UNAUTHENTICATED"),
                no(401, "UNAUTHENTICATED"),
            ]
        )
        c = Core(auth, Options(retries=0), httpx.Client(transport=transport))

        with pytest.raises(Unauthenticated):
            c.ask(GENRES)
        assert auth.refreshes == 1
        assert len(asked) == 2


class TestNobody:
    def test_goes_without_a_token_and_a_refusal_is_not_asked_about_twice(self):
        genres = said(200, {"data": {"genres": ["Drama"]}})
        transport, asked = scripted([genres, no(401, "UNAUTHENTICATED")])
        acyka = Acyka(http=httpx.Client(transport=transport))
        assert acyka.genres() == ["Drama"]
        assert "authorization" not in asked[0].headers
        with pytest.raises(Unauthenticated):
            acyka.viewer()
        assert len(asked) == 2

    def test_is_not_who_forgot_half_of_a_key(self):
        with pytest.raises(TypeError):
            Acyka("acy_1")
