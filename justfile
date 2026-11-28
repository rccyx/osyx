python_sources := "provisioning home/flavors packages/syncer .github/workflows/scripts"
uv_run := "uv run --locked --all-packages"

# this sets up everything, sets venv & installs deps, you're ready to go.
@install-python-deps:
    uv sync --all-packages

# pre commit hooks are needed for many things, aside from python projects
@install-hooks: install-python-deps
    {{uv_run}} pre-commit install --install-hooks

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