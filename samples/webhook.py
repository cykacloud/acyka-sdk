# show
import os
from collections.abc import Mapping

from acyka import BadSignature, EpisodeAired, verify


def receive(body: bytes, headers: Mapping[str, str]) -> int:
    try:
        delivery = verify(
            body=body,  # as it came, before any parsing
            signature=headers.get("X-Acyka-Signature"),
            secret=os.environ["ACYKA_WEBHOOK_SECRET"],
        )
    except BadSignature:
        return 400
    if isinstance(delivery.data, EpisodeAired):
        print("episode", delivery.data.episode, "of", delivery.data.shikimori_id)
    return 204
# end
