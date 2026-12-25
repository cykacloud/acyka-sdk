"""Sign in with Acyka from a program on Windows, Linux or macOS.

    pip install acyka
    python login-desktop.py acy_…

Make the application as "An app with no server", because a program on somebody's computer
has nowhere to hide a secret, and add http://127.0.0.1:8400/callback to its redirect addresses.
https://acyka.dev/en/native/desktop says why each step is there.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
import time
import webbrowser
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import parse_qs, urlsplit

from acyka import ACYKA, NATIVE, Acyka, Tokens, authorize_url, exchange_code, pkce

PORT = 8400
REDIRECT = f"http://127.0.0.1:{PORT}/callback"
#: a question lives this long, and nothing comes after
PATIENCE = 15 * 60
PAGE = "<!doctype html><meta charset=utf-8><title>Acyka</title><p>You can go back to the program."


def acyka_is_installed() -> bool:
    """Whether something on this computer opens ``acyka-login://``."""
    if sys.platform == "win32":
        import winreg

        try:
            winreg.CloseKey(winreg.OpenKey(winreg.HKEY_CLASSES_ROOT, "acyka-login"))
        except OSError:
            return False
        return True
    if sys.platform == "darwin":
        script = (
            'ObjC.import("AppKit"); $.NSWorkspace.sharedWorkspace'
            '.URLForApplicationToOpenURL($.NSURL.URLWithString("acyka-login://authorize")).isNil()'
        )
        asked = ["osascript", "-l", "JavaScript", "-e", script]
        return subprocess.run(asked, capture_output=True, text=True).stdout.strip() == "false"
    if not shutil.which("xdg-mime"):
        return False
    asked = ["xdg-mime", "query", "default", "x-scheme-handler/acyka-login"]
    return bool(subprocess.run(asked, capture_output=True, text=True).stdout.strip())


def open_link(url: str) -> None:
    """The way the system opens links, which is not always a browser."""
    if sys.platform == "win32":
        import os

        os.startfile(url)
    elif url.startswith("http"):
        webbrowser.open(url)
    else:
        subprocess.run(["open" if sys.platform == "darwin" else "xdg-open", url], check=True)


class Answer(BaseHTTPRequestHandler):
    """Takes the one request that comes back, and says so to whoever is looking."""

    server: Door

    def do_GET(self) -> None:
        asked = urlsplit(self.path)
        if asked.path != "/callback":
            # a browser asks for an icon too, and that is not the answer
            self.send_error(404)
            return
        self.server.answer = {name: values[0] for name, values in parse_qs(asked.query).items()}
        self.send_response(200)
        self.send_header("content-type", "text/html; charset=utf-8")
        self.end_headers()
        self.wfile.write(PAGE.encode())

    def log_message(self, format: str, *args: object) -> None:
        """Quiet: the code is in the address, and a log is no place for it."""


class Door(HTTPServer):
    answer: dict[str, str] | None = None


def sign_in(client_id: str) -> Tokens:
    pair = pkce()
    url, state = authorize_url(
        client_id=client_id,
        redirect_uri=REDIRECT,
        challenge=pair.challenge,
        scopes=["profile", "lists:read"],
        endpoints=NATIVE if acyka_is_installed() else ACYKA,
    )

    # listening first: the answer can be quicker than the next line
    with Door(("127.0.0.1", PORT), Answer) as door:
        door.timeout = 1
        open_link(url)
        until = time.monotonic() + PATIENCE
        while door.answer is None:
            if time.monotonic() > until:
                raise SystemExit("Nobody answered in 15 minutes.")
            door.handle_request()
        answer = door.answer

    if answer.get("state") != state:
        raise SystemExit("This answer is to somebody else's question.")
    if "code" not in answer:
        raise SystemExit(f"Not signed in: {answer.get('error', 'no code came')}")

    return exchange_code(
        client_id=client_id,
        code=answer["code"],
        redirect_uri=REDIRECT,
        verifier=pair.verifier,
    )


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("python login-desktop.py <client id>")
    acyka = Acyka(sys.argv[1], tokens=sign_in(sys.argv[1]))
    print("Signed in as", acyka.viewer().nickname)
