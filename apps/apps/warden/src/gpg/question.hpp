#ifndef WARDEN_GPG_QUESTION_HPP
#define WARDEN_GPG_QUESTION_HPP

#include <QByteArray>
#include <QString>
#include <QStringList>
#include <chrono>
#include <cstdint>
#include <functional>

namespace warden::gpg {

enum class Kind : std::uint8_t
{
  password,
  choice,
  message
};

struct Question
{
  Kind kind{Kind::password};
  QString app;
  QString description;
  QString prompt;
  QString error;
  QString yes;
  QString no;
  QString cancel;
  std::chrono::seconds timeout{0};
  bool repeat{false};
};

enum class Reply : std::uint8_t
{
  cancelled,
  yes,
  no
};

struct Answer
{
  Reply reply{Reply::cancelled};
  QByteArray password;
};

using Ask = std::function<Answer(const Question&)>;

[[nodiscard]] QString title(const Question& question);

[[nodiscard]] QString reason(const Question& question);

[[nodiscard]] QString placeholder(const Question& question);

[[nodiscard]] QStringList choices(const Question& question);

}

#endif
