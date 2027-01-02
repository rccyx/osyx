#include "harness/check.hpp"
#include "icons/pictures.hpp"

#include <QDebug>
#include <QDir>
#include <QGuiApplication>
#include <QImage>
#include <QString>
#include <QStringList>
#include <QtLogging>

namespace {
bool _has_a_shape(const QImage& image)
{
  bool visible = false;
  bool transparent = false;
  for (int y = 0; y < image.height(); ++y) {
    for (int x = 0; x < image.width(); ++x) {
      const auto alpha = image.pixelColor(x, y).alpha();
      visible = visible || alpha > 0;
      transparent = transparent || alpha == 0;
    }
  }
  return visible && transparent;
}

void every_shipped_icon_draws_a_shape()
{
  const QDir folder(QStringLiteral(LAUNCHER_SOURCE_DIR "/../../packages/icons"));
  const auto files =
      QDir(folder.filePath("svg")).entryList(QStringList{"*.svg"}, QDir::Files);
  check(!files.isEmpty());
  osyx::icons::Pictures icons({
      {.path = folder.path(), .names = {}}
  });
  QStringList broken;
  for (const auto& file : files) {
    const auto image =
        icons.requestImage("f0eadc/" + file.chopped(4), nullptr, {96, 96});
    if (!_has_a_shape(image)) {
      broken.push_back(file);
    }
  }
  if (!broken.isEmpty()) {
    qCritical() << "icons without a shape:" << broken;
  }
  check(broken.isEmpty());
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  every_shipped_icon_draws_a_shape();
}
