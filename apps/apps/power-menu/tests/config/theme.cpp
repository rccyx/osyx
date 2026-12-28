#include "config/config.hpp"
#include "harness/check.hpp"
#include "harness/file.hpp"

#include <QByteArray>
#include <QColor>
#include <QTemporaryDir>
#include <ryx/ryx.hpp>

namespace {
bool _accepts(const QByteArray& contents)
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("theme.toml");
  write_file(path, contents);
  return ryx::Result(power::config::load_theme(path)).has_value();
}

void confirm_color_is_read()
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("theme.toml");
  write_file(path, "[theme]\nconfirm='#B8BAB4'\n");
  const ryx::Result confirm = power::config::load_theme(path);
  check(confirm && *confirm == QColor("#B8BAB4"));
}

void anything_but_one_hex_color_is_refused()
{
  check(!_accepts("[theme]\nconfirm='#XYZ123'"));
  check(!_accepts("[theme]\nconfirm=42"));
  check(!_accepts("[theme]\nconfirm='#E7BE5B'\nextra=true"));
  check(!_accepts("confirm='#E7BE5B'"));
  check(!_accepts("[theme]\nconfirm='#E7BE5B'\n[actions]\nlock='a'"));
  check(!_accepts("[theme]\nconfirm='unterminated"));
}
}

int main()
{
  confirm_color_is_read();
  anything_but_one_hex_color_is_refused();
}
