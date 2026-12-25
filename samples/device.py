# ruff: noqa: E402
client_id = ""
# show
from acyka import Acyka, await_device, start_device

started = start_device(client_id=client_id, scopes=["profile", "lists:read"])
print(f"open {started.verification_uri} and type {started.user_code}")

tokens = await_device(
    client_id=client_id,
    device_code=started.device_code,
    interval=started.interval,
)
theirs = Acyka(client_id, tokens=tokens)
# end
