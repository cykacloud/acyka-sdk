"""Checking that a delivery came from us.

Thirty lines, every one of which is a line somebody gets wrong when they write it
themselves — which is why it is in the library rather than in the documentation.

The three that matter:

* **the raw body, not a parsed one.** The signature covers the bytes that were
  sent. ``json.loads`` and then ``json.dumps`` gives a different string the
  moment key order or number formatting differs, and the check then fails for
  good reasons that look like bad ones.
* **a constant-time compare.** ``a == b`` on strings returns as soon as two
  characters differ, and how long that took measures how much of the signature
  was right — a hundred requests per byte, and a forgeable signature at the end
  of it. ``hmac.compare_digest`` does not.
* **the timestamp.** The signed string is ``<t>.<body>``, so a captured delivery
  signs valid for ever unless somebody checks how old ``t`` is.
"""

from __future__ import annotations

import hashlib
import hmac
import json
import time
from dataclasses import dataclass
from typing import Any

from .models import EVENTS


class BadSignature(Exception):
    """A delivery that is not ours, or not this minute's."""

    def __init__(self, why: str) -> None:
        super().__init__(f"the webhook signature did not check out: {why}")


@dataclass(frozen=True, slots=True)
class Delivery:
    """One thing that happened."""

    #: the same one when a delivery is repeated: remember it, and nothing happens twice
    id: str
    #: ``episode.aired``, ``anime.rated`` and the rest of :data:`~acyka.EVENTS`
    type: str
    created_at: str
    #: an :class:`~acyka.EpisodeAired`, an :class:`~acyka.AnimeRated`… by ``type``.
    #: A kind this version has never heard of is left as the dict it came as.
    data: Any
    #: sent by hand from the console, to see whether your address answers
    test: bool = False


def _parts(header: str) -> tuple[int, str] | None:
    """``t=1700000000,v1=<hex>`` as its two halves."""
    at: int | None = None
    mac: str | None = None
    for piece in header.split(","):
        key, _, value = piece.partition("=")
        key, value = key.strip(), value.strip()
        if key == "t":
            try:
                at = int(value)
            except ValueError:
                return None
        elif key == "v1":
            mac = value
    return (at, mac) if at is not None and mac else None


def verify(
    *,
    body: str | bytes,
    signature: str | None,
    secret: str,
    tolerance: int = 300,
    now: float | None = None,
) -> Delivery:
    """The delivery, or a :class:`BadSignature`.

    ::

        event = verify(
            body=request.get_data(),  # the raw bytes, before any parsing
            signature=request.headers.get("X-Acyka-Signature"),
            secret=os.environ["ACYKA_WEBHOOK_SECRET"],
        )
        if isinstance(event.data, EpisodeAired):
            print(event.data.episode)
    """
    if not signature:
        raise BadSignature("there was no signature header")

    said = _parts(signature)
    if said is None:
        raise BadSignature("the header was not `t=…,v1=…`")
    at, mac = said

    seconds = int(now if now is not None else time.time())
    # Both directions. A delivery from the future is a clock that is wrong, and
    # accepting it would mean accepting one whose ``t`` an attacker chose.
    if abs(seconds - at) > tolerance:
        raise BadSignature(f"it is {abs(seconds - at)}s old, and the tolerance is {tolerance}s")

    raw = body.encode() if isinstance(body, str) else body
    signed = hmac.new(secret.encode(), f"{at}.".encode() + raw, hashlib.sha256).hexdigest()
    if not hmac.compare_digest(signed, mac):
        raise BadSignature("it does not match the body")

    event = json.loads(raw)
    shape = EVENTS.get(event["type"])
    return Delivery(
        id=event["id"],
        type=event["type"],
        created_at=event["createdAt"],
        data=shape._parse(event["data"]) if shape else event["data"],
        test=event.get("test", False),
    )
