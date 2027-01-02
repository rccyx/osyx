#include "app/window.hpp"

#include "app/qml_types.hpp"
#include "audio/audio.hpp"
#include "config.hpp"
#include "editor/editor.hpp"
#include "icons/names.hpp"
#include "icons/pictures.hpp"
#include "library/library.hpp"
#include "player/player.hpp"
#include "recorder/recorder.hpp"
#include "settings/failure.hpp"
#include "settings/live_theme.hpp"

#include <QGuiApplication>
#include <QObject>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QStandardPaths>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <array>
#include <cstdlib>
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace voice {
namespace {

using osyx::settings::exits_with;

QString _cache_path()
{
  return QStandardPaths::writableLocation(QStandardPaths::GenericStateLocation) +
         "/osyx/voice-recorder/recordings.db";
}

auto _load_window(QQmlApplicationEngine& engine)
{
  return ryx::run<"WindowLoadFailed">([&engine]() -> ryx::Result<void, QString> {
           engine.load(QUrl("qrc:/ui/Main.qml"));
           if (engine.rootObjects().size() != 1) {
             return ryx::err(QStringLiteral("expected one window"));
           }
           return ryx::ok();
         })
      .msg<"can't load the window">();
}

auto _run_events()
{
  return ryx::run<"EventLoopFailed">([]() -> ryx::Result<void, int> {
           const auto status = QGuiApplication::exec();
           if (status != EXIT_SUCCESS) {
             return ryx::err(status);
           }
           return ryx::ok();
         })
      .msg<"the Qt event loop exited with status">();
}

}

int open_window(const Settings& settings)
{
  register_types();
  osyx::settings::LiveTheme look(config::path("theme.toml"), settings.theme);
  audio::Audio audio;
  Library library({.recordings = settings.recordings, .cache = _cache_path()});
  Recorder recorder(audio, library);
  Player player(audio, library);
  Editor editor(player, library);
  QObject::connect(qApp, &QGuiApplication::aboutToQuit, &recorder,
                   &Recorder::finish);
  for (QObject* object :
       std::array<QObject*, 5>{&look, &library, &recorder, &player, &editor})
  {
    QQmlEngine::setObjectOwnership(object, QQmlEngine::CppOwnership);
  }
  QQuickWindow::setDefaultAlphaBuffer(true);
  QQmlApplicationEngine engine;
  osyx::icons::show_icons(engine, osyx::icons::folders());
  engine.setInitialProperties({
      {"look",     QVariant::fromValue(&look)    },
      {"library",  QVariant::fromValue(&library) },
      {"recorder", QVariant::fromValue(&recorder)},
      {"player",   QVariant::fromValue(&player)  },
      {"editor",   QVariant::fromValue(&editor)  }
  });
  return _load_window(engine)
      .next(_run_events)
      .match([] { return EX_OK; },
             ryx::on<"WindowLoadFailed">(exits_with(EX_SOFTWARE)),
             ryx::on<"EventLoopFailed">(exits_with(EX_SOFTWARE)));
}

}
