#ifndef POWYX_UI_SCENE_HPP
#define POWYX_UI_SCENE_HPP

#include "error.hpp"
#include "ui/controller.hpp"

#include <QQmlApplicationEngine>
#include <QQuickWindow>

namespace ui {

[[nodiscard]] yx::Result<QQuickWindow*> load(QQmlApplicationEngine& engine, Controller& controller);

} // namespace ui

#endif // POWYX_UI_SCENE_HPP
