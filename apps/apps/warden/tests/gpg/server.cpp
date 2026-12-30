#include "gpg/server.hpp"

#include "gpg/question.hpp"
#include "harness/check.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QList>
#include <QString>
#include <array>
#include <cstddef>
#include <fcntl.h>
#include <ryx/ryx.hpp>
#include <unistd.h>

namespace {
using warden::gpg::Answer;
using warden::gpg::Conversation;
using warden::gpg::Kind;
using warden::gpg::Question;
using warden::gpg::Reply;
using warden::gpg::serve;

struct Talk
{
  QByteArray replies;
  QList<Question> asked;
};

Talk _say(const QByteArray& lines, const Answer& answer = {})
{
  std::array<int, 2> to{};
  std::array<int, 2> from{};
  check(pipe2(to.data(), O_CLOEXEC) == 0 && pipe2(from.data(), O_CLOEXEC) == 0);
  check(write(to[1], lines.constData(), static_cast<std::size_t>(lines.size())) ==
        lines.size());
  close(to[1]);
  Talk talk;
  Conversation conversation{.ask =
                                [&talk, &answer](const Question& question) {
                                  talk.asked.append(question);
                                  return answer;
                                },
                            .question = {}};
  serve({.in = to[0], .out = from[1]}, conversation)
      .match([] {}, ryx::on<"GpgUnreachable">([](const auto&) { check(false); }),
             ryx::on<"GpgMisunderstood">([](const auto&) { check(false); }));
  close(from[1]);
  std::array<char, 16'384> buffer{};
  const auto size = read(from[0], buffer.data(), buffer.size());
  check(size > 0);
  talk.replies = QByteArray(buffer.data(), size);
  close(from[0]);
  close(to[0]);
  return talk;
}

void password_reaches_gpg_whole()
{
  const auto talk = _say(
      "SETDESC Unlock%0A%22Jean-Fran\xC3\xA7ois%22 100%25\nSETPROMPT "
      "PIN:\nGETPIN\nBYE\n",
      {.reply = Reply::yes, .password = "p%ss w\xC3\xB6rd\n+"});
  check(talk.asked.size() == 1 && talk.asked[0].kind == Kind::password);
  check(talk.asked[0].description == QString("Unlock\n\"Jean-François\" 100%"));
  check(talk.asked[0].prompt == "PIN:");
  check(talk.replies.contains("\nD p%25ss w\xC3\xB6rd%0A+\nOK\n"));
  check(!talk.replies.contains("PIN_REPEATED"));
}

void new_password_was_typed_twice()
{
  const auto talk = _say("SETREPEAT Repeat:\nGETPIN\nGETPIN\nBYE\n",
                         {.reply = Reply::yes, .password = "correct horse"});
  check(talk.asked[0].repeat && !talk.asked[1].repeat);
  check(talk.replies.count("S PIN_REPEATED") == 1);
}

void empty_password_sends_nothing()
{
  const auto talk = _say("GETPIN\nBYE\n", {.reply = Reply::yes, .password = {}});
  check(!talk.replies.contains("\nD ") && !talk.replies.contains("ERR"));
}

void escape_cancels()
{
  check(_say("GETPIN\nBYE\n").replies.contains("ERR 83886179 "));
  check(_say("CONFIRM\nBYE\n").replies.contains("ERR 83886179 "));
}

void no_is_not_the_same_as_cancel()
{
  const auto talk = _say("CONFIRM\nBYE\n", {.reply = Reply::no, .password = {}});
  check(talk.asked[0].kind == Kind::choice);
  check(talk.replies.contains("ERR 83886194 "));
}

void message_is_always_fine()
{
  const auto talk = _say("CONFIRM --one-button\nMESSAGE\nBYE\n");
  check(talk.asked[0].kind == Kind::message &&
        talk.asked[1].kind == Kind::message);
  check(!talk.replies.contains("ERR"));
}

void error_is_only_shown_once()
{
  const auto talk = _say("SETERROR Bad%20PIN\nGETPIN\nGETPIN\nBYE\n");
  check(talk.asked[0].error == "Bad PIN" && talk.asked[1].error.isEmpty());
}

void whoever_asked_is_named()
{
  const auto pid = QByteArray::number(QCoreApplication::applicationPid());
  const auto talk =
      _say("OPTION owner=" + pid + "/1000 box\nRESET\nGETPIN\nBYE\n");
  check(talk.asked[0].app == "warden.gpg.server");
}

void everything_gpg_agent_sends_is_accepted()
{
  const auto talk = _say(
      "OPTION pinentry-user-data=x\nOPTION no-grab\nOPTION ttyname=/dev/pts/1\n"
      "OPTION lc-ctype=en_US.UTF-8\nOPTION default-ok=_OK\n"
      "OPTION touch-file=/run/x\nGETINFO flavor\nGETINFO version\n"
      "GETINFO ttyinfo\nGETINFO pid\nSETKEYINFO n/ABC\nSETKEYINFO --clear\n"
      "SETQUALITYBAR Quality:\nSETREPEATERROR no\nSETREPEATOK yes\n"
      "SETGENPIN x\nSETTITLE x\nSETTIMEOUT 5\nGETPIN\nBYE\n",
      {.reply = Reply::yes, .password = "correct horse"});
  check(!talk.replies.contains("ERR"));
  check(talk.replies.contains("D warden") && talk.asked[0].timeout.count() == 5);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  password_reaches_gpg_whole();
  new_password_was_typed_twice();
  empty_password_sends_nothing();
  escape_cancels();
  no_is_not_the_same_as_cancel();
  message_is_always_fine();
  error_is_only_shown_once();
  whoever_asked_is_named();
  everything_gpg_agent_sends_is_accepted();
}
