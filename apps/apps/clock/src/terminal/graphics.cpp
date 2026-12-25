#include "terminal/graphics.hpp"

#include "terminal/terminal.hpp"

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <format>
#include <iterator>
#include <span>
#include <string>
#include <string_view>

namespace clock_app::terminal {
namespace {

constexpr std::string_view ALPHABET =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

void _append_base64(std::string& out, std::span<const unsigned char> bytes)
{
  for (std::size_t i = 0; i < bytes.size(); i += 3U) {
    const auto first = static_cast<unsigned int>(bytes[i]);
    const bool second_exists = i + 1U < bytes.size();
    const bool third_exists = i + 2U < bytes.size();
    const auto second =
        second_exists ? static_cast<unsigned int>(bytes[i + 1U]) : 0U;
    const auto third =
        third_exists ? static_cast<unsigned int>(bytes[i + 2U]) : 0U;
    const unsigned int value = (first << 16U) | (second << 8U) | third;
    out += ALPHABET[(value >> 18U) & 63U];
    out += ALPHABET[(value >> 12U) & 63U];
    out += second_exists ? ALPHABET[(value >> 6U) & 63U] : '=';
    out += third_exists ? ALPHABET[value & 63U] : '=';
  }
}

}

std::string graphics_query(std::uint32_t id)
{
  return "\x1b_Gi=" + std::to_string(id) +
         ",s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c";
}

namespace {

constexpr std::uint64_t IMAGE_LIFETIME = 96;

void _delete(std::string& output, std::uint32_t id, std::size_t placement = 0)
{
  output += placement == 0 ? "\x1b_Ga=d,d=I,q=2,i=" : "\x1b_Ga=d,d=i,q=2,i=";
  output += std::to_string(id);
  if (placement != 0) {
    output += ",p=" + std::to_string(placement);
  }
  output += ";\x1b\\";
}

void _upload_png(std::string& output, std::uint32_t id,
                 std::span<const unsigned char> png)
{
  constexpr std::size_t raw_chunk = 3072U;
  for (std::size_t offset = 0; offset < png.size(); offset += raw_chunk) {
    const auto size = std::min(raw_chunk, png.size() - offset);
    if (offset == 0) {
      output += "\x1b_Ga=t,f=100,t=d,q=2,i=" + std::to_string(id) + ",";
    }
    else {
      output += "\x1b_G";
    }
    output += offset + size < png.size() ? "m=1;" : "m=0;";
    _append_base64(output, png.subspan(offset, size));
    output += "\x1b\\";
  }
}

}

void Graphics::seed(std::uint32_t id)
{
  _next_id = id;
}

Graphics::Region Graphics::_region(const Placement& placement) const
{
  const auto& texture = placement.texture.get();
  const auto cell_width = _size.width / _size.cols;
  const auto cell_height = _size.height / _size.rows;
  const auto x = std::max(0, placement.x);
  const auto y = std::max(0, placement.y);
  const auto width =
      std::min(cell_width * _size.cols, placement.x + texture.width) - x;
  const auto height =
      std::min(cell_height * _size.rows, placement.y + texture.height) - y;
  return {.col = (x / cell_width) + 1,
          .row = (y / cell_height) + 1,
          .offset_x = x % cell_width,
          .offset_y = y % cell_height,
          .x = x - placement.x,
          .y = y - placement.y,
          .width = width,
          .height = height};
}

std::uint32_t Graphics::_upload(const Texture& texture)
{
  auto [entry, inserted] = _images.try_emplace(texture.id);
  auto& image = entry->second;
  image.last_used = _frame;
  if (inserted) {
    image.id = _next_id++;
    if (_next_id == 0) {
      ++_next_id;
    }
    _upload_png(_output, image.id, texture.png);
  }
  return image.id;
}

void Graphics::_place(const Position& position, std::size_t index)
{
  const auto& region = position.region;
  std::format_to(std::back_inserter(_output),
                 "\x1b[{};{}H\x1b_Ga=p,q=2,C=1,i={},p={},z={},X={},Y={},x={},y={},"
                 "w={},h={};\x1b\\",
                 region.row, region.col, position.image, index, index,
                 region.offset_x, region.offset_y, region.x, region.y,
                 region.width, region.height);
}

void Graphics::_drop_positions(std::size_t count)
{
  for (auto i = count; i < _positions.size(); ++i) {
    if (_positions[i].image != 0) {
      _delete(_output, _positions[i].image, i + 1);
    }
  }
  _positions.resize(count);
}

void Graphics::_move(const Placement& placement, std::size_t index)
{
  const auto region = _region(placement);
  Position next{};
  if (region.width > 0 && region.height > 0) {
    next = {.image = _upload(placement.texture.get()), .region = region};
  }
  auto& previous = _positions[index];
  if (previous == next) {
    return;
  }
  if (previous.image != 0 && previous.image != next.image) {
    _delete(_output, previous.image, index + 1);
  }
  if (next.image != 0) {
    _place(next, index + 1);
  }
  previous = next;
}

void Graphics::_forget_images()
{
  std::erase_if(_images, [this](const auto& entry) {
    const auto& image = entry.second;
    if (_frame - image.last_used <= IMAGE_LIFETIME) {
      return false;
    }
    _delete(_output, image.id);
    return true;
  });
}

std::string_view Graphics::frame(Size size, std::span<const Placement> placements)
{
  _output.assign("\x1b[?2026h");
  if (_size != size) {
    clear(_output);
    _size = size;
  }
  ++_frame;
  _drop_positions(placements.size());
  for (std::size_t i = 0; i < placements.size(); ++i) {
    _move(placements[i], i);
  }
  _forget_images();
  _output += "\x1b[H\x1b[?2026l";
  return _output;
}

void Graphics::clear(std::string& output)
{
  for (const auto& [key, image] : _images) {
    _delete(output, image.id);
  }
  _positions.clear();
  _images.clear();
}

}
