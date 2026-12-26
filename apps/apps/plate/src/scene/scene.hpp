#ifndef PLATE_SCENE_SCENE_HPP
#define PLATE_SCENE_SCENE_HPP

#include "scene/canvas.hpp"
#include "scene/card.hpp"
#include "scene/coat.hpp"
#include "scene/gpu.hpp"
#include "scene/layout.hpp"
#include "theme/theme.hpp"

#include <array>
#include <cstddef>
#include <ryx/result.hpp>
#include <span>

namespace plate {
struct Bars
{
  double seconds{};
  std::span<const float> levels;
};

class Scene final
{
private:
  static constexpr double NEVER = -100.0;

  Context _context;
  Texture _outline;
  Texture _text;
  Canvas _badge_canvas;
  Canvas _card_canvas;
  Canvas _bars_canvas;
  Program _badge;
  Program _card;
  std::array<Coat, 2> _coats;
  std::size_t _worn{};
  Layout _layout;
  double _changed_at{NEVER};

  [[nodiscard]] ryx::Result<void, GpuError> _wear(const Theme& theme);
  void _arrange(const Card& card);
  void _light_text(double seconds);

public:
  [[nodiscard]] ryx::Result<void, GpuError> open();
  [[nodiscard]] ryx::Result<void, GpuError> prepare(const Card& card,
                                                    double seconds);
  void draw_badge(double seconds, std::span<std::byte> pixels);
  void draw_text(double seconds, std::span<std::byte> pixels);
  void draw_bars(const Bars& bars_now, std::span<std::byte> pixels);
  static void finish();
  [[nodiscard]] Box bars() const;
};

[[nodiscard]] bool text_moves(double seconds);
}

#endif
