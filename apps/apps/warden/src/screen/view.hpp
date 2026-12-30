#ifndef WARDEN_SCREEN_VIEW_HPP
#define WARDEN_SCREEN_VIEW_HPP

#include <cstdint>
#include <functional>

namespace warden {

enum class View : std::uint8_t
{
  in_front,
  locked,
  away
};

using Look = std::function<View()>;

}

#endif
