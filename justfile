python_sources := "provisioning home/flavors packages/syncer .github/workflows/scripts"
uv_run := "uv run --locked --all-packages"

# this sets up everything, sets venv & installs deps, you're ready to go.
@install-python-deps:
    uv sync --all-packages

@format-python:
    {{uv_run}} ruff check --config pyproject.toml --fix-only {{python_sources}}
    {{uv_run}} ruff format --config pyproject.toml {{python_sources}}

@check-format-python:
    {{uv_run}} ruff format --config pyproject.toml --check {{python_sources}}

@lint-python:
    {{uv_run}} ruff check --config pyproject.toml {{python_sources}}

    MYPYPATH=provisioning/src {{uv_run}} mypy --config-file pyproject.toml provisioning
    MYPYPATH=home/flavors {{uv_run}} mypy --config-file pyproject.toml home/flavors
    MYPYPATH=packages/syncer {{uv_run}} mypy --config-file pyproject.toml packages/syncer
    MYPYPATH=.github/workflows/scripts {{uv_run}} mypy --config-file pyproject.toml .github/workflows/scripts

    PYTHONPATH=provisioning/src {{uv_run}} pylint --rcfile=pyproject.toml --source-roots=provisioning/src provisioning
    PYTHONPATH=home/flavors {{uv_run}} pylint --rcfile=pyproject.toml --source-roots=home/flavors home/flavors
    PYTHONPATH=packages/syncer {{uv_run}} pylint --rcfile=pyproject.toml --source-roots=packages/syncer packages/syncer
    PYTHONPATH=.github/workflows/scripts {{uv_run}} pylint --rcfile=pyproject.toml --source-roots=.github/workflows/scripts .github/workflows/scripts

@test-python:
    PYTHONPATH=provisioning/src {{uv_run}} python -B -m unittest discover -s provisioning/tests -v

# discover shell scripts across the repository, including extensionless executables
@lint-shell:
    #!/usr/bin/env bash
    set -euo pipefail

    git ls-files --cached --others --exclude-standard -z | {
        status=0

        while IFS= read -r -d '' file; do
            [[ -f "$file" && ! -L "$file" ]] || continue

            IFS= read -r -n 256 first_line < "$file" || :

            if [[ "$first_line" =~ ^#!.*[/[:space:]](bash|sh|dash|zsh)([[:space:]]|$) ]]; then
                dialect="${BASH_REMATCH[1]}"
            else
                case "${file##*/}" in
                    *.sh|*.bash|.bashrc|.bash_profile|.bash_login|.bash_logout)
                        dialect=bash ;;
                    .profile)
                        dialect=sh ;;
                    *.dash)
                        dialect=dash ;;
                    *.zsh|.zshrc|.zshenv|.zprofile|.zlogin|.zlogout)
                        dialect=zsh ;;
                    *)
                        continue ;;
                esac
            fi

            printf '[%s] %s\n' "$dialect" "$file"

            case "$dialect" in
                bash|sh|dash)
                    "$dialect" -n "$file" || status=1
                    shellcheck -x -P SCRIPTDIR -S warning -s "$dialect" -- "$file" || status=1
                    ;;
                zsh)
                    zsh -f -n "$file" || status=1
                    ;;
            esac
        done

        exit "$status"
    }

# discover all Lua files across the repository
@lint-lua:
    #!/usr/bin/env bash
    set -euo pipefail

    git ls-files --cached --others --exclude-standard -z -- '*.lua' '*.luacheckrc' |
        xargs -0 -r luacheck --config .luacheckrc --