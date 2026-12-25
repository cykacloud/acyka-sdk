"""The generated parsers, called rather than compiled.

Python resolves a name when the line runs, so a generated body naming something
that does not exist passes every check that does not call it. This calls every
operation there is, with an answer made from its own shape in ``contract.json``.
"""

from __future__ import annotations

import dataclasses
import json
import pathlib
import re
from typing import Any

import httpx
import pytest

from acyka import EVENTS, Acyka, Options, Page

CONTRACT = json.loads((pathlib.Path(__file__).parents[3] / "contract.json").read_text())
MODELS = {m["name"]: m for m in CONTRACT["models"]}


def snake(name: str) -> str:
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name).lower()


def example(ty: dict[str, Any], *, full: bool) -> Any:
    kind = ty["k"]
    if kind == "array":
        return [example(ty["of"], full=full)]
    if kind == "page":
        return {"nodes": [example(ty["of"], full=full)], "next": "abc" if full else None}
    if kind == "ref" and ty["name"] in MODELS:
        fields = MODELS[ty["name"]]["fields"]
        # everything that may be null is, in the second round
        return {
            f["name"]: None if f["optional"] and not full else example(f["ty"], full=full)
            for f in fields
        }
    return {"int": 7, "float": 7.5, "bool": True}.get(kind, "word")


@pytest.mark.parametrize("full", [True, False], ids=["full", "nulls"])
@pytest.mark.parametrize("op", CONTRACT["ops"], ids=lambda op: op["id"])
def test_every_operation_reads_its_own_answer(op: dict[str, Any], full: bool):
    asked: list[dict[str, Any]] = []

    def handle(request: httpx.Request) -> httpx.Response:
        asked.append(json.loads(request.content))
        answer = None if op["maybe"] and not full else example(op["ok"], full=full)
        for step in reversed(op["at"]):
            answer = {step: answer}
        return httpx.Response(200, json={"data": answer})

    http = httpx.Client(transport=httpx.MockTransport(handle))
    acyka = Acyka(token="acya_test", options=Options(retries=0), http=http)
    said = getattr(acyka, snake(op["id"]))(
        **{snake(p["name"]): example(p["ty"], full=True) for p in op["params"]}
    )

    # what goes on the wire is the document, whole, and every variable by its own name
    assert asked[0]["query"] == op["document"]
    assert set(asked[0]["variables"]) == {p["name"] for p in op["params"]}
    if op["maybe"] and not full:
        assert said is None
    elif op["ok"]["k"] == "page":
        assert isinstance(said, Page)
        assert said.next == ("abc" if full else None)
        assert len(said) == 1
    elif op["ok"]["k"] == "ref":
        assert dataclasses.is_dataclass(said)


@pytest.mark.parametrize("full", [True, False], ids=["full", "nulls"])
@pytest.mark.parametrize("event", CONTRACT["events"], ids=lambda event: event["type"])
def test_every_event_reads_its_own_data(event: dict[str, Any], full: bool):
    raw = example({"k": "ref", "name": event["model"]}, full=full)
    data = EVENTS[event["type"]]._parse(raw)
    assert type(data).__name__ == event["model"]
    assert dataclasses.asdict(data) == {snake(name): value for name, value in raw.items()}
