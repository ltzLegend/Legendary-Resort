#!/usr/bin/env python3
"""LEGENDARY RESORT on Linux, for Vodka Continued.

Builds the resort from your own copy of the game (version 1.0.2.1) and puts it into the "mods" folder of Vodka Continued. After that you start the game
with its launcher as always.

    ./play-legendary.sh            sets everything up, or brings it up to date, and switches the resort on
    ./play-legendary.sh off        your own "mods" folder back
    ./play-legendary.sh on         the resort again
    ./play-legendary.sh report     writes legendary-report.txt, the file to send when something is wrong

Your game folder is only read. Your saves are not touched by this program: the game itself uses them, so keep a copy.
"""
import contextlib
import hashlib
import importlib.util
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent               # resort/linux
RESORT = HERE.parent
TOP = RESORT.parent
APP = TOP / 'base' / 'App'
LOCAL = RESORT / 'Local'
BASE_LOCAL = TOP / 'base' / 'Local'
CHOSEN = LOCAL / 'linux.json'
LOG = TOP / 'legendary-linux-log.txt'
TOOL = HERE / 'vicerpf'
BEFORE, ASIDE = 'mods-before-legendary', 'mods-legendary'
EXES = ('vodka-continued.exe', 'vodka.exe')
GB = 1000 ** 3


class Stop(Exception):
    """Something to tell the player."""


def say(*a):
    line = ' '.join(str(x) for x in a)
    print(line, flush=True)
    with contextlib.suppress(OSError), open(LOG, 'a', encoding='utf-8') as f:
        f.write(time.strftime('%H:%M:%S ') + line + '\n')


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    sys.modules[name] = m
    spec.loader.exec_module(m)
    return m


def read_chosen():
    try:
        return json.loads(CHOSEN.read_text(encoding='utf-8'))
    except (OSError, ValueError):
        return {}


def choose(**new):
    LOCAL.mkdir(parents=True, exist_ok=True)
    CHOSEN.write_text(json.dumps({**read_chosen(), **new}, indent=1), encoding='utf-8')


def ask_folder(what, holds, known, guesses=()):
    """A folder that holds one of the named files: the one from last time, or typed in (or dragged into the window)."""
    good = lambda p: p.is_dir() and any((p / h).is_file() for h in holds)
    if known and good(Path(known)):
        return Path(known)
    found = []
    for g in guesses:
        if good(g) and g.resolve() not in found:
            found.append(g.resolve())
    for _ in range(6):
        say('\n' + what)
        for i, p in enumerate(found, 1):
            say('  %d   %s' % (i, p))
        answer = input('Path%s (Enter cancels): ' % (' or number' if found else '')).strip().strip('\'"')
        if not answer:
            raise Stop('Nothing was changed.')
        p = found[int(answer) - 1] if answer.isdigit() and 1 <= int(answer) <= len(found) else Path(answer.removeprefix('file://').replace('\\ ', ' ')).expanduser()
        if p.is_file():
            p = p.parent
        if good(p):
            return p.resolve()
        say('  There is no %s in %s' % (' or '.join(holds), p))
    raise Stop('Nothing was changed.')


def running():
    """The game is open: files in use must not change."""
    for d in Path('/proc').iterdir() if Path('/proc').is_dir() else []:
        if d.name.isdigit():
            with contextlib.suppress(OSError):
                line = (d / 'cmdline').read_bytes().replace(b'\0', b' ').lower()
                if b'game_scarlett_master.exe' in line and b'legendary_linux' not in line:
                    return True
    return False


def as_windows(p):
    """The path as programs in Wine and Proton see it."""
    return 'Z:' + str(p).replace('/', '\\')


# ---- the base build ("41Q Drive"): 120 map files and five picture stores (until 30 Dec 2026 also a changed copy of the level archive)

def base_engine():
    """The base build's own engine, with the four things in it that only exist on Windows done the Linux way."""
    e = module('legendary_engine', APP / 'engine.py')
    e.HOME, e.ROOT, e.PLAY, e.MOD = APP, BASE_LOCAL, BASE_LOCAL / 'Play', BASE_LOCAL / 'Play' / 'mods'

    def clean(path):
        path.lstat()
        return path

    e.clean = clean
    return e


def own_tool():
    if not TOOL.is_file():
        raise Stop('resort/linux/vicerpf is missing. Take the whole download again.')
    TOOL.chmod(TOOL.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    try:
        q = subprocess.run([str(TOOL), '--version'], capture_output=True, timeout=60)
    except OSError as x:
        raise Stop('The archive tool does not start on this Linux (%s).' % x)
    if q.returncode:
        raise Stop('The archive tool does not start on this Linux: ' + q.stderr.decode(errors='replace').strip()[:300])
    return TOOL


def find_file(folder, name):
    """A file whatever way its letters are written: Linux is strict about that, the game's copy may not be."""
    p = folder
    for part in name.split('/'):
        q = p / part
        if not q.exists():
            q = next((c for c in p.iterdir() if c.name.lower() == part.lower()), None) if p.is_dir() else None
            if q is None:
                return folder / name
        p = q
    return p


def make_base(game):
    """Everything of the base build that is not there yet. Each step is kept as soon as it is whole, so a stop costs only the step it happened in."""
    e = base_engine()
    info = e.load()
    if (BASE_LOCAL / 'source.json').is_file() and (BASE_LOCAL / 'done.txt').is_file():
        return info
    tool = own_tool()
    say('\nSTEP 1 of 3. The base from your own game files. This happens only once.')
    exe = game / 'game_scarlett_master.exe'
    say('  Checking your game version...')
    if e.sha(exe) != info['base']:
        raise Stop('Your game_scarlett_master.exe is not version 1.0.2.1 (or it was changed). The resort is made for exactly that version.')
    levels = find_file(game, 'levels.rpf')
    if not levels.is_file() or levels.stat().st_size != info['world_size']:
        raise Stop('levels.rpf in your game folder has another size than in version 1.0.2.1.')
    BASE_LOCAL.mkdir(parents=True, exist_ok=True)
    root = BASE_LOCAL / 'Play'
    # Since 30 December 2026 no changed copy of the level archive is made (76 GB, and most of the waiting): the mod loader lays four
    # small blocks over the game's own archive while the game reads it (see lay_blocks in resort/play.py).
    need = 22 * GB
    free = shutil.disk_usage(str(BASE_LOCAL)).free
    if free < need:
        raise Stop('About %d GB have to be free on the drive of this folder, %.0f GB are.' % (need / GB, free / GB))
    child = e.child
    e.child = lambda r, name: find_file(r, name) if r == game else child(r, name)
    for name, fp in info['payload'].items():
        out = BASE_LOCAL / name
        if not (out.is_file() and e.sha(out) == fp):
            out.unlink(missing_ok=True)
            e.clone(APP / 'package' / name, out, fp)
    for dest, (name, fp) in info['sdk'].items():
        out = root / dest
        if not (out.is_file() and e.sha(out) == fp):
            out.unlink(missing_ok=True)
            e.clone(APP / 'sdk' / name, out, fp)
    stream = root / e.WORLD / 'stream'
    todo = [r for r in info['maps'] if not ((stream / Path(r[0]).name).is_file() and e.sha(stream / Path(r[0]).name) == r[3])]
    for r in todo:
        (stream / Path(r[0]).name).unlink(missing_ok=True)
    if todo:
        say('  %d map files...' % len(todo))
        e.stream(game, tool, todo, root)
    stores = {rel: v for rel, v in info['textures'].items() if not ((root / e.WORLD / 'g' / rel).is_file() and (root / e.WORLD / 'g' / rel).stat().st_size == v[2])}
    for rel in stores:
        (root / e.WORLD / 'g' / rel).unlink(missing_ok=True)
    if stores:
        say('  %d picture stores...' % len(stores))
        e.textures(game, stores, root)
    (root / 'vodka.exe').write_bytes(b'the program itself is in the folder of Vodka Continued\n')      # what looks for a play folder looks for this name
    (BASE_LOCAL / 'source.json').write_text(json.dumps({'game': str(game)}), encoding='utf-8')
    (BASE_LOCAL / 'done.txt').write_text('base build complete\n', encoding='utf-8')
    say('  The base is ready.')
    return info


def big_archive(e, tool, game, info, root):
    """The water and the parked cars live in small files inside the level archive. The tool writes a copy of the archive with those two changed."""
    target = root / 'mods' / 'rpf'
    env = {k: v for k, v in os.environ.items() if not k.startswith(('LARP_', 'VICTORY_', 'VICERPF_', 'VICEHOOK_'))}
    env.update(VICERPF_MODS_SIGNATURE='on', VICTORY_HOME=str(root))
    with tempfile.TemporaryDirectory(dir=str(BASE_LOCAL), prefix='site-') as tmp:
        source = Path(tmp)
        for key, (before, n, after, delta) in info['site'].items():
            q = subprocess.run([str(tool), 'cat', str(find_file(game, 'levels.rpf')) + key[len('levels.rpf'):]], cwd=str(root), env=env, capture_output=True, timeout=600)
            if q.returncode or len(q.stdout) != n or e.hashbytes(q.stdout) != before:
                raise Stop('%s in your level archive is not the one of version 1.0.2.1. %s' % (Path(key).name, q.stderr.decode(errors='replace').strip()[:300]))
            new = e.xor(q.stdout, e.change(Path(key).name, delta, n))
            if e.hashbytes(new) != after:
                raise Stop('%s did not come out right. Please report this.' % Path(key).name)
            e.put(source / key, new)
        t0 = time.time()
        with open(BASE_LOCAL / 'archive-log.txt', 'wb') as out:
            p = subprocess.Popen([str(tool), 'mod', 'pack', str(game), str(source), '--out', str(target)], cwd=str(root), env=env, stdout=out, stderr=subprocess.STDOUT)
            try:
                while p.poll() is None:
                    try:
                        p.wait(20)
                    except subprocess.TimeoutExpired:
                        made = (target / 'levels.rpf').stat().st_size if (target / 'levels.rpf').is_file() else 0
                        say('    %.0f of %.0f GB, %d minutes' % (made / GB, info['world_size'] / GB, (time.time() - t0) / 60))
            finally:
                if p.poll() is None:
                    p.terminate()
                    p.wait()
        if p.returncode:
            raise Stop('The level archive could not be written:\n' + (BASE_LOCAL / 'archive-log.txt').read_text(errors='replace')[-600:])
    say('  Checking the copy...')
    path, paper = target / 'levels.rpf', target / 'vicerpf-signed.txt'
    if not path.is_file() or not paper.is_file() or not paper.read_text(errors='replace').startswith('levels.rpf'):
        raise Stop('The tool did not finish the level archive. Please send legendary-report.txt.')
    if path.stat().st_size != info['world_size'] or e.sha(path) != info['site_sha']:
        raise Stop('The copy of the level archive is not the one it should be. Please send legendary-report.txt.')


# ---- the resort on top of it, straight into the "mods" folder of Vodka Continued

def link_or_copy(s, d):
    d.parent.mkdir(parents=True, exist_ok=True)
    d.unlink(missing_ok=True)
    try:
        os.link(s, d)
        return True
    except OSError:
        shutil.copy2(s, d)              # with its time: the mod loader goes by it
        return False


def lay_base(info, vodka):
    """The base build's mods folder into Vodka's: the very large files as hard links when both are on one drive."""
    src, there = BASE_LOCAL / 'Play' / 'mods', vodka / 'mods'
    big = sum(f.stat().st_size for f in src.rglob('*') if f.is_file() and f.relative_to(src).parts[0] != 'rpf' and f.stat().st_size >= 16 << 20 and not (there / f.relative_to(src)).is_file())
    same = src.stat().st_dev == vodka.stat().st_dev
    if big and not same and shutil.disk_usage(str(vodka)).free < big + 8 * GB:
        raise Stop('This folder and Vodka Continued are on different drives, so the resort has to be copied over (%.0f GB) and there is not enough room.\nPut this folder on the drive of Vodka Continued: then nothing is needed twice.' % (big / GB))
    if big:
        say('  %s the base into %s...' % ('Linking' if same else 'Copying', there))
    for f in sorted(p for p in src.rglob('*') if p.is_file()):
        if f.relative_to(src).parts[0] == 'rpf':
            continue                                    # the level archive's copy of an earlier version: not used any more
        d = there / f.relative_to(src)
        if f.stat().st_size >= 16 << 20:
            if not d.is_file():
                link_or_copy(f, d)
        elif not d.exists():
            d.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(f, d)


def lay_resort(vodka, game):
    p = module('legendary_play', RESORT / 'play.py')
    p.BASE, p.LOCAL, p.MADE, p.WHERE = RESORT, LOCAL, LOCAL / 'made', LOCAL / 'where.json'
    p.TOOL = own_tool
    p.vodka_running = running
    p.say = say
    src, play = BASE_LOCAL / 'Play', vodka
    options = ([] if p.christmas(sys.argv[1:]) else ['noxmas']) + ([] if p.new_year(sys.argv[1:]) else ['nonye'])
    # the lists of light definitions and the like go by what the two folders hold: the same order as the Windows start has
    n = p.assemble(src, game)
    say('  Map files made from your own game: %d' % n)
    fixed = p.lay_fix(RESORT, play, options) + p.lay_added(RESORT, src, play, options)
    say('  Map files of the resort: %d' % len(fixed))
    say('\nSTEP 3 of 3. Our pictures go into the game\'s picture stores. They are copied, not converted: about a minute.')
    say('  Pictures: ' + p.ensure_finishes(LOCAL, play, game, src))
    say('  Area files: %d' % len(p.lay_areas(RESORT, src, play)))
    say('  Light moods: %d' % len(p.lay_common(RESORT, src, play)))
    say('  New models: %d' % len(p.lay_new(RESORT, src, play, False, options)))
    blocks = p.lay_blocks(RESORT, play, find_file(game, 'levels.rpf').parent, LOCAL, src)
    say('  Water and parking: %d changed blocks over the game\'s own level archive' % len(blocks))
    plugins = p.lay_plugins(RESORT, src, play)
    say('  Plugins: %d' % len(plugins))
    say('  Sounds: %d' % p.lay_sounds(RESORT, play))
    songs = APP / 'package' / 'tools' / 'Sound' / 'Tracks'
    text = play / 'mods' / 'LegendarySound76.txt'
    if text.is_file():
        import re
        old = text.read_text(encoding='utf-8')
        new = re.sub(r'(?m)^tracks .*$', lambda m: 'tracks ' + as_windows(songs), old)
        if new != old:
            text.write_text(new, encoding='utf-8', newline='\n')
        say('  Songs: %d' % len(list(songs.glob('*.wav'))))
    if not p.stores_applied(RESORT, play):
        raise Stop('The pictures are not in yet: see resort/texture-check/log-tools.txt. Everything else is. Start this again to try once more.')


def switch(vodka, on):
    """The resort's mods folder and the player's own change places. Nothing is deleted."""
    mods, before, aside = vodka / 'mods', vodka / BEFORE, vodka / ASIDE
    ours = lambda d: (d / 'legendary.txt').is_file()
    if on:
        if mods.exists() and ours(mods):
            return
        if mods.exists():
            if before.exists():
                raise Stop('%s is there already. Move one of the two folders away first.' % before)
            mods.rename(before)
        if aside.exists():
            aside.rename(mods)
        mods.mkdir(exist_ok=True)
        (mods / 'legendary.txt').write_text('The Legendary Resort. "./play-legendary.sh off" brings the mods folder from before back (%s).\n' % BEFORE, encoding='utf-8')
    else:
        if mods.exists() and ours(mods):
            mods.rename(aside)
        if before.exists():
            before.rename(mods)
        mods.mkdir(exist_ok=True)


def report(vodka=None, error=''):
    """What we need to know when it does not work. No saves, no private files; your user name is taken out of the paths."""
    home, lines = str(Path.home()), ['LEGENDARY RESORT, report from Linux, ' + time.strftime('%Y-%m-%d %H:%M')]
    with contextlib.suppress(OSError):
        lines += [l.strip() for l in open('/etc/os-release', encoding='utf-8') if l.startswith(('PRETTY_NAME', 'VERSION_ID'))]
    lines += ['python ' + sys.version.split()[0], 'kernel ' + os.uname().release]
    with contextlib.suppress(OSError, subprocess.SubprocessError):
        q = subprocess.run('lspci | grep -iE "vga|3d|display"', shell=True, capture_output=True, timeout=10)
        lines += [l.split(': ', 1)[-1] for l in q.stdout.decode(errors='replace').splitlines()]
    for f in Path('/sys/class/drm').glob('card*/device/mem_info_vram_total') if Path('/sys/class/drm').is_dir() else []:
        with contextlib.suppress(OSError, ValueError):
            lines.append('video memory %.0f GB' % (int(f.read_text()) / 2 ** 30))
    for p in (TOP, vodka):
        if p:
            with contextlib.suppress(OSError):
                lines.append('%s: %.0f GB free' % (p, shutil.disk_usage(str(p)).free / GB))
    if error:
        lines += ['', 'ERROR', error]
    logs = [LOG, BASE_LOCAL / 'archive-log.txt', RESORT / 'texture-check' / 'log-tools.txt']
    if vodka:
        logs += [vodka / 'mods' / n for n in ('ViceHook.log', 'vicerpf_mods.log', 'LegendaryLoading-places.txt', 'LegendaryLoading.log')]
        logs += sorted(vodka.glob('*.log'), key=lambda f: f.stat().st_mtime)[-2:]
    for f in logs:
        with contextlib.suppress(OSError):
            t = f.read_text(encoding='utf-8', errors='replace').splitlines()
            lines += ['', '==== %s (%d lines)' % (f.name, len(t))] + (t if len(t) < 700 else t[:250] + ['...'] + t[-450:])
    out = TOP / 'legendary-report.txt'
    out.write_text('\n'.join(lines).replace(home, '~').replace(Path.home().name, 'me') + '\n', encoding='utf-8')
    return out


@contextlib.contextmanager
def alone():
    import fcntl
    LOCAL.mkdir(parents=True, exist_ok=True)
    with open(LOCAL / 'linux.lock', 'a+b') as f:
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            raise Stop('This program is running already in another window.')
        yield


def main():
    if sys.version_info < (3, 11):
        raise Stop('Python 3.11 or newer is needed (this is %s).' % sys.version.split()[0])
    what = next((a.lower() for a in sys.argv[1:] if a.lower() in ('on', 'off', 'report', 'help', '--help', '-h')), '')
    if what in ('help', '--help', '-h'):
        print(__doc__)
        return
    say('LEGENDARY RESORT    /    LINUX    /    Vodka Continued')
    known = read_chosen()
    if what == 'report':
        say('Written: %s' % report(Path(known['vodka']) if known.get('vodka') else None))
        return
    for need in ('base/App/engine.py', 'base/App/manifest.json', 'resort/play.py'):
        if not (TOP / need).is_file():
            raise Stop('%s is missing. Take the whole download, not only a part of it.' % need)
    with alone():
        if running():
            raise Stop('The game is open. Close it first.')
        home = Path.home()
        vodka = ask_folder('The folder of VODKA CONTINUED (it holds vodka-continued.exe):', EXES, known.get('vodka'),
                           [q for d in (TOP.parent, home, home / 'Games', home / 'Downloads', home / 'Desktop') if d.is_dir() for q in [d / 'vodka', d / 'vodka-continued', *d.glob('vodka*'), *d.glob('vodka*/vodka*')]])
        choose(vodka=str(vodka))
        if what in ('on', 'off'):
            switch(vodka, what == 'on')
            say('The resort is %s.' % what)
            return
        game = ask_folder('Your GAME folder (it holds game_scarlett_master.exe):', ('game_scarlett_master.exe',), known.get('game'))
        choose(game=str(game))
        if vodka.is_relative_to(TOP) or game.is_relative_to(TOP) or TOP.is_relative_to(game):
            raise Stop('Keep this folder, the game and Vodka Continued beside each other, not inside one another.')
        info = make_base(game)
        say('\nSTEP 2 of 3. The resort.')
        switch(vodka, True)
        lay_base(info, vodka)
        lay_resort(vodka, game)
    say('\nREADY. The resort is in the mods folder of Vodka Continued.')
    say('  1. Start its launcher as always. Under Mods, native mods have to be ON. Leave other mods off for the first try.')
    say('  2. Use a save that is past the opening of the story (keep a copy of your saves).')
    say('  3. In the game: press F7 twice, and you stand in the lobby.')
    say('  4. No controller needed: E sits down, plays and spins, Backspace leaves, and the small lines in the corner show the other keys.')
    say('     Your own keys: %s (it is written at the first start)' % (vodka / 'mods' / 'LegendaryKeys.txt'))
    say('  If something is wrong: ./play-legendary.sh report   and send legendary-report.txt')
    say('  Your own mods back:    ./play-legendary.sh off')


if __name__ == '__main__':
    os.umask(0o022)
    sys.dont_write_bytecode = True
    try:
        main()
    except (Stop, KeyboardInterrupt) as x:
        say('\nStopped. %s' % (x or 'Nothing more was changed.'))
        with contextlib.suppress(Exception):
            if not isinstance(x, KeyboardInterrupt):
                say('A report for us: %s' % report(Path(read_chosen()['vodka']) if read_chosen().get('vodka') else None, str(x)))
        sys.exit(1)
    except Exception:
        t = traceback.format_exc()
        say('\nStopped by an error we did not expect:\n' + t)
        with contextlib.suppress(Exception):
            say('A report for us: %s' % report(Path(read_chosen()['vodka']) if read_chosen().get('vodka') else None, t))
        sys.exit(1)
