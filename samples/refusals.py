from acyka import Acyka


def refusals(theirs: Acyka) -> None:
    # show
    from acyka import AcykaError, MissingScope, NotFound

    try:
        theirs.list(code="abc")
    except NotFound:
        print("no such list, or it is not theirs to see")
    except MissingScope as err:
        print("ask them again, with", err.scope)
    except AcykaError as err:
        print(err.code, err.message, err.docs)
    # end
