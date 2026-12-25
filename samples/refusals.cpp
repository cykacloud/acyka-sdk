#include <iostream>

#include <acyka/acyka.hpp>

void refusals(const acyka::client& theirs) {
    // show
    try {
        theirs.list("abc");
    } catch (const acyka::not_found&) {
        std::cout << "no such list, or it is not theirs to see\n";
    } catch (const acyka::missing_scope& refused) {
        std::cout << "ask them again, with " << refused.scope().value_or("?") << '\n';
    } catch (const acyka::error& refused) {
        std::cout << refused.what() << ", see " << refused.docs().value_or("") << '\n';
    }
    // end
}
