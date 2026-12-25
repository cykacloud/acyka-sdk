package samples.pace

import cc.acyka.api.Acyka
import cc.acyka.api.Options

fun gauge(left: Long?): Unit = println(left)

fun pace(clientId: String, clientSecret: String): Acyka {
    // show
    val options = Options(
        retries = 3, // 0 turns it off
        maxWaitMillis = 65_000, // a longer wait is a RateLimited instead
        onPace = { gauge(it.remaining) },
    )
    val acyka = Acyka(clientId, clientSecret, options = options)
    // end
    return acyka
}
