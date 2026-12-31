# Hello Height

A small [Dirt Town](https://store.steampowered.com/app/5275590) mod in Rust. Press **Ctrl+H** on a site and a note tells you where you are:

> hello world! I'm currently at a height of 7.6m at -147.8,83.5

The game has no real latitude or longitude. The two numbers are metres north and east of the site's origin.

It is also a working example of a native mod that builds for Mac and Windows from one codebase and calls one of the game's own functions by address.

## Supported versions

| | Mac | Windows |
|---|---|---|
| Processor | Apple Silicon | x64 |
| Dirt Town | 0.2.0, build `8bc760ee0dcf` (Steam 27535554) | same |
| Mod loader | [macos-dirt-town-loader](https://github.com/bu5hm4nn/macos-dirt-town-loader), tested with v4.1.7-rc.2 | [DirtTownModLoader](https://github.com/veilednet/DirtTownModLoader), 4.1.0 or newer for this game build |
| Tested in the game | Yes, single-player | **Not yet**, only against a stand-in for the loader |

The loaders are made by players, not by the game's developer. Native mods are not sandboxed: they run with your user's full rights, so only install ones you trust. Back up your saves first.

## Download

Get the zip for your platform from the [releases](https://github.com/FloWi/dirt_town_mod_hello_height/releases):

- `hello_height-<version>-dt-<game build>-macos-arm64.zip`
- `hello_height-<version>-dt-<game build>-windows-x64.zip`

The game build is the ID in the game's main menu, such as `8bc760ee0dcf`. If a release supports several builds, its name has the newest one and the release notes list them all.

Or with the [GitHub CLI](https://cli.github.com), which gets the newest release and its checksums:

```sh
gh release download -R FloWi/dirt_town_mod_hello_height -p '*macos-arm64.zip' -p SHA256SUMS
gh release download -R FloWi/dirt_town_mod_hello_height -p '*windows-x64.zip' -p SHA256SUMS
```

To check that the download is complete, on a Mac:

```sh
shasum -a 256 --ignore-missing -c SHA256SUMS
```

In PowerShell on Windows, compare the result with the line in `SHA256SUMS`:

```powershell
Get-FileHash *.zip
```

Releases from 0.1.2 on also have a [build attestation](https://docs.github.com/en/actions/concepts/security/artifact-attestations): a signed record that this repository's workflow built the zip, and from which commit. It works for a copy from anywhere, not only from the release page. To check it, put the name of your zip into this command:

```sh
gh attestation verify NAME.zip -R FloWi/dirt_town_mod_hello_height
```

It shows where the file came from, not that the code is safe.

If there is no release yet, or you want the newest state of `main`, use the **Artifacts** of a [workflow run](https://github.com/FloWi/dirt_town_mod_hello_height/actions/workflows/build.yml). They need a GitHub login and expire after 90 days.

Unzip it. You get a folder called `hello_height`. Its `BUILD.txt` says exactly what it was built from.

**On a Mac, prefer the GitHub CLI.** The mod is not notarized by Apple, so macOS blocks it when it was downloaded with a browser. Files downloaded with the CLI are not marked for that check. That also means Apple has not checked them, so only do this if you trust this repository.

## Install on a Mac

1. Set up the loader with its [runtime guide](https://github.com/bu5hm4nn/macos-dirt-town-loader/blob/main/docs/RELEASE.md). If macOS blocks the loader itself, [build it from source](https://github.com/bu5hm4nn/macos-dirt-town-loader/blob/main/SETUP.md).
2. Quit the game and copy the `hello_height` folder into the loader's `mods` folder. That is `build/mods` if you built the loader from source. Do not use `macloader/mods`.
3. In the loader's folder, copy the Steam launch line to the clipboard. List every mod you want to load:

   ```sh
   bash steam-options.sh hello_height machine_info | tr -d '\n' | pbcopy
   ```

   In a source build the script is `tools/steam-options.sh`.
4. In Steam, open **Dirt Town → Properties → General → Launch Options** and replace the content with the copied line. It is over 300 characters long. It must start with the quoted path to `dtm-source` and end with `%command%`.
5. Start the game.

### If macOS blocks the mod

With a browser download, a warning appears while the game starts: *"hello_height.dylib" Not Opened* (German: *„hello_height.dylib“ nicht geöffnet*).

1. Click **Done** (*Fertig*), not *Move to Trash*. The game starts without the mod.
2. Quit the game and open **System Settings → Privacy & Security** (*Systemeinstellungen → Datenschutz & Sicherheit*).
3. Under **Security**, check that it names `hello_height.dylib` and click **Open Anyway** (*Dennoch öffnen*).
4. Start the game again. Confirm if macOS asks once more.

The approval is for that one copy of the file, so expect to repeat this after an update.

## Install on Windows

1. Install the [mod loader](https://github.com/veilednet/DirtTownModLoader/releases): in Steam, open **Manage → Browse local files** and put its `version.dll` next to `dirttown.exe`. Keep a copy of any `version.dll` that is already there.
2. Copy the `hello_height` folder into the `mods` folder next to `dirttown.exe`, so that you have `mods\hello_height\hello_height.dll`.
3. Restart the game.

If you try this, please report whether it works. The two heights in the log (see below) should be close to each other when you stand on the ground.

## Use

Open a site and press **Ctrl+H** while playing, not in the pause menu. On a Mac it is Control, not Command.

To change the key, edit `mod_configs/hello_height.ini`, which the loader creates on the first start:

```ini
say hello = Ctrl+H
```

## Troubleshooting

Look for `hello_height` in the loader's log, `mods/modloader.log`.

| Log line | Meaning |
|---|---|
| `found the game's ground()` and, on a Mac, `initialized` | All good |
| `library load disallowed by system policy`, then `not active` | macOS blocked the file, [see above](#if-macos-blocks-the-mod) |
| `ground() is off: no address for game build ...` | Unknown game version. The mod still works, but without the terrain height |
| `ground() is off: unexpected code at ...` | The game's code is not what the mod expects. Same effect |
| `raw: x=... y=... z=..., ground()=Some(...)` | Written on each key press: your position, and the terrain height below you |

If Steam reports **OS Error 260** on a Mac, the start of the launch line is missing. Copy the whole line again.

## Uninstall

Quit the game and delete `mods/hello_height`. On a Mac, first create a launch line without `hello_height`, or clear the launch options to start the game without the loader.

## Build it yourself

You need [Rust](https://rustup.rs). A Mac can build both platforms, with `brew install mingw-w64` and `rustup target add x86_64-pc-windows-gnu` for Windows. On Windows, use the MSVC toolchain and run the scripts in Git Bash.

```sh
scripts/build.sh macos      # or: windows
cargo test                  # the logic
scripts/test.sh             # loads the built mod in a stand-in for the loader and the game
```

The result is in `dist/<platform>/hello_height`. The test on Windows needs `clang`.

After a game update, `ground()` has probably moved. Add its new address at the top of the table in [`src/ground.rs`](src/ground.rs). The download names follow from there.

## Releases

The version follows [SemVer](https://semver.org): patch for fixes and added game builds, minor for new features, major for changes that break existing setups.

1. Set the new version in `Cargo.toml` and `mod.toml`, run `cargo check` to update `Cargo.lock`, and commit.
2. If the supported game builds changed, update the table at the top of this README. Once Windows is tested in the game, update that row and remove the note in `.github/workflows/build.yml`. The download names and release notes update themselves.
3. Tag the commit and push both, for example `git tag v0.1.0` and `git push origin main v0.1.0`.
4. The workflow builds, tests, attests the zips and creates a **draft** release. Check it and publish it on GitHub.

## Licence

[MIT](LICENSE). The loader interface in `src/api.rs` and `tests/fake_loader.c` follows `sdk/modloader.h` from [DirtTownModLoader](https://github.com/veilednet/DirtTownModLoader), also MIT.
