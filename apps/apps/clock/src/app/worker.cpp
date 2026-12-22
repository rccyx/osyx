#include "app/app.hpp"
#include "app/diagnostic.hpp"
#include "app/notification.hpp"
#include "model/snapshot.hpp"
#include "storage/session.hpp"
#include "storage/stamp.hpp"
#include "storage/storage.hpp"

#include <algorithm>
#include <array>
#include <cerrno>
#include <chrono>
#include <cstdint>
#include <ctime>
#include <filesystem>
#include <optional>
#include <poll.h>
#include <ryx/ryx.hpp>
#include <sys/inotify.h>
#include <sys/timerfd.h>
#include <sys/types.h>
#include <system_error>
#include <unistd.h>
#include <utility>

namespace clock_app {
namespace {
struct Deadline
{
  Milliseconds due;
  bool completed;
};

class Descriptor final
{
private:
  int _fd;

public:
  explicit Descriptor(int fd)
      : _fd(fd)
  {
  }
  ~Descriptor()
  {
    if (_fd >= 0) {
      (void)close(_fd);
    }
  }
  Descriptor(const Descriptor&) = delete;
  Descriptor& operator=(const Descriptor&) = delete;
  Descriptor(Descriptor&& other) noexcept
      : _fd(std::exchange(other._fd, -1))
  {
  }
  Descriptor& operator=(Descriptor&&) = delete;
  [[nodiscard]] int get() const
  {
    return _fd;
  }
};

struct Watch
{
  Descriptor changes;
  Descriptor timer;
};

std::error_code _last_error()
{
  return {errno, std::generic_category()};
}

ryx::Result<Descriptor, std::error_code>
_open_changes(const std::filesystem::path& directory)
{
  Descriptor changes(inotify_init1(IN_CLOEXEC | IN_NONBLOCK));
  if (changes.get() < 0 || inotify_add_watch(changes.get(), directory.c_str(),
                                             IN_MODIFY | IN_CREATE | IN_DELETE |
                                                 IN_MOVED_FROM | IN_MOVED_TO) < 0)
  {
    return ryx::err(_last_error());
  }
  return ryx::ok(std::move(changes));
}

ryx::Result<Descriptor, std::error_code> _open_timer()
{
  Descriptor timer(timerfd_create(CLOCK_BOOTTIME, TFD_CLOEXEC | TFD_NONBLOCK));
  if (timer.get() < 0) {
    return ryx::err(_last_error());
  }
  return ryx::ok(std::move(timer));
}

auto _open_watch(const std::filesystem::path& directory)
{
  return ryx::run<"WatchFailed">([directory] { return _open_changes(directory); })
      .msg<"Cannot watch clock state">()
      .next<"TimerFailed">([](Descriptor& changes) {
        return _open_timer().transform([&changes](Descriptor&& timer) {
          return Watch{.changes = std::move(changes), .timer = std::move(timer)};
        });
      })
      .msg<"Cannot create the clock deadline timer">()
      .ctx(directory);
}

ryx::Result<void, std::error_code> _drain_changes(const Descriptor& changes)
{
  std::array<char, 4096> pending{};
  for (;;) {
    const auto count = read(changes.get(), pending.data(), pending.size());
    if (count > 0 || (count < 0 && errno == EINTR)) {
      continue;
    }
    if (count == 0 || errno == EAGAIN) {
      return ryx::ok();
    }
    return ryx::err(_last_error());
  }
}

ryx::Result<void, std::error_code> _drain_timer(const Descriptor& timer)
{
  std::uint64_t expirations{};
  ssize_t count{};
  do {
    count = read(timer.get(), &expirations, sizeof(expirations));
  } while (count < 0 && errno == EINTR);
  if (count < 0 && errno != EAGAIN) {
    return ryx::err(_last_error());
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code> _arm(const Descriptor& timer,
                                        Milliseconds deadline)
{
  const auto seconds = std::chrono::duration_cast<std::chrono::seconds>(deadline);
  const auto nanos =
      std::chrono::duration_cast<std::chrono::nanoseconds>(deadline - seconds);
  const itimerspec spec{
      .it_interval = {},
      .it_value = {.tv_sec = seconds.count(), .tv_nsec = nanos.count()}
  };
  if (timerfd_settime(timer.get(), TFD_TIMER_ABSTIME, &spec, nullptr) != 0) {
    return ryx::err(_last_error());
  }
  return ryx::ok();
}

bool _broken(const pollfd& descriptor)
{
  constexpr unsigned int FAULTS = POLLERR | POLLHUP | POLLNVAL;
  return (static_cast<unsigned int>(descriptor.revents) & FAULTS) != 0U;
}

ryx::Result<void, std::error_code> _await(const Watch& watch)
{
  std::array<pollfd, 2> descriptors{
      {{.fd = watch.changes.get(), .events = POLLIN, .revents = 0},
       {.fd = watch.timer.get(), .events = POLLIN, .revents = 0}}
  };
  int ready{};
  do {
    ready = poll(descriptors.data(), descriptors.size(), -1);
  } while (ready < 0 && errno == EINTR);
  if (ready < 0) {
    return ryx::err(_last_error());
  }
  if (std::ranges::any_of(descriptors, _broken)) {
    return ryx::err(std::make_error_code(std::errc::bad_file_descriptor));
  }
  return ryx::ok();
}

auto _wait(const Watch& watch, Milliseconds deadline)
{
  return ryx::run<"WaitFailed">([&watch, deadline] {
           return _arm(watch.timer, deadline)
               .and_then([&watch] { return _await(watch); })
               .and_then([&watch] { return _drain_changes(watch.changes); })
               .and_then([&watch] { return _drain_timer(watch.timer); });
         })
      .msg<"Cannot wait for the clock deadline">();
}

ryx::Result<Deadline, std::error_code> _maintain(Session& session)
{
  return clock_stamp().and_then([&session](const Stamp& now) {
    return session.maintain(now).transform([&](const Maintenance& change) {
      return Deadline{.due = session.next_due(now.boot),
                      .completed = change.completed};
    });
  });
}

ryx::Result<Deadline, Diagnostic>
_reconcile(const std::filesystem::path& directory)
{
  Store store;
  return diagnose(
      open_session(
          {.store = store, .directory = directory, .access = StoreAccess::worker})
          .next<"MaintenanceFailed">(_maintain)
          .msg<"Cannot maintain the clock session">());
}

RunOutcome _serve(const std::filesystem::path& directory, const Watch& watch)
{
  for (;;) {
    auto deadline = _reconcile(directory);
    if (!deadline) {
      return ryx::err(std::move(deadline).error());
    }
    if (deadline->completed) {
      notify_complete();
    }
    if (deadline->due == Milliseconds::max()) {
      return ryx::ok();
    }
    if (auto waited = diagnose(_wait(watch, deadline->due)); !waited) {
      return waited;
    }
  }
}

RunOutcome _serve_saved(const std::optional<std::filesystem::path>& directory)
{
  if (!directory) {
    return ryx::ok();
  }
  return diagnose(_open_watch(*directory)).and_then([&](const Watch& watch) {
    return _serve(*directory, watch);
  });
}
}

RunOutcome run_worker()
{
  return diagnose(locate_state().next(locate_session)).and_then(_serve_saved);
}
}
