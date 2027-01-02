#ifndef NOTIFICATIONS_WINDOW_SCREEN_HPP
#define NOTIFICATIONS_WINDOW_SCREEN_HPP

#include "center/center.hpp"
#include "popups/popups.hpp"
#include "settings/live_theme.hpp"
#include "window/stone.hpp"

#include <QObject>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QString>
#include <ryx/ryx.hpp>

namespace notifications {

struct Content
{
  Popups* popups;
  Center* center;
  osyx::settings::LiveTheme* theme;
  Stone* stone;
};

class Screen final : public QObject
{
  Q_OBJECT
private:
  QQmlApplicationEngine _engine;
  QQuickWindow* _popups{nullptr};
  QQuickWindow* _center{nullptr};

public:
  Screen();

  [[nodiscard]] QQuickWindow& popups() const;
  [[nodiscard]] QQuickWindow& center() const;

  [[nodiscard]] auto show(Content content)
  {
    return ryx::run<"WindowLoadFailed">(
               [this, content]() -> ryx::Result<void, QString> {
                 if (!_load(content)) {
                   return ryx::err(
                       QStringLiteral("expected the popups and the center"));
                 }
                 _put_on_top();
                 return ryx::ok();
               })
        .msg<"can't show the notifications">();
  }

private:
  [[nodiscard]] bool _load(Content content);
  void _put_on_top();
  Q_SLOT void _touch_only_cards() const;
};

}

#endif
