#include "scene/canvas.hpp"

#include "scene/gpu.hpp"
#include "scene/layout.hpp"

#include <cstddef>
#include <epoxy/gl.h>
#include <span>
#include <unistd.h>

namespace plate {
namespace {
GLsizeiptr _whole_pages(std::size_t bytes)
{
  const auto page = static_cast<std::size_t>(::sysconf(_SC_PAGESIZE));
  return static_cast<GLsizeiptr>((bytes + page - 1) / page * page);
}
}

Canvas::~Canvas()
{
  if (_shared != 0) {
    glDeleteBuffers(1, &_shared);
  }
}

void Canvas::resize(Area size)
{
  _size = size;
  _pixels.allocate(size, GL_RGBA8);
}

void Canvas::bind()
{
  _target.bind(_pixels, _size);
}

void Canvas::_share(std::span<std::byte> memory)
{
  if (memory.data() == _memory.data() && memory.size() == _memory.size()) {
    return;
  }
  _memory = memory;
  if (_shared != 0) {
    glDeleteBuffers(1, &_shared);
    _shared = 0;
  }
  if (!epoxy_has_gl_extension("GL_AMD_pinned_memory")) {
    return;
  }
  glGenBuffers(1, &_shared);
  glBindBuffer(GL_EXTERNAL_VIRTUAL_MEMORY_BUFFER_AMD, _shared);
  glBufferData(GL_EXTERNAL_VIRTUAL_MEMORY_BUFFER_AMD, _whole_pages(memory.size()),
               memory.data(), GL_STREAM_READ);
  glBindBuffer(GL_EXTERNAL_VIRTUAL_MEMORY_BUFFER_AMD, 0);
  if (glGetError() != GL_NO_ERROR) {
    glDeleteBuffers(1, &_shared);
    _shared = 0;
  }
}

void Canvas::copy_to(std::span<std::byte> memory)
{
  _share(memory);
  glBindBuffer(GL_PIXEL_PACK_BUFFER, _shared);
  glReadPixels(0, 0, _size.width, _size.height, GL_RGBA, GL_UNSIGNED_BYTE,
               _shared != 0 ? nullptr : memory.data());
  glBindBuffer(GL_PIXEL_PACK_BUFFER, 0);
}
}
