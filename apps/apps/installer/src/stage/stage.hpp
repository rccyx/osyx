#ifndef OSYX_STAGE_HPP
#define OSYX_STAGE_HPP

#include "CppJob.h"
#include "DllMacro.h"
#include "Job.h"
#include "process/process.hpp"
#include "progress.hpp"
#include "retry/pauses.hpp"
#include "utils/PluginFactory.h"

#include <QProcessEnvironment>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <optional>

namespace osyx {

class PLUGINDLLEXPORT Stage final : public Calamares::CppJob
{
  Q_OBJECT

private:
  Progress* _progress;
  QString _name;
  QString _command;
  QRegularExpression _section;
  QRegularExpression _missing;
  QVariantList _left;
  QStringList _tail;
  std::optional<int> _skip_code;
  bool _user = false;
  bool _online = false;
  bool _secrets = false;

public:
  explicit Stage(QObject* parent = nullptr);

  [[nodiscard]] QString prettyName() const override;
  [[nodiscard]] QString prettyStatusMessage() const override;
  Calamares::JobResult exec() override;
  void setConfigurationMap(const QVariantMap& configuration) override;

private:
  [[nodiscard]] QStringList _argv() const;
  [[nodiscard]] QProcessEnvironment _environment() const;
  [[nodiscard]] std::optional<Calamares::JobResult> _attempt(Pauses& pauses);
  [[nodiscard]] std::optional<Calamares::JobResult>
  _settle(const process::ExitError& error, Pauses& pauses);
  [[nodiscard]] Answer _next(bool skippable, Pauses& pauses);
  [[nodiscard]] bool _offline() const;
  [[nodiscard]] bool _reconnect();
  void _report(const QStringList& lines);
  void _collect(const QString& line);
  void _follow(const QString& line);
};

}

CALAMARES_PLUGIN_FACTORY_DECLARATION(StageFactory)

#endif
