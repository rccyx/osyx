#include "screen/turn.hpp"

#include "screen/view.hpp"

#include <QDir>
#include <QLockFile>
#include <QStandardPaths>
#include <memory>

namespace warden::screen {
namespace {

bool _take(QLockFile& turn)
{
  return turn.isLocked() || turn.tryLock(0) ||
         turn.error() != QLockFile::LockFailedError;
}

}

Turn turns()
{
  const QDir runtime(
      QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation));
  auto turn = std::make_shared<QLockFile>(runtime.filePath("warden.turn"));
  turn->setStaleLockTime(0);
  return turn;
}

Look in_turn(const Turn& turn, const Look& look)
{
  return [turn, look] {
    const auto view = look();
    return view == View::in_front && !_take(*turn) ? View::locked : view;
  };
}

}
