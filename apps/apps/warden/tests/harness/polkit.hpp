#ifndef WARDEN_TESTS_POLKIT_HPP
#define WARDEN_TESTS_POLKIT_HPP

#include "harness/check.hpp"
#include "prompt/attempt.hpp"
#include "prompt/request.hpp"

#include <QString>
#include <algorithm>
#include <cstddef>
#include <memory>
#include <utility>
#include <vector>

struct Try
{
  QString cookie;
  QString password;
  warden::Attempt* attempt{};
  bool cancelled{false};
};

class FakeAttempt final : public warden::Attempt
{
private:
  std::shared_ptr<Try> _try;

public:
  explicit FakeAttempt(std::shared_ptr<Try> record)
      : _try(std::move(record))
  {
  }
  void cancel() override
  {
    _try->cancelled = true;
  }
};

class FakePolkit final
{
private:
  std::shared_ptr<std::vector<std::shared_ptr<Try>>> _tries =
      std::make_shared<std::vector<std::shared_ptr<Try>>>();

public:
  [[nodiscard]] warden::StartAttempt door() const
  {
    return
        [tries = _tries](const warden::Request& request, const QString& password) {
          auto record = std::make_shared<Try>(
              Try{.cookie = request.cookie, .password = password});
          auto attempt = std::make_unique<FakeAttempt>(record);
          record->attempt = attempt.get();
          tries->push_back(record);
          return attempt;
        };
  }
  [[nodiscard]] std::size_t count() const
  {
    return _tries->size();
  }
  [[nodiscard]] const Try& last() const
  {
    check(!_tries->empty());
    return *_tries->back();
  }
  [[nodiscard]] bool idle() const
  {
    return std::ranges::all_of(
        *_tries, [](const auto& record) { return record->cancelled; });
  }
  void reader_is_ready() const
  {
    Q_EMIT last().attempt->passwordRefused();
    Q_EMIT last().attempt->fingerReady();
  }
  void finger_misses() const
  {
    Q_EMIT last().attempt->fingerMissed();
  }
  void refuses_password() const
  {
    Q_EMIT last().attempt->passwordRefused();
  }
  void ends(bool granted) const
  {
    Q_EMIT last().attempt->ended(granted);
  }
};

[[nodiscard]] inline warden::Request request(const QString& cookie = "one")
{
  return {.cookie = cookie,
          .pid = "4242",
          .user = 1000,
          .account = {},
          .app = "gparted",
          .reason = "Opening the disk needs admin rights"};
}

#endif
