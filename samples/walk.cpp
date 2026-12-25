#include <iostream>

#include <acyka/acyka.hpp>

void walk(const acyka::client& client) {
    // show
    for (const auto& anime : client.catalog_all({.genres = {{"Drama"}}, .min_score = 8})) {
        std::cout << anime.name << '\n';
    }

    // or a page by hand: `next` goes back as `after`
    auto page = client.catalog({.genres = {{"Drama"}}, .first = 20});
    if (page.next) page = client.catalog({.genres = {{"Drama"}}, .first = 20, .after = page.next});
    // end
}
