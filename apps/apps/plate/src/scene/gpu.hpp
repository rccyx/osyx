#ifndef PLATE_SCENE_GPU_HPP
#define PLATE_SCENE_GPU_HPP

#include "scene/layout.hpp"

#include <epoxy/egl.h>
#include <epoxy/gl.h>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <string_view>

namespace plate {
struct GpuError
{
  std::string reason;
  [[nodiscard]] const std::string& message() const;
};

class Context final
{
private:
  EGLDisplay _display{EGL_NO_DISPLAY};
  EGLContext _context{EGL_NO_CONTEXT};

public:
  Context() = default;
  Context(const Context&) = delete;
  Context& operator=(const Context&) = delete;
  Context(Context&&) = delete;
  Context& operator=(Context&&) = delete;
  ~Context();

  [[nodiscard]] ryx::Result<void, GpuError> open();
};

class Texture final
{
private:
  GLuint _id{};
  Area _size;
  GLint _format{};

public:
  Texture() = default;
  Texture(const Texture&) = delete;
  Texture& operator=(const Texture&) = delete;
  Texture(Texture&&) = delete;
  Texture& operator=(Texture&&) = delete;
  ~Texture();

  [[nodiscard]] GLuint id() const;
  void allocate(Area size, GLint format);
  void shrink() const;
  void attach(int unit) const;
  void load_segments(Area size, std::span<const float> values);
  void load_pixels(Area size, std::span<const unsigned char> pixels);
};

class Target final
{
private:
  GLuint _id{};

public:
  Target() = default;
  Target(const Target&) = delete;
  Target& operator=(const Target&) = delete;
  Target(Target&&) = delete;
  Target& operator=(Target&&) = delete;
  ~Target();

  void bind(const Texture& texture, Area size);
  static void read_values(std::span<float, 4> values);
};

class Program final
{
private:
  GLuint _id{};
  GLuint _shape{};

  [[nodiscard]] GLint _slot(const char* name) const;

public:
  Program() = default;
  Program(const Program&) = delete;
  Program& operator=(const Program&) = delete;
  Program(Program&&) = delete;
  Program& operator=(Program&&) = delete;
  ~Program();

  [[nodiscard]] ryx::Result<void, GpuError>
  build(std::span<const std::string_view> parts);
  void use() const;
  void set(const char* name, int value) const;
  void set(const char* name, double value) const;
  void set(const char* name, std::span<const float> values) const;
  void set_each(const char* name, std::span<const float> values) const;
  static void draw();
};
}

#endif
