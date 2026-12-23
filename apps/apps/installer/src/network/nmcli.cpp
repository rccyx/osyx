#include "network/nmcli.hpp"

#include "process/process.hpp"

#include <QObject>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <coroutine>
#include <expected>
#include <memory>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::network {

namespace {

class Running : private std::suspend_always
{
private:
  QStringList _arguments;
  std::unique_ptr<QProcess> _process = std::make_unique<QProcess>();

public:
  explicit Running(QStringList arguments)
      : _arguments(std::move(arguments))
  {
  }

  Running(const Running&) = delete;
  Running& operator=(const Running&) = delete;
  Running(Running&&) = delete;
  Running& operator=(Running&&) = delete;

  ~Running()
  {
    QProcess* process = _process.release();
    process->disconnect();
    if (process->state() == QProcess::NotRunning) {
      process->deleteLater();
      return;
    }
    QObject::connect(process, &QProcess::finished, process, &QObject::deleteLater);
    process->kill();
  }

  using std::suspend_always::await_ready;

  void await_suspend(std::coroutine_handle<> waiting)
  {
    QProcess* process = _process.get();
    process->setProcessChannelMode(QProcess::MergedChannels);
    QObject::connect(process, &QProcess::finished, process,
                     [waiting] { waiting.resume(); });
    QObject::connect(process, &QProcess::errorOccurred, process,
                     [waiting](QProcess::ProcessError error) {
                       if (error == QProcess::FailedToStart) {
                         waiting.resume();
                       }
                     });
    process->start("nmcli", _arguments);
  }

  [[nodiscard]] std::expected<QString, process::ExitError> await_resume()
  {
    QString output = QString::fromUtf8(_process->readAll()).trimmed();
    return process::outcome(*_process)
        .transform([&output] { return std::move(output); })
        .transform_error([&output](process::ExitError error) {
          if (error.fault == process::Fault::refused) {
            error.reason = std::move(output);
          }
          return error;
        });
  }
};

}

ryx::task<std::expected<QString, process::ExitError>> nmcli(QStringList arguments)
{
  co_return co_await Running(std::move(arguments));
}

}
