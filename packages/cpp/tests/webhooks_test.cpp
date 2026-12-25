/// Verification is the one piece of this library that is a security boundary
/// rather than a convenience, so the tests are the attacks.

#define ACYKA_NO_CURL
#include <iostream>
#include <string>
#include <variant>

#include <acyka/acyka.hpp>

namespace {

int failures = 0;

void check(const char* what, bool passed, const std::string& detail = {}) {
    if (passed) {
        std::cout << "PASS  " << what << '\n';
    } else {
        failures += 1;
        std::cout << "FAIL  " << what << (detail.empty() ? "" : "  — " + detail) << '\n';
    }
}

const char* secret = "acyw_0123456789abcdef";
const char* body =
    R"({"id":"evt_1","type":"anime.rated","createdAt":"2026-12-24T10:00:00Z",)"
    R"("data":{"userId":"7","animeId":"a21","shikimoriId":21,"score":null}})";
constexpr std::int64_t now = 1700000000;

std::string sign(const std::string& over, std::int64_t at, const char* with = secret) {
    return "t=" + std::to_string(at) + ",v1=" +
           acyka::detail::hmac_sha256_hex(with, std::to_string(at) + "." + over);
}

/// Whether a call throws a `bad_signature`, and what it said if so.
bool refused(const std::string& over, const std::string& header, std::string* why = nullptr,
             std::int64_t tolerance = 300) {
    try {
        acyka::verify(over, header, secret, tolerance, now);
        return false;
    } catch (const acyka::bad_signature& bad) {
        if (why != nullptr) *why = bad.what();
        return true;
    }
}

}  // namespace

int main() {
    {
        const auto said = acyka::verify(body, sign(body, now), secret, 300, now);
        const auto* rated = std::get_if<acyka::AnimeRated>(&said.data);
        check("a delivery that is ours comes back parsed",
              said.id == "evt_1" && said.type == "anime.rated" && !said.test && rated != nullptr &&
                  rated->shikimori_id == 21 && !rated->score);
    }

    {
        // The api may learn to say more than this version knows, and that is not a
        // reason to answer it with an error.
        const std::string moon =
            R"({"id":"evt_2","type":"moon.risen","createdAt":"x","test":true,"data":{"n":1}})";
        const auto said = acyka::verify(moon, sign(moon, now), secret, 300, now);
        const auto* data = std::get_if<nlohmann::json>(&said.data);
        check("a kind nobody here has heard of is handed over as it came",
              said.type == "moon.risen" && said.test && data != nullptr && data->at("n") == 1);
    }

    {
        std::string edited = body;
        edited.replace(edited.find("21,"), 2, "22");
        check("a body edited after signing", refused(edited, sign(body, now)));
    }

    check("a signature made with another secret",
          refused(body, sign(body, now, "acyw_someone_elses")));

    {
        // The whole reason the timestamp is inside the signed string: signing
        // the body alone gives a signature that never stops being valid.
        std::string why;
        const bool threw = refused(body, sign(body, now - 3600), &why);
        check("a replay of a real delivery from an hour ago",
              threw && why.find("3600s old") != std::string::npos, why);
    }

    check("a delivery from the future, which is a clock somebody chose",
          refused(body, sign(body, now + 3600)));

    check("no header at all", refused(body, ""));

    for (const char* nonsense : {"deadbeef", "v1=deadbeef", "t=notanumber,v1=x"}) {
        check("a header in some other shape", refused(body, nonsense), nonsense);
    }

    {
        // The constant-time compare's own case: right length, every byte wrong.
        std::string why;
        const bool threw =
            refused(body, "t=" + std::to_string(now) + ",v1=" + std::string(64, '0'), &why);
        check("a signature of the right length that is wrong",
              threw && why.find("does not match") != std::string::npos, why);
    }

    {
        check("290 seconds is inside the default tolerance", !refused(body, sign(body, now - 290)));
        check("310 is not", refused(body, sign(body, now - 310)));
        // a caller who knows their queue is slow can say so
        std::string why;
        check("and the tolerance moves", !refused(body, sign(body, now - 310), &why, 600));
    }

    if (failures > 0) {
        std::cout << failures << " failed\n";
        return 1;
    }
    std::cout << "all good\n";
    return 0;
}
