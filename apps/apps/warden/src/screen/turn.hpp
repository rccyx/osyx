#ifndef WARDEN_SCREEN_TURN_HPP
#define WARDEN_SCREEN_TURN_HPP

#include "screen/view.hpp"

#include <QLockFile>
#include <memory>

namespace warden::screen {

using Turn = std::shared_ptr<QLockFile>;

[[nodiscard]] Turn turns();

[[nodiscard]] Look in_turn(const Turn& turn, const Look& look);

}

#endif
