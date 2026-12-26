#ifndef OSYX_WORK_HPP
#define OSYX_WORK_HPP

#include <coroutine>
#include <exception>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx {

class Work
{
public:
  struct promise_type
  {
    [[nodiscard]] Work get_return_object() noexcept
    {
      return Work(std::coroutine_handle<promise_type>::from_promise(*this));
    }

    [[nodiscard]] static std::suspend_never initial_suspend() noexcept
    {
      return {};
    }

    [[nodiscard]] static std::suspend_always final_suspend() noexcept
    {
      return {};
    }

    static void return_void() noexcept {}

    [[noreturn]] static void unhandled_exception() noexcept
    {
      std::terminate();
    }
  };

private:
  std::coroutine_handle<promise_type> _frame;

  explicit Work(std::coroutine_handle<promise_type> frame) noexcept
      : _frame(frame)
  {
  }

public:
  Work() noexcept = default;
  Work(const Work&) = delete;
  Work& operator=(const Work&) = delete;

  Work(Work&& other) noexcept
      : _frame(std::exchange(other._frame, {}))
  {
  }

  Work& operator=(Work&& other) noexcept
  {
    std::swap(_frame, other._frame);
    return *this;
  }

  ~Work()
  {
    if (_frame) {
      _frame.destroy();
    }
  }

  [[nodiscard]] static Work start(ryx::task<void> task)
  {
    co_await std::move(task);
  }
};

}

#endif
