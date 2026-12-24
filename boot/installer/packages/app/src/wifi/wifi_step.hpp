#ifndef OSYX_WIFI_STEP_HPP
#define OSYX_WIFI_STEP_HPP

#include "DllMacro.h"
#include "utils/PluginFactory.h"
#include "viewpages/QmlViewStep.h"
#include "wifi.hpp"

namespace osyx {

class PLUGINDLLEXPORT WifiStep final : public Calamares::QmlViewStep
{
  Q_OBJECT

private:
  Wifi* _wifi;
  bool _skipped = false;

public:
  explicit WifiStep(QObject* parent = nullptr);

  [[nodiscard]] QString prettyName() const override;
  [[nodiscard]] bool isNextEnabled() const override;
  [[nodiscard]] bool isBackEnabled() const override;
  [[nodiscard]] bool isAtBeginning() const override;
  [[nodiscard]] bool isAtEnd() const override;
  void onActivate() override;
  QObject* getConfig() override;

private:
  void _skip();
};

} // namespace osyx

CALAMARES_PLUGIN_FACTORY_DECLARATION(WifiStepFactory)

#endif
