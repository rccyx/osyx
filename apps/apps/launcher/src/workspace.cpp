#include "workspace.hpp"

#include "catalog.hpp"
#include "config/config.hpp"
#include "icons.hpp"
#include "process.hpp"

#include <QDebug>
#include <QDir>
#include <QFileInfo>
#include <QFileSystemWatcher>
#include <QObject>
#include <QVariant>
#include <QtCore/qcontainerfwd.h>
#include <QtCore/qtmetamacros.h>
#include <QtLogging>
#include <algorithm>
#include <ryx/ryx.hpp>
#include <utility>

namespace launcher {

Workspace::Workspace(WorkspaceConfig config, QObject* parent)
    : QObject(parent)
    , _catalog(std::move(config.apps))
    , _icon_directories(std::move(config.icons))
    , _theme_path(std::move(config.theme_path))
    , _theme(config.theme)
{
  _theme_debounce.setSingleShot(true);
  _theme_debounce.setInterval(40);
  connect(&_theme_debounce, &QTimer::timeout, this, &Workspace::reload_theme);
  const auto changed = [this](const QString&) {
    _theme_debounce.start();
  };
  connect(&_theme_watcher, &QFileSystemWatcher::fileChanged, this, changed);
  connect(&_theme_watcher, &QFileSystemWatcher::directoryChanged, this, changed);
  _watch_theme();
  _theme_timer.setInterval(1500);
  connect(&_theme_timer, &QTimer::timeout, this, &Workspace::reload_theme);
  _theme_timer.start();
}

QVariantList Workspace::tiles() const
{
  QVariantList result;
  const auto visible = _catalog.visible_count();
  result.reserve(visible);
  for (int i = 0; i < visible; ++i) {
    const auto* app = _catalog.at(i);
    const auto tile = _catalog.tile(i);
    const bool has_icon = !resolve_icon(_icon_directories, app->icon).isEmpty();
    result.push_back(QVariantMap{
        {"name",      app->name                       },
        {"icon",      has_icon ? app->icon : QString{}},
        {"column",    tile.x()                        },
        {"row",       tile.y()                        },
        {"columns",   tile.width()                    },
        {"rows",      tile.height()                   },
        {"prominent", _catalog.featured() && i < 2    },
        {"compact",   _catalog.featured() && i >= 5   },
    });
  }
  return result;
}

int Workspace::page() const
{
  return _catalog.page();
}
int Workspace::page_direction() const
{
  return _page_direction;
}
int Workspace::page_count() const
{
  return _catalog.pages();
}
int Workspace::count() const
{
  return _catalog.count();
}
int Workspace::total() const
{
  return _catalog.total();
}
bool Workspace::featured() const
{
  return _catalog.featured();
}
int Workspace::selected() const
{
  return _selected;
}
const QString& Workspace::error() const
{
  return _error;
}

QVariantMap Workspace::theme() const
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

void Workspace::_reset_selection()
{
  const auto next = _catalog.searching() && _catalog.visible_count() > 0 ? 0 : -1;
  if (_selected != next) {
    _selected = next;
    Q_EMIT selectionChanged();
  }
}

void Workspace::_set_error(QString error)
{
  if (error != _error) {
    _error = std::move(error);
    Q_EMIT errorChanged();
  }
}

void Workspace::search(const QString& query)
{
  _catalog.search(query);
  _page_direction = 0;
  _reset_selection();
  _set_error({});
  Q_EMIT viewChanged();
}

void Workspace::goTo(int requested)
{
  _set_page(requested, requested > page() ? 1 : -1);
}

void Workspace::_set_page(int requested, int direction)
{
  const auto previous = page();
  _catalog.set_page(requested);
  if (page() != previous) {
    _page_direction = direction;
    _reset_selection();
    _set_error({});
    Q_EMIT viewChanged();
  }
}

void Workspace::step(int direction)
{
  if (direction == 0) {
    return;
  }
  const auto pages = page_count();
  const auto delta = direction > 0 ? 1 : -1;
  _set_page((page() + delta + pages) % pages, delta);
}

void Workspace::cycle(int direction)
{
  if (!_catalog.searching()) {
    step(direction);
    return;
  }
  if (direction == 0 || count() == 0) {
    return;
  }
  const auto delta = direction > 0 ? 1 : -1;
  const auto current = (page() * PAGE_SIZE) + std::max(0, _selected);
  const auto next = (current + delta + count()) % count();
  _set_page(next / PAGE_SIZE, delta);
  select(next % PAGE_SIZE);
}

void Workspace::select(int index)
{
  if (_catalog.at(index) != nullptr && _selected != index) {
    _selected = index;
    Q_EMIT selectionChanged();
  }
}

void Workspace::move(int dx, int dy)
{
  select(_catalog.neighbor(_selected, QPoint(dx, dy)));
}

void Workspace::activate(int index)
{
  if (_closing) {
    return;
  }
  const auto fallback = std::max(0, _selected);
  const auto* app = _catalog.at(index < 0 ? fallback : index);
  if (app == nullptr) {
    return;
  }
  const auto launched = launch(*app);
  if (!launched) {
    _set_error(launched.error().message);
    return;
  }
  cancel();
}

void Workspace::cancel()
{
  if (!_closing) {
    _closing = true;
    Q_EMIT closeRequested();
  }
}

void Workspace::_watch_theme()
{
  const auto directory = QFileInfo(_theme_path).absolutePath();
  if (QFileInfo(directory).isDir() &&
      !_theme_watcher.directories().contains(directory))
  {
    static_cast<void>(_theme_watcher.addPath(directory));
  }
  if (QFileInfo(_theme_path).isFile() &&
      !_theme_watcher.files().contains(_theme_path))
  {
    static_cast<void>(_theme_watcher.addPath(_theme_path));
  }
}

void Workspace::reload_theme()
{
  _watch_theme();
  if (!QFileInfo::exists(_theme_path)) {
    return;
  }
  const auto warn = [this](const QString& message) {
    if (_theme_error != message) {
      _theme_error = message;
      qWarning().noquote() << _theme_error;
    }
  };
  config::load_theme(_theme_path)
      .match(
          [this](const Theme& theme) {
            _theme_error.clear();
            if (theme != _theme) {
              _theme = theme;
              Q_EMIT themeChanged();
            }
          },
          ryx::on<"ThemeReadFailed">(
              [&](const auto& error) { warn(error.cause.message); }),
          ryx::on<"ThemeInvalid">([&](const auto& error) { warn(error.cause); }));
}

}
