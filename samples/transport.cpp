#include <memory>

#include <acyka/acyka.hpp>

acyka::client with_your_own(const std::string& token) {
    // show
    class my_transport : public acyka::http_transport {
     public:
        acyka::http_response send(const acyka::http_request& request) override {
            // send it with what you have; throw `acyka::unreachable` when nothing answers
            throw acyka::unreachable(request.url, "not written yet");
        }
    };

    acyka::client client{std::make_shared<acyka::bearer_token>(token), std::make_shared<my_transport>()};
    // end
    return client;
}
