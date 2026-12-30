#ifndef WARDEN_GPG_ENTRY_HPP
#define WARDEN_GPG_ENTRY_HPP

#include "gpg/question.hpp"
#include "window/dialog.hpp"

#include <QString>
#include <QStringList>
#include <cstdint>

namespace warden::gpg {

class Entry final : public Dialog
{
  Q_OBJECT
private:
  enum class State : std::uint8_t
  {
    first,
    again,
    wrong,
    differs,
    choosing,
    answered,
    accepted,
    closed
  };

  Question _question;
  Answer _answer;
  QString _first;
  State _state{State::closed};

public:
  using Dialog::Dialog;

  [[nodiscard]] QString icon() const override;
  [[nodiscard]] QString title() const override;
  [[nodiscard]] QString reason() const override;
  [[nodiscard]] QString placeholder() const override;
  [[nodiscard]] QStringList choices() const override;
  [[nodiscard]] bool is_waiting() const override;
  [[nodiscard]] bool is_missed() const override;
  [[nodiscard]] bool is_typing() const override;
  [[nodiscard]] bool is_wrong() const override;
  [[nodiscard]] bool is_checking() const override;
  [[nodiscard]] bool is_busy() const override;
  [[nodiscard]] bool is_accepted() const override;

  void ask(const Question& question);
  void start_over();
  void finish();
  [[nodiscard]] Answer take_answer();

  void type() override;
  void toggle() override;
  void back() override;
  void submit(const QString& password) override;
  void choose(int choice) override;
  void cancel() override;

Q_SIGNALS:
  void answered();

private:
  void _submit_new(const QString& password);
  void _reply(const Answer& answer);
  void _refuse(State state);
  void _turn(State state);
};

}

#endif
