# Legendary Casino & Resort

Welcome to Legendary, a single-player resort mod. Take a seat at the blackjack tables, challenge the poker champion, or head across the lagoon for a night of bowling and arcade games.

## [Download V1.0 for Windows · 1.38 GB](https://github.com/ltzLegend/Legendary-Resort/releases/download/v1.0/Legendary-Resort-1.0-beta-hk147-DeckFix2.zip)

[Release notes and known issues](https://github.com/ltzLegend/Legendary-Resort/releases/tag/v1.0) · [SHA-256 checksum](https://github.com/ltzLegend/Legendary-Resort/releases/download/v1.0/Legendary-Resort-1.0-beta-hk147-DeckFix2.zip.sha256)

Use the release download above to play. GitHub’s automatic source archives do not contain the playable resort. We kept the tested **hk147 DeckFix2** package intact, so the playable ZIP and a few screens still say “beta”.

### Get started

1. You’ll need **Windows 10 or 11 (64-bit)**, your own game **1.0.2.1**, and **Vodka Continued 1.1.3 or newer** with the standard renderer. Run the normal game once. Back up a save past the opening, then close the game and loader.
2. Choose **Extract All** and use a new folder outside both the game and loader folders. Leave **30 GB free after extraction** and extra room for any optional shader copy.
3. Open `Play Legendary Resort.cmd` and choose **Set up from my game**. Select the folder containing `vodka-continued.exe`, then the original game folder if asked. Check the date and slots before choosing your save. On Windows, the launcher copies it for each run and tracks resort progress separately.
4. Choose **Skip copy** if you’re unsure about importing a shader cache. Leave the launcher open. At the first dark game screen, tap **A** or briefly hold **Shift**. Once you can move, press **F7 twice** to arrive in the lobby.

If you see a new game instead of your save, exit without saving, open `Change save.cmd` and select the folder with your usual story progress. You can keep your prepared graphics files.

## First launch on Windows

**Allow about an hour for first setup and loading.** On our test PC, it took about 26 minutes to get from choosing the game files to the launch step. That included about 17 minutes for the optional shader copy. The game still needs time to load after that. Setup time depends on your drive, graphics settings and how many files you already have. After extracting the release, leave at least **30 GB free**, plus room for the optional shader cache.

- **If you copy the cache**, use one from this PC with matching graphics settings. The installer shows how much space it needs before you confirm. Our test had **340,088 files** to copy and needed **15.62 GiB extra**. Your numbers will vary.
- **If you press Enter to skip the optional copy**, the game prepares shaders locally. That first load alone can take around 25 minutes.
- **Keep the launcher open.** The screen can go dark and the game can start another counter at zero, even after a full shader copy. If the count keeps going up, setup is still working. When a question appears, answer it so setup can continue.

For later visits, keep the extracted folder and its `resort\Local` folder together. Run `Play Legendary Resort.cmd` from the same place so Legendary can reuse the prepared files.

## Before you play

The README inside the release ZIP covers activities, controls, updates and troubleshooting. Lagoon golf needs polish. Fresh-PC installation, keyboard-only play and Linux gameplay still need independent testing. **Linux is experimental and uses your normal saves directly.** Back them up before following the separate Linux instructions in the ZIP.

## Source and build checks

The [native plugin code](Live/plugins), [launcher and installer](release), [build instructions](BUILDING.md) and [file comparison](BUILD-CHECK.md) are here on the main branch. All 17 launcher files match the V1.0 ZIP. All 41 active native plugins compile. 35 match V1.0 byte for byte. Two use a replacement guest counter and four other builds differ. See the comparison for details and the outstanding penthouse billiards test.

The [tower and Beach Club entrance files](tower) include the four V1.0 geometry patches, three sign textures and an offline package check. **The Windows download already includes all seven files.**

The original V1.0 tag predates this source snapshot. This checkout does not include game files, playable media packs, prebuilt dependencies or private development history. Third-party components retain their [original terms](NOTICES.md). The project owner’s license selection for the original source is pending.

## Support Legendary

If you’d like to support development, you can [buy me a coffee ☕](https://buymeacoffee.com/nureflectic). Contributions are always optional.

Thanks for following the project and for helping us test Legendary.

— Legend & the team
