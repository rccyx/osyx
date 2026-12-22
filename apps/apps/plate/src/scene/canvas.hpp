#ifndef PLATE_SCENE_CANVAS_HPP
#define PLATE_SCENE_CANVAS_HPP

#include "scene/gpu.hpp"
#include "scene/layout.hpp"

#include <cstddef>
#include <epoxy/gl.h>
#include <span>

namespace plate {
class Canvas final
{
private:
  Texture _pixels;
  Target _target;
  Area _size;
  GLuint _shared{};
  std::span<std::byte> _memory;

  void _share(std::span<std::byte> memory);

public:
  Canvas() = default;
  Canvas(const Canvas&) = delete;
  Canvas& operator=(const Canvas&) = delete;
  Canvas(Canvas&&) = delete;
  Canvas& operator=(Canvas&&) = delete;
  ~Canvas();

  void resize(Area size);
  void bind();
  void copy_to(std::span<std::byte> memory);
};
}

#endif
