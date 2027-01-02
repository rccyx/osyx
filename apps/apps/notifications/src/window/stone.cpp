#include "window/stone.hpp"

#include "settings/failure.hpp"
#include "settings/table.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QDebug>
#include <QFile>
#include <QString>
#include <QUrl>
#include <QtCore/qtmetamacros.h>
#include <QtLogging>
#include <ryx/ryx.hpp>
#include <utility>

namespace notifications {
namespace {

QUrl _picture_in(const toml::table& table)
{
  const auto picture = osyx::settings::text(table["picture"]);
  return picture.isEmpty() ? QUrl() : QUrl::fromLocalFile(picture);
}

auto _find_picture(const QString& path)
{
  return ryx::run<"PictureUnreadable">(
             [path] { return osyx::settings::read(path); })
      .msg<"can't read which picture the flavor has">()
      .next<"PictureInvalid">([](const QByteArray& document) {
        return osyx::settings::parse_table(document).transform(_picture_in);
      })
      .msg<"can't tell which picture the flavor has">()
      .ctx(path);
}

}

Stone::Stone(QString path)
    : _path(std::move(path))
{
  refresh();
}

QUrl Stone::picture() const
{
  return _picture;
}

void Stone::refresh()
{
  if (!QFile::exists(_path)) {
    _use({});
    return;
  }
  const auto warn = [this](const auto& failure) {
    _warn(osyx::settings::describe(failure));
  };
  _find_picture(_path).match([this](const QUrl& picture) { _use(picture); },
                             ryx::on<"PictureUnreadable">(warn),
                             ryx::on<"PictureInvalid">(warn));
}

void Stone::_use(const QUrl& picture)
{
  _problem.clear();
  if (picture != _picture) {
    _picture = picture;
    Q_EMIT changed();
  }
}

void Stone::_warn(const QString& problem)
{
  if (problem != _problem) {
    _problem = problem;
    qWarning().noquote() << QCoreApplication::applicationName() + ":" << _problem;
  }
}

}
