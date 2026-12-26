#include "placement/placement.hpp"

#include "harness/check.hpp"

#include <QList>

using osyx::Disk;
using osyx::Mode;
using osyx::Placement;

namespace {

constexpr qint64 REQUIRED = 40;

Disk blank_disk()
{
  Disk disk;
  disk.capacity = 100;
  disk.empty = 100;
  disk.erasable = true;
  disk.blank = true;
  return disk;
}

Disk shared_disk(qint64 empty)
{
  Disk disk;
  disk.capacity = 200;
  disk.empty = empty;
  disk.erasable = true;
  return disk;
}

Placement offered(const QList<Disk>& disks)
{
  Placement placement;
  placement.require(REQUIRED);
  placement.offer(disks);
  return placement;
}

void the_only_disk_is_picked()
{
  check(offered({blank_disk()}).index() == 0);
}

void nothing_is_picked_between_two_disks()
{
  const Placement placement = offered({blank_disk(), shared_disk(80)});
  check(placement.disk() == nullptr && !placement.ready());
}

void a_blank_disk_is_used_whole()
{
  const Placement placement = offered({blank_disk()});
  check(placement.mode() == Mode::erase && placement.ready());
}

void a_disk_in_use_offers_its_empty_space_first()
{
  const Placement placement = offered({shared_disk(80)});
  check(placement.mode() == Mode::empty && placement.size() == 80);
  check(placement.ready());
}

void a_full_disk_is_never_erased_without_asking()
{
  const Placement placement = offered({shared_disk(0)});
  check(placement.mode() == Mode::none && !placement.ready());
}

void a_disk_that_cannot_be_erased_is_not_ready()
{
  Disk disk = shared_disk(0);
  disk.erasable = false;
  Placement placement = offered({disk});
  check(placement.choose(Mode::erase) && !placement.ready());
}

void the_size_stays_between_required_and_empty()
{
  Placement placement = offered({shared_disk(80)});
  check(placement.resize(1) && placement.size() == REQUIRED);
  check(placement.resize(500) && placement.size() == 80);
}

void too_little_empty_space_cannot_be_resized_into_use()
{
  Placement placement = offered({shared_disk(REQUIRED - 1)});
  check(!placement.resize(REQUIRED) && !placement.ready());
}

void each_disk_remembers_its_choice()
{
  Placement placement = offered({shared_disk(80), shared_disk(90)});
  check(placement.pick(0) && placement.resize(50));
  check(placement.pick(1) && placement.choose(Mode::erase));
  check(placement.pick(0));
  check(placement.mode() == Mode::empty && placement.size() == 50);
  check(placement.pick(1) && placement.mode() == Mode::erase);
}

void a_disk_that_does_not_exist_cannot_be_picked()
{
  Placement placement = offered({blank_disk()});
  check(!placement.pick(1) && !placement.pick(-2) && placement.index() == 0);
}

}

int main()
{
  the_only_disk_is_picked();
  nothing_is_picked_between_two_disks();
  a_blank_disk_is_used_whole();
  a_disk_in_use_offers_its_empty_space_first();
  a_full_disk_is_never_erased_without_asking();
  a_disk_that_cannot_be_erased_is_not_ready();
  the_size_stays_between_required_and_empty();
  too_little_empty_space_cannot_be_resized_into_use();
  each_disk_remembers_its_choice();
  a_disk_that_does_not_exist_cannot_be_picked();
}
