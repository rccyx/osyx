#include "theme/flavor.hpp"

#include "harness/check.hpp"

#include <cstdlib>
#include <filesystem>
#include <format>
#include <fstream>
#include <ryx/ryx.hpp>
#include <string>
#include <string_view>

namespace {
class Folder final
{
private:
  std::filesystem::path _path;

public:
  Folder()
  {
    std::string name =
        (std::filesystem::temp_directory_path() / "plate-XXXXXX").string();
    check(::mkdtemp(name.data()) != nullptr);
    _path = name;
  }
  Folder(const Folder&) = delete;
  Folder& operator=(const Folder&) = delete;
  Folder(Folder&&) = delete;
  Folder& operator=(Folder&&) = delete;
  ~Folder()
  {
    std::filesystem::remove_all(_path);
  }

  void write(std::string_view name, std::string_view text) const
  {
    std::ofstream(_path / name) << text;
  }

  [[nodiscard]] const std::filesystem::path& path() const
  {
    return _path;
  }
};

std::string _flavor(const std::filesystem::path& texture)
{
  return std::format(R"([theme]
name = "tide"
foreground = "#ffffff"
accent = "#00ff00"
muted = "#cccccc"
body = "#808080"
shade = "#000000"
texture = "{}"
)",
                     texture.string());
}

void a_flavor_gets_the_file_it_points_at()
{
  const Folder folder;
  folder.write("texture.glsl", "mine");
  folder.write("theme.toml", _flavor(folder.path() / "texture.glsl"));
  const ryx::Result theme = plate::load_flavor(folder.path());
  check(theme.has_value());
  check(theme->name == "tide");
  check(theme->texture == "mine");
}

void a_deleted_texture_is_an_error()
{
  const Folder folder;
  folder.write("theme.toml", _flavor(folder.path() / "texture.glsl"));
  const ryx::Result theme = plate::load_flavor(folder.path());
  check(!theme.has_value());
}
}

int main()
{
  a_flavor_gets_the_file_it_points_at();
  a_deleted_texture_is_an_error();
}
