# V1.0 tower and Beach Club entrance

**Already playing V1.0?** The [Windows download](https://github.com/ltzLegend/Legendary-Resort/releases/tag/v1.0) already includes these files. You can keep playing. This folder is for people assembling or checking a package.

The entrance and streamed versions of the building need different geometry. Using the older pair can leave a solid teal wall across the Beach Club doorway. The sign also needs three 2048 × 2048 textures. This folder contains the four exact V1.0 patch files and those three textures. The launcher reconstructs the geometry from a player's own base. The spelling `entrnace` matches the filenames the launcher uses.

[manifest.json](manifest.json) records the input, patch and output hashes, final sizes and texture checksums. **Never substitute this small manifest for the full package's patches.json.** The launcher uses the full list to decide which generated files to keep.

## Check a package

Use Python 3.11+ from the repository root. These checks run offline without starting the game. The first checks this checkout. The second checks all seven files and their four manifest entries in an extracted package.

```powershell
python tower/sync.py
python tower/sync.py "D:\Staging\Legendary\resort"
```

## Prepare a build with older tower files

Use a clean, disposable package. The checker rejects loose files and seasonal tower overrides that could mask the patches at launch. Check any newer tower work before using this V1.0 snapshot. The tool stages V1.0 versions even if another version uses the same base.

```powershell
python tower/sync.py "D:\Staging\Legendary\resort" --stage "D:\Staging\TowerV1"
```

The output directory must be new. This command reads the package's full manifest, merges the four rows by destination filename and writes seven payloads plus the complete merged manifest under `TowerV1\resort`. The input stays unchanged. All unrelated entries, including the normal and New Year's deck repairs, keep their original patch hashes. The tool writes all seven files even if some are already current.

Merge the contents of `TowerV1\resort` into the matching disposable package's `resort` folder. Keep all other files. Repeat the package check above. Generate a fresh overlay for each build so the manifest includes that build's other changes. Keep the patch and texture files together through packaging.

## Verification scope

The reference archive is `Legendary-Resort-1.0-beta-hk147-DeckFix2.zip` with SHA-256 `40c90cd7512cb6eda2b24b96edb0ef3bf75f797a41aab85c091d4731039295de`. The original package has 89 map patch entries and 539 texture records. Future builds can have different totals.

The offline check establishes file identity. To test in game, enter and leave the Beach Club through the gold doors, move away until the building streams out, then return and repeat. Check the paving between the white planters separately. The deck collision repair belongs to the base package.
