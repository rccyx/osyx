#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "prompt/prompt.hpp"

#include <QCoreApplication>
#include <QSignalSpy>
#include <QTest>

namespace {
using warden::Prompt;

void nothing_shows_until_the_reader_answers()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  const QSignalSpy shown(&prompt, &Prompt::shown);
  prompt.start();
  check(shown.isEmpty() && polkit.last().password.isEmpty());
  polkit.reader_is_ready();
  check(shown.size() == 1 && prompt.is_waiting() && prompt.has_reader());
}

void no_reader_goes_straight_to_the_password()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  const QSignalSpy shown(&prompt, &Prompt::shown);
  prompt.start();
  polkit.ends(false);
  check(shown.size() == 1 && prompt.is_typing() && !prompt.has_reader());
  prompt.toggle();
  prompt.back();
  check(prompt.is_typing() && polkit.count() == 1);
}

void reader_that_never_answers_ends_in_the_password()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  check(QTest::qWaitFor([&prompt] { return prompt.is_typing(); }));
  check(polkit.idle());
}

void missed_finger_says_so_and_waits_again()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.reader_is_ready();
  polkit.finger_misses();
  check(prompt.is_missed());
  check(prompt.reason() == "Didn't catch that, try again");
  check(QTest::qWaitFor([&prompt] { return prompt.is_waiting(); }));
  check(prompt.reason() == request().reason && polkit.count() == 1);
}

void finger_timeout_restarts_the_wait_quietly()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.reader_is_ready();
  polkit.ends(false);
  check(prompt.is_waiting());
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 2; }));
  check(prompt.is_waiting() && polkit.last().password.isEmpty());
}

void busy_reader_is_tried_again()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.reader_is_ready();
  prompt.type();
  prompt.back();
  polkit.ends(false);
  check(prompt.is_waiting() && prompt.has_reader());
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 2; }));
}

void accepted_finger_finishes_once_and_closes()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  const QSignalSpy finished(&prompt, &Prompt::finished);
  QSignalSpy closed(&prompt, &Prompt::closeRequested);
  prompt.start();
  polkit.reader_is_ready();
  polkit.ends(true);
  check(prompt.is_accepted() && finished.size() == 1 && closed.isEmpty());
  check(closed.wait());
  prompt.cancel();
  check(finished.size() == 1);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  nothing_shows_until_the_reader_answers();
  no_reader_goes_straight_to_the_password();
  reader_that_never_answers_ends_in_the_password();
  missed_finger_says_so_and_waits_again();
  finger_timeout_restarts_the_wait_quietly();
  busy_reader_is_tried_again();
  accepted_finger_finishes_once_and_closes();
}
