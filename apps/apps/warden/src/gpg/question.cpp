#include "gpg/question.hpp"

#include "printable.hpp"

#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <Qt>

namespace warden::gpg {
namespace {

QRegularExpressionMatch _key(const Question& question)
{
  static const QRegularExpression key(
      R"key("(.+)"\s+(\d+)-bit (\w+) key, ID (?:0x)?([0-9A-F]+))key");
  return key.match(question.description);
}

QRegularExpressionMatch _tries(const Question& question)
{
  static const QRegularExpression tries(
      R"(^Bad (?:Passphrase|PIN) \(try (\d+) of (\d+)\)$)");
  return tries.match(question.error);
}

bool _is_known(const Question& question)
{
  static const QRegularExpression known(
      "^Please enter the passphrase to unlock |"
      " delete the OpenPGP secret key:");
  return known.match(question.description).hasMatch() && _key(question).hasMatch();
}

QString _short_key(const Question& question)
{
  const auto key = _key(question);
  const auto type = key.captured(3).toLower();
  const auto size = type == "rsa" ? key.captured(2) : QString{};
  return key.captured(1) + '\n' + type + size + ", " + key.captured(4);
}

QString _whole(const Question& question)
{
  QStringList lines;
  for (const auto& line : question.description.split('\n')) {
    lines << line.simplified();
  }
  lines.removeAll(QString{});
  return lines.join('\n');
}

QString _tells(const Question& question)
{
  return question.description.startsWith("Warning:") ? "has a warning" : "says";
}

QString _wants(const Question& question)
{
  switch (question.kind) {
    case Kind::message:
      return _tells(question);
    case Kind::choice:
      return _is_known(question) ? "wants to delete a secret key"
                                 : _tells(question);
    case Kind::password:
      break;
  }
  if (question.repeat) {
    return "needs a new password";
  }
  return _is_known(question) ? "needs your GPG key" : "needs your GPG password";
}

QString _label(const QString& text, const QString& otherwise)
{
  auto label = text;
  label.replace("__", "\n").remove('_').replace('\n', '_');
  return label.isEmpty() ? otherwise : printable(label);
}

}

QString title(const Question& question)
{
  const auto app =
      question.app.isEmpty() ? QStringLiteral("An app") : question.app;
  return printable(app) + ' ' + _wants(question);
}

QString reason(const Question& question)
{
  const auto about = _is_known(question) ? _short_key(question) : _whole(question);
  const bool plain = question.error.isEmpty() || _tries(question).hasMatch();
  return printable(plain ? about : question.error + '\n' + about);
}

QString placeholder(const Question& question)
{
  if (const auto tries = _tries(question); tries.hasMatch()) {
    const auto left = tries.captured(2).toInt() - tries.captured(1).toInt() + 1;
    return left == 1 ? QStringLiteral("Wrong, last try")
                     : QStringLiteral("Wrong, %1 tries left").arg(left);
  }
  if (question.repeat) {
    return QStringLiteral("New password");
  }
  if (question.prompt.contains("PIN")) {
    return printable(question.prompt.section(':', 0, 0));
  }
  return QStringLiteral("GPG password");
}

QStringList choices(const Question& question)
{
  switch (question.kind) {
    case Kind::password:
      return {};
    case Kind::message:
      return {_label(question.yes, "OK")};
    case Kind::choice:
      break;
  }
  const auto& no = question.no.isEmpty() ? question.cancel : question.no;
  return {_label(question.yes, "Yes"), _label(no, "No")};
}

}
