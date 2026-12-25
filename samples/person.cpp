#include <iostream>

#include <acyka/acyka.hpp>

void person(const std::string& client_id, const std::string& client_secret,
            const acyka::tokens& tokens, const acyka::keeper& save) {
    // show
    acyka::client theirs{client_id, tokens, client_secret, save};

    const auto me = theirs.viewer();
    const auto anime = theirs.anime({.shikimori_id = 52991});

    theirs.set_status(anime.id, "WATCHING");
    theirs.set_progress(anime.id, 4);
    theirs.rate(anime.id, 9);
    // end
    std::cout << me.nickname;
}
