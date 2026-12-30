#include "settings/table.hpp"

#include <QByteArray>
#include <QFile>
#include <QFileDevice>
#include <QIODevice>
#include <QString>
#include <QtTypes>
#include <cstddef>
#include <ryx/result.hpp>
#include <string>
#include <string_view>
#include <utility>

namespace osyx::settings {
namespace {

constexpr qint64 LARGEST = 4LL * 1024 * 1024;

}

ryx::Result<QByteArray, QString> read(const QString& path)
{
  QFile file(path);
  if (!file.open(QIODevice::ReadOnly)) {
    return ryx::err(file.errorString());
  }
  auto bytes = file.read(LARGEST + 1);
  if (file.error() != QFileDevice::NoError) {
    return ryx::err(file.errorString());
  }
  return ryx::ok(std::move(bytes));
}

ryx::Result<toml::table, QString> parse_table(const QByteArray& document)
{
  if (document.size() > LARGEST) {
    return ryx::err(QStringLiteral("larger than 4 MiB"));
  }
  auto parsed = toml::parse(std::string_view(
      document.constData(), static_cast<std::size_t>(document.size())));
  if (!parsed) {
    const auto& error = parsed.error();
    const auto line = QString::number(error.source().begin.line);
    const auto description = error.description();
    const auto reason = QString::fromUtf8(
        description.data(), static_cast<qsizetype>(description.size()));
    return ryx::err("line " + line + ": " + reason);
  }
  return ryx::ok(std::move(parsed).table());
}

QString text(const toml::node_view<const toml::node>& node)
{
  const auto value = node.value<std::string>();
  return value ? QString::fromStdString(*value) : QString{};
}

}
