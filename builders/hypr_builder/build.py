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
        print(f"[apt] {' '.join(missing)}")
        print("[compiler] validate C++26 after APT")
        for project in manifest.dependencies:
            print(f"[host or build] {project.name} {project.ref}")
        for project in manifest.components:
            print(f"[build or restore] {project.name} {project.ref}")
        return
    ctx = context()
    plan_dependencies(ctx)
    _plan_components(ctx)


def _plan_components(ctx: Context) -> None:
    for stage in _stages(ctx):
        if installed(stage):
            action = "installed"
        elif ctx.cache.current(stage.name, stage.key):
            action = "restore"
        else:
            action = "build"
        print(f"[{action}] {stage.name}")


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
