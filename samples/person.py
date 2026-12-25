from acyka import Acyka, Tokens


def save(tokens: Tokens) -> None: ...


def person(client_id: str, client_secret: str, tokens: Tokens) -> None:
    # show
    theirs = Acyka(client_id, client_secret, tokens=tokens, on_tokens=save)

    me = theirs.viewer()
    anime = theirs.anime(shikimori_id=52991)

    theirs.set_status(anime_id=anime.id, status="WATCHING")
    theirs.set_progress(anime_id=anime.id, episode=4)
    theirs.rate(anime_id=anime.id, score=9)
    # end
    print(me)
