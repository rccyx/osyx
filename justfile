uv_run := "uv run --locked --all-packages"
python_quality := "internals/python-quality/quality.py"

# this sets up everything, sets venv & installs deps, you're ready to go.
@install-python-deps:
    uv sync --all-packages

@format-python:
    {{uv_run}} python {{python_quality}} format

@check-format-python:
    {{uv_run}} python {{python_quality}} check-format

@lint-python:
    {{uv_run}} python {{python_quality}} lint

@test-python:
    {{uv_run}} python {{python_quality}} test

# every language, configs don't count
@lint-lines:
    python3 internals/line_limits.py

# builds the apps in internals/measure.toml and says what each one costs,
# `just measure launcher` does only that one
measure *apps:
    @python3 internals/measure.py {{apps}}

# plenty of the shell scripts have no extension
lint-shell:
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

# the workflows and actions in .github, submodules lint their own
@lint-ci:
    {{uv_run}} zizmor --offline --no-progress .github

lint-lua:
    #!/usr/bin/env bash
    set -euo pipefail

    git ls-files --cached --others --exclude-standard -z -- '*.lua' '*.luacheckrc' |
        xargs -0 -r luacheck --config .luacheckrc --
