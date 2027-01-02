#include "card/pixels.hpp"

#include "harness/check.hpp"

#include <QByteArray>
#include <QGuiApplication>
#include <QImage>
#include <QJsonObject>
#include <QSize>
#include <QString>
#include <QTemporaryFile>

namespace {
QImage _show(const QJsonObject& picture)
{
  const auto id = notifications::pixels_url(picture).path().mid(1);
  QSize size;
  return notifications::Pixels().requestImage(id, &size, {});
}

QJsonObject _picture(const QString& path, int height)
{
  return {
      {"path",   path  },
      {"width",  1     },
      {"height", height},
      {"stride", 4     },
      {"alpha",  false }
  };
}

void padded_lines_come_out_straight()
{
  QTemporaryFile file;
  check(file.open());
  check(file.write(QByteArray::fromHex("ff000000"
                                       "00ff00")) == 7 &&
        file.flush());
  const auto image = _show(_picture(file.fileName(), 2));
  check(image.size() == QSize(1, 2));
  check(image.pixelColor(0, 0) == QColor(255, 0, 0));
  check(image.pixelColor(0, 1) == QColor(0, 255, 0));
}

void a_file_that_is_too_short_shows_nothing()
{
  QTemporaryFile file;
  check(file.open());
  check(file.write("abc") == 3 && file.flush());
  check(_show(_picture(file.fileName(), 9)).isNull());
}

void a_new_picture_in_the_same_file_has_a_new_address()
{
  const auto picture = _picture("/tmp/same", 1);
  check(notifications::pixels_url(picture) != notifications::pixels_url(picture));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  padded_lines_come_out_straight();
  a_file_that_is_too_short_shows_nothing();
  a_new_picture_in_the_same_file_has_a_new_address();
}
