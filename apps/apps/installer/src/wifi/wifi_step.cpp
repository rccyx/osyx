#include "wifi_step.hpp"

#include "ViewManager.h"
#include "utils/PluginFactory.h"
#include "viewpages/QmlViewStep.h"
#include "wifi.hpp"

#include <QTimer>

namespace osyx {

WifiStep::WifiStep(QObject* parent)
    : Calamares::QmlViewStep(parent)
    , _wifi(new Wifi(this))
{
  connect(_wifi, &Wifi::online_changed, this, [this] {
    emit nextStatusChanged(_wifi->online());
    _skip();
  });
}

QString WifiStep::prettyName() const
{
  return tr("Network");
}

bool WifiStep::isNextEnabled() const
{
  return _wifi->online();
}

bool WifiStep::isBackEnabled() const
{
  return true;
}

bool WifiStep::isAtBeginning() const
{
  return true;
}

bool WifiStep::isAtEnd() const
{
  return true;
}

void WifiStep::onActivate()
{
  Calamares::QmlViewStep::onActivate();
  _wifi->watch();
  _skip();
}

QObject* WifiStep::getConfig()
{
  return _wifi;
}

void WifiStep::_skip()
{
  if (_skipped || !_wifi->online()) {
    return;
  }
  _skipped = true;
  QTimer::singleShot(0, Calamares::ViewManager::instance(),
                     &Calamares::ViewManager::next);
}

} // namespace osyx

CALAMARES_PLUGIN_FACTORY_DEFINITION(WifiStepFactory,
                                    registerPlugin<osyx::WifiStep>();)
