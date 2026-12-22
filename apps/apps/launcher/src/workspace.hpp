#ifndef LAUNCHER_WORKSPACE_HPP
#define LAUNCHER_WORKSPACE_HPP

#include "catalog.hpp"

#include <QFileSystemWatcher>
#include <QObject>
#include <QTimer>
#include <QVariantList>
#include <QVariantMap>

namespace launcher {

struct WorkspaceConfig
{
  QVector<App> apps;
  QStringList icons;
  QString theme_path;
  Theme theme;
};

class Workspace final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QVariantList tiles READ tiles NOTIFY viewChanged)
  Q_PROPERTY(int page READ page NOTIFY viewChanged)
  Q_PROPERTY(int pageDirection READ page_direction NOTIFY viewChanged)
  Q_PROPERTY(int pageCount READ page_count NOTIFY viewChanged)
  Q_PROPERTY(int count READ count NOTIFY viewChanged)
  Q_PROPERTY(int total READ total CONSTANT)
  Q_PROPERTY(bool featured READ featured NOTIFY viewChanged)
  Q_PROPERTY(int selected READ selected NOTIFY selectionChanged)
  Q_PROPERTY(QVariantMap theme READ theme NOTIFY themeChanged)
  Q_PROPERTY(QString error READ error NOTIFY errorChanged)
private:
  Catalog _catalog;
  QStringList _icon_directories;
  QString _theme_path;
  Theme _theme;
  QString _theme_error;
  QString _error;
  int _selected{-1};
  int _page_direction{0};
  bool _closing{false};
  QFileSystemWatcher _theme_watcher;
  QTimer _theme_debounce;
  QTimer _theme_timer;

public:
  explicit Workspace(WorkspaceConfig config, QObject* parent = nullptr);

  [[nodiscard]] QVariantList tiles() const;
  [[nodiscard]] int page() const;
  [[nodiscard]] int page_direction() const;
  [[nodiscard]] int page_count() const;
  [[nodiscard]] int count() const;
  [[nodiscard]] int total() const;
  [[nodiscard]] bool featured() const;
  [[nodiscard]] int selected() const;
  [[nodiscard]] QVariantMap theme() const;
  [[nodiscard]] const QString& error() const;

  Q_INVOKABLE void search(const QString& query);
  Q_INVOKABLE void goTo(int requested);
  Q_INVOKABLE void step(int direction);
  Q_INVOKABLE void cycle(int direction);
  Q_INVOKABLE void move(int dx, int dy);
  Q_INVOKABLE void select(int index);
  Q_INVOKABLE void activate(int index = -1);
  Q_INVOKABLE void cancel();
  void reload_theme();

Q_SIGNALS:
  void viewChanged();
  void selectionChanged();
  void themeChanged();
  void errorChanged();
  void closeRequested();

private:
  void _watch_theme();
  void _set_page(int requested, int direction);
  void _reset_selection();
  void _set_error(QString error);
};

}

#endif
