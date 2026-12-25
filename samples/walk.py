from acyka import Acyka


def walk(acyka: Acyka) -> None:
    # show
    for anime in acyka.catalog_all(genres=["Drama"], min_score=8):
        print(anime.name)

    # or a page by hand: ``next`` goes back as ``after``
    page = acyka.catalog(genres=["Drama"], first=20)
    if page.next:
        page = acyka.catalog(genres=["Drama"], first=20, after=page.next)
    # end
