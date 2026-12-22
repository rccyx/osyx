#include "app/app.hpp"

#include "app/diagnostic.hpp"
#include "app/loop.hpp"
#include "storage/session.hpp"
#include "storage/storage.hpp"
#include "terminal/terminal.hpp"

#include <filesystem>
#include <ryx/ryx.hpp>

namespace clock_app {
namespace {
auto _interact(Terminal& terminal, Session& session)
{
  return ryx::run<"TerminalOpenFailed">([&terminal] { return terminal.open(); })
      .msg<"Cannot open the terminal">()
      .next<"EventLoopFailed">(
          [&terminal, &session] { return run_loop(terminal, session); })
      .msg<"The interactive clock stopped">();
}
}

RunOutcome run()
{
  Store store;
  Terminal terminal;
  return diagnose(locate_state()
                      .next([&store](const std::filesystem::path& directory) {
                        return open_session({.store = store,
                                             .directory = directory,
                                             .access = StoreAccess::interactive});
                      })
                      .next([&terminal](Session& session) {
                        return _interact(terminal, session);
                      }));
}
}
