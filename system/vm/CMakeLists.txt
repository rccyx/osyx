pkg_check_modules(LIBVIRT REQUIRED IMPORTED_TARGET libvirt)
add_program(vm PkgConfig::LIBVIRT)
