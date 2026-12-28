#include "harness/check.hpp"
#include "harness/file.hpp"
#include "icons/icons.hpp"

#include <QColor>
#include <QGuiApplication>
#include <QImage>
#include <QSize>
#include <QStringList>
#include <QTemporaryDir>
#include <cmath>

namespace {
void icon_takes_the_requested_color()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("square.svg"),
             R"(<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20">
             <rect width="20" height="20"/></svg>)");
  launcher::Icons icons(QStringList{directory.path()});
  const auto image = icons.requestImage("aabbcc/square", nullptr, {20, 20});
  check(image.pixelColor(10, 10) == QColor("#aabbcc"));
}

void holes_stay_transparent()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("ring.svg"),
             R"(<svg xmlns="http://www.w3.org/2000/svg" width="60" height="40">
             <path fill-rule="evenodd" d="M0 0H60V40H0Z M20 10H40V30H20Z"/></svg>)");
  launcher::Icons icons(QStringList{directory.path()});
  const auto image = icons.requestImage("aabbcc/ring", nullptr, {120, 120});
  check(image.pixelColor(60, 40).alpha() == 0);
}

void half_transparent_parts_stay_half_transparent()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("faded.svg"),
             R"(<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20">
             <rect width="20" height="20" opacity="0.5"/></svg>)");
  launcher::Icons icons(QStringList{directory.path()});
  const auto image = icons.requestImage("aabbcc/faded", nullptr, {20, 20});
  check(std::abs(image.pixelColor(10, 10).alpha() - 128) <= 1);
}

void scaling_keeps_the_proportions()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("wide.svg"),
             R"(<svg xmlns="http://www.w3.org/2000/svg" width="60" height="40">
             <rect width="60" height="40"/></svg>)");
  launcher::Icons icons(QStringList{directory.path()});
  QSize original;
  const auto image = icons.requestImage("aabbcc/wide", &original, {120, 120});
  check(original == QSize(60, 40) && image.size() == QSize(120, 80));
}

void file_that_is_not_an_svg_has_no_image()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("broken.svg"), "not an SVG");
  launcher::Icons icons(QStringList{directory.path()});
  check(icons.requestImage("ffffff/broken", nullptr, {20, 20}).isNull());
}

void invisible_svg_has_no_image()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("empty.svg"),
             R"(<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20">
             <rect width="20" height="20" fill="none"/></svg>)");
  launcher::Icons icons(QStringList{directory.path()});
  check(icons.requestImage("ffffff/empty", nullptr, {20, 20}).isNull());
}

void malformed_requests_have_no_image()
{
  const QTemporaryDir directory;
  write_file(directory.filePath("square.svg"),
             R"(<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20">
             <rect width="20" height="20"/></svg>)");
  launcher::Icons icons(QStringList{directory.path()});
  check(icons.requestImage("bad/square", nullptr, {20, 20}).isNull());
  check(icons.requestImage("ffffff/../square", nullptr, {20, 20}).isNull());
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  icon_takes_the_requested_color();
  holes_stay_transparent();
  half_transparent_parts_stay_half_transparent();
  scaling_keeps_the_proportions();
  file_that_is_not_an_svg_has_no_image();
  invisible_svg_has_no_image();
  malformed_requests_have_no_image();
}
