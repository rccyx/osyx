#include "icons/lookup.hpp"

#include "harness/check.hpp"
#include "harness/file.hpp"

#include <QDir>
#include <QFile>
#include <QStringList>
#include <QTemporaryDir>

namespace {
using launcher::resolve_icon;

void finds_an_svg_by_its_name()
{
  const QTemporaryDir icons;
  write_file(icons.filePath("figma.svg"), "svg");
  check(resolve_icon({icons.path()}, "figma").toLocalFile() ==
        icons.filePath("figma.svg"));
}

void other_image_types_do_not_count()
{
  const QTemporaryDir icons;
  write_file(icons.filePath("figma.png"), "png");
  check(resolve_icon({icons.path()}, "figma").isEmpty());
}

void users_icon_wins_over_the_shipped_one()
{
  const QTemporaryDir user;
  const QTemporaryDir shipped;
  write_file(user.filePath("figma.svg"), "user");
  write_file(shipped.filePath("figma.svg"), "shipped");
  check(resolve_icon({user.path(), shipped.path()}, "figma").toLocalFile() ==
        user.filePath("figma.svg"));
}

void shipped_icon_is_used_when_the_user_has_no_icon_folder()
{
  const QTemporaryDir shipped;
  write_file(shipped.filePath("figma.svg"), "shipped");
  const QStringList folders{shipped.filePath("absent"), shipped.path()};
  check(resolve_icon(folders, "figma").toLocalFile() ==
        shipped.filePath("figma.svg"));
}

void link_out_of_the_folder_is_not_followed()
{
  const QTemporaryDir directory;
  check(QDir(directory.path()).mkpath("icons"));
  write_file(directory.filePath("secret.svg"), "private");
  check(QFile::link(directory.filePath("secret.svg"),
                    directory.filePath("icons/escape.svg")));
  check(resolve_icon({directory.filePath("icons")}, "escape").isEmpty());
}

void parent_folder_cannot_be_reached_by_name()
{
  const QTemporaryDir directory;
  check(QDir(directory.path()).mkpath("icons"));
  write_file(directory.filePath("secret.svg"), "private");
  check(resolve_icon({directory.filePath("icons")}, "../secret").isEmpty());
}
}

int main()
{
  finds_an_svg_by_its_name();
  other_image_types_do_not_count();
  users_icon_wins_over_the_shipped_one();
  shipped_icon_is_used_when_the_user_has_no_icon_folder();
  link_out_of_the_folder_is_not_followed();
  parent_folder_cannot_be_reached_by_name();
}
