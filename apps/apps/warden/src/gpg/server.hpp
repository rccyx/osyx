#ifndef WARDEN_GPG_SERVER_HPP
#define WARDEN_GPG_SERVER_HPP

#include "gpg/question.hpp"

#include <QString>
#include <assuan.h>
#include <gpg-error.h>
#include <memory>
#include <ryx/ryx.hpp>

namespace warden::gpg {

struct Pipe
{
  int in;
  int out;
};

struct Conversation
{
  Ask ask;
  Question question;
};

struct Hangup
{
  void operator()(assuan_context_t server) const
  {
    assuan_release(server);
  }
};

using Server = std::unique_ptr<assuan_context_s, Hangup>;

[[nodiscard]] ryx::Result<Server, QString> greet(Pipe pipe,
                                                 Conversation& conversation);

[[nodiscard]] ryx::Result<void, QString> talk(const Server& server, int gpg);

[[nodiscard]] inline auto serve(Pipe pipe, Conversation& conversation)
{
  return ryx::run<"GpgUnreachable">(
             [pipe, &conversation] { return greet(pipe, conversation); })
      .msg<"can't answer GPG">()
      .next<"GpgMisunderstood">(
          [pipe](const Server& server) { return talk(server, pipe.in); })
      .msg<"GPG stopped talking">();
}

}

#endif
