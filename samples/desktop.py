# ruff: noqa: E402
client_id = ""
has_acyka = False
# show
from acyka import ACYKA, NATIVE, authorize_url, pkce

# your program listens here, and the console has the same address, port and all
redirect_uri = "http://127.0.0.1:8400/callback"

pair = pkce()
url, state = authorize_url(
    client_id=client_id,
    redirect_uri=redirect_uri,
    challenge=pair.challenge,
    scopes=["profile", "lists:read"],
    # the app where there is one, a browser where there is not
    endpoints=NATIVE if has_acyka else ACYKA,
)
# end
