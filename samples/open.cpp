// show
#include <iostream>

#include <acyka/acyka.hpp>

int main() {
    acyka::client client;
    const auto anime = client.anime({.shikimori_id = 52991});
    std::cout << anime.name << ' ' << anime.episodes.value_or(0) << '\n';
}
// end
