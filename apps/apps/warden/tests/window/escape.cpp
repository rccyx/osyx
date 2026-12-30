#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "prompt/line.hpp"
#include "window/desk.hpp"

#include <QGuiApplication>
#include <QSignalSpy>
#include <Qt>

namespace {
void escape_refuses_only_the_open_request()
{
  Desk desk;
  const QSignalSpy declined(&desk.line(), &warden::Line::declined);
  const QSignalSpy finished(&desk.line(), &warden::Line::finished);
  desk.line().add(request("one"));
  desk.line().add(request("two"));
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
  desk.press(Qt::Key_Escape);
  check(declined.size() == 1 && declined.at(0).at(0).toString() == "4242");
  check(finished.size() == 1 && finished.at(0).at(0).toString() == "one");
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  escape_refuses_only_the_open_request();
}
