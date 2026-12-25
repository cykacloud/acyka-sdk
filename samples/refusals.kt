package samples.refusals

import cc.acyka.api.Acyka
// show
import cc.acyka.api.AcykaException
import cc.acyka.api.MissingScope
import cc.acyka.api.NotFound

// end
suspend fun refusals(theirs: Acyka) {
    // show
    try {
        theirs.list(code = "abc")
    } catch (refused: NotFound) {
        println("no such list, or it is not theirs to see")
    } catch (refused: MissingScope) {
        println("ask them again, with ${refused.scope}")
    } catch (refused: AcykaException) {
        println("${refused.code} ${refused.message} ${refused.docs}")
    }
    // end
}
