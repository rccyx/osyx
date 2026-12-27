#include "config/config.hpp"
#include "config/document.hpp"
#include "harness/check.hpp"
#include "icons.hpp"

#include <QByteArray>
#include <QDir>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>
#include <initializer_list>
#include <ryx/failure.hpp>
#include <ryx/ryx.hpp>
#include <variant>

namespace {
auto _parse(const QByteArray& toml)
{
  return launcher::config::parse_catalog({.path = "config.toml", .bytes = toml});
}

void _check_rejected(const QByteArray& toml)
{
  const auto parsed = _parse(toml);
  check(!parsed.has_value());
  check(parsed.error().startsWith("config.toml:"));
}

void native_command_keeps_its_literal_arguments()
{
  const auto apps = _parse(R"toml([[apps]]
name = "Shell"
icon = "shell"
command = ["/bin/echo", "$(touch /tmp/not-a-command)", "two words", ""]
)toml");
  check(apps.has_value() && apps->size() == 1);
  check(apps->front().command ==
        QStringList{"/bin/echo", "$(touch /tmp/not-a-command)", "two words", ""});
}

void apps_keep_the_order_of_the_file()
{
  const auto apps = _parse(R"toml([[apps]]
name = "Spotify"
icon = "spotify"
command = ["spotify"]
[[apps]]
name = "Discord"
icon = "discord"
command = ["discord"]
)toml");
  check(apps.has_value() && apps->size() == 2);
  check(apps->at(0).name == "Spotify" && apps->at(1).name == "Discord");
}

void web_app_opens_its_url_in_the_chosen_profile()
{
  const auto apps = _parse(R"toml([[apps]]
name = "YouTube"
icon = "youtube"
type = "web"
browser = "brave-browser"
profile = "Profile 3"
url = "https://youtube.com/watch?v=abc&feature=share"
)toml");
  check(apps.has_value());
  check(apps->front().command ==
        QStringList{"brave-browser", "--profile-directory=Profile 3",
                    "--app=https://youtube.com/watch?v=abc&feature=share"});
}

void aliases_are_optional()
{
  const auto apps = _parse(R"toml([[apps]]
name = "YouTube"
icon = "youtube"
command = ["youtube"]
aliases = ["yt"]
[[apps]]
name = "Spotify"
icon = "spotify"
command = ["spotify"]
)toml");
  check(apps.has_value());
  check(apps->at(0).aliases == QStringList{"yt"});
  check(apps->at(1).aliases.isEmpty());
}

void empty_catalog_is_valid()
{
  const auto apps = _parse("apps = []");
  check(apps.has_value() && apps->empty());
}

void rejects_a_browser_that_cannot_open_app_windows()
{
  _check_rejected(
      "[[apps]]\nname='X'\nicon='x'\ntype='web'\nbrowser='firefox'\n"
      "profile='Default'\nurl='https://example.com'");
}

void rejects_a_profile_that_leaves_the_browser_folder()
{
  _check_rejected(
      "[[apps]]\nname='X'\nicon='x'\ntype='web'\n"
      "browser='google-chrome'\nprofile='../Profile 4'\n"
      "url='https://example.com'");
}

void rejects_urls_that_are_not_web_addresses()
{
  for (const QByteArray url :
       {"file:///tmp/x", "https://:443", "https://example.com:abc"})
  {
    _check_rejected(
        "[[apps]]\nname='X'\nicon='x'\ntype='web'\n"
        "browser='google-chrome'\nprofile='Default'\nurl='" +
        url + "'");
  }
}

void rejects_a_web_app_without_a_profile()
{
  _check_rejected(
      "[[apps]]\nname='X'\nicon='x'\ntype='web'\n"
      "browser='google-chrome'\nurl='https://example.com'");
}

void rejects_fields_of_the_other_type()
{
  _check_rejected(
      "[[apps]]\nname='X'\nicon='x'\ntype='web'\n"
      "browser='google-chrome'\nprofile='Default'\n"
      "url='https://example.com'\ncommand=['true']");
  _check_rejected(
      "[[apps]]\nname='X'\nicon='x'\ntype='native'\n"
      "command=['true']\nprofile='Default'");
}

void rejects_an_unknown_field()
{
  _check_rejected("[[apps]]\nname='X'\nicon='x'\ncommand=['true']\nrank=1");
}

void rejects_an_unknown_type()
{
  _check_rejected("[[apps]]\nname='X'\nicon='x'\ntype='other'\ncommand=['true']");
}

void rejects_aliases_that_are_blank_or_not_a_list()
{
  _check_rejected("[[apps]]\nname='X'\nicon='x'\ncommand=['true']\naliases=['']");
  _check_rejected("[[apps]]\nname='X'\nicon='x'\ncommand=['true']\naliases='x'");
}

void rejects_commands_that_cannot_run()
{
  for (const QByteArray command :
       {"[]", "['true', 5]", "['  ']", "'true'", R"(["x\u0000y"])"})
  {
    _check_rejected("[[apps]]\nname='X'\nicon='x'\ncommand=" + command);
  }
}

void rejects_icon_names_that_are_paths_or_files()
{
  for (const QByteArray icon : {"'../x'", "'x.svg'", R"("x\n")"}) {
    _check_rejected("[[apps]]\nname='X'\ncommand=['true']\nicon=" + icon);
  }
}

void rejects_apps_that_are_not_a_list()
{
  _check_rejected("apps = 5");
}

void missing_file_names_its_path()
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("absent.toml");
  const ryx::Result catalog = launcher::config::load_catalog(path);
  check(!catalog.has_value());
  const auto* failure =
      std::get_if<ryx::Failure<"CatalogReadFailed", launcher::config::ReadError,
                               "cannot read the app list">>(&catalog.error());
  check(failure != nullptr && failure->cause.message.contains(path));
}

void shipped_catalog_is_valid_and_every_app_has_an_icon()
{
  const QDir source(QStringLiteral(LAUNCHER_SOURCE_DIR));
  const ryx::Result apps =
      launcher::config::load_catalog(source.filePath("config/config.toml"));
  check(apps.has_value() && !apps->empty());
  const QString icons = source.filePath("../../../packages/icons/apps");
  for (const auto& app : *apps) {
    check(!launcher::resolve_icon({icons}, app.icon).isEmpty());
  }
}
}

int main()
{
  native_command_keeps_its_literal_arguments();
  apps_keep_the_order_of_the_file();
  web_app_opens_its_url_in_the_chosen_profile();
  aliases_are_optional();
  empty_catalog_is_valid();
  rejects_a_browser_that_cannot_open_app_windows();
  rejects_a_profile_that_leaves_the_browser_folder();
  rejects_urls_that_are_not_web_addresses();
  rejects_a_web_app_without_a_profile();
  rejects_fields_of_the_other_type();
  rejects_an_unknown_field();
  rejects_an_unknown_type();
  rejects_aliases_that_are_blank_or_not_a_list();
  rejects_commands_that_cannot_run();
  rejects_icon_names_that_are_paths_or_files();
  rejects_apps_that_are_not_a_list();
  missing_file_names_its_path();
  shipped_catalog_is_valid_and_every_app_has_an_icon();
}
