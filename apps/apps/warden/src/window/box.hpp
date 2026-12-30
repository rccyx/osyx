#ifndef WARDEN_WINDOW_BOX_HPP
#define WARDEN_WINDOW_BOX_HPP

#include "settings/live_theme.hpp"
#include "window/dialog.hpp"

#include <QObject>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <memory>

namespace warden {

class Box final : public QObject
{
  Q_OBJECT
private:
  osyx::settings::LiveTheme* _theme;
  std::unique_ptr<QQmlApplicationEngine> _engine;

public:
  explicit Box(osyx::settings::LiveTheme& theme);

  [[nodiscard]] QQuickWindow* window() const;
  void hide() const;
  void open(warden::Dialog* dialog);

Q_SIGNALS:
  void closed();

private:
  void _show(QQuickWindow& window);
  void _close();
};

}

#endif
