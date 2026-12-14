# Updating PrismEngine

`prism update` updates your engine repository and any installed platform repositories under `Platforms/`.

## Usage

```sh
prism update [--version <tag>] [--list] [-y|--yes]
```

### Options

| Flag | Description |
| --- | --- |
| `--version <tag>`, `-v <tag>`, `--tag <tag>` | Fetch tags and check out a specific engine version tag. |
| `--list`, `--tags` | Fetch and list available engine version tags, sorted newest first. |
| `-y`, `--yes` | Automatically confirm prompts (useful for CI/CD pipelines). |

## Selecting a Version

List available tags:

```sh
prism update --list
```

Switch to a specific tag:

```sh
prism update --version v1.0.0
```

Pull the latest changes on the current branch:

```sh
prism update
```

## Preserving Local Changes

If you have modified files in the engine repository (for example, `CMakeLists.txt` or `meta/metadata.json`), `prism update` detects them via `git status --porcelain` before updating:

1. Lists the modified files.
2. Prompts you to confirm whether to preserve your changes, update, and re-apply them (`[y/N]`).
   - Pass `-y` or `--yes` to skip this prompt in automated/CI environments.
3. Stashes your local changes (`git stash push -u -m "prism-update-preserve"`).
4. Fetches tags and either checks out the requested tag or pulls `--ff-only`.
5. Re-applies your stashed changes (`git stash pop`).

If a merge conflict occurs during `git stash pop`, `prism` exits with an error and leaves your changes safely stored in `git stash` so you can resolve them manually.
