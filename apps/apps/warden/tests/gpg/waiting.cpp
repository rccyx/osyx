#include "gpg/question.hpp"
#include "gpg/server.hpp"
#include "gpg/session.hpp"
#include "harness/check.hpp"
#include "harness/item.hpp"
#include "screen/view.hpp"
#include "settings/live_theme.hpp"

#include <QByteArray>
#include <QGuiApplication>
#include <QQuickItem>
#include <QQuickWindow>
#include <QTemporaryDir>
#include <QTest>
#include <QTimer>
#include <Qt>
#include <QtTypes>
#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstddef>
#include <fcntl.h>
#include <ryx/ryx.hpp>
#include <thread>
#include <unistd.h>

namespace {
using std::chrono::milliseconds;
using warden::gpg::Conversation;
using warden::gpg::Question;
using warden::gpg::Session;

constexpr milliseconds CHECK_TAKES{700};

class SlowGpg final
{
private:
  std::array<int, 2> _to{};
  std::array<int, 2> _from{};

public:
  SlowGpg()
  {
    check(pipe2(_to.data(), O_CLOEXEC) == 0);
    check(pipe2(_from.data(), O_CLOEXEC) == 0);
  }
  [[nodiscard]] warden::gpg::Pipe box() const
  {
    return {.in = _to[0], .out = _from[1]};
  }
  void refuses_the_first_password() const
  {
    _hear("OK");
    _say("GETPIN\n");
    _hear("D ");
    std::this_thread::sleep_for(CHECK_TAKES);
    _say("SETERROR Bad Passphrase (try 2 of 3)\nGETPIN\n");
    _hear("ERR");
    _say("BYE\n");
  }

private:
  void _say(const QByteArray& line) const
  {
    check(write(_to[1], line.constData(), static_cast<std::size_t>(line.size())) ==
          line.size());
  }
  void _hear(const QByteArray& wanted) const
  {
    QByteArray heard;
    std::array<char, 256> buffer{};
    while (!heard.contains(wanted)) {
      const auto size = read(_from[0], buffer.data(), buffer.size());
      check(size > 0);
      heard.append(buffer.data(), size);
    }
  }
};

struct Watcher
{
  Session& session;
  bool typed{false};
  qreal turned{0};

  void look()
  {
    auto* window = session.box().window();
    if (window == nullptr || window->activeFocusItem() == nullptr) {
      return;
    }
    auto& entry = session.entry();
    if (entry.is_checking()) {
      const auto* mark =
          find(window->contentItem(), "mark")->parentItem()->parentItem();
      turned = std::max(turned, std::abs(mark->rotation()));
    }
    else if (entry.is_wrong()) {
      QTest::keyClick(window, Qt::Key_Escape);
    }
    else if (!typed && !entry.is_busy()) {
      typed = true;
      QTest::keyClick(window, 'x');
      QTest::keyClick(window, Qt::Key_Return);
    }
  }
};

void key_turns_while_gpg_checks_the_password()
{
  const QTemporaryDir folder;
  osyx::settings::LiveTheme theme(folder.filePath("theme.toml"), {});
  const SlowGpg gpg;
  Session session(
      theme, {.look = [] { return warden::View::in_front; }, .gpg = gpg.box().in});
  Watcher watcher{.session = session};
  QTimer eyes;
  QObject::connect(&eyes, &QTimer::timeout, &session,
                   [&watcher] { watcher.look(); });
  eyes.start(milliseconds(15));
  Conversation conversation{
      .ask =
          [&session](const Question& question) { return session.ask(question); },
      .question = {}};
  const std::jthread other_side([&gpg] { gpg.refuses_the_first_password(); });
  warden::gpg::serve(gpg.box(), conversation)
      .match([] {}, ryx::on<"GpgUnreachable">([](const auto&) { check(false); }),
             ryx::on<"GpgMisunderstood">([](const auto&) { check(false); }));
  check(watcher.typed && watcher.turned > 45);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  key_turns_while_gpg_checks_the_password();
}
