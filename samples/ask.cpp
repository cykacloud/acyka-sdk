#include <iostream>

#include <acyka/acyka.hpp>

void ask(const acyka::client& client) {
    // show
    const auto data = client.ask(
        "query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }",
        {{"id", 52991}});
    std::cout << data.at("anime").at("name") << '\n';
    // end
}
