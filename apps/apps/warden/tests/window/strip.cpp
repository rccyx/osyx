#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "screen/view.hpp"
#include "window/desk.hpp"

#include <QColor>
#include <QFile>
#include <QGuiApplication>
#include <QQuickWindow>
#include <QString>
#include <QTest>
#include <Qt>
#include <QtNumeric>
#include <QtTypes>

namespace {
constexpr qreal FIELD = 262;

void _open(Desk& desk)
{
  desk.line().add(request());
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
}

QString _mark(const Desk& desk)
{
  auto name = desk.item("mark")->property("name").toString();
  check(QFile::exists(":/icons/svg/" + name + ".svg"));
  return name;
}

void strip_widens_for_the_password()
{
  Desk desk;
  _open(desk);
  const auto waiting = desk.item("strip")->width();
  desk.press(Qt::Key_Tab);
  check(QTest::qWaitFor([&desk, waiting] {
    return qFuzzyCompare(desk.item("strip")->width(), waiting + FIELD);
  }));
}

void window_leaves_the_rest_of_the_screen_alone()
{
  Desk desk;
  _open(desk);
  check(desk.window()->width() == 790 && desk.window()->height() == 118);
}

void no_reader_shows_a_lock()
{
  Desk desk;
  desk.line().add(request());
  desk.polkit().ends(false);
  desk.wait_until_open();
  check(_mark(desk) == "lock" && desk.item("mark")->isVisible());
}

void reader_shows_a_fingerprint()
{
  Desk desk;
  _open(desk);
  check(_mark(desk) == "fingerprint");
  desk.press(Qt::Key_H);
  check(_mark(desk) == "fingerprint");
}

void lock_glows_while_the_password_is_checked()
{
  Desk desk;
  desk.line().add(request());
  desk.polkit().ends(false);
  desk.wait_until_open();
  const auto* mark = desk.item("mark")->parentItem()->parentItem();
  desk.press(Qt::Key_H);
  check(qFuzzyIsNull(mark->property("pulse").toReal()));
  desk.press(Qt::Key_Return);
  check(
      QTest::qWaitFor([mark] { return mark->property("pulse").toReal() > 0.5; }));
  check(qFuzzyIsNull(mark->rotation()));
}

void screen_behind_clears_when_it_leaves()
{
  Desk desk;
  _open(desk);
  auto* veil = desk.window()->property("veil").value<QQuickWindow*>();
  check(veil != nullptr && veil->isVisible());
  desk.press(Qt::Key_Escape);
  check(!veil->isVisible());
}

void missed_finger_turns_the_reason_red()
{
  Desk desk;
  desk.line().add(request());
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
  desk.polkit().finger_misses();
  check(desk.item("reason")->property("color").value<QColor>() ==
        QColor("#ffa3a3"));
}

void long_text_stays_inside_the_strip()
{
  Desk desk;
  auto wordy = request();
  wordy.app = QString(300, 'a');
  wordy.reason = QString("words and <b>more</b> words ").repeated(50);
  desk.line().add(wordy);
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
  auto* reason = desk.item("reason");
  check(desk.item("title")->width() <= 440 && reason->width() <= 440);
  check(reason->height() < 80 && !reason->property("truncated").toBool());
}

QString _reason_for(const QString& command)
{
  Desk desk;
  auto wordy = request();
  wordy.reason = command;
  desk.line().add(wordy);
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
  check(!desk.item("reason")->property("truncated").toBool());
  return desk.item("reason")->property("text").toString();
}

void command_that_fits_is_shown_whole()
{
  const auto command =
      QString("Running sudo apt-get install ") + QString("ripgrep ").repeated(15);
  check(_reason_for(command) == command);
}

void long_command_keeps_its_start_and_its_end()
{
  for (const auto* filler : {"harmless ", "W", "i", "WWWWWWWWWWWWWWWWWWWW/"}) {
    const auto shown = _reason_for("Running sudo sh -c '" +
                                   QString(filler).repeated(2000) + "; rm -rf /'");
    check(shown.startsWith("Running sudo sh -c") && shown.contains(" ... "));
    check(shown.endsWith("; rm -rf /'"));
  }
}

void locked_screen_takes_the_box_away_and_brings_it_back()
{
  Desk desk;
  _open(desk);
  desk.look(warden::View::locked);
  check(QTest::qWaitFor([&desk] { return desk.window() == nullptr; }));
  check(desk.polkit().idle());
  desk.look(warden::View::in_front);
  check(QTest::qWaitFor([&desk] { return desk.polkit().count() == 2; }));
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  strip_widens_for_the_password();
  window_leaves_the_rest_of_the_screen_alone();
  no_reader_shows_a_lock();
  reader_shows_a_fingerprint();
  lock_glows_while_the_password_is_checked();
  screen_behind_clears_when_it_leaves();
  missed_finger_turns_the_reason_red();
  long_text_stays_inside_the_strip();
  command_that_fits_is_shown_whole();
  long_command_keeps_its_start_and_its_end();
  locked_screen_takes_the_box_away_and_brings_it_back();
}
