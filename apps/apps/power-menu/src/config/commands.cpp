#include "action/action.hpp"
#include "config/config.hpp"
#include "settings/table.hpp"

#include <QByteArray>
#include <QChar>
#include <QProcess>
#include <QString>
#include <ryx/result.hpp>
#include <utility>

namespace power::config {
namespace {

ryx::Result<Commands, QString> _commands(const toml::table& document)
{
  const auto* actions = document["actions"].as_table();
  if (document.size() != 1 || actions == nullptr ||
      actions->size() != ACTIONS.size())
  {
    return ryx::err(QStringLiteral(
        "expected lock, suspend, hibernate, reboot and shutdown in [actions]"));
  }
  Commands commands;
  for (const auto& spec : ACTIONS) {
    const auto line = osyx::settings::text((*actions)[spec.key]);
    auto words = QProcess::splitCommand(line);
    if (line.contains(QChar::Null) || words.isEmpty() ||
        words.front().trimmed().isEmpty())
    {
      return ryx::err("actions." + key(spec.action) + " must be a command");
    }
    commands.at(index(spec.action)) = std::move(words);
  }
  return ryx::ok(std::move(commands));
}

}

ryx::Result<Commands, QString> parse_commands(const QByteArray& document)
{
  return osyx::settings::parse_table(document).and_then(_commands);
}

}
