#include "network/nmcli.hpp"

#include "process/process.hpp"

#include <QObject>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <coroutine>
#include <memory>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::network::nmcli {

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

  [[nodiscard]] ryx::Result<QString, process::ExitError> await_resume()
  {
    QString output = QString::fromUtf8(_process->readAll()).trimmed();
    auto ended = process::outcome(*_process);
    if (ended) {
      return ryx::ok(std::move(output));
    }
    if (ended.error().code) {
      ended.error().reason = std::move(output);
    }
    return ryx::err(std::move(ended).error());
  }
};

}

ryx::task<ryx::Result<QString, process::ExitError>> query(QStringList arguments)
{
  co_return co_await Running(std::move(arguments));
}

ryx::task<ryx::Result<void, process::ExitError>> change(QStringList arguments)
{
  co_return (co_await Running(std::move(arguments))).transform([](const QString&) {
  });
}

}
