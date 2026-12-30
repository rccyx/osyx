#include "gpg/app.hpp"

#include "app/setup.hpp"
#include "gpg/question.hpp"
#include "gpg/server.hpp"
#include "gpg/session.hpp"
#include "screen/hyprland.hpp"
#include "screen/turn.hpp"
#include "screen/view.hpp"
#include "settings/failure.hpp"
#include "settings/live_theme.hpp"
#include "settings/theme.hpp"

#include <QCoreApplication>
#include <QGuiApplication>
#include <QObject>
#include <QString>
#include <QtCore/qtenvironmentvariables.h>
#include <QtLogging>
#include <optional>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <unistd.h>

namespace warden::gpg {
namespace {

using osyx::settings::exits_with;
using osyx::settings::LiveTheme;
using osyx::settings::Theme;

constexpr const char* TERMINAL_BOX = "/usr/bin/pinentry-curses";
constexpr Pipe GPG{.in = STDIN_FILENO, .out = STDOUT_FILENO};

auto _ask_in_terminal(char** arguments)
{
  return ryx::run<"TerminalUnavailable">(
             [arguments]() -> ryx::Result<void, QString> {
               execv(TERMINAL_BOX, arguments);
               return ryx::err(qt_error_string());
             })
      .msg<"can't ask in the terminal">()
      .ctx(QString(TERMINAL_BOX));
}

bool _can_be_seen(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  const auto wishes = qEnvironmentVariable("PINENTRY_USER_DATA");
  return !wishes.contains("USE_CURSES=1") && screen::find_hyprland() &&
         screen::look() != View::away;
}

int _answer(LiveTheme& theme)
{
  const auto turn = screen::turns();
  Session session(theme,
                  {.look = screen::in_turn(turn, screen::look), .gpg = GPG.in});
  QObject::connect(&session, &Session::closed, &session,
                   [turn] { turn->unlock(); });
  Conversation conversation{
      .ask =
          [&session](const Question& question) { return session.ask(question); },
      .question = {}};
  const auto status =
      serve(GPG, conversation)
          .match([] { return EX_OK; },
                 ryx::on<"GpgUnreachable">(exits_with(EX_PROTOCOL)),
                 ryx::on<"GpgMisunderstood">(exits_with(EX_PROTOCOL)));
  session.finish();
  return status;
}

std::optional<int> _ask_on_screen()
{
  const auto no_box = [](const auto& failure) -> std::optional<int> {
    exits_with(EX_UNAVAILABLE)(failure);
    return std::nullopt;
  };
  const auto path = theme_path();
  return protect_memory()
      .next(check_platform)
      .next([&path] { return osyx::settings::load_theme(path); })
      .match(
          [&path](const Theme& theme) -> std::optional<int> {
            LiveTheme live(path, theme);
            return _answer(live);
          },
          ryx::on<"MemoryUnprotected">(no_box),
          ryx::on<"UnsupportedPlatform">(no_box),
          ryx::on<"ThemeUnreadable">(no_box), ryx::on<"ThemeInvalid">(no_box));
}

}

int run(int /*argc*/, char** argv)
{
  QCoreApplication::setApplicationName("warden-gpg");
  int only_name = 1;
  if (_can_be_seen(only_name, argv)) {
    if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM")) {
      qputenv("QT_QPA_PLATFORM", "wayland");
    }
    const QGuiApplication app(only_name, argv);
    QGuiApplication::setQuitOnLastWindowClosed(false);
    if (const auto status = _ask_on_screen()) {
      return *status;
    }
  }
  return _ask_in_terminal(argv).match(
      [] { return EX_OK; },
      ryx::on<"TerminalUnavailable">(exits_with(EX_UNAVAILABLE)));
}

}
