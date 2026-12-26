#include "placement/placement.hpp"

#include <QList>
#include <algorithm>
#include <utility>

namespace osyx {

const QList<Disk>& Placement::disks() const
{
  return _disks;
}

const Disk* Placement::disk() const
{
  if (_index < 0 || _index >= _disks.size()) {
    return nullptr;
  }
  return &_disks.at(_index);
}

int Placement::index() const
{
  return _index;
}

Mode Placement::mode() const
{
  return _choice.mode;
}

qint64 Placement::size() const
{
  return _choice.size;
}

qint64 Placement::required() const
{
  return _required;
}

bool Placement::ready() const
{
  const Disk* picked = disk();
  if (picked == nullptr) {
    return false;
  }
  switch (_choice.mode) {
    case Mode::none:
      return false;
    case Mode::erase:
      return picked->erasable;
    case Mode::empty:
      return _choice.size >= _required && _choice.size <= picked->empty;
  }
  std::unreachable();
}

void Placement::require(qint64 bytes)
{
  _required = bytes;
}

void Placement::offer(QList<Disk> disks)
{
  _disks = std::move(disks);
  _kept.clear();
  _index = _disks.size() == 1 ? 0 : -1;
  _suggest();
}

bool Placement::pick(int index)
{
  if (index == _index || index < -1 || index >= _disks.size()) {
    return false;
  }
  _kept.insert(_index, _choice);
  _index = index;
  if (const auto kept = _kept.constFind(index); kept != _kept.cend()) {
    _choice = *kept;
  }
  else {
    _suggest();
  }
  return true;
}

bool Placement::choose(Mode mode)
{
  if (disk() == nullptr || mode == _choice.mode) {
    return false;
  }
  _choice.mode = mode;
  return true;
}

bool Placement::resize(qint64 bytes)
{
  const Disk* picked = disk();
  if (picked == nullptr || picked->empty == 0 || picked->empty < _required) {
    return false;
  }
  const qint64 size = std::clamp(bytes, _required, picked->empty);
  if (size == _choice.size) {
    return false;
  }
  _choice.size = size;
  return true;
}

void Placement::_suggest()
{
  _choice = {};
  const Disk* picked = disk();
  if (picked == nullptr) {
    return;
  }
  _choice.size = picked->empty;
  if (picked->blank && picked->erasable) {
    _choice.mode = Mode::erase;
  }
  else if (picked->empty > 0) {
    _choice.mode = Mode::empty;
  }
}

}
