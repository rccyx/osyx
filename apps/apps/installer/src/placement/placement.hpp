#ifndef OSYX_PLACEMENT_HPP
#define OSYX_PLACEMENT_HPP

#include <QHash>
#include <QList>
#include <QString>
#include <QStringList>
#include <cstdint>

namespace osyx {

struct Disk
{
  QString node;
  QString name;
  qint64 capacity = 0;
  QStringList systems;
  qint64 empty = 0;
  qint64 empty_start = 0;
  bool erasable = false;
  bool blank = false;
  bool bitlocker = false;
};

enum class Mode : std::uint8_t
{
  none,
  erase,
  empty,
};

class Placement
{
private:
  struct Choice
  {
    Mode mode = Mode::none;
    qint64 size = 0;
  };

  QList<Disk> _disks;
  QHash<int, Choice> _kept;
  Choice _choice;
  qint64 _required = 0;
  int _index = -1;

public:
  [[nodiscard]] const QList<Disk>& disks() const;
  [[nodiscard]] const Disk* disk() const;
  [[nodiscard]] int index() const;
  [[nodiscard]] Mode mode() const;
  [[nodiscard]] qint64 size() const;
  [[nodiscard]] qint64 required() const;
  [[nodiscard]] bool ready() const;

  void require(qint64 bytes);
  void offer(QList<Disk> disks);
  bool pick(int index);
  bool choose(Mode mode);
  bool resize(qint64 bytes);

private:
  void _suggest();
};

}

#endif
