// show
#include <cstdlib>
#include <iostream>

#include <acyka/acyka.hpp>

int main() {
    acyka::client client{std::getenv("ACYKA_ID"), std::getenv("ACYKA_SECRET")};

    const auto anime = client.anime({.shikimori_id = 52991});
    std::cout << anime.name << ' ' << anime.year.value_or(0) << '\n';
}
// end
