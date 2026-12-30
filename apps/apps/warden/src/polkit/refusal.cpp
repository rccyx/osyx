#include "polkit/refusal.hpp"

#include "settings/failure.hpp"

#include <QCoreApplication>
#include <QDebug>
#include <QDir>
#include <QFile>
#include <QIODevice>
#include <QSaveFile>
#include <QStandardPaths>
#include <QString>
#include <QtLogging>
#include <ryx/ryx.hpp>

namespace warden::polkit {
namespace {

constexpr int START_TIME = 19;

auto _save(const QString& pid, const QString& path)
{
  return ryx::run<"RefusalUnsaved">([pid, path]() -> ryx::Result<void, QString> {
           QFile stat("/proc/" + pid + "/stat");
           if (!stat.open(QIODevice::ReadOnly)) {
             return ryx::err(stat.errorString());
           }
           const auto text = QString::fromUtf8(stat.readAll());
           const auto fields = text.mid(text.lastIndexOf(')') + 2).split(' ');
           const auto line = pid + ' ' + fields.value(START_TIME);
           QSaveFile note(path);
           if (!note.open(QIODevice::WriteOnly) || note.write(line.toUtf8()) < 0 ||
               !note.commit())
           {
             return ryx::err(note.errorString());
           }
           return ryx::ok();
         })
      .msg<"can't note the refusal, so sudo asks in the terminal">()
      .ctx(path);
}

}

void note_refusal(const QString& pid)
{
  const QDir runtime(
      QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation));
  _save(pid, runtime.filePath("warden.refused"))
      .match([] {}, ryx::on<"RefusalUnsaved">([](const auto& failure) {
               qCritical().noquote() << QCoreApplication::applicationName() + ":"
                                     << osyx::settings::describe(failure);
             }));
}

}
