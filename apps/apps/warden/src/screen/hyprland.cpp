#include "screen/hyprland.hpp"

#include "screen/view.hpp"

#include <QByteArray>
#include <QDir>
#include <QFile>
#include <QIODevice>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonValue>
#include <QLocalSocket>
#include <QStandardPaths>
#include <QString>
#include <QtCore/qtenvironmentvariables.h>
#include <cstdlib>
#include <memory>
#include <systemd/sd-login.h>
#include <type_traits>
#include <unistd.h>

namespace warden::screen {
namespace {

constexpr int LONGEST_ANSWER_MS = 500;

using Free = std::integral_constant<void (*)(void*), std::free>;

bool _desktop_is_in_front()
{
  char* session = nullptr;
  if (sd_uid_get_display(getuid(), &session) < 0) {
    return false;
  }
  const std::unique_ptr<char, Free> owned(session);
  return sd_session_is_active(session) > 0;
}

}

View ask_hyprland(const QString& socket)
{
  QLocalSocket hyprland;
  hyprland.connectToServer(socket);
  if (!hyprland.waitForConnected(LONGEST_ANSWER_MS)) {
    return View::away;
  }
  hyprland.write("j/locked");
  hyprland.waitForReadyRead(LONGEST_ANSWER_MS);
  const auto answer = QJsonDocument::fromJson(hyprland.readAll());
  const auto locked = answer.object().value("locked");
  return locked == QJsonValue(false) ? View::in_front : View::locked;
}

View look()
{
  const auto instance = qEnvironmentVariable("HYPRLAND_INSTANCE_SIGNATURE");
  if (instance.isEmpty() || !_desktop_is_in_front()) {
    return View::away;
  }
  const QDir runtime(
      QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation));
  return ask_hyprland(runtime.filePath("hypr/" + instance + "/.socket.sock"));
}

bool find_hyprland()
{
  const QDir folder(
      QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation) + "/hypr");
  const auto instances = folder.entryList(QDir::Dirs | QDir::NoDotAndDotDot);
  for (const auto& instance : instances) {
    QFile note(folder.filePath(instance + "/hyprland.lock"));
    const auto socket = folder.filePath(instance + "/.socket.sock");
    if (note.open(QIODevice::ReadOnly) && ask_hyprland(socket) != View::away) {
      qputenv("HYPRLAND_INSTANCE_SIGNATURE", instance.toUtf8());
      qputenv("WAYLAND_DISPLAY", note.readAll().split('\n').value(1));
      return true;
    }
  }
  return false;
}

}
