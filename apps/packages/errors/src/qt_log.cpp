#include "errors/qt_log.hpp"

#include "errors/log.hpp"

#include <QString>
#include <QtLogging>
#include <string_view>

namespace osyx::errors {
namespace {

struct Log
{
  std::string_view app;
  QtMessageHandler print{};
};

Log& _log()
{
  static Log log;
  return log;
}

void _write(QtMsgType type, const QMessageLogContext& context,
            const QString& message)
{
  _log().print(type, context, message);
  if (type != QtDebugMsg && type != QtInfoMsg) {
    keep(_log().app, message.toStdString());
  }
}

}

void start_log(std::string_view app)
{
  _log() = {.app = app, .print = qInstallMessageHandler(_write)};
}

}
