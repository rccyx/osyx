# OSyx installer: what we're doing now, what's next, how it works

Last updated 2026-12-24, in the evening. Replaces every older plan. This is the only plan file, keep it up to date as you work.

**New agent:** start with "Where we are". It says what's done and what comes next. Read on down to "How it works", then "A. The whole repo", which says what every folder does. Stop there. Open a section of "How it works" only when your step touches it. That's what it's for, so you don't read the whole repo. Then tell the maintainer what you'd do first and wait.

## The goal

OSyx is a Debian 13 distro. You boot a USB stick, answer a few questions (Wi-Fi if offline, keyboard, disk, username, password), and get an encrypted machine with Hyprland and our apps.

**What OSyx gives people:** a machine that's ready to work the first time it starts. Languages, compilers, editors, apps, themes and shortcuts, all set up the way the maintainer likes their own computer. Debian underneath keeps it stable, and we know what every single dependency is there for.

**And total freedom.** Whatever someone doesn't like, they take off with one command, and it leaves nothing behind. They never have to work out how we installed it.

The road: containers and CI, the TPM, one full install in a VM, then a real laptop, then release.

## Working with the maintainer

- **Say what you're going to do, then wait for a yes. One step, one yes.** Keep steps small, and leave the repo working after each one.
- Ask where things live instead of searching everything. Two questions at most, then go. Read the files you'll edit and the ones next to them. Ask before reading wider.
- They dictate, so expect typos and repeats. If it's unclear, ask.
- They commit everything. Never commit, stage or touch the git index. They often squash everything into one commit and force push, so check `git status` before you start, and look at files, not at old commit hashes.
- Never run a linter (`just l`, clang-tidy, qmllint, shellcheck) unless they say so. Ask before builds too. Test builds go in a copy outside the repo, on half the cores (`-j6`), because a full build takes over their computer.
- If something needs sudo, stop and give them the exact command.
- They run `just setup`, `just app`, `just iso` and the VM themselves. Only start the ISO in a VM of your own if they say so. They judge the looks, you can't see them.
- Ask before big downloads, their internet is slow. Never print long logs.
- Never cut or "improve" their own lists, like the aliases.
- `~/.config/osyx` on their machine is their private repo. Read only. Never copy from it into this repo.
- Never write security code. Only use the standard tools.
- No overengineering, no migrations, no old-version support. Fix the cause, never the check.
- Plain English, short answers, contractions, no semicolons, no em or en dashes. Code files stay under about 300 lines.
- Before writing code, read the `standards` skill and all of its `base/`.

## Where we are

**One full install in the VM is running.** The maintainer started it on 2026-12-24 with the new ISO. The cursor, the arrows, the disk page, the recovery key and the account page all worked in the VM, and it got about halfway through the install. The picture looks a little softer than in `just app`, and they think it's the VM's graphics. Ask how it ended before anything else. Everything before it is built, and CI was green on 2026-12-24 (commit `0a90798`): the installer, both ISOs, the boot screen, `system/`, and the provisioner on x86 and ARM. The arrow keys, lookas and the last keyboard and username changes came after that run, so check the newest one.

How to run it again:

1. Commit and push `dev`. The installer downloads it.
2. `just iso`, then copy `out/osyx-amd64.iso` to `~/isos`. The ISO from 2026-12-24 16:51 is too old, it still has the broken cursor.
3. `vm create --name osyx --iso ~/isos/osyx-amd64.iso --cpu 4 --ram 8G --disk 80G --secure-boot=on --tpm=on`, then `vm start --name osyx`. `vm` is their own tool.
4. Install all the way, save the 48 digits, and take a photo of the code on the last page.

It works if the blue screen comes once, then the boot menu, the splash and thyx, and the 48 digits are never asked for. If it breaks, go to "When an install fails".

What you do next, once they say yes. Asked on 2026-12-24, not answered yet:

1. The VM tests in CI: TPM and Secure Boot, boot screen install and uninstall, ISO start. See "CI is a real, bare machine".
2. The full swapped disk attack. The fix is in, the attack itself was never tried.
3. VS Code and Obsidian that come ready to use. Talk it through with the maintainer first, see "VS Code and Obsidian come ready".
4. Newer languages, each one easy to take off, see "Languages, and taking things off".
5. A real laptop.
6. The maintainer's own apps move into `apps/`, one by one, see "The next phase".
7. Before release: clone `main` instead of `dev`, and agree on how often Chromium and LocalSend get updated.

Also waiting for an answer: renaming the check `boot / installer / build / ...` to `boot / installer / app / build / ...`, so it's clear it checks the app and the other two build the ISO.

**Never reached in a real install:** Hyprland, the boot screen, `system/`, the TPM step, cleanup, first boot and login. The furthest one, the fifth ISO, crashed while installing the compiled GCC. What it taught us:

| What went wrong | Why | State |
| --- | --- | --- |
| `ModuleNotFoundError: No module named 'tui'` while installing GCC | `_elevate` in `builders/install.py` ran `/usr/bin/python3` as root. Only the repo's `.venv` has `tui` | fixed, not yet tried in an install |
| GCC download was cut, curl error 18 | `_download` in `builders/source.py` starts from zero, and curl's `--retry` doesn't cover a cut transfer | accepted, the maintainer wants the builders left alone |
| CI didn't catch the `tui` crash | `builders/images/trixie/Dockerfile` installs `tui` and `rich` for the whole system. A real machine doesn't have them | open, the builders are left alone |
| Docker step failed | mise refuses to manage services when systemd isn't running, like in the installer | fixed. Never use `[bootstrap.services]` in a block |

What broke on 2026-12-24, all fixed:

- The mouse in the VM was upside down and clicks landed one row off. It's a QEMU bug, see "I. The ISO".
- CI's installer check failed because the container had no `os-prober`. A dev machine often has it already, so a local build proves nothing about missing packages. They go in `orch/deps-debian.txt`.
- clang-tidy ran in CI for the first time and found 25 errors.

Done and committed:

- The repo is generic, the maintainer's personal setup is out. No `--personal`.
- `provisioning/engine/deb.py` installs an app from pinned `.deb` files. `brave`, `vscode` and `obsidian` use it.
- `home/.config/osyx/hypr/startup.lua`, `ALT + G` for Chromium, launcher web apps in Brave, `killall`, `bat` and `$EDITOR` for the aliases.

The 5 apps install, reinstall and uninstall in CI on both machines. No real login was tried yet.

The maintainer changed the boot screen and the themes since. They work, leave them alone.

# Now

In this order.

## 1. The bugs that stop the next ISO

- [x] `tui`: use `sys.executable` in `_elevate`. `builders/__main__.py` has already switched to the `.venv` Python by then. Hyprland uses the same code. Keep the TUI.
- [x] Downloads continue after a cut: keep the partial file, retry on every error, give up only when nothing arrives for 30 seconds. The checksum decides at the end. In `provisioning/engine/release.py` and the mise download in `provisioning/bootstrap`. Not in `builders/`, the maintainer wants the builders left alone.
- [x] Steps retry by themselves (`Stage::exec` in `packages/app/src/stage/stage.cpp`). Offline, wait up to an hour, then show "Try again". Online, 3 tries in total. Core then asks, "Try again" or "Stop". An app shows "Skip" during the waits, and after the third try the install moves on without it. Not yet tried in an install.

## 2. The apps

All are normal blocks in `provisioning/blocks.py`, marked `extra`, so one failing never stops the OS.

They're all pinned and run in CI. The versions below were newest on 2026-12-23. To add or move one: get the file from the maker's own release, get the checksum the maker publishes (GitHub shows it as `digest`), put the version and date in a comment above it, and copy `provisioning/apps/obsidian/__init__.py`. If the maker publishes no checksum, download it once and compute it.

| Block | Version | Pinned from | State |
| --- | --- | --- | --- |
| `brave` | 1.101.67, 2026-12-18 | Brave's GitHub | written |
| `vscode` | 1.151.1, 2026-12-19 | Microsoft | written |
| `obsidian` | 1.15.1, 2026-11-12 | Obsidian's GitHub | written |
| `chromium` | 159.0.8154.112-1, 2026-12-18 | ungoogled-chromium's GitHub | written |
| `localsend` | 1.19.1, 2026-12-12 | LocalSend's GitHub | written |

- [x] `localsend`, with `deb.py`: `https://github.com/localsend/localsend/releases/download/v1.19.1/LocalSend-1.19.1-linux-x86-64.deb`, sha256 `18b5973b332144b75470f1a28d51321da33ba698e286211226fe5278a0181ef8`, 25 MB. Read the package name from the file, don't guess it. It needs port 53317. We ship no firewall rules, so it's open.
- [x] `chromium`, the ungoogled one, without Google's services: `ungoogled-chromium-159.0.8154.112-1-x86_64_linux.tar.xz` from release `159.0.8154.112-1` of `github.com/ungoogled-software/ungoogled-chromium-portablelinux`, sha256 `d80a20197637712e6d93d28803e7dc24fff72e567571284d6c6c5a5f3bceff1c`, 168 MB. It's an archive, so `deb.py` can't do it. It needs a `chromium` command, a working sandbox, an uninstall, and no Debian Chromium. Written, with its own launcher. The first real login has to show that its window class is `chromium`, like `startup.lua` expects.
- [ ] Updates. Pinned browsers miss security fixes. The Brave and VS Code packages should add their maker's update source while installing, check that on the first real install. Obsidian updates itself. Chromium and LocalSend only move when we move the pin, so agree with the maintainer on how often.
- [x] A `packages` file in every app's folder with the Debian libraries it needs.
- [x] `provisioning/bootstrap` takes every Debian package from one day (`debian=` at the top) and puts apt back to normal when it ends. Docker is pinned from Docker's own `.deb` files, like Brave. No Docker Desktop.
- [x] Install and uninstall all 5 apps for real in a bare Debian 13 container. CI does it on x86 and ARM.
- [x] Every download has an x86 and an ARM version, `either()` in `provisioning/engine/release.py` picks the one for this computer. Obsidian has no `.deb` for ARM, so its archive goes to `/opt` through `provisioning/engine/portable.py`, like Chromium. The provisioner's CI passes on both.

What opens at every login:

| Workspace | Opens |
| --- | --- |
| 1 | Obsidian |
| 2 | Chromium |
| 3 | three terminals |
| 4 | VS Code, on the OSyx repo in `~/osyx` |
| 9 | YouTube in Brave, as an app window |

LocalSend is installed and doesn't open by itself. Brave names the YouTube window `brave-youtube.com__-Default`.

- [ ] Look at the first real login: welcome pages, keyring prompts, and whether each window lands on its workspace.

### Languages, and taking things off

Asked for on 2026-12-24. **Nothing here is built yet. Go through it with the maintainer first.**

**The rule for versions:** new, but not brand new. Take the newest version line that has been out for about three months, and its latest fix. OSyx's own code stays a step behind on purpose: we ship GCC 16, which can do C++26, and our apps are written in C++23.

All of these are in `provisioning/core/development/mise.toml`. Checked on 2026-12-24:

| Tool | We ship | Move to | Why |
| --- | --- | --- | --- |
| Node | 20.19.4 | 26.15.1 | Node 20 gets no more security fixes |
| Python | Debian's 3.13 only | 3.15.3 | the maintainer wants the latest. 3.15 came out on 2026-10-09, 3.16 isn't out |
| Go | 1.24.4 | 1.27.5 | 1.24 gets no more fixes |
| Rust | 1.95.0 | 1.99.1 | 1.100 is only six weeks old. swww and lookas have to build with it |
| pnpm | 11.18.0 | 12.30.1 | version 12 came out in August |
| Bun | 1.3.3 | 1.4.5 | 1.5 is a week old |
| gh | 2.46.0 | a recent one | newest is 2.108.0 |

- [ ] Move the versions, run `mise lock` for x86 and ARM, and put the date next to each one.
- [ ] Add Python. **It comes next to Debian's Python, never instead of it.** Debian's own tools need theirs. mise puts its tools first on the PATH, so plain `python3` would become the new one, and that breaks what counts on Debian's packages. Point these at `/usr/bin/python3` in the same change: `home/flavors/generate.py`, `home/flavors/themes.zsh` and `ALT + R` in `home/.config/hypr/keybinds.lua` (they need Debian's Jinja2). Check `system/justfile` too.

**Taking things off.** `just uninstall <block>` works today, but `development` is one block, so someone who doesn't want Go has to drop Rust, Node and the compilers with it.

- [ ] One block for each language: `node`, `python`, `go`, `rust`, `pnpm`, `bun`. Then `just uninstall go` works with the code we already have. This is only a suggestion, ask the maintainer. The compilers and build tools stay in `development`.
- [ ] Say what stops working before something comes off. Neovim's code completion (coc) needs Node. Building swww or lookas needs Rust, running them doesn't.
- [ ] GCC. The maintainer wants it to stay, because everything gets compiled with it. Today it can be uninstalled once Hyprland is gone. Ask if it should refuse.
- [ ] CI uninstalls each of them and checks nothing is left, like it does for every block.

Extensions inside VS Code or plugins inside Neovim are the user's own business. We only make sure the whole app comes off.

**Neovim is the example to follow.** `home/.config/nvim` is a complete setup, and the first time someone opens it, it downloads its plugins by itself. Those plugins aren't pinned, they're whatever is newest that day. Ask if that's fine.

### VS Code and Obsidian come ready

People should open them and find them already good, not empty. They can remove anything they don't want. **Not designed yet. Go through it with the maintainer before writing anything.** They have their own setup for both and like it.

Today VS Code ships with only `home/.config/Code/User/settings.json`, no extensions and no theme. Obsidian ships empty.

What they want:

- VS Code ready for real work in C++, Python and the rest, with the extensions for it.
- Obsidian with a good layout and good extensions.

Ask them:

- [ ] Which VS Code extensions from their own list go in.
- [ ] Which VS Code theme. They use Atom Dark and aren't sure it should ship. The other option is a theme that follows Flavors.
- [ ] Which Obsidian theme, layout and extensions, and where the first vault lives.
- [ ] What happens on a machine where someone already changed their settings.

Rules that already apply: pin every extension with version, date and checksum, both have to come off with `just uninstall`, and nothing personal from their notes or settings goes into this repo.

## 3. CI is a real, bare machine

**Rule number one: never stub CI.** If a fresh Debian doesn't have it, CI doesn't either.

- CI tests the checkout it runs in. It never clones OSyx, and it never tests "what's on `dev`". Only the installer clones, because a new machine has nothing yet. `dev` is the maintainer's temporary branch, so CI running on `main` and pull requests is fine. Don't change the triggers.
- [x] The whole provisioner passed on 2026-12-24 on x86 and on ARM: install, second install, uninstall and reinstall of every app.
- [ ] Start from plain Debian 13 with a normal user and sudo. No `pip install`, no preinstalled packages, no variables the installer doesn't set. `.github/scripts/provisioning-test.sh` sets `MISE_YES`, `CI` and `DEBIAN_FRONTEND` today.
- [ ] Run exactly what the installer runs: `./provisioning/bootstrap`, with `--without gcc hyprland` because the builders have their own CI. CI runs its own integration module for the builders today, not these commands.
- [x] Hook up every app: Brave, VS Code, Obsidian, Chromium and LocalSend. Test each like any other block: it installs, a second install says `already installed`, the command exists and prints its version, uninstall leaves nothing behind.
- [x] The uninstall test takes its list from `provisioning.blocks`, so it covers every app, Docker, asryx and thyx.
- [ ] TPM and Secure Boot test: a throwaway VM with a fake TPM installs `boot/startup`, restarts, updates the kernel, wipes the TPM, turns Secure Boot off and changes a boot file. The scripts that did it by hand are ready, see "What can go wrong with the TPM". GitHub's ARM machines probably can't run VMs fast, so check that first. Its own `on-workflow-call-*.yml`, called from `ci.yml`, only when boot files change. The logic goes in `.github/scripts` as typed Python.
- [ ] ISO test: CI builds it on an x86 and an ARM machine. Start each one in a VM and check that the installer opens.
- [x] Every check name says what runs, with versions and the machine. `boot / bootscreen` and `boot / installer` are one check each, and the ISO builds next to them without waiting. The distro is only named in the image lines, Debian's own addresses and the check names. The container CI boots is called `base-distro`.
- [x] Every hash has its version or date next to it.
- [x] The submodule check is gone, the maintainer doesn't use the submodules. The twice-a-week sync stays and is the only thing that uses `GH_PAT`.
- [x] The live system has the Adwaita cursor, the one the desktop uses. QEMU draws a 3D VM's cursor upside down and 48 pixels too low (QEMU issue 2315), so sway draws it itself with `WLR_NO_HARDWARE_CURSORS=1`. Checked in a VM on 2026-12-24.
- [ ] The whole installer works from the keyboard: arrows move, Enter clicks (`Arrows.qml`). The keys are tested on the real buttons, lists, slider and fields. The maintainer went through the pages with the arrows in `just app` and likes it, except the username, which now has the keyboard when its page opens. Still to check in the VM: a new page takes the keyboard without a click first.
- [ ] Boot screen test: install and uninstall it in a VM without a window. CI only builds, checks and unit tests it. Its check name gets `install / uninstall` once this runs.
- [ ] The installer app has no tests of its own.
- [ ] The installer runs without systemd and CI runs with it. That's how the Docker bug got through. Cover both.
- [ ] In CI a failing app fails the run, even though a real install lets people skip it. Otherwise nobody notices a broken pin.
- [ ] GCC takes long and Actions minutes are short. Agree with the maintainer on when the full run happens.

## 4. The install screen

The maintainer finds it beautiful. Change only this:

- [x] Remove the small line of output under the step name. Keep "Show log", and keep "Waiting for the internet" visible.
- [x] Say what a thing is, not what its project is called. People don't know what thyx is. The project name only shows in the log.

  Each block has a lowercase title in `provisioning/blocks.py`, and the screen says "Installing power menu (18 of 25)". A new project brings its own title.
- [ ] GCC and Hyprland show downloading, compiling and installing, and the bar moves. Today it sits at 33% for about 15 minutes. The maintainer said to leave it for now.
- [ ] The keyboard page should only offer US QWERTY and French AZERTY. Today it lists every layout except xkb's empty "custom" one. The login and lock screens use the same one.

## 5. The TPM

Wanted for sure, before the next ISO. It's built, and still needs a run of the whole installer in a VM and on a real computer. No ISO goes to anyone else before that. The design is in "Encryption design" below, and it's decided. Plan the step with the maintainer first.

- [x] Require TPM 2.0 and Secure Boot. If one is off, the first page says so, with a button that restarts into the computer's settings. `just app` skips this check.
- [x] New disk layout: a 1 GB ESP with rEFInd and our signed boot file, the rest LUKS2. No separate `/boot`.
- [x] GRUB, `initramfscfg`, `initramfs` and initramfs-tools go. dracut comes in.
- [x] `boot/startup`, the last step in the installed system: the machine's signing key on the encrypted disk, the signed boot file, shim and the menu, the TPM slot, `mokutil --import` with the one-time code. It checks that the 48 digits still open the disk.
- [x] Kernel updates rebuild and sign the boot file by themselves.
- [x] The key page shows the 48 digits. C turns them into a QR code, C again brings them back. It says when the key is needed, and that a blue screen comes once after the restart.
- [x] The last page shows the one-time code (`enrollCode` in Calamares' global storage) and what to pick on the blue screen: Enroll MOK, Continue, Yes, the code, Reboot. It asks for a photo, because the page is gone after the restart. Apps that didn't install get one line each.
- [x] `enrollCode` and the 48 digits go to `boot/startup/install` through the environment (`secrets: true` in `startup.conf`).
- [x] The blue screen waits for the person (`mokutil --timeout -1`). By default it goes away after a few seconds and OSyx can't start.

What people go through:

1. In Windows they free up some space, then start from the USB stick.
2. Wi-Fi, keyboard, disk.
3. The key page. They save the 48 digits. The page explains the chip, when the key is needed, and that a blue screen comes just once.
4. Account, then it installs.
5. The last page. "One more step, only this once", the choices and the code.
6. Restart, blue screen, code.
7. thyx, password or fingerprint. Every later start goes straight here.

The one-time code is 8 random digits the installer makes up, new for every install. `mokutil` stores it with the request to trust our signature. Typing it on the blue screen proves it's the same person who ran the installer. It's useless after that, and it has nothing to do with the 48 digits. Only digits, because the blue screen always uses a US keyboard.
- [ ] The maintainer tests in a VM with swtpm and Secure Boot. A normal start and a kernel update unlock by themselves. A swapped initramfs and Secure Boot off must ask for the disk key. If one of those two unlocks, it doesn't ship.

### What can go wrong with the TPM

Built on 2026-12-24 in `boot/startup`. The installer runs `boot/startup/install` as its last step. Tested in a QEMU VM with Secure Boot, a fake TPM and plain Debian 13, using these exact files but not the whole installer. The tests are in `~/.local/share/osyx/installer/tpm-test/real` on the maintainer's machine: `mkstick`, `setup.py`, `mok.py`, `start.py`, then `t.py <test>`.

Passed: the install, the blue screen, the menu, the splash, the first and second start, the kernel update hook, the previous kernel, a theme change, Secure Boot off and back on, a wiped TPM, the 48 digits, wrong digits, a changed boot file, asking the TPM again after the start, Debian's kernel with our measurements. The package step ran in a Debian 13 container.

Not tested: the whole installer, thyx, a real computer, NVIDIA, arm64, a changed Secure Boot list, the swapped disk. The VM sometimes froze while starting, stock Debian did it too.

- `osyx-boot` builds and signs the boot file. The kernel hook and theme changes both run it. The kernel before the newest stays as "PREVIOUS KERNEL", F2 on the logo shows it.
- `osyx-tpm.service` gives the TPM the disk key again when the machine changed.
- `dracut.conf` loads the graphics driver first, or the splash loses its wallpaper.

- [x] **Our boot screen refuses Secure Boot.** `boot/bootscreen/package/boot` stops unless Secure Boot is off, because rEFInd is unsigned. It also needs GRUB and `update-initramfs`. `boot/startup` replaces that script on installed machines: it signs rEFInd with the machine's key, so the chain is shim, rEFInd, our boot file. `boot/bootscreen/package` still works on machines without it.
- [x] **The first start.** PCR 7 during the install comes from the USB stick, so it never matches the installed system. The install adds a TPM slot with only the signed PCR 11 policy. The first start replaces it with PCR 7 plus signed PCR 11.
- [x] **BIOS and Secure Boot list updates, a cleared TPM.** PCR 7 or the TPM's own key changes, and the machine would ask for the 48 digits at every start from then on. One small service, the same one as for the first start. When PCR 7 or the TPM key differs from last time and Secure Boot is on, it wipes the TPM slot, then enrolls again. Two commands, never one: with both in one, `systemd-cryptenroll` says "already enrolled" after a TPM wipe and does nothing. The unit hides `/run/systemd/tpm2-pcr-signature.json`, because the check against it can't pass after early boot. So the digits are asked once. It needs a root-only key file on the encrypted disk, with its own LUKS slot.
- [ ] **The swapped disk.** A thief puts a fake encrypted partition with their own password in place of ours, our boot file starts it, and their system asks the TPM for our key. Published in January 2025, https://oddlama.org/blog/bypassing-disk-encryption-with-tpm2-unlock/. Fix: sign PCR 11 only for `Phases=enter-initrd`, and have dracut include `systemd-pcrphase`. The TPM then refuses once early boot is over. Both are in, and asking the TPM after the start was refused in the VM. The whole attack was never tried.
- [x] **The rescue shell.** When unlocking fails, dracut can drop to a root shell while the TPM is still willing. Fix: `rd.shell=0 rd.emergency=halt` in the signed command line.
- [x] **Debian's own signed files.** Our shim also trusts every kernel Debian signed. Someone skilled could start Debian's kernel, copy our measurements and ask for the key. The VM shows it works against the loose slot, so only between the install and the first start. After that it's refused, because we sign everything after shim with the machine's key and PCR 7 records that Debian's certificate was used. So never put a Debian-signed loader in our chain, and don't block Debian's certificate.
- [x] **Kernel updates.** The new boot file is written next to the old one, never over it. The last working kernel stays. If signing fails, apt shows the error and the old one still starts.
- **The 48 digits on other keyboards.** The early boot prompt uses the layout picked in the installer. On French AZERTY the top row needs Shift. The maintainer dropped this, don't bring it up.
- [ ] **Hibernation.** Debian's kernel turns it off under Secure Boot. Sleep still works. `home/.local/bin/hibernate` stops working. The maintainer hasn't said what to do with it.
- **NVIDIA.** We install nothing extra, Debian's own open driver is there. Off the list.

VM tests on top of the two below: swapped disk, rescue shell, Debian's kernel with our files, cleared TPM, changed Secure Boot list, failed signing during a kernel update.

## 6. New ISO

The TPM is done, so this is the step we're on. Catch everything else in containers, CI and a small plain Debian VM first. The base system in the ISO has to come from the same Debian date as `provisioning/bootstrap`, or apt gets stuck on newer base packages.

1. The maintainer pushes `dev`. The install clones `dev` from GitHub, so anything outside `boot/installer` only counts once it's pushed.
2. They run `just iso`, then one full install in the VM, cutting the network on purpose.

# The next phase: the maintainer's own apps

After the full install works. They asked to be reminded of this.

Each app is its own repo today, with its own build and most with their own CI. They move into `apps/` in this repo, **one at a time**. The next one starts only when the last one builds, installs, uninstalls and is green in CI.

| App | What it is | Repo |
| --- | --- | --- |
| launcher | opens apps and web pages, fullscreen, from the keyboard | `rccyx/launcher` |
| ctrlyx | the control center | `rccyx/ctrlyx` |
| clock | clock, countdown and stopwatch in the terminal | `rccyx/clock` |
| visyx | controls the computer with hand gestures through the camera | `rccyx/visyx` |

The maintainer feels they forgot one, so ask. `.gitmodules` also lists powyx, clipyx, keyring, voice and cognition.

For each app:

- [ ] Agree on the order, and read only that app's repo.
- [ ] Move it to `apps/<name>`. The shared build parts are already in `apps/cmake`, `apps/lint` and `apps/justfile`, so it uses those and drops its own copies.
- [ ] Its CI becomes one check like the ones in `system/`: `apps / <name> / install / uninstall / analysis / tests (...)`.
- [ ] A block in `provisioning/blocks.py`, so everyone gets it.
- [ ] Take its submodule out of `.gitmodules`.
- [ ] These repos are private and this one is public. Look for keys, personal paths and names before anything moves, git history included.

**Then `cmd`** (`rccyx/cmd`). It's one Rust workspace with about 25 command line tools and a big CI of its own: audio, battery, disk, net, vpn, usb and more. It moves in as a whole, after the apps. Where it goes isn't decided.

# Later

## Our own Microsoft signature

Gets rid of the blue screen for new installs. After the release.

- [ ] A registered company, and a code signing certificate in its name.
- [ ] Two security contacts with PGP keys.
- [ ] Our own shim through https://github.com/rhboot/shim-review. Approvals in 2026 took from a few days to about 4 months.
- [ ] One ready-made boot file per kernel update, built and signed by us, instead of one per machine.

## Before release

- [ ] The clone goes back from `dev` to `main` (`packages/app/config/modules/clone.conf`).
- [x] arm64 ISO, built on an arm64 machine. CI builds it, nothing has started it yet.
- [ ] A smaller ISO. Maybe fetch the base over the internet instead of copying the live system. Ask first.
- [ ] A try on a real laptop.

## Parked

- asryx: `./package/install --auto` picks Vulkan for a working GPU, CUDA only if `nvcc` is there, otherwise the CPU. A failed model download shouldn't fail the install. That's work in its own repo, then OSyx moves its pin in `provisioning/core/asryx`.
- A city vanished from the time zone list on hover, in the VM only. The keyboard page uses the same `Finder`.
- Ready-made GCC and Hyprland downloads instead of compiling on every machine. It would save the most time of anything here. Not decided.

# What may fail, and what may not

| What fails | What happens |
| --- | --- |
| The OS itself: every core block, GCC, Hyprland, asryx, thyx, the maintainer's other tools, the boot screen, the services | **Hard stop.** "Try again" or "Stop", never "Skip" |
| Extras: Brave, VS Code, Obsidian, Chromium, LocalSend | "Try again" or "Skip" during the waits. After 3 tries they're left out, and the last page says how to get them |

The same screen as when asryx failed, the maintainer likes it. An extra that fails must not stop the other extras. A core block that fails must never look like an extra: provisioning exits with 3 only when extras alone failed.

- [x] The last page says which app failed and the command to get it (`missing` in `provision.conf`). Not yet seen on a screen.
- [ ] Check that a machine without thyx still gets a login screen.

# Decided, don't reopen

- **Everything that isn't the OS itself can come off,** with one command, and leaves nothing behind.
- **New, but not brand new.** Languages and tools are a version that has been out for about three months.
- **Debian's Python stays.** A newer one goes next to it.
- **Apps are pinned from their maker's release on the web**, with version, date and checksum. Not from apt. apt is for Debian's own packages and the libraries apps need. Docker follows it too.
- **Only what provisioning hands over is pinned.** Debian packages by date, the rest by version. After that it's their machine, with normal updates.
- **The TPM opens the disk by itself, with stable tools only.** One blue screen after the install is accepted. No experimental `systemd-pcrlock`, and no password before thyx like Omarchy does.
- **PCs from about 2022 on.** No TPM 2.0, no OSyx.
- **No carrying on after a power cut.** The install starts over from the stick. No second part on the disk, no saved progress.
- **No desktop entries and no icons for them.** People have their own launcher. An app gets a command, nothing else.
- **Nothing through Nix, ever.** `packages/syncer` only lists Nix packages a user already has.
- Browsers: Brave and ungoogled Chromium. No LibreWolf, Google Chrome, Firefox, Opera, Mullvad or Tor. People install those themselves.
- No personal data in this repo, and no script that strips it at install time.
- US QWERTY and French AZERTY only. F1 to F7 work for everyone, from `home/.config/osyx/hypr/keybinds.lua`. Don't move them to the shared file, or mute fires twice for the maintainer.
- Project names are lowercase: thyx, asryx.
- thyx follows its `dev`. asryx is pinned.
- English only. The time zone comes from the internet. The computer is always called `osyx`.
- OSyx makes the 48-digit disk key and shows it before the install. C shows it as a QR code. No typing it back. The account password is at least 6 characters. Never log in automatically, thyx always shows after a start.
- OSyx takes empty space (80 GB at least) or a whole disk. It never shrinks Windows.
- ISOs are built on the maintainer's machine or in CI. The maintainer decides when one is published on GitHub. No second repo.
- The installer runs on Wayland. Never fix something by forcing X11 or Xwayland.
- No white Calamares windows. Failures show on our own screen.

# When an install fails

1. Ask the maintainer to keep the VM open and send the end of our log.
2. The full log is `/root/.cache/calamares/session.log` on the ISO, gone once the VM closes. `Ctrl+Alt+F2` should give a console, not tried yet.
3. Find the step under "Install sequence" and its command in `packages/app/config/modules/<step>.conf`.
4. It runs in a chroot, as the new user with passwordless sudo, without systemd, a session or a terminal.
5. Make it happen again, small, in a container without systemd. Fix the cause.
6. Fixes in `boot/installer` need a new ISO. Everything else needs a push to `dev`.

# How it works

Only open what you need.

| Section | Read it when you touch |
| --- | --- |
| A | anything, read it once |
| B | what happens on a machine, from the USB stick to the desktop |
| C | files and folders |
| D | screens, Calamares, the disk, Wi-Fi or stage modules |
| E | encryption, the TPM, booting |
| F | install steps |
| G | setup, `just` commands, the preview |
| H | looks |
| I | the ISO build |
| J | thyx, asryx, wallpapers |

How a block works: a folder in `provisioning/core/` (OSyx and the maintainer's own tools) or `provisioning/apps/` (other people's apps, the extras) plus a line in `blocks.py` with the name the installer shows. A `packages` file lists Debian packages, one per line with the reason. A `mise.toml` declares tools. An `__init__.py` has `install()`, which returns False when nothing changed, and `uninstall()`. `provisioning/apps/obsidian/__init__.py` is the smallest app to copy. Provisioning exits with 3 when only extras failed.

## A. The whole repo

About 35,000 lines, measured on 2026-12-24 without lock files, pictures and fonts. Every folder does one job:

| Folder | Lines | What it is |
| --- | --- | --- |
| `system/` | 9,900 | small background services and switches for the desktop, in C17 |
| `home/` | 7,200 | everything that lands in the user's home: shell, Hyprland, Neovim, terminal, themes |
| `boot/installer/` | 6,200 | the installer app and the ISO, C++23 and QML |
| `boot/bootscreen/` | 3,400 | the boot menu and the splash, C17 |
| `builders/` | 3,000 | compiles GCC and Hyprland from source, Python |
| `provisioning/` | 2,100 | installs and uninstalls everything, block by block, Python |
| `.github/` | 1,600 | CI |
| `internals/` | 800 | Python code the other folders share |
| `apps/` | 700 | build rules waiting for the maintainer's own apps, no app in it yet |
| `boot/startup/` | 200 | TPM, signing and Secure Boot on installed machines, bash |
| `packages/syncer/` | 200 | `syncer` writes down which packages a machine has, one text file per package manager |
| `brand/` | small | logo, version, codename |

The other folders in `packages/` are submodules of the maintainer's own repos. Nothing in OSyx uses them, leave them alone.

**`system/`** Services in `system/services`, each one a systemd user service that sends a notification:

- `audio`: the speaker or microphone changed
- `battery`: power in or out, low battery
- `disk`: little space left
- `heat`: the CPU is too hot
- `network`: internet and VPN changes, and traffic that leaves the VPN
- `pressure`: CPU or memory is full
- `secrets-sync`: keeps an encrypted secrets folder in Git
- `usb`: something was plugged in or out

Switches in `system/controls`: `focus` hides notifications, `efficiency` saves power. Both take `on`, `off`, `toggle` and `status`. Shared C code is in `system/common`, the install scripts in `system/package`. `system/README.md` has the exact limits.

**`home/`** Copied into the user's home by the `home` block. A file is copied only when it's missing and never overwritten, so it belongs to the user from then on. An update to a file here doesn't reach machines that already have it.

- `home/.config/hypr`: the shared Hyprland setup, one Lua file per topic.
- `home/.config/osyx`: the user's own layer. It loads last, so it wins. Shortcuts, startup apps, Git name, aliases.
- `home/flavors`: Flavors, the theme switcher. A palette in `palettes/` goes through the files in `templates/`, and that recolors the terminal, Hyprland, notifications, the login screen, the boot screen and more. `ALT + R` goes to the next theme. `generate.py` starts it, `generator/reload.py` tells the running apps.
- `home/.config/nvim`: a complete Neovim setup.
- `home/zsh`, `home/.zshrc`: the shell. `home/.local/bin`: 35 small commands, like `extract`, `shot` and `reboot`.

**`provisioning/`** One folder per block, see "How a block works" above. `engine/` does the work: `apt.py` and `meta.py` for Debian packages, `mise.py` for languages and tools, `deb.py`, `portable.py` and `release.py` for downloads, `project.py` for the maintainer's own repos, `builder.py` for GCC and Hyprland. What a block added is written to `/var/lib/osyx/<block>`, and that's how an uninstall knows what to remove. Whatever was there before OSyx stays. `provisioning/README.md` explains all of it.

**`builders/`** GCC 16.1.0 goes to `/usr/local/lib/gccyx`. That GCC then compiles Hyprland and 20 libraries and tools around it, into `/usr/local`. Versions are in `gcc_builder/manifest.toml` and `hypr_builder/manifest.toml`, receipts in `/var/lib/osyx-builders`. The maintainer wants this folder left alone.

**`internals/`** `tui` prints the nice terminal output, `python-quality` runs the Python format, lint and tests, `duplicate-conflicts` finds duplicate files and settings.

**CI** `.github/workflows/ci.yml` only decides what runs. Each part has its own `on-workflow-call-<part>.yml`, and only runs when its files changed.

| Check | What it does |
| --- | --- |
| `osyx / ...` | secrets, big files, duplicates, shell and Lua for the whole repo |
| `py / ...` | Python format, lint and tests |
| `system / <name>` | installs, uninstalls, checks and tests one service |
| `boot / bootscreen` | builds, checks and tests the boot screen |
| `boot / installer` | builds and checks the installer app, and builds both ISOs |
| `packages / syncer` | builds and starts `syncer` |
| `builders / ...` | compiles GCC and Hyprland, minutes when cached, hours when not |
| `provisioning / Debian 13` | installs, reinstalls and uninstalls every block, on x86 and ARM |

`boot/startup` has no check yet.

**Which language is used where:** C17 for services and the boot screen, C++23 with Qt for apps with a window, Python for installing, bash only for short scripts, Lua for Hyprland. Commands go through `just`.

## B. From the USB stick to the desktop

1. The ISO starts a small Debian that only runs our installer.
2. The installer makes the encrypted disk and copies Debian onto it.
3. It downloads this repo into `~/osyx` on the new system. Everything after this comes from there.
4. `provisioning/bootstrap` installs mise and uv, then runs the 25 blocks. Two of them compile GCC and Hyprland, which takes most of the time.
5. `boot/bootscreen` and `system/` get built and installed.
6. `boot/startup` signs the boot files and gives the TPM its key.
7. After the restart: firmware, shim, the boot menu, our signed boot file with the kernel in it, the TPM opens the disk, the splash, thyx, Hyprland.

## C. Layout

```
boot/installer/
  CMakeLists.txt          root build: Calamares, Qt, KF6, ryx, warnings, hardening
  CMakePresets.json       base, release, debug (Ninja, ccache, clang++)
  justfile                every command
  design.md               this file
  .clang-format .clang-tidy .editorconfig .qmllint.ini
  orch/
    setup                 fresh Debian machine to working dev setup
    calamares             builds and installs the patched Calamares into a prefix
    calamares.patch       our patch to Calamares, applied before every Calamares build
    deps-debian.txt       apt packages, grouped with comments
  packages/
    app/
      CMakeLists.txt      stages UI, themes, backgrounds, preview, install rules
      branding/           branding.desc (version from brand/VERSION), stylesheet.qss
      config/settings.conf       the real install sequence
      config/modules/*.conf      per-module config, including post-install steps
      preview/            config for running the app on a dev machine, made-up disks included
      src/wifi/           Wi-Fi module (C++)
      src/disk/           disk module (C++)
      src/stage/          long install steps with live output (C++)
      ui/                 one QML file per screen, plus show.qml (logo and clock) and install.qml (progress, log, buttons)
      ui/design/tokens/   Colors Effects Motion Spacing Typography, themes.js
      ui/design/primitives/  Action Arrows Choice Field Finder Glass Note Page Pane Tile
    iso/
      Dockerfile          builder image: pinned Debian 13, live-build, orch/deps-debian.txt
      build               runs inside Docker, builds one ISO
      layer/              files that ship in the installer layer (the systemd service)
      live/               live-build config, package list, hooks
```

CI: `.github/workflows/on-workflow-call-installer.yml` in the repo root. It builds the x86 and ARM ISOs on pull requests that touch `boot/installer`, on every change to the installer. It publishes them to the `iso` release on GitHub only when the maintainer starts `ci.yml` by hand on `main`. Both built there on 2026-12-24, about 17 minutes each. Nothing is published yet.

The `boot / installer / build` check runs `just setup`, `just modules`, `just lint` and `just format-check` in a plain Debian 13 container. The boot screen, `system/` and the provisioner run in `base-distro`, a Debian 13 container with systemd: `.github/actions/base-distro` starts it and `.github/scripts/base-distro <folder> <command>` runs something in it.

## D. Calamares and our layer

Calamares v3.3.14 (commit `21ea803527735cfaf54fa6059e71d1ef65004864`) does partitioning, LUKS, copying and users. `boot/startup` does the booting part. We don't reimplement any of it. We own the experience and the steps Calamares lacks.

- Every screen is our QML through Calamares' QML modules (`welcomeq`, `keyboardq`, `localeq`, `usersq`, `summaryq`, `finishedq`) plus our C++ modules `wifi` and `disk`. `stage` is a C++ job module without a screen of its own.
- `branding.desc` sets `sidebar: none` and `navigation: none`. Our `Page` primitive draws Back and Continue.
- Each page gets its own QML engine. Nothing is shared between pages in QML. Cross-page state like the theme is decided outside QML.
- An unmet mandatory requirement from any module keeps the user on `welcomeq`.
- `welcomeq` and `localeq` are hidden steps. They move on by themselves, so keyboard's Back goes back twice. `Page.screen` leaves them out of the dots, by step index.
- Pages load at startup, not when they open. Use the `onActivate()` function in QML for work on open. `keyboardq` never calls it.
- The time zone lookup goes to `https://geoip.kde.org/v1/calamares`, which sees the user's IP. The maintainer agreed to that. With no answer in 4 seconds it's `Atlantic/Reykjavik`, which is UTC all year, because Calamares has no plain UTC.
- A module's `requiredModules` must load earlier in the sequence. Being installed isn't enough. `orch/calamares.patch` points `bootloader` at `disk`.
- `calamares -d -c <dir>` needs `qml/`, `branding/`, `modules/` and `settings.conf`.
- `wifi` and `disk` are built without `NO_CONFIG` on purpose (`disk` needs `disk.conf`). The CMake "NO_CONFIG should be set" warning is harmless. Leave it.

Disk module:

- Calamares ships no partitioning library, so `src/disk/CMakeLists.txt` compiles Calamares' partition module sources (`Config.cpp`, `core/*.cpp`, `jobs/*.cpp`) into an OBJECT library `disk_engine`, with SYSTEM includes, linking KPMcore.
- `survey.cpp` turns a KPMcore `Device` plus os-prober results into a `Disk` for QML.
- `disks.cpp` applies the choice with `ryx::run<"DiskVanished">(...).next<"PartitionVanished">(...)`. Failures go to `ViewManager::onInstallationFailed`.
- Disk choice: every disk is a card. With at least 80 GB of empty space in one piece, a slider picks how much of it OSyx takes. Any disk that isn't in use can be erased whole, whatever is on it, after two clicks. A blank disk is taken whole. Other disks are never touched.
- The disk page shows the plan, not the disk as it is. Pick erase and the card says OSyx has the whole disk, and the slider and notes about the old system go away. Click again to undo. Each disk remembers its choice when the user looks at another one. Nothing on the disk changes before Install.
- System names come from `os-prober`, any Windows is just "Windows", and a BitLocker partition counts as one. The BitLocker note only shows when KPMcore finds such a partition.
- In empty space OSyx makes its own EFI partition, so Windows' boot files stay as they are. Old MBR disks can only be erased.
- Erasing makes a new partition table and new encryption. It doesn't write zeros over the whole disk.
- `rehearsal` in `disk.conf` replaces the scan with made-up disks and turns off the jobs. Only `preview/disk.conf` has it.
- `disk_step.cpp` holds requirements. `osyx-uefi`, and `osyx-chip` for the TPM and Secure Boot.

Wi-Fi module:

- `Wifi` is the QObject QML sees as `config`.
- Properties `online`, `scanning`, `joining`, `networks` and `error` each have their own `*_changed` signal. A signal fires only when the value really changes, so QML doesn't rebuild the list for nothing.
- `_run` starts `nmcli` with the arguments and hands back `ryx::Result<QString, QString>`. A failed start counts as a failure too.
- `_list(rescan)` lists networks (`--rescan auto` on activate, `yes` for "Look again", `no` after a join). A list asked for while one runs is queued and runs once after it.
- `join()` replaces the profile named after the SSID: `nmcli connection delete id <ssid>`, then `connection add` with `wifi-sec.key-mgmt` picked from the scanned security (`wpa-psk` for WPA1 or WPA2, `sae` for WPA3 only) and `wifi-sec.psk`, then `nmcli -w 30 connection up id <ssid>`. A failed join deletes the profile so no wrong password is left saved. Enterprise (802.1X), WEP and OWE networks get a clear "can't join" message. `device wifi connect` isn't used because it fails with `key-mgmt: property is missing` whenever a profile for the SSID already exists. Clicking the connected network does nothing. One join at a time. `cancel()` (while joining, Join reads "Connecting…" and is disabled, "Look again" turns into Cancel, and Esc in the password field cancels too) kills the running nmcli step and deletes the half-made profile, so NetworkManager stops the attempt and falls back to the previous network.
- Connectivity comes from NetworkManager's `Connectivity` over D-Bus. Online shows at once, offline only after 2 seconds of staying offline.

Stage module:

- One `stage` instance is one long install step. Its conf has `name`, `command`, `user` (run as the new user), `online` (wait for internet on failure), `section` (a regex with name, number and total) and `skippable` (the exit code that allows Skip).
- `Stage` runs on Calamares' job thread and streams the command's output, at most ten updates a second. Every line also goes to Calamares' `session.log`.
- `Progress` lives on the UI thread, and QML sees it as `Install` from `osyx.install`. There's one for all stages because each page has its own QML engine. Stages reach it only through queued signals and `ask()`, which blocks until the user presses a button.
- Provisioning prints `install · <title> (12/25)`, the screen says "Installing <title>", and the `section` regex in `provision.conf` reads it. Change both together.
- Counters that redraw their line (git, apt) leave only their last state in the log.
- To add a project, add its folder and a line in `provisioning/blocks.py`, after `hyprland`. No new ISO needed, only a push.
- The fake install in `just app` fails its last step once on purpose, to show the buttons.

Code rules:

- No singletons. Plain QML components that take what they need as properties. The design tokens are `pragma Singleton` today. Raise that before restructuring them.
- ryx for errors (pinned at `8a8701c5321300eedd036b735a6524ba0d6d041c`), nested runners and named errors. Read the ryx reference in the standards skill first.
- With Qt, use inheritance where Qt expects it (QObject, view steps).
- Never write security code. Only orchestrate standard tools (systemd-cryptenroll, ukify, systemd-boot, shim, dracut, cryptsetup).
- C++23, clang, `-Werror`, hardening flags.
- clang-tidy naming: private members and methods start with `_`, constants `UPPER_CASE`, never `_Capital`.
- String constants are `constexpr QLatin1StringView`. Include what you use.
- qmllint 6.11 keys are `UnqualifiedAccess` and `ImportFailure`. Older names are silently ignored.
- Never name a JS import `Palette` (clashes with `QQuickPalette`).
- Code files capped at 350 lines. No comments except existing short "why" comments (`src/disk/CMakeLists.txt`, `orch/deps-debian.txt`, the Logger patch in `orch/setup`).
- Pin everything: images by digest, git deps by commit, downloads by sha256, actions by commit.
- CMake globs sources, never lists them.

## E. Encryption design (decided)

In short:

1. The disk page makes the 48 digits. They're only in memory.
2. Install wipes or fills the space and makes the partitions. One small unencrypted one for booting and one big one.
3. The big one becomes LUKS2 with ext4 inside. LUKS makes its own random key and locks it with the 48 digits.
4. Debian gets copied in, so everything on it is encrypted as it's written.
5. The TPM step adds a second key slot near the end of the install, held by the TPM. It opens only when Secure Boot is on and our signed boot files started the machine. Then the user only sees the login.
6. The 48 digits stay as the way in when the TPM refuses. On the first restart, a blue screen (MokManager) asks once for a short code we show at the end of the install.

Works like BitLocker. The TPM unlocks the disk on every normal boot. Tampering makes the TPM refuse and the machine asks for the disk key.

Why not the simple version: on Debian's shim, GRUB, kernel, initramfs chain, the initramfs sits unsigned on unencrypted `/boot` and PCR 7 doesn't record it. A thief swaps the initramfs and the TPM still unseals. Sealing to PCR 9 breaks on every kernel update, because the next PCR 9 can't be predicted.

The design:

- Boot chain: shim (Debian, Microsoft-signed) loads our rEFInd menu (signed with the per-machine key), which loads our UKI (kernel, initramfs and cmdline in one file), built by `ukify` and signed with a per-machine key generated at install.
- systemd's EFI stub measures the UKI into PCR 11.
- TPM policy: release the key only when PCR 7 shows Secure Boot on with expected certs, and PCR 11 matches a value signed by the machine key (`systemd-measure`, `--tpm2-public-key`).
- Kernel updates rebuild and re-sign the UKI and its PCR 11 signature. No reseal.
- A swapped kernel or initramfs changes PCR 11 with no valid signature, so the TPM refuses. The private key lives on the encrypted root.
- Secure Boot is required. Without it an attacker can replay measurements by hand.
- Early boot uses dracut with `systemd-cryptsetup`. initramfs-tools ignores `tpm2-device=`.
- `/etc/crypttab` has `tpm2-device=auto`.
- LUKS2 keyslots after install: the TPM slot, the disk key, and a root-only key file on the encrypted disk that `osyx-tpm.service` uses to give the TPM the key again.
- Disk key: 48 random digits from the system's generator, in 8 groups of 6 like BitLocker. The dashes are part of the key. Made once per run of the installer, so going back shows the same one. Never logged and never written to the installed system.
- SDDM always asks for a login, by password or fingerprint. Never autologin. A fingerprint can't unlock the disk.

Firmware trust: the per-machine key is queued with `mokutil --import`. On the first reboot shim's MokManager appears once. The user picks enroll and types the one-time code the installer shows. It never appears again.

Disk layout:

- GPT always.
- ESP, FAT32, about 1 GB, holding shim, rEFInd and the UKIs. No separate `/boot`.
- Everything else LUKS2, ext4 root with a swap file inside.
- The user never picks a filesystem or layout.

## F. Install sequence

From `packages/app/config/settings.conf`.

Show: `welcomeq, wifi, localeq, keyboardq, disk, usersq, summaryq`, then exec, then `finishedq`.

Exec: `disk, mount, unpackfs, machineid, fstab, localeq, keyboardq, localecfg, usersq, networkcfg, hwclock, stage@base`, then the post-install `stage` instances, then `umount`.

Post-install steps, each with its own conf in `config/modules/`:

0. `base`: firmware, removes the live packages and GRUB, adds dracut and the signing tools, temporary passwordless sudo.
1. `clone`: clones the OSyx repo into the user's home.
2. `provision`: `./provisioning/bootstrap`, 25 blocks today. The core ones, then `gcc` and `hyprland`, which call `python3 -m builders apply` through `provisioning/engine/builder.py`, then asryx and thyx. lookas, the audio visualizer, is a block of its own and builds with Rust, so it needs `development`. The last five are extras: brave, chromium, vscode, obsidian, localsend. It exits with 3 when only extras failed.
3. `bootscreen`: build deps, then builds and renders `boot/bootscreen`. `startup` installs it after `system`: menu, splash, signing, TPM, blue screen.
4. `system`: `just setup i` in `system/`.
5. `cleanup` (still `shellprocess`): removes the temporary sudo rule and every installer trace.

Open question: `unpackfs` copies the live root as the installed base, which is why GRUB, shim and cryptsetup-initramfs are on the ISO. Bootstrapping over the internet would keep only the installer on the ISO. See "Later".

## G. Dev setup and commands

`orch/setup`, safe to rerun:

1. Installs apt packages from `orch/deps-debian.txt` (skips blanks and `#` lines, uses sudo unless root).
2. Checks out ryx at its pin.
3. Checks out Calamares at its pin and runs `orch/calamares` to build it with clang into `~/.local/share/osyx/installer/deps/calamares/prefix` (`WITH_QT6=ON`, `WITH_PYTHON=ON`). Skips when `prefix/.rev` matches the pin plus the hash of `orch/calamares` and the patch.
4. Patches the installed `Logger.h` (`return s;` becomes `return static_cast< CDebug& >( s );`).
5. Downloads the pinned fonts zip (sha256 checked), extracts Plus Jakarta Sans for text and one Meslo Nerd Font file for icons.

Deps live under `$XDG_DATA_HOME/osyx/installer/deps`. Root CMake fails early if Calamares isn't there.

`justfile` (exports clang, puts `/usr/lib/qt6/bin` on PATH):

- `just setup`: the above, then a debug build and `compile_commands.json` at the root.
- `just build` (`b`): release build.
- `just app`: debug build, random theme, wipes `~/.cache/calamares`, runs against `build/debug/packages/app/preview` with `QML_DISABLE_DISK_CACHE=1`.
- `just iso [arch]`: ISO in Docker. `amd64|x86|x64|x86_64` or `arm64|arm|aarch64`. Output `out/osyx-<arch>.iso`.
- `just modules`: loads `config/settings.conf` in the dev Calamares without a window. Runs no install step. Needs a debug build.
- `just format` (`f`), `just format-check` (`fc`), `just lint` (`l`), `just clean`, `just iso-clean`.

Builds stay gentle on the machine. `CMAKE_BUILD_PARALLEL_LEVEL` is half the cores, builds run under `nice -n 19`, and the ISO container gets `--cpus` of half the cores plus the lowest CPU weight. Calamares builds go through ccache. The ISO container keeps its ccache in its `osyx-iso-<arch>` volume.

`just lint`: format check, 350-line cap on C++ and QML, shellcheck, debug build, qmllint, clang-tidy, `just modules`.

Preview notes: runs only the screens and made-up install steps, no requirements. The apps step fails once on purpose, to show the wait, Skip and the last page. A broken install step never shows here, `just modules` catches it. A normal user can't read disks, so the disk screen uses the made-up ones in `preview/disk.conf`: one with Windows and empty space, one blank, one with no empty space, and one too small. Don't run it as root. `QDBusError AccessDenied` lines are normal.

## H. Design system (approved, don't redesign)

- Glass panes over a blurred, tinted wallpaper. `Glass.qml` is a Canvas glass with gradient body, sheen, pointer glow and gradient rim. Visual reference: `/home/ashgw/personal/projects/launcher/ui`. Nothing reads from it at build or run time.
- Font: Plus Jakarta Sans only.
- Text fields: a single underline, never pills.
- Buttons: 12px radius, never full pills.
- List rows (`Choice.qml`): glass tile with an accent marker on the left when hovered, highlighted or selected.
- Faint rims, tight spacing.
- Scrollbar: thin, themed, draggable. One wheel notch moves about three rows.

Themes: exactly four, cinnabar, labradorite, cellini and amber. Palettes in `ui/design/tokens/themes.js`. CMake writes `themes/<theme>/name.js` and renders `themes/<theme>/background.png` with ImageMagick from `home/flavors/backgrounds/<theme>.jpg`. At run time a `theme` symlink points at one theme dir, picked with `shuf` (by `just app`, and on the ISO by the installer service's `ExecStartPre`). No caches: `QML_DISABLE_DISK_CACHE=1` everywhere.

Keyboard (`Arrows.qml`): the base of `Page` and `show.qml`. Arrows move the focus along Qt's own Tab order and Enter clicks, once per press even when it's held. Lists, the slider and text fields take the arrows they need first. The disk slider moves 10 GB per press. Escape does nothing on pages, the maintainer doesn't want it to go back. A button that isn't `active` is disabled, so the arrows skip it. The mouse works as before.

Type to filter (`Finder.qml`): point at a list and type. Fuzzy subsequence match, early and tight matches first. Esc clears, Backspace removes a letter, Enter picks the top match. What's typed isn't shown. Hovering gives a list the keys. The layout list takes keys when its page opens. Delegates use `modelData.row` when talking to Calamares, never the visible index. `hiddenKey` leaves one entry out. Used for layout and variant. A visible search bar was rejected twice. Don't bring it back.

## I. The ISO

`just iso` runs `packages/iso/build` in a builder image: Debian 13, pinned per architecture by the platform digests `debian-amd64` and `debian-arm64` in the justfile (both from index `sha256:db311a...`), plus live-build and everything in `orch/deps-debian.txt`, built from `packages/iso/Dockerfile`. The image is tagged `osyx-iso:<arch>-<hash of the Dockerfile and deps list>`, so it only rebuilds when those change.

Each architecture keeps one Docker volume, `osyx-iso-<arch>`, mounted at `/work`. It holds the deps (`XDG_DATA_HOME=/work/data`), ccache, our release build, the `/usr` Calamares build (rebuilt only when the pin, `orch/calamares` or the patch changes) and live-build's package and bootstrap cache. The first build is slow, and later builds only redo what changed. The base system is reused until something in `packages/iso/live` changes, so run `just iso-clean` to pick up Debian updates. `just iso-clean` deletes both volumes. The old `osyx-ccache` volume is unused and can be removed with `docker volume rm osyx-ccache`.

The ISO holds two stacked squashfs files, and live-boot mounts one over the other. `filesystem.squashfs` is the base Debian system. `osyx.squashfs` is the installer: Calamares, our modules, screens, configs, fonts and the service.

What `packages/iso/build` does, in order:

1. `orch/setup`: ryx, Calamares for the dev prefix (skipped when its stamp matches), fonts.
2. Installer layer: the release build, then `orch/calamares /work/calamares /usr`, installed into `/work/layer`. Both only recompile what changed.
3. Base system with `lb config` and `lb build`, kept as `/work/base.iso`. Skipped with `base system already built` when `packages/iso/live` hasn't changed.
4. Mounts the layer over the base and fails if Calamares or a module misses a library.
5. Squashes the layer, adds it to the base ISO with xorriso along with an EFI partition for USB sticks, and moves the result to `out/`.

Don't edit `packages/iso/build` or `orch/*` while a build runs. bash reads scripts as it goes, so a running build can break halfway.

Why a container and not the host: the ISO is clean Debian 13, and the maintainer's machine is Debian 13 with many libraries from sid (Qt 6.11, `libkpmcore13`, `libyaml-cpp0.9`). A host build links against those and fails on the ISO. live-build also needs root for debootstrap, mounts and chroot.

What's on the ISO: shim and GRUB, the kernel and initramfs, and `filesystem.squashfs` holding the live system with Wi-Fi and GPU firmware, NetworkManager, sway, the Adwaita cursor, our Calamares, our modules, screens, configs and fonts. It runs from RAM and never touches the disk until Install.

On the ISO, `osyx-installer.service` runs `sway` with `/etc/osyx-installer/sway.conf`, which starts Calamares, on tty1 under Wayland. A hook hides the GRUB menu.

QEMU draws the cursor of a VM with 3D graphics upside down and 48 pixels too low (QEMU issue 2315), so clicks land in the wrong place. `WLR_NO_HARDWARE_CURSORS=1` in the service makes sway draw it itself. Don't remove it. To look at a cursor problem again, `~/.local/share/osyx/installer/cursor-test` on the maintainer's machine starts an ISO in a VM without a window, clicks, and takes pictures (`up.py`, then `ctl.py`).

To try a change on the ISO without `just iso`: put the changed files in a folder, make `zz.squashfs` from it with `mksquashfs`, and add it to a copy of the ISO as `/live/zz.squashfs` with xorriso. live-boot puts it on top.

The `cryptsetup: Couldn't resolve device` lines during the build are the container seeing the host's disk. They're harmless. An arm64 ISO built on an amd64 machine runs entirely under qemu emulation and takes hours, so build arm64 natively.

## J. Related places outside the installer

- `home/flavors/backgrounds/*.jpg`: the four theme wallpapers, read at build time. `home/flavors/palettes/*.toml`: where the theme colors came from.
- `brand/VERSION` and `brand/png/white/icon-256.png`: version and logo for `branding.desc`.
- `boot/bootscreen`: the rEFInd menu and the Plymouth splash. Everyone gets it, the installer builds it and `boot/startup` installs and signs it.
- `boot/startup`: the signed boot files and the TPM on installed machines.
- `provisioning/`, `builders/`, `system/`: what the post-install steps run.
- thyx, `github.com/rccyx/thyx`, checked out next to this repo: the login theme for SDDM. Installs with `uv run --isolated --locked --no-dev --python /usr/bin/python3 python -m thyx install --yes`. The theme switcher in `home/flavors/generator/reload.py` changes its preset. Read only its README.
- asryx, `github.com/rccyx/asryx`, checked out next to this repo: speech to text, runs on the machine. Installs with `./package/install`, which compiles it and downloads a speech model. `ALT + W` in the Hyprland keybinds starts it. Read only its README.
- Neither needs Hyprland. More of the maintainer's own tools go in the same way.
- `/home/ashgw/personal/projects/launcher/ui`: visual reference for the glass style.
- `/home/ashgw/personal/projects/clipb`: the project whose structure and lint config this one copies.
