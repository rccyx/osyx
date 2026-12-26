#ifndef PLATE_SCENE_LAYOUT_HPP
#define PLATE_SCENE_LAYOUT_HPP

namespace plate {
struct Area
{
  int width{}, height{};
  friend bool operator==(const Area&, const Area&) = default;
};

struct Box
{
  int x{}, y{}, width{}, height{};
};

struct Layout
{
  Box badge;
  Box card;
  double center_x{};
  double center_y{};
  double unit{};
  double scale{};
  bool mirrored{};
};

[[nodiscard]] Layout arrange(Area window);
}

#endif
