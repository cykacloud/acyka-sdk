# ruff: noqa: E402
from acyka import Acyka


def gauge(left: int | None) -> None: ...


client_id = client_secret = ""
# show
from acyka import Options

acyka = Acyka(
    client_id,
    client_secret,
    options=Options(
        retries=3,  # 0 turns it off
        max_wait=65,  # a longer wait is a RateLimited instead
        on_pace=lambda pace: gauge(pace.remaining),
    ),
)
# end
