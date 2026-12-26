#include "disk_step.hpp"

#include "Config.h"
#include "GlobalStorage.h"
#include "Job.h"
#include "JobQueue.h"
#include "core/PartUtils.h"
#include "core/PartitionCoreModule.h"
#include "firmware.hpp"
#include "modulesystem/Requirement.h"
#include "secrets.hpp"
#include "utils/PluginFactory.h"
#include "utils/Units.h"
#include "utils/Variant.h"
#include "viewpages/QmlViewStep.h"

#include <QQmlEngine>
#include <QtConcurrent/QtConcurrent>

namespace osyx {

namespace {
constexpr double REQUIRED_GIB = 74.5;

}

DiskStep::DiskStep(QObject* parent)
    : Calamares::QmlViewStep(parent)
    , _config(new Config(this))
    , _core(new PartitionCoreModule(this))
    , _disks(_config, _core)
{
  connect(&_disks, &Disks::changed, this,
          [this] { emit nextStatusChanged(_disks.placed()); });
  connect(&_scan, &QFutureWatcher<void>::finished, this,
          [this] { _disks.load(); });
  qmlRegisterSingletonInstance("osyx.firmware", 1, 0, "Firmware",
                               new Firmware(this));
}

QString DiskStep::prettyName() const
{
  return tr("Disk");
}

QString DiskStep::prettyStatus() const
{
  return _disks.summary();
}

bool DiskStep::isNextEnabled() const
{
  return _disks.placed();
}

bool DiskStep::isBackEnabled() const
{
  return true;
}

bool DiskStep::isAtBeginning() const
{
  return true;
}

bool DiskStep::isAtEnd() const
{
  return true;
}

void DiskStep::onActivate()
{
  _config->fillGSSecondaryConfiguration();
  Calamares::QmlViewStep::onActivate();
}

void DiskStep::onLeave()
{
  if (!_rehearsal) {
    _disks.apply();
  }
  Calamares::QmlViewStep::onLeave();
}

Calamares::JobList DiskStep::jobs() const
{
  return _rehearsal ? Calamares::JobList() : _core->jobs(_config);
}
void DiskStep::setConfigurationMap(const QVariantMap& configuration)
{
  _config->setConfigurationMap(configuration);
  Calamares::GlobalStorage* storage =
      Calamares::JobQueue::instance()->globalStorage();
  storage->insert("enableLuksAutomatedPartitioning", true);
  storage->insert("enrollCode", enroll_code());
  storage->insert(
      "defaultPartitionTableType",
      Calamares::getString(configuration, "defaultPartitionTableType"));

  const double required =
      Calamares::getDouble(configuration, "requiredStorage", REQUIRED_GIB);
  storage->insert("requiredStorageGiB", required);
  _disks.set_required(Calamares::GiBtoBytes(required));

  _core->partitionLayout().init(_config->defaultFsType(),
                                configuration.value("partitionLayout").toList());
  _core->dirFSRestrictLayout().init(
      configuration.value("directoryFilesystemRestrictions").toList());
  _rehearsal = configuration.contains("rehearsal");
  if (_rehearsal) {
    _disks.rehearse(configuration.value("rehearsal").toList());
  }
  else {
    _scan.setFuture(QtConcurrent::run([this] { _core->init(); }));
  }

  Calamares::QmlViewStep::setConfigurationMap(configuration);
}

Calamares::RequirementsList DiskStep::checkRequirements()
{
  const bool efi = PartUtils::isEfiSystem();
  return {
      {.name = QStringLiteral("osyx-uefi"),
       .enumerationText = [] { return tr("The machine starts in UEFI mode."); },
       .negatedText =
           [] {
             return tr(
                 "OSyx needs UEFI. Turn off legacy or CSM boot in the "
                 "firmware.");
           }, .satisfied = efi,
       .mandatory = true},
      {.name = QStringLiteral("osyx-chip"),
       .enumerationText =
           [] { return tr("The security chip and Secure Boot are on."); },
       .negatedText =
           [] {
             return tr(
                 "Turn on your security chip and Secure Boot. OSyx uses "
                 "them to open your disk by itself. Look for \"TPM\" and "
                 "\"Secure Boot\" in your computer's settings.");
           }, // without uefi there's no secure boot to turn on yet
       .satisfied = _rehearsal || !efi || Firmware::ready(),
       .mandatory = true},
  };
}

QObject* DiskStep::getConfig()
{
  return &_disks;
}

} // namespace osyx

CALAMARES_PLUGIN_FACTORY_DEFINITION(DiskStepFactory,
                                    registerPlugin<osyx::DiskStep>();)
