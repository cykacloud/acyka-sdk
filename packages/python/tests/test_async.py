"""The awaited client is the same client, and the test is that it is."""

from __future__ import annotations

import asyncio
import json

import httpx

from acyka import AsyncAcyka, NotFound, Options


def client(handle) -> AsyncAcyka:
    http = httpx.AsyncClient(transport=httpx.MockTransport(handle))
    return AsyncAcyka(token="acya_test", options=Options(retries=0), http=http)


def test_a_list_is_walked_to_its_end():
    asked: list[dict] = []

    def handle(request: httpx.Request) -> httpx.Response:
        variables = json.loads(request.content)["variables"]
        asked.append(variables)
        start = int(variables.get("after", 0))
        lists = {"nodes": [LIST, LIST], "next": "2" if start == 0 else None}
        return httpx.Response(200, json={"data": {"user": {"lists": lists}}})

    async def run() -> list[str]:
        acyka = client(handle)
        return [one.id async for one in acyka.user_lists_all(nickname="someone", first=2)]

    # A full last page is not a reason to ask again: the server said it is the last.
    assert len(asyncio.run(run())) == 4
    assert [v.get("after") for v in asked] == [None, "2"]


LIST = {
    "id": "1",
    "code": "AbCdEf",
    "name": None,
    "url": "https://acyka.cc/folders/AbCdEf",
    "status": "WATCHING",
    "color": "#000000",
    "cover": None,
    "posters": [],
    "public": True,
    "size": 0,
}


def test_a_refusal_is_the_same_exception_awaited():
    async def run():
        acyka = client(lambda _: httpx.Response(200, json={"data": {"anime": None}}))
        try:
            await acyka.anime(id="1")
        except NotFound as err:
            return err.operation
        return None

    assert asyncio.run(run()) == "anime"


def test_a_question_of_your_own_comes_back_whole():
    async def run():
        acyka = client(lambda _: httpx.Response(200, json={"data": {"genres": ["Drama"]}}))
        assert await acyka.genres(lang="RU") == ["Drama"]
        return await acyka.ask("{ genres }")

    assert asyncio.run(run()) == {"genres": ["Drama"]}
