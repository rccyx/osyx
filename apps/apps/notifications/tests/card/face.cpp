#include "card/face.hpp"

#include "harness/check.hpp"
#include "icons/icons.hpp"
#include "icons/names.hpp"
#include "settings/complaint.hpp"

#include <QByteArray>
#include <QDir>
#include <QFile>
#include <QIODevice>
#include <QList>
#include <QString>
#include <QTemporaryDir>
#include <QTemporaryFile>
#include <QUrl>
#include <QtCore/qtenvironmentvariables.h>

namespace {
osyx::icons::Icons _icons(const QString& yours)
{
  QList<osyx::icons::Folder> folders{
      {.path = yours,                                            .names = {}},
      {.path = NOTIFICATIONS_SOURCE_DIR "/../../packages/icons", .names = {}}
  };
  osyx::icons::read_names(folders, [](const osyx::settings::Complaint&) {});
  return osyx::icons::Icons(folders);
}

void _write(const QString& path, const QByteArray& content)
{
  QFile file(path);
  check(file.open(QIODevice::WriteOnly) && file.write(content) == content.size());
}

notifications::Face _face(const notifications::Sender& sender)
{
  static const auto icons = _icons("/no/such/folder");
  return notifications::find_face(sender, icons);
}

QString _site(const QString& site)
{
  return _face({.app = "Chromium", .site = site, .icon = {}, .title = "x"}).icon;
}

void a_website_shows_its_own_icon()
{
  const auto face =
      _face({.app = "Chromium", .site = "github.com", .icon = {}, .title = "CI"});
  check(face.icon == "github" && face.picture.isEmpty());
}

void a_product_of_a_website_shows_its_own_icon()
{
  check(_site("calendar.google.com") == "google-calendar");
  check(_site("teams.microsoft.com") == "microsoft-teams");
  check(_site("mail.google.com") == "gmail");
}

void a_website_cant_borrow_an_icon()
{
  const auto icons = _icons("/no/such/folder");
  check(icons.of_site("chase.com") == "chase");
  for (const auto* site : {"chase.example.org", "se.cha.com", "cha-se.com"}) {
    check(icons.of_site(site).isEmpty());
  }
}

void your_icons_win()
{
  const QTemporaryDir yours;
  check(QDir(yours.path()).mkpath("svg"));
  _write(yours.filePath("svg/XYZ.svg"), "<svg/>");
  _write(yours.filePath("svg/telegram.svg"), "<svg/>");
  _write(
      yours.filePath("icons.toml"),
      "[icons]\nxyz = ['XYZ Solutions', 'xyz.example.org']\ngitlab = ['GitHub']");
  const auto icons = _icons(yours.path());
  check(icons.of_program("xyz") == "XYZ");
  check(icons.of_program("XYZ Solutions") == "XYZ");
  check(icons.of_site("xyz.example.org") == "XYZ");
  check(icons.of_program("GitHub") == "gitlab");
  check(icons.of_program("network") == "wifi");
  check(icons.of_program("Voice Recorder") == "voice-recorder");
}

void a_broken_file_leaves_the_rest()
{
  const QTemporaryDir yours;
  for (const auto* broken :
       {"[icons]\ngithub = 'GitHub'", "[icons", "github = ['GitHub']"})
  {
    _write(yours.filePath("icons.toml"), broken);
    check(_icons(yours.path()).of_program("network") == "wifi");
  }
}

void a_website_nobody_knows_shows_what_it_sent()
{
  QTemporaryFile picture;
  check(picture.open());
  const auto face = _face({.app = "Chromium",
                           .site = "example.org",
                           .icon = picture.fileName(),
                           .title = "Hi"});
  check(face.icon.isEmpty());
  check(face.picture == QUrl::fromLocalFile(picture.fileName()));
}

void our_services_have_an_icon()
{
  for (const auto* app :
       {"battery", "network", "vpn", "usb", "disk", "heat", "audio", "cpu",
        "memory", "clock", "reminders", "secrets-sync", "settings"})
  {
    const auto face = _face({.app = app, .site = {}, .icon = {}, .title = "x"});
    check(!face.icon.isEmpty());
  }
}

void a_program_in_the_terminal_shows_its_own_icon()
{
  const QTemporaryDir data;
  check(QDir(data.path()).mkpath("applications"));
  QFile entry(data.filePath("applications/anyterm.desktop"));
  check(entry.open(QIODevice::WriteOnly));
  entry.write("[Desktop Entry]\nName=Any\nCategories=System;TerminalEmulator;\n");
  entry.close();
  qputenv("XDG_DATA_HOME", data.path().toUtf8());
  const auto face =
      _face({.app = "anyterm", .site = {}, .icon = {}, .title = "Telegram Desktop"});
  check(face.icon == "telegram");
}

void a_renamed_program_shows_the_icon_of_its_new_name()
{
  const QTemporaryDir data;
  check(QDir(data.path()).mkpath("applications"));
  QFile entry(data.filePath("applications/oldname.desktop"));
  check(entry.open(QIODevice::WriteOnly));
  entry.write("[Desktop Entry]\nName=Grok Build\n");
  entry.close();
  qputenv("XDG_DATA_HOME", data.path().toUtf8());
  const auto face =
      _face({.app = "OldName", .site = {}, .icon = {}, .title = "Agent error"});
  check(face.icon == "grok-build");
}

void anything_else_gets_the_first_letter()
{
  const auto face =
      _face({.app = "zellner", .site = {}, .icon = "/no/such.png", .title = "Hi"});
  check(face.icon.isEmpty() && face.picture.isEmpty() && face.letter == "Z");
}

void a_card_from_nobody_has_no_letter()
{
  for (const auto* app : {"", "notify-send"}) {
    const auto face = _face({.app = app, .site = {}, .icon = {}, .title = "Hi"});
    check(face.icon.isEmpty() && face.letter.isEmpty());
  }
}

void a_name_never_leaves_the_icons()
{
  const auto face =
      _face({.app = "../icons/github", .site = {}, .icon = {}, .title = "x"});
  check(face.icon.isEmpty());
}
}

int main()
{
  a_website_shows_its_own_icon();
  a_product_of_a_website_shows_its_own_icon();
  a_website_cant_borrow_an_icon();
  your_icons_win();
  a_broken_file_leaves_the_rest();
  a_website_nobody_knows_shows_what_it_sent();
  our_services_have_an_icon();
  a_program_in_the_terminal_shows_its_own_icon();
  a_renamed_program_shows_the_icon_of_its_new_name();
  anything_else_gets_the_first_letter();
  a_card_from_nobody_has_no_letter();
  a_name_never_leaves_the_icons();
}
