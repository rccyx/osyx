#ifndef WARDEN_PROMPT_PROMPT_HPP
#define WARDEN_PROMPT_PROMPT_HPP

#include "prompt/attempt.hpp"
#include "prompt/request.hpp"
#include "window/dialog.hpp"

#include <QElapsedTimer>
#include <QString>
#include <QStringList>
#include <QTimer>
#include <chrono>
#include <cstdint>
#include <memory>

namespace warden {

class Prompt final : public Dialog
{
  Q_OBJECT
private:
  enum class State : std::uint8_t
  {
    starting,
    finger,
    missed,
    password,
    wrong,
    checking,
    accepted,
    closed
  };

  Request _request;
  StartAttempt _start_attempt;
  std::unique_ptr<Attempt> _attempt;
  QTimer _slow;
  QTimer _retry;
  QTimer _miss;
  QTimer _leave;
  QElapsedTimer _waited;
  std::chrono::milliseconds _pause;
  State _state{State::starting};
  bool _reader{false};
  bool _ready{false};
  bool _finished{false};

public:
  Prompt(Request request, StartAttempt start_attempt);

  [[nodiscard]] QString icon() const override;
  [[nodiscard]] QString title() const override;
  [[nodiscard]] QString reason() const override;
  [[nodiscard]] QString placeholder() const override;
  [[nodiscard]] QStringList choices() const override;
  [[nodiscard]] bool has_reader() const;
  [[nodiscard]] bool is_waiting() const override;
  [[nodiscard]] bool is_missed() const override;
  [[nodiscard]] bool is_typing() const override;
  [[nodiscard]] bool is_wrong() const override;
  [[nodiscard]] bool is_checking() const override;
  [[nodiscard]] bool is_busy() const override;
  [[nodiscard]] bool is_accepted() const override;

  void start();
  void stop();
  void pause();
  void type() override;
  void toggle() override;
  void back() override;
  void submit(const QString& password) override;
  void choose(int choice) override;
  void cancel() override;

Q_SIGNALS:
  void shown();
  void declined();
  void finished();

private:
  void _begin(const QString& password);
  void _drop();
  void _wait_for_finger();
  void _use_finger();
  void _use_password();
  void _finger_ready();
  void _finger_missed();
  void _password_refused();
  void _end(bool granted);
  void _look_again();
  void _refuse();
  void _finish();
  void _turn(State state);
};

}

#endif
