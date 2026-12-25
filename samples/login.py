# ruff: noqa: E402
client_id = client_secret = code = ""
# show
from acyka import authorize_url, exchange_code, pkce

redirect_uri = "https://example.com/callback"

# 1. before you send them: keep ``pair.verifier`` and ``state`` in the session
pair = pkce()
url, state = authorize_url(
    client_id=client_id,
    redirect_uri=redirect_uri,
    challenge=pair.challenge,
    scopes=["profile", "lists:read", "lists:write", "offline_access"],
)

# 2. when they come back, and ``state`` is the one you kept
tokens = exchange_code(
    client_id=client_id,
    client_secret=client_secret,
    code=code,
    redirect_uri=redirect_uri,
    verifier=pair.verifier,
)
# end
