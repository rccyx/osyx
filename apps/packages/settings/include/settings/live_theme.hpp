#ifndef OSYX_SETTINGS_LIVE_THEME_HPP
#define OSYX_SETTINGS_LIVE_THEME_HPP

#include "settings/theme.hpp"

#include <QFileSystemWatcher>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantMap>

namespace osyx::settings {

class LiveTheme final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QVariantMap colors READ colors NOTIFY changed)
private:
  QString _path;
  Theme _theme;
  QString _problem;
  QFileSystemWatcher _watcher;
  QTimer _debounce;
  QTimer _retry;

public:
  LiveTheme(QString path, const Theme& theme);

  [[nodiscard]] QVariantMap colors() const;

Q_SIGNALS:
  void changed();

private:
  void _watch();
  void _reload();
  void _use(const Theme& theme);
  void _warn(const QString& problem);
};

}

#endif
