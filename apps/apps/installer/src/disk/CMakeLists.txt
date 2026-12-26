# draws the recovery key as a QR code
pkg_check_modules(QRENCODE REQUIRED IMPORTED_TARGET libqrencode)
add_plugin(disk viewmodule LIBRARIES installer_placement disk_engine PkgConfig::QRENCODE)
