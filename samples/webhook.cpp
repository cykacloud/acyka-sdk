// show
#include <iostream>
#include <string>

#include <acyka/acyka.hpp>

/// `body` is the bytes as they came, before any parsing; `signature` is the
/// `X-Acyka-Signature` header.
int receive(const std::string& body, const std::string& signature, const std::string& secret) {
    try {
        const auto delivery = acyka::verify(body, signature, secret);
        if (const auto* aired = std::get_if<acyka::EpisodeAired>(&delivery.data)) {
            std::cout << "episode " << aired->episode << " of " << aired->shikimori_id << '\n';
        }
        return 204;
    } catch (const acyka::bad_signature&) {
        return 400;
    }
}
// end
