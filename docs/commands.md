# Command Reference

## `prism init`

Create a new PrismEngine project.

```sh
prism init
prism init <game_name> [--author <author>] [--platforms <p1,p2>]
```

- Running `prism init` with no arguments starts an interactive setup wizard that prompts for all `general` fields (`name`, `author`, `version`, `publisher`, `description`, `short_description`, `long_description`, `id`, `website`, `license`) and target `platforms`, then generates `meta/metadata.json` following the full PrismEngine specification.
- `<game_name>`: Name of the new project directory and game (non-interactive mode).
- `--author <author>`: Author name written to `CMakeLists.txt` and `meta/metadata.json` (defaults to `PrismEngine`).
- `--platforms <p1,p2>`: Comma-separated list of platforms to install (defaults to `desktop`).

**Behavior:**
1. Clones `PrismEngine` into `<game_name>`.
2. Renames `Sandbox` to `src` (or clones `SampleGame` into `src` if `Sandbox` does not exist).
3. Updates `CMakeLists.txt` and `meta/metadata.json` with `<game_name>` and `<author>`.
4. Clones each requested platform into `Platforms/<PlatformName>`.

---

## `prism build`

Build the project for a specific platform or all platforms.

```sh
prism build <platform|all>
```

- `desktop`: Configures with CMake + Ninja (`build_desktop`) and builds the `dist` target.
- `wii`, `gamecube`, `3ds`, `nds`, `wiiu`, `switch`: Configures and builds via devkitPro MSYS2 (`build_<platform>`).
- `ios`, `android`: Prints a notice that native SDKs (Xcode / Android NDK) are required.
- `all`: Runs `build_all.bat` in the current directory if present.

---

## `prism run`

Build (optional) and run the project on Desktop.

```sh
prism run [desktop] [--no-build]
```

- Currently supports `desktop` only.
- `--no-build`: Skips `prism build desktop` and runs the existing `.exe` in `dist/Desktop`.

---

## `prism clean`

Remove build and distribution directories.

```sh
prism clean [platform|all]
```

- `all` (default): Removes all `build_*` directories and `dist/`.
- `<platform>`: Removes `build_<platform>` and `dist/<PlatformName>`.

---

## `prism platform`

Manage installed platform backends in `Platforms/`.

```sh
prism platform add <platform> [--url <git_url>]
prism platform remove <platform>
prism platform rm <platform>
prism platform list
```

- `add`: Clones the platform repository into `Platforms/<PlatformName>`. If `--url <git_url>` is provided, clones from that custom Git URL instead of the default PrismEngine platform repository. If `<platform>` is not a built-in name, `prism` assumes `<PlatformName>` (capitalized) and `<platform>.git`.
- `remove` / `rm`: Deletes `Platforms/<PlatformName>`.
- `list`: Lists all supported platforms and any custom platforms in `Platforms/`.

---

## `prism info`

Display project metadata (`CMakeLists.txt`) and installed platforms.

```sh
prism info
```

---

## `prism doctor`

Check that required and optional build tools are available on your system.

```sh
prism doctor
```

Checks `git`, `cmake`, `ninja`, `g++`, `gcc`, and devkitPro (`C:\devkitPro\msys2\usr\bin\bash.exe`).

---

## `prism docs`

Print the PrismEngine documentation URL (`https://prismdocs.omgrod.me`) and open it in your default browser.

```sh
prism docs
```

---

## `prism update`

Update the PrismEngine repository and installed platforms. See [Updating PrismEngine](./updating.md) for full details.

```sh
prism update [--version <tag>] [--list] [-y|--yes]
```

---

## `prism version`

Print the CLI version.

```sh
prism version
prism --version
prism -V
```
