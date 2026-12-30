#include "prompt/line.hpp"

#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "prompt/prompt.hpp"
#include "screen/view.hpp"

#include <QCoreApplication>
#include <QObject>
#include <QSignalSpy>
#include <QTest>

namespace {
using warden::Line;
using warden::View;

View in_front()
{
  return View::in_front;
}

void second_request_waits_for_the_first()
{
  const FakePolkit polkit;
  Line line(polkit.door(), in_front);
  const QSignalSpy opened(&line, &Line::opened);
  const QSignalSpy finished(&line, &Line::finished);
  line.add(request("one"));
  line.add(request("two"));
  polkit.reader_is_ready();
  check(polkit.count() == 1 && opened.size() == 1);
  polkit.ends(true);
  check(finished.size() == 1 && finished.at(0).at(0).toString() == "one");
  check(polkit.count() == 1);
  line.advance();
  line.add(request("three"));
  QTest::qWait(500);
  check(polkit.count() == 1);
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 2; }));
  check(polkit.last().cookie == "two");
  polkit.reader_is_ready();
  check(opened.size() == 2);
}

void closed_window_refuses_its_request()
{
  const FakePolkit polkit;
  Line line(polkit.door(), in_front);
  const QSignalSpy finished(&line, &Line::finished);
  const QSignalSpy declined(&line, &Line::declined);
  line.add(request("one"));
  polkit.reader_is_ready();
  line.advance();
  check(finished.size() == 1 && polkit.idle());
  check(declined.isEmpty());
}

void polkit_cancelling_refuses_everyone_in_line()
{
  const FakePolkit polkit;
  Line line(polkit.door(), in_front);
  const QSignalSpy finished(&line, &Line::finished);
  const QSignalSpy declined(&line, &Line::declined);
  line.add(request("one"));
  line.add(request("two"));
  polkit.reader_is_ready();
  line.refuse_all();
  check(finished.size() == 2 && polkit.idle());
  check(declined.isEmpty());
  line.advance();
  check(polkit.count() == 1);
}

void cancelled_before_it_shows_lets_the_next_one_in()
{
  const FakePolkit polkit;
  Line line(polkit.door(), in_front);
  const QSignalSpy opened(&line, &Line::opened);
  line.add(request("one"));
  line.refuse_all();
  line.add(request("two"));
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 2; }));
  check(opened.isEmpty() && polkit.last().cookie == "two");
}

void locked_screen_waits_for_you()
{
  const FakePolkit polkit;
  auto view = View::locked;
  Line line(polkit.door(), [&view] { return view; });
  const QSignalSpy finished(&line, &Line::finished);
  line.add(request("one"));
  line.add(request("two"));
  QTest::qWait(600);
  check(polkit.count() == 0 && finished.isEmpty());
  view = View::in_front;
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 1; }));
  check(polkit.last().cookie == "one");
}

void locking_lets_go_of_the_reader_and_comes_back()
{
  const FakePolkit polkit;
  auto view = View::in_front;
  Line line(polkit.door(), [&view] { return view; });
  const QSignalSpy finished(&line, &Line::finished);
  const QSignalSpy declined(&line, &Line::declined);
  const QSignalSpy withdrawn(&line, &Line::withdrawn);
  line.add(request("one"));
  polkit.reader_is_ready();
  view = View::locked;
  check(QTest::qWaitFor([&polkit] { return polkit.idle(); }));
  check(withdrawn.size() == 1);
  line.advance();
  QTest::qWait(400);
  check(polkit.count() == 1 && finished.isEmpty() && declined.isEmpty());
  view = View::in_front;
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 2; }));
  check(polkit.last().cookie == "one");
}

void refused_request_never_comes_back()
{
  const FakePolkit polkit;
  auto view = View::in_front;
  Line line(polkit.door(), [&view] { return view; });
  warden::Prompt* prompt = nullptr;
  QObject::connect(&line, &Line::opened, &line,
                   [&prompt](warden::Prompt* opened) { prompt = opened; });
  line.add(request("one"));
  polkit.reader_is_ready();
  check(prompt != nullptr);
  prompt->cancel();
  view = View::locked;
  QTest::qWait(400);
  line.advance();
  view = View::in_front;
  QTest::qWait(400);
  check(polkit.count() == 1);
}

void plain_console_is_left_to_the_terminal()
{
  const FakePolkit polkit;
  auto view = View::away;
  Line line(polkit.door(), [&view] { return view; });
  const QSignalSpy finished(&line, &Line::finished);
  const QSignalSpy declined(&line, &Line::declined);
  line.add(request("one"));
  check(polkit.count() == 0 && finished.size() == 1);
  view = View::in_front;
  line.add(request("two"));
  view = View::away;
  check(QTest::qWaitFor([&finished] { return finished.size() == 2; }));
  check(polkit.idle() && declined.isEmpty());
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  second_request_waits_for_the_first();
  closed_window_refuses_its_request();
  polkit_cancelling_refuses_everyone_in_line();
  cancelled_before_it_shows_lets_the_next_one_in();
  locked_screen_waits_for_you();
  locking_lets_go_of_the_reader_and_comes_back();
  refused_request_never_comes_back();
  plain_console_is_left_to_the_terminal();
}
