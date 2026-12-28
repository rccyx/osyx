#include "icons/icons.hpp"

#include "icons/lookup.hpp"

#include <QImage>
#include <QImageReader>
#include <QPainter>
#include <QQuickImageProvider>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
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
