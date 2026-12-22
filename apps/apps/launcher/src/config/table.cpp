#include "config/table.hpp"

#include "config/document.hpp"

#include <QString>
#include <QtTypes>
#include <cstddef>
#include <ryx/result.hpp>
#include <string>
#include <string_view>
#include <utility>

namespace launcher::config {

ryx::Result<toml::table, QString> parse_table(const Document& document)
{
  const auto& [path, bytes] = document;
  if (bytes.size() > MAX_DOCUMENT_BYTES) {
    return ryx::err(path + ": configuration exceeds 4 MiB");
  }
  auto parsed = toml::parse(
      std::string_view(bytes.constData(), static_cast<std::size_t>(bytes.size())));
  if (!parsed) {
    const auto& error = parsed.error();
    const auto line = QString::number(error.source().begin.line);
    const auto description = error.description();
    const auto reason = QString::fromUtf8(
        description.data(), static_cast<qsizetype>(description.size()));
    return ryx::err(path + ":" + line + ": " + reason);
  }
  return ryx::ok(std::move(parsed).table());
}

QString text(const toml::node_view<const toml::node>& node)
{
  const auto value = node.value<std::string>();
  return value ? QString::fromStdString(*value) : QString{};
}

}
