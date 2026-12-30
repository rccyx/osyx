#include "gpg/server.hpp"

#include "caller.hpp"
#include "gpg/question.hpp"

#include <QByteArray>
#include <QEventLoop>
#include <QObject>
#include <QSocketNotifier>
#include <QString>
#include <array>
#include <assuan.h>
#include <chrono>
#include <cstddef>
#include <gpg-error.h>
#include <ryx/ryx.hpp>
#include <string_view>
#include <unistd.h>
#include <utility>

namespace warden::gpg {
namespace {

struct Command
{
  const char* name;
  assuan_handler_t handler;
};

gpg_error_t _failed(gpg_err_code_t code)
{
  return gpg_err_make(GPG_ERR_SOURCE_PINENTRY, code);
}

QString _text(gpg_error_t error)
{
  return QString::fromUtf8(gpg_strerror(error));
}

Conversation& _conversation(assuan_context_t server)
{
  return *static_cast<Conversation*>(assuan_get_pointer(server));
}

template <QString Question::* FIELD>
gpg_error_t _set(assuan_context_t server, char* line)
{
  _conversation(server).question.*FIELD =
      QString::fromUtf8(QByteArray::fromPercentEncoding(QByteArray(line)));
  return 0;
}

gpg_error_t _set_repeat(assuan_context_t server, char* /*line*/)
{
  _conversation(server).question.repeat = true;
  return 0;
}

gpg_error_t _set_timeout(assuan_context_t server, char* line)
{
  _conversation(server).question.timeout =
      std::chrono::seconds(QByteArray(line).toInt());
  return 0;
}

gpg_error_t _ignore(assuan_context_t /*server*/, char* /*line*/)
{
  return 0;
}

gpg_error_t _send(assuan_context_t server, const QByteArray& text)
{
  return assuan_send_data(server, text.constData(),
                          static_cast<std::size_t>(text.size()));
}

gpg_error_t _send_password(assuan_context_t server, const QByteArray& password)
{
  assuan_begin_confidential(server);
  auto error = _send(server, password);
  if (error == 0) {
    error = assuan_send_data(server, nullptr, 0);
  }
  assuan_end_confidential(server);
  return error;
}

Answer _ask(Conversation& conversation, Kind kind)
{
  auto& question = conversation.question;
  question.kind = kind;
  auto answer = conversation.ask(question);
  question.error.clear();
  return answer;
}

gpg_error_t _get_password(assuan_context_t server, char* /*line*/)
{
  auto& conversation = _conversation(server);
  const auto answer = _ask(conversation, Kind::password);
  const bool repeated = std::exchange(conversation.question.repeat, false);
  if (answer.reply != Reply::yes) {
    return _failed(GPG_ERR_CANCELED);
  }
  if (answer.password.isEmpty()) {
    return 0;
  }
  if (repeated) {
    if (const auto error = assuan_write_status(server, "PIN_REPEATED", "")) {
      return error;
    }
  }
  return _send_password(server, answer.password);
}

gpg_error_t _show_message(assuan_context_t server, char* /*line*/)
{
  static_cast<void>(_ask(_conversation(server), Kind::message));
  return 0;
}

gpg_error_t _confirm(assuan_context_t server, char* line)
{
  if (std::string_view(line).contains("--one-button")) {
    return _show_message(server, line);
  }
  switch (_ask(_conversation(server), Kind::choice).reply) {
    case Reply::yes:
      return 0;
    case Reply::no:
      return _failed(GPG_ERR_NOT_CONFIRMED);
    case Reply::cancelled:
      break;
  }
  return _failed(GPG_ERR_CANCELED);
}

gpg_error_t _get_info(assuan_context_t server, char* line)
{
  const std::string_view wanted(line);
  if (wanted == "pid") {
    return _send(server, QByteArray::number(getpid()));
  }
  if (wanted == "flavor") {
    return _send(server, "warden");
  }
  if (wanted == "version") {
    return _send(server, "1.0.0");
  }
  if (wanted == "ttyinfo") {
    return _send(server, "- - - - 0/0 -");
  }
  return _failed(GPG_ERR_ASS_PARAMETER);
}

gpg_error_t _set_option(assuan_context_t server, const char* name,
                        const char* value)
{
  if (std::string_view(name) == "owner") {
    const auto pid = QString::fromUtf8(value).section('/', 0, 0);
    _conversation(server).question.app = asking_app(pid, process_name(pid));
  }
  return 0;
}

gpg_error_t _reset(assuan_context_t server, char* /*line*/)
{
  auto& question = _conversation(server).question;
  auto app = std::move(question.app);
  question = {};
  question.app = std::move(app);
  return 0;
}

template <assuan_handler_t WORK>
gpg_error_t _reply(assuan_context_t server, char* line)
{
  return assuan_process_done(server, WORK(server, line));
}

constexpr std::array COMMANDS{
    Command{.name = "SETDESC",          .handler = _reply<_set<&Question::description>>},
    Command{.name = "SETPROMPT",        .handler = _reply<_set<&Question::prompt>>     },
    Command{.name = "SETERROR",         .handler = _reply<_set<&Question::error>>      },
    Command{.name = "SETOK",            .handler = _reply<_set<&Question::yes>>        },
    Command{.name = "SETNOTOK",         .handler = _reply<_set<&Question::no>>         },
    Command{.name = "SETCANCEL",        .handler = _reply<_set<&Question::cancel>>     },
    Command{.name = "SETREPEAT",        .handler = _reply<_set_repeat>                 },
    Command{.name = "SETTIMEOUT",       .handler = _reply<_set_timeout>                },
    Command{.name = "SETREPEATERROR",   .handler = _reply<_ignore>                     },
    Command{.name = "SETREPEATOK",      .handler = _reply<_ignore>                     },
    Command{.name = "SETKEYINFO",       .handler = _reply<_ignore>                     },
    Command{.name = "SETQUALITYBAR",    .handler = _reply<_ignore>                     },
    Command{.name = "SETQUALITYBAR_TT", .handler = _reply<_ignore>                     },
    Command{.name = "SETGENPIN",        .handler = _reply<_ignore>                     },
    Command{.name = "SETGENPIN_TT",     .handler = _reply<_ignore>                     },
    Command{.name = "SETTITLE",         .handler = _reply<_ignore>                     },
    Command{.name = "CLEARPASSPHRASE",  .handler = _reply<_ignore>                     },
    Command{.name = "GETPIN",           .handler = _reply<_get_password>               },
    Command{.name = "CONFIRM",          .handler = _reply<_confirm>                    },
    Command{.name = "MESSAGE",          .handler = _reply<_show_message>               },
    Command{.name = "GETINFO",          .handler = _reply<_get_info>                   },
};

gpg_error_t _teach(assuan_context_t server)
{
  for (const auto& command : COMMANDS) {
    if (const auto error = assuan_register_command(server, command.name,
                                                   command.handler, nullptr))
    {
      return error;
    }
  }
  if (const auto error = assuan_register_option_handler(server, _set_option)) {
    return error;
  }
  return assuan_register_reset_notify(server, _reset);
}

}

ryx::Result<Server, QString> greet(Pipe pipe, Conversation& conversation)
{
  assuan_context_t created = nullptr;
  if (const auto error = assuan_new(&created)) {
    return ryx::err(_text(error));
  }
  Server server(created);
  assuan_set_pointer(created, &conversation);
  std::array files{assuan_fdopen(pipe.in), assuan_fdopen(pipe.out)};
  if (const auto error = assuan_init_pipe_server(created, files.data())) {
    return ryx::err(_text(error));
  }
  if (const auto error = _teach(created)) {
    return ryx::err(_text(error));
  }
  if (const auto error = assuan_accept(created)) {
    return ryx::err(_text(error));
  }
  return ryx::ok(std::move(server));
}

ryx::Result<void, QString> talk(const Server& server, int gpg)
{
  QEventLoop loop;
  QSocketNotifier heard(gpg, QSocketNotifier::Read);
  gpg_error_t error = 0;
  QObject::connect(&heard, &QSocketNotifier::activated, &loop, [&] {
    heard.setEnabled(false);
    int finished = 0;
    error = assuan_process_next(server.get(), &finished);
    if (error != 0 || finished != 0) {
      loop.quit();
    }
    else {
      heard.setEnabled(true);
    }
  });
  loop.exec();
  if (error != 0) {
    return ryx::err(_text(error));
  }
  return ryx::ok();
}

}
