#include "icons/pictures.hpp"

#include "icons/names.hpp"

#include <QColor>
#include <QDir>
#include <QFile>
#include <QImage>
#include <QImageReader>
#include <QList>
#include <QPainter>
#include <QQmlEngine>
#include <QQuickImageProvider>
#include <QRegularExpression>
#include <QSize>
#include <QString>
#include <QStringList>
#include <Qt>
#include <QtGui/qrgb.h>
#include <memory>

namespace osyx::icons {
namespace {

QString _path(const QStringList& folders, const QString& name)
{
  for (const auto& folder : folders) {
    const auto path = QDir(folder).filePath(name + ".svg");
    if (QFile::exists(path)) {
      return path;
    }
  }
  return {};
}

bool _row_visible(const QImage& image, int y)
{
  for (int x = 0; x < image.width(); ++x) {
    if (qAlpha(image.pixel(x, y)) != 0) {
      return true;
    }
  }
  return false;
}

bool _visible(const QImage& image)
{
  for (int y = 0; y < image.height(); ++y) {
    if (_row_visible(image, y)) {
      return true;
    }
  }
  return false;
}

QSize _fit(const QSize& original, const QSize& requested)
{
  constexpr int LIMIT = 1024;
  const QSize cap(LIMIT, LIMIT);
  const auto& wanted = requested.isEmpty() ? original : requested;
  return original.scaled(wanted.boundedTo(cap), Qt::KeepAspectRatio)
      .expandedTo(QSize(1, 1));
}

QImage _tinted(QImage image, const QColor& color)
{
  QPainter painter(&image);
  painter.setCompositionMode(QPainter::CompositionMode_SourceIn);
  painter.fillRect(image.rect(), color);
  painter.end();
  return image;
}

}

Pictures::Pictures(const QList<Folder>& folders)
    : QQuickImageProvider(QQuickImageProvider::Image)
{
  for (const auto& folder : folders) {
    _folders.append(pictures_folder(folder));
  }
}

QImage Pictures::requestImage(const QString& id, QSize* size,
                              const QSize& requested_size)
{
  static const QRegularExpression request(
      QStringLiteral(R"(\A(?:([0-9a-fA-F]{6})/)?([^/]+)\z)"));
  const auto match = request.match(id);
  if (!match.hasMatch()) {
    return {};
  }

  const auto path = _path(_folders, match.captured(2));
  if (path.isEmpty()) {
    return {};
  }
  QImageReader reader(path, "svg");
  const auto original = reader.size();
  if (!original.isValid() || original.isEmpty()) {
    return {};
  }
  reader.setScaledSize(_fit(original, requested_size));
  const auto image =
      reader.read().convertToFormat(QImage::Format_ARGB32_Premultiplied);
  if (image.isNull() || !_visible(image)) {
    return {};
  }
  if (size != nullptr) {
    *size = original;
  }
  const auto color = match.captured(1);
  return color.isEmpty() ? image : _tinted(image, QColor("#" + color));
}

void show_icons(QQmlEngine& engine, const QList<Folder>& folders)
{
  engine.addImageProvider("icons", std::make_unique<Pictures>(folders).release());
}

}
