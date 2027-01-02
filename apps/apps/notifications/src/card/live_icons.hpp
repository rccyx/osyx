#ifndef NOTIFICATIONS_CARD_LIVE_ICONS_HPP
#define NOTIFICATIONS_CARD_LIVE_ICONS_HPP

#include "icons/icons.hpp"
#include "icons/names.hpp"

#include <QFileSystemWatcher>
#include <QList>
#include <QObject>
#include <QTimer>

namespace notifications {

class LiveIcons final : public QObject
{
  Q_OBJECT
private:
  QList<osyx::icons::Folder> _folders;
  osyx::icons::Icons _icons;
  QFileSystemWatcher _watcher;
  QTimer _debounce;

public:
  explicit LiveIcons(QList<osyx::icons::Folder> folders);

  [[nodiscard]] const osyx::icons::Icons& icons() const;

Q_SIGNALS:
  void changed();

private:
  void _watch();
  void _reload();
};

}

#endif
