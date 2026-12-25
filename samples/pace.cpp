#include <functional>

#include <acyka/acyka.hpp>

void pace(const std::string& client_id, const std::string& client_secret,
          const std::function<void(std::optional<std::int64_t>)>& gauge) {
    // show
    acyka::options settings;
    settings.retries = 3;                          // 0 turns it off
    settings.max_wait = std::chrono::seconds(65);  // a longer wait is a rate_limited instead
    settings.on_pace = [&](const acyka::pace& seen) { gauge(seen.remaining); };

    acyka::client client{client_id, client_secret, {}, settings};
    // end
}
