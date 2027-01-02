#include "config/config.hpp"
#include "harness/check.hpp"
#include "harness/file.hpp"
#include "window/overlay.hpp"

#include <QDir>
#include <QFile>
#include <QGuiApplication>
#include <QList>
#include <QPoint>
#include <QQuickItem>
#include <QString>
#include <QTest>
#include <QVector>
#include <Qt>
#include <algorithm>
#include <cmath>
#include <utility>

namespace {
const QString ICONS = QStringLiteral(LAUNCHER_SOURCE_DIR "/../../packages/icons");

QVector<launcher::App> _shipped_apps(int count)
{
  const auto files = QDir(ICONS + "/svg")
                         .entryList(QStringList{"*.svg"}, QDir::Files, QDir::Name);
  QVector<launcher::App> apps;
  for (const auto& file : files.first(count)) {
    const auto name = file.chopped(4);
    apps.push_back({name, name, {"/not-a-real-program"}, {}});
  }
  return apps;
}

QList<QQuickItem*> _items(QQuickItem* root, const QString& name)
{
  QList<QQuickItem*> found;
  if (root->objectName() == name) {
    found.push_back(root);
  }
  for (auto* child : root->childItems()) {
    found.append(_items(child, name));
  }
  return found;
}

QList<QQuickItem*> _loaded_icons(const Overlay& overlay, int count)
{
  QList<QQuickItem*> icons;
  check(QTest::qWaitFor(
      [&] {
        icons = _items(overlay.window()->contentItem(), "appIcon");
        return icons.size() == count &&
               std::ranges::all_of(icons, [](const QQuickItem* icon) {
                 return icon->property("status").toInt() == 1;
               });
      },
      5000));
  return icons;
}

void every_page_loads_its_icons()
{
  Overlay overlay(_shipped_apps(35), ICONS);
  overlay.window()->resize(1920, 1080);
  for (const auto& [page, tiles] :
       {
           std::pair{0, 9},
           std::pair{1, 9},
           std::pair{2, 9},
           std::pair{3, 8}
  })
  {
    overlay.workspace().goTo(page);
    check(_loaded_icons(overlay, tiles).size() == tiles);
    overlay.settle("pageTransition");
  }
}

void icon_sits_above_its_label_in_the_same_column()
{
  Overlay overlay(_shipped_apps(9), ICONS);
  overlay.window()->resize(1920, 1080);
  for (const auto* icon : _loaded_icons(overlay, 9)) {
    auto* tile = icon->parentItem();
    const auto labels = _items(tile, "appLabel");
    check(labels.size() == 1);
    const auto* label = labels.front();
    check(std::abs(label->x() - icon->x()) < 1);
    check(label->y() > icon->y() + icon->height());
    check(label->y() + label->height() < tile->height());
  }
}

void clicking_a_page_marker_opens_that_page()
{
  Overlay overlay(_shipped_apps(22), ICONS);
  const auto markers = _items(overlay.window()->contentItem(), "pageMarker2");
  check(markers.size() == 1);
  const auto* marker = markers.front();
  QTest::mouseClick(
      overlay.window(), Qt::LeftButton, Qt::NoModifier,
      marker->mapToScene({marker->width() / 2, marker->height() / 2}).toPoint());
  check(overlay.workspace().page() == 2);
}

void light_follows_the_pointer_while_the_tile_stays_still()
{
  Overlay overlay(_shipped_apps(9), ICONS);
  auto* tile = _loaded_icons(overlay, 9).front()->parentItem();
  const auto corner = tile->mapToScene({tile->width(), tile->height()});
  const auto pointer =
      tile->mapToScene({tile->width() * 0.78, tile->height() * 0.72}).toPoint();
  QTest::mouseMove(overlay.window(), pointer);
  check(QTest::qWaitFor([tile] {
    return tile->property("lightX").toReal() > 0.70 &&
           tile->property("lightY").toReal() > 0.65 &&
           tile->property("interaction").toReal() > 0.60;
  }));
  check(tile->mapToScene({tile->width(), tile->height()}) == corner);
}

void new_theme_recolors_the_icons()
{
  Overlay overlay(_shipped_apps(1), ICONS);
  check(_loaded_icons(overlay, 1).size() == 1);
  write_file(overlay.theme_path(), palette("#eeddbb"));
  check(QTest::qWaitFor(
      [&overlay] {
        const auto icons = _items(overlay.window()->contentItem(), "appIcon");
        return icons.size() == 1 &&
               icons.front()->property("source").toUrl().toString().contains(
                   "/eeddbb/");
      },
      3000));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  every_page_loads_its_icons();
  icon_sits_above_its_label_in_the_same_column();
  clicking_a_page_marker_opens_that_page();
  light_follows_the_pointer_while_the_tile_stays_still();
  new_theme_recolors_the_icons();
}
