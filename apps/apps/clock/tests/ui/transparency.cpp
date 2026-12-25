#include "harness/check.hpp"
#include "model/model.hpp"
#include "model/snapshot.hpp"
#include "terminal/terminal.hpp"
#include "ui/scene.hpp"
#include "ui/ui.hpp"

#include <algorithm>
#include <cairo.h>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <memory>
#include <span>
#include <vector>

namespace {
using namespace clock_app;
using namespace std::chrono_literals;

struct PngReader
{
  std::span<const unsigned char> bytes;
  std::size_t offset{};
};

struct Rows
{
  int first;
  int last;
};

// NOLINTNEXTLINE(readability-function-size)
cairo_status_t _read_png(void* userdata, unsigned char* output,
                         unsigned int length)
{
  auto& reader = *static_cast<PngReader*>(userdata);
  if (length > reader.bytes.size() - reader.offset) {
    return CAIRO_STATUS_READ_ERROR;
  }
  std::memcpy(output, reader.bytes.data() + reader.offset, length);
  reader.offset += length;
  return CAIRO_STATUS_SUCCESS;
}

std::vector<std::uint32_t> _pixels(std::span<const Placement> placements)
{
  using Surface =
      std::unique_ptr<cairo_surface_t, decltype(&cairo_surface_destroy)>;
  const Surface surface(
      cairo_image_surface_create(CAIRO_FORMAT_ARGB32, WINDOW.width, WINDOW.height),
      cairo_surface_destroy);
  const std::unique_ptr<cairo_t, decltype(&cairo_destroy)> context(
      cairo_create(surface.get()), cairo_destroy);
  for (const auto& placement : placements) {
    PngReader reader{.bytes = placement.texture.get().png};
    const Surface image(
        cairo_image_surface_create_from_png_stream(_read_png, &reader),
        cairo_surface_destroy);
    check(cairo_surface_status(image.get()) == CAIRO_STATUS_SUCCESS);
    cairo_set_source_surface(context.get(), image.get(), placement.x, placement.y);
    cairo_paint(context.get());
  }
  cairo_surface_flush(surface.get());
  std::vector<std::uint32_t> pixels(static_cast<std::size_t>(WINDOW.width) *
                                    static_cast<std::size_t>(WINDOW.height));
  std::memcpy(pixels.data(), cairo_image_surface_get_data(surface.get()),
              pixels.size() * sizeof(std::uint32_t));
  return pixels;
}

bool _clear(std::uint32_t pixel)
{
  return (pixel >> 24U) == 0U;
}

void _check_background(const Snapshot& state)
{
  Renderer renderer;
  const auto pixels = _pixels(render(renderer, state));
  const auto clear = std::ranges::count_if(pixels, _clear);
  const auto painted = std::ssize(pixels) - clear;
  check(painted > 100 && clear > painted);
}

bool _rows_are_clear(const Snapshot& state, Rows rows)
{
  Renderer renderer;
  const auto pixels = _pixels(render(renderer, state));
  return std::all_of(pixels.begin() + (std::ptrdiff_t{rows.first} * WINDOW.width),
                     pixels.begin() + (std::ptrdiff_t{rows.last} * WINDOW.width),
                     _clear);
}

void clock_leaves_kittys_background_alone()
{
  const State state;
  _check_background(state.snapshot(0ms));
}

void timer_picker_leaves_kittys_background_alone()
{
  State state;
  state.select_mode(Mode::timer);
  _check_background(state.snapshot(0ms));
}

void running_timer_leaves_kittys_background_alone()
{
  State state;
  state.select_mode(Mode::timer);
  check(state.start_timer(0ms));
  _check_background(state.snapshot(22s));
}

void finished_timer_leaves_kittys_background_alone()
{
  State state;
  state.select_mode(Mode::timer);
  check(state.start_timer(0ms));
  check(state.tick(1501s));
  _check_background(state.snapshot(1501s));
}

void stopwatch_with_laps_leaves_kittys_background_alone()
{
  State state;
  state.select_mode(Mode::stopwatch);
  state.toggle(0ms);
  state.record_lap(76s);
  state.record_lap(158s);
  state.record_lap(252s);
  _check_background(state.snapshot(273s));
}

void no_shortcut_hints_are_drawn_above_the_navigation()
{
  State state;
  state.select_mode(Mode::timer);
  check(state.start_timer(0ms));
  check(_rows_are_clear(state.snapshot(22s), {.first = 420, .last = 451}));
}
}

int main()
{
  clock_leaves_kittys_background_alone();
  timer_picker_leaves_kittys_background_alone();
  running_timer_leaves_kittys_background_alone();
  finished_timer_leaves_kittys_background_alone();
  stopwatch_with_laps_leaves_kittys_background_alone();
  no_shortcut_hints_are_drawn_above_the_navigation();
}
