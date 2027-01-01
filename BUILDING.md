# Building and reviewing the V1.0 code

The [player download](https://github.com/ltzLegend/Legendary-Resort/releases/tag/v1.0) is the original hk147 DeckFix2 release. This source snapshot was published separately after the release. The original v1.0 tag predates this snapshot. Use the main branch for source.

## Start here

- [Live/build.py](Live/build.py) maps 41 native plugin names to their Rust entry points. The code uses rustc directly. No Cargo workspace is required.
- [Live/plugins/floor](Live/plugins/floor) contains the table games, wagers, cashier, seats, dealer and guest logic. [Common code](Live/plugins/common) covers input, prompts and shared capacity. [Places](Live/plugins/places) includes lagoon golf.
- [release](release) follows the ZIP layout for all 17 first-party launcher, setup, web interface and Linux scripts. Start at [the Windows entry point](release/Play%20Legendary%20Resort.cmd), [welcome host](release/welcome/host.py), [base setup](release/base/App/engine.py), [resort assembly](release/resort/play.py) or [Linux setup](release/resort/linux/legendary_linux.py). The Windows interface uses a local web server.
- [Verification](verify.py) compares local files to the release. It never launches the game, downloads dependencies or reads a save.

## Build on Windows

Use 64-bit Python 3.11 or later, Rust 1.98.1 with the x86_64-pc-windows-msvc target and Visual Studio C++ Build Tools with a Windows SDK. Use a developer command prompt at the repository root.

```powershell
python verify.py
python Live/build.py
python Live/build.py --test
```

Build a subset with `python Live/build.py floor roulette`. Builds go to `Live/out`. Keep your normal game installation and personal saves separate. You do not need a game installation to compile the plugins.

For a standalone SDK, pass `--rustc` with the full path to the toolchain's rustc executable and `--sdk` with the SDK root. The script then uses rust-lld with either `um`, `ucrt`, `crt` or the x86_64 folders under `sdk/lib/um`, `sdk/lib/ucrt` and `crt/lib`. This is the layout used for the local Windows checks. For Linux cross-compilation the Windows Rust target and import libraries are still required.

## Compare with the public release

```powershell
python verify.py --zip "D:\Downloads\Legendary-Resort-1.0-beta-hk147-DeckFix2.zip"
python verify.py --built
python Live/build.py floor --test --playable "D:\Legendary"
```

The first command checks the full ZIP hash, the launcher files and all 41 active plugin entries. The second command returns a nonzero result for **any** missing or different plugin. The third command enables additional tests using the 22 slot image files in an extracted release. Without that argument those cases are skipped. Run individual suites such as `python Live/build.py vault --test` to isolate a failure. The room plugin has no offline suite.

## What changed for the source snapshot

- The build target list follows the 41 active V1.0 plugins. It omits the unused Christmas variant. [Expected hashes](Live/expected.json) were calculated directly from the published ZIP. Build-time and user-editable audio defaults are kept separate. The embedded versions are under the two audio plugins' `compiled` folders.
- The build script handles the standalone Windows SDK, normalizes Rust source paths and keeps generated slot settings consistent across platforms. Two tests that once pointed at a private path now read an optional `LEGENDARY_TEST_VICEHOOK` environment variable pointing to a local copy of ViceHook.dll. Tests include the matching legacy music presets and the shipped audio defaults.
- The original PoolBar and Walkers builds included a file outside the source tree. [room_small.rs](Live/plugins/common/room_small.rs) is a replacement based on the shared guest-count rules in [room.rs](Live/plugins/common/room.rs). It tracks 15 counts with five spaces in reserve. It has been tested offline, **not** inside the game.
- [Build comparison](BUILD-CHECK.md) lists the measured result for every plugin. Treat the launcher's 17 original files and the native source rebuild as separate checks. A successful compile does not prove binary or gameplay equivalence.

## Scope

The code checkout does not assemble a complete game or asset pack. The [tower kit](tower) contains four geometry patches, three sign textures and a tool to check or stage them against an existing package. Use the original release for remaining media, compiled assets, runtime dependencies, data patches and setup files. The data pipeline for producing the art and the private development history are outside this source snapshot. The three older base plugins are superseded in normal play by the active versions in `resort/mods`. Their historical builds have not been matched to independent source snapshots. Third-party runtime sources and terms are documented in [NOTICES](NOTICES.md).

Keep saves, account information, game files, personal paths and unredacted diagnostic logs out of public issues and pull requests.
