from acyka import Acyka


def ask(acyka: Acyka) -> None:
    # show
    data = acyka.ask(
        "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }",
        {"id": 52991},
    )
    # end
    print(data)
