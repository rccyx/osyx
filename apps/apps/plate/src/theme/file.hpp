#ifndef PLATE_THEME_FILE_HPP
#define PLATE_THEME_FILE_HPP

#include <filesystem>
#include <ryx/result.hpp>
#include <string>
#include <system_error>

namespace plate {
[[nodiscard]] ryx::Result<std::string, std::error_code>
read_text(const std::filesystem::path& path);
[[nodiscard]] std::filesystem::path settings_folder();
}

#endif
