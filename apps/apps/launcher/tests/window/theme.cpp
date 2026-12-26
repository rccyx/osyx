#include "harness/check.hpp"
#include "harness/file.hpp"
#include "window/overlay.hpp"

#include <QColor>
#include <QFile>
#include <QGuiApplication>
#include <QTest>

namespace {
bool _turns(Overlay& overlay, const QColor& color)
{
  return QTest::qWaitFor(
      [&overlay, &color] {
        return overlay.workspace().theme()["foreground"].value<QColor>() == color;
      },
      3000);
}

void saved_theme_shows_up_while_open()
{
  Overlay overlay(numbered_apps(1));
  write_file(overlay.theme_path(), palette("#22aa33"));
  check(_turns(overlay, "#22aa33"));
}

void broken_theme_keeps_the_last_good_one()
{
  Overlay overlay(numbered_apps(1));
  write_file(overlay.theme_path(), palette("#22aa33"));
  check(_turns(overlay, "#22aa33"));
  write_file(overlay.theme_path(), "broken");
  QTest::qWait(100);
  check(_turns(overlay, "#22aa33"));
}

void deleted_theme_comes_back_when_it_is_written_again()
{
  Overlay overlay(numbered_apps(1));
  check(QFile::remove(overlay.theme_path()));
  QTest::qWait(100);
  check(_turns(overlay, "#ffffff"));
  write_file(overlay.theme_path(), palette("#4488cc"));
  check(_turns(overlay, "#4488cc"));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  saved_theme_shows_up_while_open();
  broken_theme_keeps_the_last_good_one();
  deleted_theme_comes_back_when_it_is_written_again();
}
