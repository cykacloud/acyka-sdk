#include <iostream>

#include <acyka/acyka.hpp>

void device(const std::string& client_id) {
    // show
    acyka::curl_transport http;
    const auto started = acyka::start_device(http, client_id, std::nullopt, {"profile", "lists:read"});
    std::cout << "open " << started.verification_uri << " and type " << started.user_code << '\n';

    const auto tokens = acyka::await_device(http, client_id, std::nullopt, started.device_code,
                                            started.interval);
    acyka::client theirs{client_id, tokens};
    // end
    std::cout << theirs.viewer().nickname;
}
