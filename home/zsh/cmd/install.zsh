typeset -g _osyx_install_parent="${${(%):-%x}:A:h}"

install() {
  PYTHONPATH="$_osyx_install_parent${PYTHONPATH:+:$PYTHONPATH}" python3 -P -m install.main "$@"
}
