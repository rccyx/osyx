#include "scene/gpu.hpp"

#include "scene/layout.hpp"

#include <array>
#include <cstddef>
#include <epoxy/egl.h>
#include <epoxy/gl.h>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace plate {
namespace {
constexpr std::string_view FULL_SCREEN = R"(#version 330 core
void main()
{
  vec2 corner = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
)";

EGLDisplay _open_display()
{
  const std::array platforms{EGL_PLATFORM_SURFACELESS_MESA,
                             EGL_PLATFORM_DEVICE_EXT};
  const std::string_view known(
      epoxy_has_egl_extension(EGL_NO_DISPLAY, "EGL_EXT_platform_base")
          ? eglQueryString(EGL_NO_DISPLAY, EGL_EXTENSIONS)
          : "");
  const std::array names{std::string_view{"EGL_MESA_platform_surfaceless"},
                         std::string_view{"EGL_EXT_platform_device"}};
  for (std::size_t index = 0; index < platforms.size(); ++index) {
    if (!known.contains(names.at(index))) {
      continue;
    }
    auto* display = eglGetPlatformDisplayEXT(
        static_cast<EGLenum>(platforms.at(index)), EGL_DEFAULT_DISPLAY, nullptr);
    if (display != EGL_NO_DISPLAY &&
        eglInitialize(display, nullptr, nullptr) == EGL_TRUE)
    {
      return display;
    }
  }
  auto* display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
  return eglInitialize(display, nullptr, nullptr) == EGL_TRUE ? display
                                                              : EGL_NO_DISPLAY;
}

ryx::Result<GLuint, GpuError> _compile(GLenum kind,
                                       std::span<const std::string_view> parts)
{
  std::vector<const char*> texts;
  std::vector<GLint> lengths;
  for (const auto part : parts) {
    texts.push_back(part.data());
    lengths.push_back(static_cast<GLint>(part.size()));
  }
  const auto shader = glCreateShader(kind);
  glShaderSource(shader, static_cast<GLsizei>(texts.size()), texts.data(),
                 lengths.data());
  glCompileShader(shader);
  GLint compiled = GL_FALSE;
  glGetShaderiv(shader, GL_COMPILE_STATUS, &compiled);
  if (compiled == GL_TRUE) {
    return ryx::ok(shader);
  }
  std::array<char, 512> log{};
  glGetShaderInfoLog(shader, static_cast<GLsizei>(log.size()), nullptr,
                     log.data());
  glDeleteShader(shader);
  const std::string_view report(log.data());
  return ryx::err(GpuError{std::string(report.substr(0, report.find('\n')))});
}
}

const std::string& GpuError::message() const
{
  return reason;
}

Context::~Context()
{
  if (_display != EGL_NO_DISPLAY) {
    eglMakeCurrent(_display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
    if (_context != EGL_NO_CONTEXT) {
      eglDestroyContext(_display, _context);
    }
    eglTerminate(_display);
  }
}

ryx::Result<void, GpuError> Context::open()
{
  _display = _open_display();
  if (_display == EGL_NO_DISPLAY) {
    return ryx::err(GpuError{"no GPU driver answered"});
  }
  constexpr std::array wanted{EGL_RENDERABLE_TYPE, EGL_OPENGL_BIT,
                              EGL_SURFACE_TYPE, 0, EGL_NONE};
  constexpr std::array version{EGL_CONTEXT_MAJOR_VERSION,
                               3,
                               EGL_CONTEXT_MINOR_VERSION,
                               3,
                               EGL_CONTEXT_OPENGL_PROFILE_MASK,
                               EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT,
                               EGL_NONE};
  EGLConfig config = nullptr;
  EGLint count = 0;
  eglBindAPI(EGL_OPENGL_API);
  eglChooseConfig(_display, wanted.data(), &config, 1, &count);
  _context = eglCreateContext(_display, count > 0 ? config : EGL_NO_CONFIG_KHR,
                              EGL_NO_CONTEXT, version.data());
  if (_context == EGL_NO_CONTEXT ||
      eglMakeCurrent(_display, EGL_NO_SURFACE, EGL_NO_SURFACE, _context) !=
          EGL_TRUE)
  {
    return ryx::err(GpuError{"the GPU driver has no OpenGL 3.3"});
  }
  return ryx::ok();
}

Texture::~Texture()
{
  if (_id != 0) {
    glDeleteTextures(1, &_id);
  }
}

GLuint Texture::id() const
{
  return _id;
}

void Texture::allocate(Area size, GLint format)
{
  if (_id != 0 && size == _size && format == _format) {
    return;
  }
  if (_id == 0) {
    glGenTextures(1, &_id);
  }
  _size = size;
  _format = format;
  glBindTexture(GL_TEXTURE_2D, _id);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
  glTexImage2D(GL_TEXTURE_2D, 0, format, size.width, size.height, 0, GL_RGBA,
               GL_UNSIGNED_BYTE, nullptr);
}

void Texture::shrink() const
{
  glBindTexture(GL_TEXTURE_2D, _id);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
  glGenerateMipmap(GL_TEXTURE_2D);
}

void Texture::attach(int unit) const
{
  glActiveTexture(GL_TEXTURE0 + static_cast<GLenum>(unit));
  glBindTexture(GL_TEXTURE_2D, _id);
}

void Texture::load_segments(Area size, std::span<const float> values)
{
  allocate(size, GL_RGBA32F);
  glBindTexture(GL_TEXTURE_2D, _id);
  glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, size.width, size.height, GL_RGBA,
                  GL_FLOAT, values.data());
}

void Texture::load_pixels(Area size, std::span<const unsigned char> pixels)
{
  allocate(size, GL_RGBA8);
  glBindTexture(GL_TEXTURE_2D, _id);
  glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, size.width, size.height, GL_BGRA,
                  GL_UNSIGNED_BYTE, pixels.data());
}

Target::~Target()
{
  if (_id != 0) {
    glDeleteFramebuffers(1, &_id);
  }
}

void Target::bind(const Texture& texture, Area size)
{
  if (_id == 0) {
    glGenFramebuffers(1, &_id);
  }
  glBindFramebuffer(GL_FRAMEBUFFER, _id);
  glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D,
                         texture.id(), 0);
  glViewport(0, 0, size.width, size.height);
}

void Target::read_values(std::span<float, 4> values)
{
  glReadPixels(0, 0, 1, 1, GL_RGBA, GL_FLOAT, values.data());
}

Program::~Program()
{
  if (_id != 0) {
    glDeleteProgram(_id);
  }
  if (_shape != 0) {
    glDeleteVertexArrays(1, &_shape);
  }
}

GLint Program::_slot(const char* name) const
{
  return glGetUniformLocation(_id, name);
}

ryx::Result<void, GpuError> Program::build(std::span<const std::string_view> parts)
{
  const auto corners = _compile(GL_VERTEX_SHADER, {&FULL_SCREEN, 1});
  if (!corners) {
    return ryx::err(corners.error());
  }
  const auto pixels = _compile(GL_FRAGMENT_SHADER, parts);
  if (!pixels) {
    glDeleteShader(*corners);
    return ryx::err(pixels.error());
  }
  _id = glCreateProgram();
  glGenVertexArrays(1, &_shape);
  for (const auto shader : {*corners, *pixels}) {
    glAttachShader(_id, shader);
    glDeleteShader(shader);
  }
  glLinkProgram(_id);
  GLint linked = GL_FALSE;
  glGetProgramiv(_id, GL_LINK_STATUS, &linked);
  if (linked != GL_TRUE) {
    return ryx::err(GpuError{"the GPU driver can't link a shader"});
  }
  return ryx::ok();
}

void Program::use() const
{
  glUseProgram(_id);
  glBindVertexArray(_shape);
}

void Program::set(const char* name, int value) const
{
  glUniform1i(_slot(name), value);
}

void Program::set(const char* name, double value) const
{
  glUniform1f(_slot(name), static_cast<GLfloat>(value));
}

void Program::set(const char* name, std::span<const float> values) const
{
  if (values.size() == 2) {
    glUniform2fv(_slot(name), 1, values.data());
  }
  else if (values.size() == 3) {
    glUniform3fv(_slot(name), 1, values.data());
  }
  else if (values.size() == 9) {
    glUniformMatrix3fv(_slot(name), 1, GL_FALSE, values.data());
  }
}

void Program::set_each(const char* name, std::span<const float> values) const
{
  glUniform1fv(_slot(name), static_cast<GLsizei>(values.size()), values.data());
}

void Program::draw()
{
  glDrawArrays(GL_TRIANGLES, 0, 3);
}
}
