#include "icons.hpp"

#include <QDir>
#include <QFileInfo>
#include <QImage>
#include <QImageReader>
#include <QPainter>
#include <QQuickImageProvider>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <Qt>
#include <QtGui/qrgb.h>
#include <utility>

namespace launcher {
namespace {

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

}

bool valid_icon(const QString& name)
{
  static const QRegularExpression pattern(
      QStringLiteral(R"(\A[A-Za-z0-9_-][A-Za-z0-9_.-]*\z)"));
  return pattern.match(name).hasMatch() &&
         !name.endsWith(QStringLiteral(".svg"), Qt::CaseInsensitive) &&
         !name.endsWith(QStringLiteral(".png"), Qt::CaseInsensitive);
}

QUrl resolve_icon(const QStringList& directories, const QString& basename)
{
  if (!valid_icon(basename)) {
    return {};
  }
  for (const auto& directory : directories) {
    const auto root = QFileInfo(directory).canonicalFilePath();
    const QFileInfo file(
        QDir(directory).filePath(basename + QStringLiteral(".svg")));
    const auto path = file.canonicalFilePath();
    if (!root.isEmpty() && file.isFile() && file.isReadable() &&
        path.startsWith(root + QDir::separator()))
    {
      return QUrl::fromLocalFile(path);
    }
  }
  return {};
}

Icons::Icons(QStringList directories)
    : QQuickImageProvider(QQuickImageProvider::Image)
    , _directories(std::move(directories))
{
}

QImage Icons::requestImage(const QString& id, QSize* size,
                           const QSize& requested_size)
{
  static const QRegularExpression request(
      QStringLiteral(R"(\A([0-9a-fA-F]{6})/([^/]+)\z)"));
  const auto match = request.match(id);
  if (!match.hasMatch()) {
    return {};
  }

  const auto path = resolve_icon(_directories, match.captured(2));
  if (path.isEmpty()) {
    return {};
  }
  QImageReader reader(path.toLocalFile(), "svg");
  const auto original = reader.size();
  if (!original.isValid() || original.isEmpty()) {
    return {};
  }
  constexpr int LIMIT = 1024;
  const QSize cap(LIMIT, LIMIT);
  const auto bounds = requested_size.isValid() && !requested_size.isEmpty()
                          ? requested_size.boundedTo(cap)
                          : original.boundedTo(cap);
  reader.setScaledSize(
      original.scaled(bounds, Qt::KeepAspectRatio).expandedTo(QSize(1, 1)));
  auto image = reader.read().convertToFormat(QImage::Format_ARGB32_Premultiplied);
  if (image.isNull() || !_visible(image)) {
    return {};
  }
  if (size != nullptr) {
    *size = original;
  }
  QPainter painter(&image);
  painter.setCompositionMode(QPainter::CompositionMode_SourceIn);
  painter.fillRect(image.rect(), QColor("#" + match.captured(1)));
  painter.end();
  return image;
}

}
