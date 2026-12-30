#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "prompt/line.hpp"
#include "window/desk.hpp"

#include <QGuiApplication>
#include <QSignalSpy>
#include <QTimer>
#include <QtCore/qtresource.h>
#include <sysexits.h>

namespace {
void box_that_cannot_load_ends_warden_without_an_answer()
{
  Desk desk;
  const QSignalSpy declined(&desk.line(), &warden::Line::declined);
  const QSignalSpy finished(&desk.line(), &warden::Line::finished);
  desk.line().add(request("one"));
  desk.line().add(request("two"));
  QTimer::singleShot(0, [&desk] { desk.polkit().reader_is_ready(); });
  check(QGuiApplication::exec() == EX_SOFTWARE);
  check(declined.isEmpty() && finished.isEmpty());
  check(desk.window() == nullptr && desk.polkit().count() == 1);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  Q_CLEANUP_RESOURCE(warden_qml);
  box_that_cannot_load_ends_warden_without_an_answer();
}
