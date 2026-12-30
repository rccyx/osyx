#include "gpg/session.hpp"

#include "gpg/entry.hpp"
#include "gpg/question.hpp"
#include "screen/view.hpp"
#include "settings/live_theme.hpp"
#include "window/box.hpp"

#include <QEventLoop>
#include <QObject>
#include <QSocketNotifier>
#include <QTimer>
#include <chrono>
#include <utility>

namespace warden::gpg {
namespace {

using std::chrono::milliseconds;

constexpr milliseconds LOOK_AGAIN{250};
constexpr milliseconds LONGEST_GOODBYE{1000};

}

Session::Session(osyx::settings::LiveTheme& theme, Screen screen)
    : _look(std::move(screen.look))
    , _gpg(screen.gpg)
    , _box(theme)
{
  _watch.setInterval(LOOK_AGAIN);
  connect(&_watch, &QTimer::timeout, this, &Session::_check_view);
  connect(&_box, &Box::closed, this, &Session::closed);
}

Entry& Session::entry()
{
  return _entry;
}

const Box& Session::box() const
{
  return _box;
}

Answer Session::ask(const Question& question)
{
  QEventLoop loop;
  QTimer timeout;
  const QSocketNotifier hung_up(_gpg, QSocketNotifier::Read);
  connect(&_entry, &Entry::answered, &loop, &QEventLoop::quit);
  connect(&hung_up, &QSocketNotifier::activated, &_entry, &Entry::cancel);
  connect(&timeout, &QTimer::timeout, &_entry, &Entry::cancel);
  if (question.timeout.count() > 0) {
    timeout.start(question.timeout);
  }
  _entry.ask(question);
  _watch.start();
  _check_view();
  loop.exec();
  _watch.stop();
  return _entry.take_answer();
}

void Session::finish()
{
  if (_box.window() == nullptr) {
    return;
  }
  QEventLoop loop;
  connect(&_box, &Box::closed, &loop, &QEventLoop::quit);
  QTimer::singleShot(LONGEST_GOODBYE, &loop, &QEventLoop::quit);
  _entry.finish();
  loop.exec();
}

void Session::_check_view()
{
  const bool visible = _look() == View::in_front;
  const bool open = _box.window() != nullptr;
  if (visible && !open) {
    _entry.start_over();
    _box.open(&_entry);
  }
  else if (!visible && open) {
    _box.hide();
  }
}

}
