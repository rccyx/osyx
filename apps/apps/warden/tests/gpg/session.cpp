#include "gpg/session.hpp"

#include "gpg/question.hpp"
#include "harness/check.hpp"
#include "harness/item.hpp"
#include "screen/view.hpp"
#include "settings/live_theme.hpp"

#include <QFile>
#include <QGuiApplication>
#include <QQuickItem>
#include <QQuickWindow>
#include <QString>
#include <QTemporaryDir>
#include <QTest>
#include <QTimer>
#include <Qt>
#include <QtNumeric>
#include <array>
#include <chrono>
#include <fcntl.h>
#include <functional>
#include <unistd.h>

namespace {
using warden::View;
using warden::gpg::Answer;
using warden::gpg::Kind;
using warden::gpg::Question;
using warden::gpg::Reply;
using warden::gpg::Session;

Question choice(const QString& yes = {}, const QString& no = {})
{
  Question question;
  question.kind = Kind::choice;
  question.yes = yes;
  question.no = no;
  return question;
}

class Gpg final
{
private:
  QTemporaryDir _folder;
  std::array<int, 2> _pipe{};
  osyx::settings::LiveTheme _theme{_folder.filePath("theme.toml"), {}};
  View _view{View::in_front};
  Session _session;

public:
  Gpg()
      : _session(_theme, {.look = [this] { return _view; }, .gpg = _open()})
  {
  }
  ~Gpg()
  {
    close(_pipe[0]);
    hang_up();
  }
  Gpg(const Gpg&) = delete;
  Gpg& operator=(const Gpg&) = delete;
  Gpg(Gpg&&) = delete;
  Gpg& operator=(Gpg&&) = delete;

  [[nodiscard]] Answer ask(const Question& question,
                           const std::function<void()>& person)
  {
    QTimer::singleShot(0, person);
    return _session.ask(question);
  }
  void finish()
  {
    _session.finish();
  }
  void look(View view)
  {
    _view = view;
  }
  void hang_up()
  {
    if (_pipe[1] >= 0) {
      close(_pipe[1]);
      _pipe[1] = -1;
    }
  }
  [[nodiscard]] QQuickWindow* window() const
  {
    return _session.box().window();
  }
  [[nodiscard]] QQuickItem* item(const QString& name) const
  {
    auto* found = find(window()->contentItem(), name);
    check(found != nullptr);
    return found;
  }
  void wait_until_open() const
  {
    check(QTest::qWaitFor([this] { return window() != nullptr; }));
    check(QTest::qWaitForWindowExposed(window()));
    check(QTest::qWaitFor([this] {
      return window()->property("opened").toBool() &&
             window()->activeFocusItem() != nullptr;
    }));
  }
  void type(const QString& text) const
  {
    write(text);
    press(Qt::Key_Return);
  }
  void write(const QString& text) const
  {
    for (const auto letter : text) {
      QTest::keyClick(window(), letter.toLatin1());
    }
  }
  void press(Qt::Key key) const
  {
    QTest::keyClick(window(), key);
  }
  [[nodiscard]] QString hint() const
  {
    return item("password")->property("placeholderText").toString();
  }
  [[nodiscard]] QString typed() const
  {
    return item("password")->property("text").toString();
  }

private:
  int _open()
  {
    check(pipe2(_pipe.data(), O_CLOEXEC) == 0);
    return _pipe[0];
  }
};

void typed_password_is_the_answer()
{
  Gpg gpg;
  const auto answer = gpg.ask({}, [&gpg] {
    gpg.wait_until_open();
    check(gpg.item("mark")->property("name") == "key");
    check(QFile::exists(":/icons/svg/key.svg"));
    gpg.type("correct horse");
  });
  check(answer.reply == Reply::yes && answer.password == "correct horse");
  gpg.finish();
  check(gpg.window() == nullptr);
}

void wrong_password_stays_in_the_same_box()
{
  Gpg gpg;
  static_cast<void>(gpg.ask({}, [&gpg] {
    gpg.wait_until_open();
    gpg.type("wrong");
  }));
  const auto* box = gpg.window();
  Question again;
  again.error = "Bad Passphrase (try 2 of 3)";
  const auto answer = gpg.ask(again, [&gpg, box] {
    check(gpg.window() == box && gpg.typed().isEmpty());
    check(gpg.hint() == "Wrong, 2 tries left");
    gpg.type("right");
  });
  check(answer.password == "right");
}

void empty_password_is_not_sent()
{
  Gpg gpg;
  const auto answer = gpg.ask({}, [&gpg] {
    gpg.wait_until_open();
    gpg.press(Qt::Key_Return);
    check(gpg.item("password")->property("wrong").toBool());
    gpg.type("after all");
  });
  check(answer.password == "after all");
}

void new_password_has_to_match()
{
  Gpg gpg;
  Question question;
  question.repeat = true;
  const auto answer = gpg.ask(question, [&gpg] {
    gpg.wait_until_open();
    gpg.type("first");
    check(gpg.hint() == "Type it again" && gpg.typed().isEmpty());
    gpg.type("frist");
    check(gpg.hint() == "They don't match, start over" && gpg.typed().isEmpty());
    gpg.type("second");
    gpg.type("second");
  });
  check(answer.reply == Reply::yes && answer.password == "second");
}

void escape_cancels_and_closes()
{
  Gpg gpg;
  const auto answer = gpg.ask({}, [&gpg] {
    gpg.wait_until_open();
    gpg.write("secret");
    gpg.press(Qt::Key_Escape);
  });
  check(answer.reply == Reply::cancelled && answer.password.isEmpty());
  check(QTest::qWaitFor([&gpg] { return gpg.window() == nullptr; }));
}

void enter_picks_the_safe_answer()
{
  Gpg gpg;
  const auto answer = gpg.ask(choice("Delete key", "Keep"), [&gpg] {
    gpg.wait_until_open();
    check(gpg.item("choice1")->hasActiveFocus());
    check(!gpg.item("password")->isVisible() ||
          qFuzzyIsNull(gpg.item("password")->opacity()));
    gpg.press(Qt::Key_Return);
  });
  check(answer.reply == Reply::no);
}

void arrows_reach_the_other_answer()
{
  Gpg gpg;
  const auto answer = gpg.ask(choice(), [&gpg] {
    gpg.wait_until_open();
    gpg.press(Qt::Key_Left);
    gpg.press(Qt::Key_Return);
  });
  check(answer.reply == Reply::yes);
}

void long_answers_fit_in_the_window()
{
  Gpg gpg;
  auto question = choice("Take this one anyway", "Enter new passphrase");
  question.description =
      QString("Warning: You have entered an insecure passphrase. ").repeated(9);
  static_cast<void>(gpg.ask(question, [&gpg] {
    gpg.wait_until_open();
    auto* last = gpg.item("choice1");
    check(QTest::qWaitFor([&gpg, last] {
      const auto left = gpg.item("choice0")->mapToScene({0, 0}).x();
      const auto right = last->mapToScene({last->width(), 0}).x();
      return left > 0 && right <= gpg.window()->width();
    }));
    gpg.press(Qt::Key_Escape);
  }));
}

void locked_screen_hides_it_and_brings_it_back_empty()
{
  Gpg gpg;
  gpg.look(View::locked);
  const auto answer = gpg.ask({}, [&gpg] {
    QTest::qWait(400);
    check(gpg.window() == nullptr);
    gpg.look(View::in_front);
    gpg.wait_until_open();
    gpg.write("half a pass");
    gpg.look(View::locked);
    check(QTest::qWaitFor([&gpg] { return gpg.window() == nullptr; }));
    gpg.look(View::in_front);
    gpg.wait_until_open();
    check(gpg.typed().isEmpty());
    gpg.type("whole");
  });
  check(answer.password == "whole");
}

void gpg_leaving_closes_it()
{
  Gpg gpg;
  const auto answer = gpg.ask({}, [&gpg] {
    gpg.wait_until_open();
    gpg.hang_up();
  });
  check(answer.reply == Reply::cancelled);
}

void timeout_cancels()
{
  Gpg gpg;
  Question question;
  question.timeout = std::chrono::seconds(1);
  const auto answer = gpg.ask(question, [] {});
  check(answer.reply == Reply::cancelled);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  typed_password_is_the_answer();
  wrong_password_stays_in_the_same_box();
  empty_password_is_not_sent();
  new_password_has_to_match();
  escape_cancels_and_closes();
  enter_picks_the_safe_answer();
  arrows_reach_the_other_answer();
  long_answers_fit_in_the_window();
  locked_screen_hides_it_and_brings_it_back_empty();
  gpg_leaving_closes_it();
  timeout_cancels();
}
