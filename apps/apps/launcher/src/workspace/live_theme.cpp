#include "workspace/live_theme.hpp"

#include "config/config.hpp"
#include "diagnostic.hpp"

#include <QDebug>
#include <QFileInfo>
#include <QFileSystemWatcher>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantMap>
#include <QtCore/qtmetamacros.h>
#include <QtLogging>
#include <ryx/ryx.hpp>
#include <utility>

namespace launcher {

LiveTheme::LiveTheme(QString path, const Theme& theme)
    : _path(std::move(path))
    , _theme(theme)
{
  _debounce.setSingleShot(true);
  _debounce.setInterval(40);
  connect(&_debounce, &QTimer::timeout, this, &LiveTheme::_reload);
  const auto touched = [this] {
    _debounce.start();
  };
  connect(&_watcher, &QFileSystemWatcher::fileChanged, this, touched);
  connect(&_watcher, &QFileSystemWatcher::directoryChanged, this, touched);
  _watch();
  _retry.setInterval(1500);
  connect(&_retry, &QTimer::timeout, this, &LiveTheme::_reload);
  _retry.start();
}

QVariantMap LiveTheme::colors() const
{
  return {
      {"background", _theme.background},
      {"surface",    _theme.surface   },
      {"foreground", _theme.foreground},
      {"muted",      _theme.muted     },
      {"accent",     _theme.accent    },
      {"border",     _theme.border    }
  };
}

void LiveTheme::_watch()
{
  const auto directory = QFileInfo(_path).absolutePath();
  if (QFileInfo(directory).isDir() && !_watcher.directories().contains(directory))
  {
    static_cast<void>(_watcher.addPath(directory));
  }
  if (QFileInfo(_path).isFile() && !_watcher.files().contains(_path)) {
    static_cast<void>(_watcher.addPath(_path));
  }
}

void LiveTheme::_reload()
{
  _watch();
  if (!QFileInfo::exists(_path)) {
    return;
  }
  const auto warn = [this](const auto& failure) {
    _warn(diagnostic::describe(failure));
  };
  config::load_theme(_path).match([this](const Theme& theme) { _use(theme); },
                                  ryx::on<"ThemeUnreadable">(warn),
                                  ryx::on<"ThemeInvalid">(warn));
}

void LiveTheme::_use(const Theme& theme)
{
  _problem.clear();
  if (theme != _theme) {
    _theme = theme;
    Q_EMIT changed();
  }
}

void LiveTheme::_warn(const QString& problem)
{
  if (problem != _problem) {
    _problem = problem;
    qWarning().noquote() << "launcher:" << _problem;
  }
}

}
