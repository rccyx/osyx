#!/usr/bin/env bash
set -Eeuo pipefail

POWYX_REPO_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd -- "$POWYX_REPO_DIR"

# shellcheck source=package/lib/_shell.sh
source package/lib/_shell.sh
# shellcheck source=package/lib/_build.sh
source package/lib/_build.sh

_qt_bins() {
  if command -v qmlformat >/dev/null && command -v qmllint >/dev/null; then
    dirname "$(command -v qmlformat)"
  else
    qtpaths6 --query QT_HOST_BINS
  fi
}

_cpp_sources() {
  find src tests -type f \( -name '*.cpp' -o -name '*.hpp' \) -print0
}

_qml_sources() {
  find src/ui -type f -name '*.qml' -print0
}

_format() {
  local qt_bins
  qt_bins="$(_qt_bins)"

  _cpp_sources | xargs -0 -r clang-format -i
  _qml_sources | xargs -0 -r "$qt_bins/qmlformat" -i
}

_format_check() {
  local qt_bins file
  qt_bins="$(_qt_bins)"

  _cpp_sources | xargs -0 -r clang-format --dry-run --Werror
  _qml_sources | while IFS= read -r -d '' file; do
    "$qt_bins/qmlformat" "$file" | diff -u "$file" -
  done
}

_lint() {
  local qt_bins qml_import_path path
  local -a paths args=()

  python3 lint/check-line-limits.py
  python3 lint/check-module-boundaries.py

  qt_bins="$(_qt_bins)"
  qml_import_path="${QML_IMPORT_PATH:-$(qtpaths6 --query QT_INSTALL_QML)}"
  IFS=: read -r -a paths <<< "$qml_import_path"
  for path in "${paths[@]}"; do
    args+=(-I "$path")
  done
  _qml_sources | xargs -0 -r "$qt_bins/qmllint" "${args[@]}" -I src/ui --max-warnings 0

  _powyx_configure test
  find src tests -type f -name '*.cpp' -print0 |
    xargs -0 -r -n 1 -P 2 clang-tidy --quiet --config-file=.clang-tidy -p build/test
  cppcheck --enable=all --error-exitcode=1 --inline-suppr \
    --suppress=checkersReport --suppress=missingInclude --suppress=normalCheckLevelMaxBranches \
    --suppressions-list=cppcheck.suppressions --std=c++23 --library=qt --library=posix -I src -I tests src tests
}

_shellcheck() {
  find package -type f \( -name '*.sh' -o -name build -o -name install -o -name uninstall \) -print0 |
    xargs -0 -r shellcheck -x -P SCRIPTDIR -P .
}

_test() {
  _powyx_build "$1"
  ctest --preset "$1"
}

case "${1:-}" in
  format) _format ;;
  format-check) _format_check ;;
  lint) _lint ;;
  shellcheck) _shellcheck ;;
  test) _test test ;;
  check)
    _format_check
    _lint
    _shellcheck
    _test test
    ;;
  sanitizers)
    _test asan
    _test ubsan
    ;;
  run) exec ./build/release/powyx ;;
  ln) ln -sf build/release/compile_commands.json . ;;
  clean) rm -rf build compile_commands.json ;;
  *) _powyx_fail 'usage: bash package/dev.sh {format|format-check|lint|shellcheck|test|check|sanitizers|run|ln|clean}' ;;
esac
