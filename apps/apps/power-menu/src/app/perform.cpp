#include "app/perform.hpp"

#include "action/action.hpp"
#include "action/execute.hpp"
#include "config/config.hpp"
#include "diagnostic.hpp"

#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace power {

int perform(Action action)
{
  using diagnostic::exits_with;
  return config::load_commands(config::folder() + "/config.toml")
      .next<"ActionFailed">([action](const config::Commands& commands) {
        return execute(commands.at(index(action)));
      })
      .msg<"can't run the action">()
      .match([] { return EX_OK; },
             ryx::on<"CommandsUnreadable">(exits_with(EX_CONFIG)),
             ryx::on<"CommandsInvalid">(exits_with(EX_CONFIG)),
             ryx::on<"ActionFailed">(exits_with(EX_UNAVAILABLE)));
}

}
