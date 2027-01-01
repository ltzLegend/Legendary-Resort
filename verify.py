"""Check source files and optional local builds against the published V1.0 ZIP."""
import argparse
import hashlib
import json
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RELEASE_SHA = "40c90cd7512cb6eda2b24b96edb0ef3bf75f797a41aab85c091d4731039295de"


def digest(stream):
    h = hashlib.sha256()
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        h.update(block)
    return h.hexdigest()


def local(path):
    with path.open("rb") as stream:
        return digest(stream)


def compare(label, expected, actual):
    different = sorted(k for k, h in expected.items() if actual.get(k) != h)
    print(f"{label}: {len(expected)-len(different)}/{len(expected)} exact SHA-256 matches")
    for key in different:
        print("  ", key, "missing" if key not in actual else "different")
    return not different


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--zip", type=Path, help="Check an existing full V1.0 download, without extracting or running it.")
    parser.add_argument("--built", action="store_true", help="Require byte-for-byte matching local plugins under Live/out.")
    args = parser.parse_args()
    scripts = json.loads((ROOT / "release/scripts.sha256.json").read_text("utf-8"))
    plugins = json.loads((ROOT / "Live/expected.json").read_text("utf-8"))
    if len(scripts) != 17 or len(plugins) != 41:
        sys.exit("V1.0 expects 17 launcher files and 41 active plugins.")
    actual = {}
    for name in scripts:
        path = ROOT / "release" / name
        if path.is_file():
            actual[name] = local(path)
            if path.suffix == ".py":
                compile(path.read_bytes(), name, "exec")
    ok = compare("Launcher and setup files", scripts, actual)
    if args.zip:
        if local(args.zip) != RELEASE_SHA:
            sys.exit("This is not the published V1.0 DeckFix2 ZIP.")
        with zipfile.ZipFile(args.zip) as archive:
            expected = {**scripts, **{"resort/mods/" + k: v for k, v in plugins.items()}}
            archive_hashes = {}
            for name in expected:
                with archive.open(name) as stream:
                    archive_hashes[name] = digest(stream)
            ok &= compare("Published ZIP entries", expected, archive_hashes)
    if args.built:
        binaries = {p.name: local(p) for p in (ROOT / "Live/out").glob("*.asi")}
        ok &= compare("Local plugin build", plugins, binaries)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
