"""Check the V1.0 tower files or stage them for a separate resort package."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MANIFEST = "patches/patches.json"
SHELLS = {
    f"{area}/{name}.zdr"
    for area in ("entrance", "stream")
    for name in ("nm_38_casino_entrnace_sign_01_cln", "nm_38_startingbox_dtl")
}
TEXTURES = {
    f"finishes/ttdb_maps_5_7.ttpf/{key}.tex"
    for key in ("ffff7d5cb8bc0fdd", "ffffa282f931a28d", "ffffafcab4b86d7d")
}


def indexed(rows):
    result = {row["file"]: row for row in rows}
    if len(result) != len(rows):
        raise ValueError("Duplicate file in patch list.")
    return result


def tower():
    data = json.loads((ROOT / "manifest.json").read_bytes())
    rows = indexed(data["shells"])
    hashes = dict(data["textures"])
    if set(rows) != SHELLS or set(hashes) != TEXTURES:
        raise ValueError("Expected the four V1.0 shells and three sign textures.")
    for key, row in rows.items():
        name = key.replace("/", "--") + ".patch"
        if row["patch"] != name or row["from"] != "base":
            raise ValueError(f"Unexpected patch source for {key}")
        hashes["patches/" + name] = row["patch_sha256"]
    files = {}
    for path, expected in hashes.items():
        raw = (ROOT / "resort" / path).read_bytes()
        if hashlib.sha256(raw).hexdigest() != expected:
            raise ValueError(f"Checksum mismatch for {path}")
        files[path] = raw
    return rows, files


def check_overrides(resort, current):
    # The launcher can prefer loose files or a seasonal variant over a generated shell.
    names = {Path(key).name for key in SHELLS}
    for area in ("stream", "entrance", "xmas", "nye"):
        directory = resort / area
        if directory.is_dir():
            for path in directory.iterdir():
                if path.is_file() and path.name.casefold() in names:
                    raise ValueError(f"Loose file overrides a patch: {path}")
    for key in current:
        area, _, name = key.casefold().partition("/")
        if area in ("xmas", "nye", "stream", "entrance") and name in names and key not in SHELLS:
            raise ValueError(f"Additional patch overrides a tower file: {key}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("resort", nargs="?", type=Path, help="Check a packaged resort directory.")
    parser.add_argument("--stage", type=Path, help="Write a merged overlay in a new directory.")
    args = parser.parse_args()
    if args.stage and not args.resort:
        parser.error("--stage needs an existing package's resort directory.")
    rows, files = tower()
    print("Verified all four V1.0 patches and three textures in this checkout.")
    if not args.resort:
        return

    doc = json.loads((args.resort / MANIFEST).read_bytes())
    current = indexed(doc["patches"])
    check_overrides(args.resort, current)
    if not args.stage:
        different = [key for key, row in rows.items() if current.get(key) != row]
        for path, raw in files.items():
            source = args.resort / path
            if not source.is_file() or source.read_bytes() != raw:
                different.append(path)
        if different:
            raise ValueError("Missing or different in package:\n  " + "\n  ".join(different))
        print(f"All seven files and four entries match in the {len(current)}-entry package.")
        return

    # Never merge a different base or replace a whole manifest with a four-row fragment.
    if not (current.keys() - SHELLS):
        raise ValueError("Supply the full package manifest.")
    if args.stage.resolve().is_relative_to(args.resort.resolve()):
        raise ValueError("Stage outside the input resort directory.")
    reserved = {r["patch"].casefold() for r in rows.values()}
    for key, old in current.items():
        if key not in rows and old["patch"].casefold() in reserved:
            raise ValueError(f"Patch path already used by {key}")
    for key, row in rows.items():
        if key in current:
            old = current[key]
            if any(old[field] != row[field] for field in ("from", "from_sha256", "patch")):
                raise ValueError(f"Incompatible base or patch path for {key}")
            if old != row:
                print(f"Replacing {key}  {old['sha256'][:12]} -> {row['sha256'][:12]}")
        else:
            print(f"Adding {key}")
        current[key] = row
    doc["patches"] = [current[key] for key in sorted(current)]
    files[MANIFEST] = json.dumps(doc, indent=1).encode("utf-8")
    args.stage.mkdir()  # Refuse to overwrite an existing folder, including an installation.
    for path, raw in files.items():
        dst = args.stage / "resort" / path
        dst.parent.mkdir(parents=True, exist_ok=True)
        with dst.open("xb") as stream:
            stream.write(raw)
    print(f"Staged seven files and a {len(current)}-entry manifest in {args.stage / 'resort'}.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as exc:
        raise SystemExit(f"Tower check failed: {exc}")
