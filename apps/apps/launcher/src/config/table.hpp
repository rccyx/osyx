#ifndef LAUNCHER_CONFIG_TABLE_HPP
#define LAUNCHER_CONFIG_TABLE_HPP

#include <QByteArray>
#include <QString>
#include <ryx/result.hpp>
#include <toml++/toml.hpp> // IWYU pragma: export

namespace launcher::config {

[[nodiscard]] ryx::Result<QByteArray, QString> read(const QString& path);
[[nodiscard]] ryx::Result<toml::table, QString>
parse_table(const QByteArray& document);
[[nodiscard]] QString text(const toml::node_view<const toml::node>& node);

}

#endif
