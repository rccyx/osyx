#include "scene/layout.hpp"

#include <algorithm>
#include <cmath>

namespace plate {
namespace {
constexpr double SMALLEST_SCALE = 0.66;

struct Plan
{
  double badge_width, badge_height, center, unit;
  double gap, card_width, card_height;
  bool stacked;
};

constexpr Plan WIDE{.badge_width = 760,
                    .badge_height = 980,
                    .center = 430,
                    .unit = 322,
                    .gap = 80,
                    .card_width = 650,
                    .card_height = 596,
                    .stacked = false};
constexpr Plan SHORT{.badge_width = 520,
                     .badge_height = 640,
                     .center = 300,
                     .unit = 220,
                     .gap = 50,
                     .card_width = 560,
                     .card_height = 596,
                     .stacked = false};
constexpr Plan TALL{.badge_width = 700,
                    .badge_height = 740,
                    .center = 345,
                    .unit = 290,
                    .gap = 0,
                    .card_width = 650,
                    .card_height = 596,
                    .stacked = true};
constexpr Plan NARROW{.badge_width = 520,
                      .badge_height = 540,
                      .center = 255,
                      .unit = 215,
                      .gap = 0,
                      .card_width = 560,
                      .card_height = 596,
                      .stacked = true};

double _width(const Plan& plan)
{
  return plan.stacked ? std::max(plan.badge_width, plan.card_width)
                      : plan.badge_width + plan.gap + plan.card_width;
}

double _height(const Plan& plan)
{
  return plan.stacked ? plan.badge_height + plan.card_height
                      : plan.center + std::max(plan.center, plan.card_height / 2);
}

double _scale(const Plan& plan, Area window)
{
  return std::min({window.width * 0.94 / _width(plan),
                   window.height * 0.96 / _height(plan), 1.8});
}

int _pixels(double value)
{
  return static_cast<int>(std::lround(value));
}
}

Layout arrange(Area window)
{
  const auto stacked = window.width < window.height * 1.15;
  auto plan = stacked ? TALL : WIDE;
  if (_scale(plan, window) < SMALLEST_SCALE) {
    plan = stacked ? NARROW : SHORT;
  }
  const auto scale = _scale(plan, window);
  const auto left = (window.width - (_width(plan) * scale)) / 2;
  const auto top = (window.height - (_height(plan) * scale)) / 2;
  const auto badge_x =
      plan.stacked ? (window.width - (plan.badge_width * scale)) / 2 : left;
  const auto badge_height =
      std::min(plan.badge_height * scale, window.height - top);
  const auto card_x = plan.stacked
                          ? (window.width - (plan.card_width * scale)) / 2
                          : left + ((plan.badge_width + plan.gap) * scale);
  const auto card_y =
      plan.stacked
          ? top + (plan.badge_height * scale)
          : std::max(0.0, top + ((plan.center - (plan.card_height / 2)) * scale));
  return {
      .badge = {.x = _pixels(badge_x),
                .y = _pixels(top),
                .width = _pixels(plan.badge_width * scale),
                .height = _pixels(badge_height)            },
      .card = {.x = _pixels(card_x),
                .y = _pixels(card_y),
                .width = _pixels(plan.card_width * scale),
                .height = _pixels(plan.card_height * scale)},
      .center_x = plan.badge_width * scale / 2,
      .center_y = plan.center * scale,
      .unit = plan.unit * scale,
      .scale = scale,
      .mirrored = !plan.stacked
  };
}
}
