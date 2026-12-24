calamares_add_plugin(wifi
  TYPE viewmodule
  EXPORT_MACRO PLUGINDLLEXPORT_PRO
  SOURCES wifi.cpp wifi_step.cpp
  LINK_PRIVATE_LIBRARIES Qt6::DBus ryx::ryx
  SHARED_LIB)
installer_target(calamares_viewmodule_wifi)
