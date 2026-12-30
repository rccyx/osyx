#include "caller.hpp"

#include <QByteArray>
#include <QFile>
#include <QFileInfo>
#include <QIODevice>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QtTypes>
#include <algorithm>

namespace warden {
namespace {

constexpr int PARENT = 1;

QByteArray _read(const QString& pid, const QString& file)
{
  QFile entry("/proc/" + pid + "/" + file);
  return !pid.isEmpty() && entry.open(QIODevice::ReadOnly) ? entry.readAll()
                                                           : QByteArray{};
}

QString _parent(const QString& pid)
{
  const auto stat = QString::fromUtf8(_read(pid, "stat"));
  return stat.mid(stat.lastIndexOf(')') + 2).split(' ').value(PARENT);
}

bool _is_helper(const QString& name)
{
  static const QStringList helpers{"sudo",      "sudoedit", "pkexec",
                                   "systemctl", "gpg",      "gpgsm"};
  return helpers.contains(name);
}

bool _is_shell(const QString& name)
{
  static const QStringList shells{"sh", "dash", "bash", "zsh", "fish"};
  return shells.contains(name);
}

bool _is_interpreter(const QString& name)
{
  static const QRegularExpression interpreter(
      "^(python[0-9.]*|node|perl|ruby|lua[0-9.]*)$");
  return _is_shell(name) || interpreter.match(name).hasMatch();
}

QStringList _arguments(const QString& pid)
{
  auto words = QString::fromUtf8(_read(pid, "cmdline")).split(QChar(u'\0'));
  words.removeLast();
  return words.mid(1);
}

struct Launch
{
  bool one_line{false};
  QString script;
};

bool _takes_a_value(const QString& option)
{
  static const QRegularExpression with_value(
      "^(-[a-zA-Z]*[oO]|-[WXrI]|--rcfile|--init-file|--require)$");
  return with_value.match(option).hasMatch();
}

bool _names_the_script(const QString& word)
{
  return !word.startsWith('-') && !word.startsWith('+');
}

bool _script_is_next(const QString& word, bool shell)
{
  static const QRegularExpression module("^-[a-zA-Z]*m$");
  return word == "--" || (!shell && module.match(word).hasMatch());
}

bool _is_one_line(const QString& word, bool shell)
{
  static const QRegularExpression shell_line("^-[a-zA-Z]*c[a-zA-Z]*$");
  static const QRegularExpression other_line("^(-[a-zA-Z]*[ce]|--eval)$");
  return (shell ? shell_line : other_line).match(word).hasMatch();
}

Launch _launch(const QString& pid)
{
  const bool shell = _is_shell(process_name(pid));
  auto words = _arguments(pid);
  while (!words.isEmpty()) {
    const auto word = words.takeFirst();
    if (_names_the_script(word)) {
      return {.script = word};
    }
    if (_script_is_next(word, shell)) {
      return {.script = words.value(0)};
    }
    if (_is_one_line(word, shell)) {
      return {.one_line = true, .script = {}};
    }
    if (_takes_a_value(word)) {
      words = words.mid(1);
    }
  }
  return {};
}

bool _is_prompt(const QString& pid)
{
  if (!_is_shell(process_name(pid))) {
    return false;
  }
  const auto launch = _launch(pid);
  return !launch.one_line && launch.script.isEmpty();
}

bool _runs_for_another(const QString& pid)
{
  const auto name = process_name(pid);
  return _is_helper(name) || (_is_shell(name) && _launch(pid).one_line);
}

QString _name(const QString& pid)
{
  auto name = process_name(pid);
  if (!_is_interpreter(name)) {
    return name;
  }
  auto script = QFileInfo(_launch(pid).script).fileName();
  return script.isEmpty() ? name : script;
}

QString _pkexec_program(const QString& pid)
{
  auto words = _arguments(pid);
  if (const auto user = words.indexOf("--user"); user >= 0) {
    words.remove(user, std::min<qsizetype>(2, words.size() - user));
  }
  const auto program = std::ranges::find_if(
      words, [](const QString& word) { return !word.startsWith("--"); });
  return program == words.end() ? QString{} : *program;
}

QString _typed(const QString& pid, const QString& prompt, const QString& program)
{
  auto name = process_name(pid);
  const auto runs = name == "pkexec" ? _pkexec_program(pid) : program;
  if (!runs.isEmpty()) {
    return QFileInfo(runs).fileName();
  }
  if (name == "systemctl") {
    return name;
  }
  auto terminal = _parent(prompt);
  while (_is_prompt(terminal) || _runs_for_another(terminal)) {
    terminal = _parent(terminal);
  }
  return _name(terminal);
}

}

QString process_name(const QString& pid)
{
  const auto name = QString::fromUtf8(_read(pid, "comm")).trimmed();
  if (name.isEmpty()) {
    return {};
  }
  auto program =
      QFileInfo(QFile::symLinkTarget("/proc/" + pid + "/exe")).fileName();
  program.remove(" (deleted)");
  const bool titled = !program.isEmpty() && name.startsWith(program + ":");
  return titled || program.startsWith(name) ? program : name;
}

QString asking_app(const QString& pid, const QString& program)
{
  auto asker = pid;
  while (_runs_for_another(asker)) {
    asker = _parent(asker);
  }
  const auto app = _is_prompt(asker) ? _typed(pid, asker, program) : _name(asker);
  return app.isEmpty() ? process_name(pid) : app;
}

}
