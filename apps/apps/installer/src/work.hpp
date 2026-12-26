#ifndef OSYX_WORK_HPP
#define OSYX_WORK_HPP

#include <coroutine>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx {

class Work
{
private:
  using Running = decltype(std::declval<ryx::task<void>>().operator co_await());

  Running _running;

  explicit Work(ryx::task<void> task)
      : _running(std::move(task).operator co_await())
  {
    _running.await_suspend(std::noop_coroutine()).resume();
  }

public:
  Work() = default;
  Work(const Work&) = delete;
  Work& operator=(const Work&) = delete;
  Work(Work&&) = delete;
  Work& operator=(Work&&) noexcept = default;
  ~Work() = default;

  [[nodiscard]] static Work start(ryx::task<void> task)
  {
    return Work(std::move(task));
  }
};

}

#endif
