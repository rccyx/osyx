#include "card/live_icons.hpp"

#include "icons/icons.hpp"
#include "icons/names.hpp"
#include "settings/complaint.hpp"

#include <QFileInfo>
#include <QFileSystemWatcher>
#include <QList>
#include <QObject>
#include <QTimer>
#include <QtCore/qtmetamacros.h>
#include <utility>

namespace notifications {

LiveIcons::LiveIcons(QList<osyx::icons::Folder> folders)
    : _folders(std::move(folders))
{
  _debounce.setSingleShot(true);
  _debounce.setInterval(40);
  connect(&_debounce, &QTimer::timeout, this, &LiveIcons::_reload);
  const auto touched = [this] {
    _debounce.start();
  };
  connect(&_watcher, &QFileSystemWatcher::fileChanged, this, touched);
  connect(&_watcher, &QFileSystemWatcher::directoryChanged, this, touched);
  _reload();
}

const osyx::icons::Icons& LiveIcons::icons() const
{
  return _icons;
}

void LiveIcons::_watch()
{
  for (const auto& folder : _folders) {
    for (const auto& path : {folder.path, osyx::icons::names_file(folder),
                             osyx::icons::pictures_folder(folder)})
    {
      if (!path.startsWith(':') && QFileInfo::exists(path)) {
        static_cast<void>(_watcher.addPath(path));
      }
    }
  }
}

void LiveIcons::_reload()
{
  _watch();
  osyx::icons::read_names(_folders, osyx::settings::complain);
  _icons = osyx::icons::Icons(_folders);
  Q_EMIT changed();
}

}
