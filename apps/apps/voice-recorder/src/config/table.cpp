#include "config/table.hpp"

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

namespace voice::config {

ryx::Result<QByteArray, QString> read(const QString& path)
{
  QFile file(path);
  if (!file.open(QIODevice::ReadOnly)) {
    return ryx::err(file.errorString());
  }
  auto bytes = file.readAll();
  if (file.error() != QFileDevice::NoError) {
    return ryx::err(file.errorString());
  }
  return ryx::ok(std::move(bytes));
}

ryx::Result<toml::table, QString> parse_table(const QByteArray& document)
{
  auto parsed = toml::parse(std::string_view(
      document.constData(), static_cast<std::size_t>(document.size())));
  if (!parsed) {
    const auto& error = parsed.error();
    const auto reason = error.description();
    return ryx::err(
        "line " + QString::number(error.source().begin.line) + ": " +
        QString::fromUtf8(reason.data(), static_cast<qsizetype>(reason.size())));
  }
  return ryx::ok(std::move(parsed).table());
}

QString text(const toml::node_view<const toml::node>& node)
{
  const auto value = node.value<std::string>();
  return value ? QString::fromStdString(*value) : QString{};
}

}
