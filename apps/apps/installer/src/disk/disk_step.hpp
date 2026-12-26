#ifndef OSYX_DISK_STEP_HPP
#define OSYX_DISK_STEP_HPP

#include "DllMacro.h"
#include "disks.hpp"
#include "utils/PluginFactory.h"
#include "viewpages/QmlViewStep.h"

#include <QFutureWatcher>

class Config;
class PartitionCoreModule;

namespace osyx {

class PLUGINDLLEXPORT DiskStep final : public Calamares::QmlViewStep
{
  Q_OBJECT

private:
  Config* _config;
  PartitionCoreModule* _core;
  Disks _disks;
  QFutureWatcher<void> _scan;
  bool _rehearsal = false;

public:
  explicit DiskStep(QObject* parent = nullptr);

  QString prettyName() const override;
  QString prettyStatus() const override;
  bool isNextEnabled() const override;
  bool isBackEnabled() const override;
  bool isAtBeginning() const override;
  bool isAtEnd() const override;
  void onActivate() override;
  void onLeave() override;
  Calamares::JobList jobs() const override;
  void setConfigurationMap(const QVariantMap& configuration) override;
  Calamares::RequirementsList checkRequirements() override;
  QObject* getConfig() override;
};

} // namespace osyx

CALAMARES_PLUGIN_FACTORY_DECLARATION(DiskStepFactory)

#endif
