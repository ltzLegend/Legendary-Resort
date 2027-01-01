"""Builds the resort's plugins from this folder.

  python build.py                 all plugins into ./out
  python build.py floor doors     only these
  python build.py --test          their offline tests, no game needed
  python build.py --test --playable D:\\Legendary      the floor's slot tests too: they read the reel pictures of the playable build
  python build.py floor --into "D:\\Legendary\\resort\\mods"      and copies the result there

Needs Rust 1.98.1 (rustup toolchain install 1.98.1) with the target x86_64-pc-windows-msvc.
Windows: the Visual Studio Build Tools (C++) give the linker and the system libraries. Nothing else to set.
Linux:   --sdk DIR with the import libraries (DIR/um, DIR/ucrt, DIR/crt), for example from xwin; the linker is Rust's own.
expected.json records the V1.0 release hashes. An independent rebuild can differ."""
import argparse, hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
HERE = Path(__file__).resolve().parent
VERSION = '1.98.1'
# name: (folder, crate root, file, kind). "std": with Rust's library. "bare": without, smaller, own entry point.
PLUGINS = {
    'floor': ('plugins/floor/code', 'guests.rs', 'LegendaryFloor41.asi', 'floor'),
    'roulette': ('plugins/roulette', 'roulette.rs', 'LegendaryRoulette47.asi', 'bare'),
    'lights': ('plugins/lights/source', 'lights.rs', 'LegendaryLights41.asi', 'bare'),
    'slots': ('plugins/slots', 'slots.rs', 'LegendarySlots45.asi', 'bare'),
    'neon': ('plugins/neon', 'neon.rs', 'LegendaryNeonSlots48.asi', 'bare'),
    'poolbar': ('plugins/poolbar/source', 'pool.rs', 'LegendaryPoolBar43.asi', 'bare'),
    'art': ('plugins/art', 'art.rs', 'LegendaryArt41.asi', 'std'),
    'doors': ('plugins/doors', 'doors.rs', 'LegendaryDoors41.asi', 'std'),
    'valet': ('plugins/valet', 'valet.rs', 'LegendaryValet57.asi', 'std'),
    'room': ('plugins/room', 'room.rs', 'LegendaryRoom49.asi', 'std'),
    'cabinets': ('plugins/cabinets', 'cab.rs', 'LegendaryCabinets49.asi', 'std'),
    'penthouse': ('plugins/penthouse', 'penthouse.rs', 'LegendaryPenthouse62.asi', 'std'),
    'fountains': ('plugins/fountains', 'fountains.rs', 'LegendaryFountains68.asi', 'std'),
    'sound': ('plugins/sound/source', 'sound.rs', 'LegendarySound76.asi', 'music'),
    'slotsounds': ('plugins/slotsounds/source', 'floor.rs', 'LegendaryFloor76.asi', 'music'),
    'walkers': ('plugins/walkers/source', 'cast.rs', 'LegendaryWalkers76.asi', 'bare'),
    'moves': ('plugins/moves', 'moves.rs', 'LegendaryMoves78.asi', 'std'),
    'party': ('plugins/party/src', 'party.rs', 'LegendaryParty82.asi', 'std'),
    'company': ('plugins/company/src', 'company.rs', 'LegendaryCompany84.asi', 'std'),
    'suites': ('plugins/suites/src', 'suites.rs', 'LegendarySuites85.asi', 'std'),
    'club': ('plugins/club/src', 'club.rs', 'LegendaryClub86.asi', 'std'),
    'sportsbook': ('plugins/sportsbook/src', 'board.rs', 'LegendaryBoard88.asi', 'std'),
    'finaltable': ('plugins/finaltable/src', 'final.rs', 'LegendaryFinal87.asi', 'std'),
    'promenade': ('plugins/promenade/src', 'prom.rs', 'LegendaryPromenade88.asi', 'std'),
    'steakhouse': ('plugins/steakhouse/src', 'steak.rs', 'LegendaryHeadliner89.asi', 'std'),
    'vault': ('plugins/vault/src', 'vault.rs', 'LegendaryVault92.asi', 'std'),
    'arcade': ('plugins/arcade/src', 'arcade.rs', 'LegendaryArcade99.asi', 'std'),
    'skybar': ('plugins/skybar/src', 'sky.rs', 'LegendarySky107.asi', 'std'),
    'venues': ('plugins/venues/src', 'venues.rs', 'LegendaryVenues114.asi', 'std'),
    'places': ('plugins/places/src', 'venues.rs', 'LegendaryVenues125.asi', 'std'),
    'telly': ('plugins/telly/src', 'telly.rs', 'LegendaryTelly138.asi', 'std'),
    'shopdoors': ('plugins/shopdoors/src', 'shops.rs', 'LegendaryShopDoors136.asi', 'std'),
    'revolvingdoor': ('plugins/revolvingdoor/src', 'rotor.rs', 'LegendaryRotor41.asi', 'std'),
    'cabin': ('plugins/cabin/src', 'lift.rs', 'LegendaryLift114.asi', 'std'),
    'midnight': ('plugins/midnight/src', 'midnight.rs', 'LegendaryMidnight93.asi', 'std'),
    'spa': ('plugins/spa/src', 'spa.rs', 'LegendarySpa94.asi', 'std'),
    'boutique': ('plugins/boutique/src', 'bou.rs', 'LegendaryBoutique95.asi', 'std'),
    'lanes': ('plugins/lanes/src', 'lan.rs', 'LegendaryLanes96.asi', 'std'),
    'pooldeck': ('plugins/pooldeck/src', 'oasis.rs', 'LegendaryOasis91.asi', 'std'),
    'asks': ('plugins/asks/src', 'asks.rs', 'LegendaryAsk139.asi', 'std'),
    'loadlog': ('plugins/loadlog/src', 'load.rs', 'LegendaryLoad139.asi', 'std'),
}
SPEED = {'penthouse': 3}   # the others: 2
WINDOWS = os.name == 'nt'
NO_TESTS = ('room',) if WINDOWS else ('room', 'sound', 'slotsounds')   # room: one small part, nothing to test offline; the sounds: their tests read files through Windows
TARGET = 'x86_64-pc-windows-msvc'


def compiler(given):
    if given:
        return str(Path(given).resolve()) if Path(given).exists() else given
    try:
        return subprocess.run(['rustup', 'which', 'rustc', '--toolchain', VERSION], capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return shutil.which('rustc') or sys.exit('Rust was not found. Install rustup, then: rustup toolchain install %s' % VERSION)


def run(cmd, cwd, env=None):
    r = subprocess.run([str(c) for c in cmd], cwd=str(cwd), env={**os.environ, **(env or {})})
    if r.returncode:
        sys.exit('Stopped: %s' % ' '.join(str(c) for c in cmd[:6]))


def prepare(name, work):
    """Tables that a plugin includes and a script writes first."""
    folder = HERE / PLUGINS[name][0]
    if name == 'slots':
        gen = work / 'slots'
        gen.mkdir(exist_ok=True)
        run([sys.executable, '-I', folder / 'tables.py', gen], folder)
        return {'SLOTS45_GENERATED': str(gen)}
    if name == 'neon':
        run([sys.executable, '-B', folder / 'assets.py', work / 'neon.rs'], folder)
        return {'NEON_DATA': str(work / 'neon.rs')}
    return {}


def sdk_args(rustc, sdk):
    if sdk is None:
        return []
    host = Path(rustc).resolve().parents[1]
    lld = next(host.glob('lib/rustlib/*/bin/rust-lld' + ('.exe' if WINDOWS else '')))
    dirs = ('um', 'ucrt', 'crt')
    if (sdk / 'sdk/lib/um/x86_64').is_dir():
        dirs = ('sdk/lib/um/x86_64', 'sdk/lib/ucrt/x86_64', 'crt/lib/x86_64')
    return ['-Clinker=%s' % lld] + ['-Lnative=%s' % (sdk / d) for d in dirs]


def build(name, rustc, sdk, work, out):
    folder, root, file, kind = PLUGINS[name]
    folder, target = HERE / folder, out / file
    env, link = prepare(name, work), []
    link = sdk_args(rustc, sdk)
    home = ['--remap-path-prefix=%s=legendary' % HERE]
    # Linux cross-builds use forward slashes in file!() and panic locations.
    if WINDOWS:
        for depth in ('..', '../..'):
            for source in sorted((HERE / 'plugins/common').glob('*.rs')):
                rel = f'{depth}/common/{source.name}'
                home.append(f'--remap-path-prefix={Path(rel)}={rel}')

        for directory in ('pool', '../../skybar/src', '../../vault/src'):
            for source in sorted((folder / directory).glob('*.rs')):
                rel = f'{directory}/{source.name}'
                home.append(f'--remap-path-prefix={Path(rel)}={rel}')
    base = [rustc, '--target', TARGET, '--edition=2021', '-Awarnings', '-Ccodegen-units=1', '-Clink-arg=/Brepro', '-Clink-arg=/DEBUG:NONE', '-Clink-arg=/NOIMPLIB'] + link + home
    if kind == 'floor':
        env['BANK_DIR'] = 'mods\\Standing41D'
        rules = work / 'libresort_games.rlib'
        home.append('--remap-path-prefix=%s=legendary/plugin/build/rules' % (HERE / 'plugins/floor/rules'))
        base.append(home[-1])
        if WINDOWS:
            src = HERE / 'plugins/floor/rules'
            for source in sorted(src.glob('*/*.rs')):
                stem = source.relative_to(src).as_posix()
                rel = stem if stem.startswith('Casino/') else 'Casino/../' + stem
                arg = f'--remap-path-prefix={src / rel}=legendary/plugin/build/rules/{rel}'
                base.append(arg)
                home.append(arg)
        run(base[:7] + link + home + ['--crate-name=resort_games', '--crate-type=rlib', '-Copt-level=2', '-Cpanic=abort', HERE / 'plugins/floor/rules/Casino/library.rs', '-o', rules], folder, env)
        run(base + ['--extern', 'resort_games=%s' % rules, '--crate-type=cdylib', '-Cpanic=abort', '-Copt-level=2', '-Cstrip=debuginfo', root, '-o', target], folder, env)
    elif kind == 'std':
        run(base + ['--crate-type=cdylib', '-Cpanic=abort', '-Copt-level=%d' % SPEED.get(name, 2), '-Cstrip=debuginfo', root, '-o', target], folder, env)
    else:
        run(base + ['-Copt-level=3', '-Cdebuginfo=0', '--crate-type=cdylib', '-Cpanic=abort', '-Clto=fat', '-Clink-arg=/ENTRY:DllMain', '-Clink-arg=/NODEFAULTLIB'] + (['-Clink-arg=msvcrt.lib'] if kind == 'music' else []) + ['-Cstrip=debuginfo', root, '-o', target], folder, env)
    return target


def test(name, rustc, work, playable, sdk):
    """The offline tests on this computer. The floor's link lines for Windows are taken out of a copy when this is not Windows."""
    folder, root, _, kind = PLUGINS[name]
    folder, env, exe = HERE / folder, prepare(name, work), work / ('test-%s%s' % (name, '.exe' if WINDOWS else ''))
    compiler_args = [rustc] + (sdk_args(rustc, sdk) if WINDOWS else [])
    more, skip = [], []
    if kind == 'floor':
        copy = work / 'floor'
        shutil.copytree(HERE / 'plugins/floor', copy, dirs_exist_ok=True)
        env['BANK_DIR'] = 'mods\\Standing41D'
        if not WINDOWS:
            import re
            for f in copy.rglob('*.rs'):
                s = f.read_text(encoding='utf-8')
                t = re.sub(r'#\[link\(name ?= ?"(ViceHook|kernel32)", ?kind ?= ?"raw-dylib"\)\]', '', s)
                if t != s:
                    f.write_text(t, encoding='utf-8')
            more = ['-Clink-arg=-Wl,--unresolved-symbols=ignore-all']
        folder, rules = copy / 'code', work / 'librules.rlib'
        if playable:
            for f in (playable / 'base/App/package/Play/mods/Standing41D').glob('*.pix'):
                shutil.copyfile(f, copy / 'data' / f.name)
            env['SLOT_DATA'] = str(copy / 'data')
        else:
            skip = ['--skip', 'collection_tests::', '--skip', 'machine_tests::', '--skip', 'station53_activate']
            print('(slot tests that read the reel pictures are left out, see --playable)', flush=True)
        run(compiler_args + ['--edition=2021', '-Awarnings', '--crate-name=resort_games', '--crate-type=rlib', '-Copt-level=2', copy / 'rules/Casino/library.rs', '-o', rules], folder, env)
        more += ['--extern', 'resort_games=%s' % rules]
    run(compiler_args + ['--edition=2021', '-Awarnings', '-Copt-level=1', '--test', root, '-o', exe] + more, folder, env)
    print('== %s' % name, flush=True)
    return subprocess.run([str(exe), '--test-threads=1'] + skip, cwd=str(folder), env={**os.environ, **env}).returncode


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('names', nargs='*', help='plugins: ' + ', '.join(PLUGINS))
    ap.add_argument('--test', action='store_true')
    ap.add_argument('--playable', type=Path, help='folder of the playable build')
    ap.add_argument('--sdk', type=Path, default=os.environ.get('LEGENDARY_SDK'))
    ap.add_argument('--rustc')
    ap.add_argument('--into', type=Path, help='copy the finished files into this folder')
    a = ap.parse_args()
    if a.sdk: a.sdk = Path(a.sdk).resolve()
    names = a.names or list(PLUGINS)
    if any(n not in PLUGINS for n in names):
        ap.error('unknown plugin. There are: ' + ', '.join(PLUGINS))
    rustc = compiler(a.rustc)
    with tempfile.TemporaryDirectory(prefix='legendary-') as tmp:
        if a.test:
            for n in [n for n in names if n in NO_TESTS]:
                print('%s has no offline tests' % n)
            bad = [n for n in names if n not in NO_TESTS and test(n, rustc, Path(tmp), a.playable, a.sdk)]
            sys.exit('Failed: ' + ', '.join(bad) if bad else 0)
        if not WINDOWS and not a.sdk:
            ap.error('--sdk DIR is needed on this system')
        out = HERE / 'out'
        out.mkdir(exist_ok=True)
        want = json.loads((HERE / 'expected.json').read_text())
        for n in names:
            f = build(n, rustc, Path(a.sdk) if a.sdk else None, Path(tmp), out)
            digest = hashlib.sha256(f.read_bytes()).hexdigest()
            print('%-10s %-28s %8d bytes  %s  %s' % (n, f.name, f.stat().st_size, digest[:12], 'as in the playable build' if want.get(f.name) == digest else 'differs from the playable build'), flush=True)
            if a.into:
                shutil.copyfile(f, a.into / f.name)


if __name__ == '__main__':
    main()
