calamares_add_plugin(stage
  TYPE job
  EXPORT_MACRO PLUGINDLLEXPORT_PRO
  SOURCES progress.cpp stage.cpp
  LINK_PRIVATE_LIBRARIES Qt6::DBus Qt6::Qml
  SHARED_LIB)
installer_target(calamares_job_stage)
