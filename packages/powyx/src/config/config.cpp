#include "config/config.hpp"

#include <QProcess>
#include <QString>
#include <QStringList>
#include <algorithm>
#include <iterator>
#include <string_view>
#include <toml++/toml.hpp>

namespace config {

namespace {

yx::Result<std::vector<std::string>> _command(const toml::node_view<const toml::node>& node,
                                              std::string_view key)
{
  const auto value = node.value<std::string>();
  if (value && value->find('\0') == std::string::npos) {
    const auto words = QProcess::splitCommand(QString::fromStdString(*value));
    if (!words.empty() && !words.front().trimmed().isEmpty()) {
      std::vector<std::string> command;
      command.reserve(static_cast<std::size_t>(words.size()));
      std::transform(words.cbegin(), words.cend(), std::back_inserter(command),
                     [](const QString& word) { return word.toStdString(); });
      return command;
    }
  }

  return std::unexpected(yx::Error{
      .code = yx::ErrorCode::config_value,
      .message = "action must contain an executable and optional arguments",
      .detail = "actions." + std::string(key),
  });
}

bool _hex(char digit)
{
  return (digit >= '0' && digit <= '9') || (digit >= 'a' && digit <= 'f') ||
         (digit >= 'A' && digit <= 'F');
}

bool _valid_color(std::string_view color)
{
  return color.size() == 7 && color.front() == '#' &&
         std::all_of(color.begin() + 1, color.end(), _hex);
}

yx::Result<toml::table> _parse(const std::filesystem::path& path)
{
  auto parsed = toml::parse_file(path.string());
  if (!parsed) {
    const auto& cause = parsed.error();
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::config_read,
        .message = "cannot read powyx configuration",
        .detail = path.string() + ":" + std::to_string(cause.source().begin.line) + ": " +
                  std::string(cause.description()),
    });
  }
  return std::move(parsed).table();
}

yx::Result<void> _read_actions(const toml::table& table, Config& cfg)
{
  const auto* actions = table["actions"].as_table();
  if (actions == nullptr || actions->size() != model::ACTIONS.size() || table.size() != 1) {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::config_value,
        .message = "config requires four actions",
        .detail = "[actions] lock, suspend, reboot, shutdown",
    });
  }

  for (const auto& spec : model::ACTIONS) {
    auto command = _command((*actions)[spec.key], spec.key);
    if (!command) {
      return std::unexpected(std::move(command).error());
    }
    cfg.commands.at(model::index(spec.action)) = *std::move(command);
  }
  return {};
}

yx::Result<std::string> _read_theme(const toml::table& table)
{
  const auto* theme = table["theme"].as_table();
  if (theme == nullptr || theme->size() != 1 || table.size() != 1) {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::config_value,
        .message = "theme requires one confirmation color",
        .detail = "[theme] confirm",
    });
  }

  const auto confirm = (*theme)["confirm"].value<std::string>();
  if (!confirm || !_valid_color(*confirm)) {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::config_value,
        .message = "confirmation color must use #RRGGBB",
        .detail = "theme.confirm",
    });
  }
  return *confirm;
}

} // namespace

yx::Result<Config> load(const std::filesystem::path& directory)
{
  const auto actions = _parse(directory / "config.toml");
  if (!actions) {
    return std::unexpected(actions.error());
  }
  auto confirm = load_theme(directory);
  if (!confirm) {
    return std::unexpected(std::move(confirm).error());
  }

  Config cfg;
  if (auto read = _read_actions(*actions, cfg); !read) {
    return std::unexpected(std::move(read).error());
  }
  cfg.confirm = *std::move(confirm);
  return cfg;
}

yx::Result<std::string> load_theme(const std::filesystem::path& directory)
{
  const auto theme = _parse(directory / "theme.toml");
  if (!theme) {
    return std::unexpected(theme.error());
  }
  return _read_theme(*theme);
}

} // namespace config
