#ifndef CLOCK_TERMINAL_GRAPHICS_HPP
#define CLOCK_TERMINAL_GRAPHICS_HPP

#include "terminal/terminal.hpp"

#include <cstdint>
#include <map>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace clock_app::terminal {

[[nodiscard]] std::string graphics_query(std::uint32_t id);

class Graphics final
{
private:
  struct Image
  {
    std::uint32_t id{};
    std::uint64_t last_used{};
  };

  struct Region
  {
    int col{}, row{}, offset_x{}, offset_y{}, x{}, y{}, width{}, height{};
    bool operator==(const Region&) const = default;
  };

  struct Position
  {
    std::uint32_t image{};
    Region region;
    bool operator==(const Position&) const = default;
  };

  Size _size;
  std::map<std::uint64_t, Image> _images;
  std::vector<Position> _positions;
  std::string _output;
  std::uint32_t _next_id{};
  std::uint64_t _frame{};

  [[nodiscard]] Region _region(const Placement& placement) const;
  [[nodiscard]] std::uint32_t _upload(const Texture& texture);
  void _place(const Position& position, std::size_t index);
  void _drop_positions(std::size_t count);
  void _move(const Placement& placement, std::size_t index);
  void _forget_images();

public:
  void seed(std::uint32_t id);
  [[nodiscard]] std::string_view frame(Size size,
                                       std::span<const Placement> placements);
  void clear(std::string& output);
};

}

#endif
