#include "process/lines.hpp"

#include "harness/check.hpp"

#include <QByteArray>
#include <QStringList>

using osyx::process::take_lines;

namespace {

void an_unfinished_line_waits_for_its_end()
{
  QByteArray buffer = "first\nsec";
  check(take_lines(buffer) == QStringList{"first"});
  buffer += "ond\n";
  check(take_lines(buffer) == QStringList{"second"});
  check(buffer.isEmpty());
}

void colors_are_removed()
{
  QByteArray buffer = "\x1b[1;32mdone\x1b[0m\n";
  check(take_lines(buffer) == QStringList{"done"});
}

void a_progress_line_shows_its_last_state()
{
  QByteArray buffer = "10%\r50%\r100%\n";
  check(take_lines(buffer) == QStringList{"100%"});
}

void blank_lines_are_dropped()
{
  QByteArray buffer = "one\n\n  \ntwo\n";
  check((take_lines(buffer) == QStringList{"one", "two"}));
}

}

int main()
{
  an_unfinished_line_waits_for_its_end();
  colors_are_removed();
  a_progress_line_shows_its_last_state();
  blank_lines_are_dropped();
}
