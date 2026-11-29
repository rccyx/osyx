from tui import Row, State, console

from builders.cache import fingerprint, workspace
from builders.command import CommandError
from builders.host import (
    configure_seatd,
    install_packages,
    missing_packages,
    package_versions,
)
from builders.hypr_builder.context import (
    Context,
    context,
    packages,
    probe,
    specification,
)
from builders.hypr_builder.deps import (
    apply_dependencies,
    dependency_fingerprint,
    plan_dependencies,
)
from builders.hypr_builder.native import Build, build
from builders.hypr_builder.verify import validate_stack
from builders.install import PREFIX, Stage, destroy, install, installed

__all__ = ["apply", "doctor", "plan", "remove"]


def plan() -> None:
    manifest = specification()
    missing = missing_packages(packages(manifest))
    if missing:
        console.info("Validate C++26 after installing APT prerequisites")
        console.plan(
            "Hyprland build plan",
            {
                "APT prerequisites": [Row(name, State.PENDING) for name in missing],
                "Dependencies": [
                    Row(f"{project.name} {project.ref}", State.PENDING)
                    for project in manifest.dependencies
                ],
                "Components": [
                    Row(f"{project.name} {project.ref}", State.PENDING)
                    for project in manifest.components
                ],
            },
        )
        return
    ctx = context()
    plan_dependencies(ctx)
    rows: list[Row] = []
    for stage in _stages(ctx):
        state = State.PENDING
        if installed(stage):
            state = State.UNCHANGED
        elif ctx.cache.current(stage.name, stage.key):
            state = State.CACHED
        rows.append(Row(stage.name, state))
    console.plan("Hyprland build plan", {"Components": rows})


def apply() -> None:
    install_packages(packages(specification()))
    ctx = context()
    apply_dependencies(ctx)
    for project, stage in zip(ctx.manifest.components, _stages(ctx), strict=True):
        if not installed(stage):
            if not ctx.cache.current(stage.name, stage.key):
                build(ctx, Build(project, PREFIX, stage.key))
            install(stage)
        if not probe(ctx, project):
            raise CommandError(f"component probe failed: {project.name}")
    validate_stack(ctx)
    configure_seatd()


def doctor() -> None:
    ctx = context()
    validate_stack(ctx)
    for stage in _stages(ctx):
        if not installed(stage):
            raise CommandError(
                f"installation differs from current build inputs: {stage.name}"
            )


def remove() -> None:
    destroy("hypr")
    workspace("hypr").clear()


def _stages(ctx: Context) -> list[Stage]:
    previous = fingerprint(
        {
            "compiler": ctx.compiler.fingerprint,
            "packages": repr(sorted(package_versions(packages(ctx.manifest)).items())),
            "dependencies": dependency_fingerprint(ctx),
            "manifest": repr(ctx.manifest),
        }
    )
    stages: list[Stage] = []
    for project in ctx.manifest.components:
        key = fingerprint({"previous": previous, "project": repr(project)})
        stages.append(Stage("hypr", project.name, ctx.cache.stage(project.name), key))
        previous = key
    return stages
