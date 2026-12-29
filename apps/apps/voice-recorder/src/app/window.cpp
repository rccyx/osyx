#include "app/window.hpp"

#include "app/live_theme.hpp"
#include "app/qml_types.hpp"
#include "audio/pulse/server.hpp"
#include "config/config.hpp"
#include "diagnostic.hpp"
#include "editor/editor.hpp"
#include "library/library.hpp"
#include "player/player.hpp"
#include "recorder/recorder.hpp"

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
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace voice {
namespace {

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

}

int open_window(const Settings& settings)
{
  register_types();
  LiveTheme look(config::folder() + "/theme.toml", settings.theme);
  audio::pulse::Server server;
  Library library({.recordings = settings.recordings, .cache = _cache_path()});
  Recorder recorder(server, library);
  Player player(server, library);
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
  engine.setInitialProperties({
      {"look",     QVariant::fromValue(&look)    },
      {"library",  QVariant::fromValue(&library) },
      {"recorder", QVariant::fromValue(&recorder)},
      {"player",   QVariant::fromValue(&player)  },
      {"editor",   QVariant::fromValue(&editor)  }
  });
  return _load_window(engine).match(
      [] { return QGuiApplication::exec(); },
      ryx::on<"WindowLoadFailed">(diagnostic::exits_with(EX_SOFTWARE)));
}

}
