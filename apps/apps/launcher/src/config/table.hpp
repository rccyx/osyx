#ifndef LAUNCHER_CONFIG_TABLE_HPP
#define LAUNCHER_CONFIG_TABLE_HPP

#include "config/document.hpp"

#include <QString>
#include <ryx/result.hpp>
#include <toml++/toml.hpp> // IWYU pragma: keep

namespace launcher::config {

[[nodiscard]] ryx::Result<toml::table, QString>
parse_table(const Document& document);
[[nodiscard]] QString text(const toml::node_view<const toml::node>& node);

}

#endif
