typeset -g _osyx_videdit_script="${${(%):-%x}:A:h}/videdit/main.py"

videdit() {
  python3 -P "$_osyx_videdit_script" "$@"
}
