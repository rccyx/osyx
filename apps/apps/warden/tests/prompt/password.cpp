#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "prompt/prompt.hpp"

#include <QCoreApplication>
#include <QSignalSpy>
#include <QTest>

namespace {
using warden::Prompt;

void finger_still_works_while_typing()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.reader_is_ready();
  prompt.type();
  check(prompt.is_typing() && !polkit.idle() && polkit.count() == 1);
  polkit.finger_misses();
  check(prompt.is_typing());
  polkit.ends(true);
  check(prompt.is_accepted());
}

void finger_still_works_after_a_wrong_password()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.reader_is_ready();
  prompt.type();
  prompt.submit("nope");
  polkit.reader_is_ready();
  check(prompt.is_wrong() && !polkit.idle() && polkit.count() == 2);
  polkit.ends(false);
  check(prompt.is_wrong());
  check(QTest::qWaitFor([&polkit] { return polkit.count() == 3; }));
  polkit.reader_is_ready();
  check(prompt.is_wrong());
  polkit.ends(true);
  check(prompt.is_accepted());
}

void wrong_password_without_a_reader_keeps_saying_so()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.ends(false);
  prompt.submit("nope");
  polkit.refuses_password();
  polkit.ends(false);
  check(prompt.is_wrong() && !prompt.has_reader());
  QTest::qWait(700);
  check(prompt.is_wrong() && polkit.count() == 2);
}

void enter_opens_the_field_before_it_submits()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.reader_is_ready();
  prompt.submit({});
  check(prompt.is_typing() && !prompt.is_wrong() && polkit.count() == 1);
}

void empty_password_is_refused_without_asking_polkit()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  const QSignalSpy refused(&prompt, &Prompt::refused);
  prompt.start();
  polkit.ends(false);
  prompt.submit({});
  check(refused.size() == 1 && prompt.is_wrong() && polkit.count() == 1);
}

void wrong_password_stays_in_the_field()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  const QSignalSpy refused(&prompt, &Prompt::refused);
  prompt.start();
  polkit.reader_is_ready();
  prompt.type();
  prompt.submit("nope");
  check(prompt.is_busy() && polkit.last().password == "nope");
  polkit.refuses_password();
  check(refused.size() == 1 && prompt.is_wrong() && prompt.is_typing());
  check(prompt.placeholder() == "Wrong password, try again");
  QTest::qWait(700);
  check(prompt.is_wrong() && polkit.count() == 2);
}

void check_that_breaks_counts_as_wrong()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.ends(false);
  prompt.submit("right");
  polkit.ends(false);
  check(prompt.is_wrong() && !prompt.is_accepted());
}

void second_enter_waits_for_the_first_answer()
{
  const FakePolkit polkit;
  Prompt prompt(request(), polkit.door());
  prompt.start();
  polkit.ends(false);
  prompt.submit("right");
  prompt.submit("right");
  prompt.back();
  check(polkit.count() == 2);
  polkit.ends(true);
  check(prompt.is_accepted());
}

void field_names_another_account()
{
  const FakePolkit polkit;
  auto other = request();
  check(Prompt(other, polkit.door()).placeholder() == "Password");
  other.account = "alice";
  check(Prompt(other, polkit.door()).placeholder() == "Password for alice");
}

void missing_app_name_still_reads_well()
{
  const FakePolkit polkit;
  auto unknown = request();
  check(Prompt(unknown, polkit.door()).title() == "gparted needs admin rights");
  unknown.app.clear();
  check(Prompt(unknown, polkit.door()).title() == "An app needs admin rights");
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  finger_still_works_while_typing();
  finger_still_works_after_a_wrong_password();
  wrong_password_without_a_reader_keeps_saying_so();
  enter_opens_the_field_before_it_submits();
  empty_password_is_refused_without_asking_polkit();
  wrong_password_stays_in_the_field();
  check_that_breaks_counts_as_wrong();
  second_enter_waits_for_the_first_answer();
  field_names_another_account();
  missing_app_name_still_reads_well();
}
