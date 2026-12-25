#ifndef PLATE_SCENE_CARD_HPP
#define PLATE_SCENE_CARD_HPP

#include "machine/machine.hpp"
#include "scene/layout.hpp"
#include "theme/theme.hpp"

#include <vector>

namespace plate {
struct Card
{
  Machine machine;
  Theme theme;
  Layout layout;
};

[[nodiscard]] std::vector<unsigned char> draw_card(const Card& card);
}

#endif
