"""Legendary Resort: puts the playable build together on this PC and starts it. Opened by "Play Legendary Resort.cmd".

What it does
  1. First start only: sets up the base build ("base" beside this folder) from YOUR OWN copy of the game and VODKA. That needs
     about 30 GB of free space and some minutes. The game's level archive (76 GB) is not copied any more: the four small blocks
     of it that we change are laid over the game's own bytes while the game reads them ("blocks", see lay_blocks). A 41Q Drive
     build that is set up already can be used instead.
  2. Puts together the files that began as files of the game ("patches"): only our own bytes are in this folder, the rest is copied
     from your files and checked.
  3. Makes the play folder (Local\\Play): the very large files are hard links, everything of ours is laid over the copy. Later starts
     only replace what changed, so an update is: put the new files over the old folder and start.
  4. Starts VODKA with the game on a throw-away copy of a save you choose. Your game, your VODKA and your saves are only read.
  5. After the game closes, writes Summary.txt into Local\\Runs\\<run>. Send that file when something looks wrong.
"""
import concurrent.futures
import datetime
import hashlib
import importlib.util
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import zipfile
import zlib
import zlib
from pathlib import Path

BASE = Path(__file__).resolve().parent
LOCAL = BASE / 'Local'
MADE = LOCAL / 'made'                 # what the patches gave on this PC
WHERE = LOCAL / 'where.json'          # what was chosen on this PC: the base build, the save to copy, a warm shader cache
VERSION = '22 December 2026'
TITLE = '7952987A'
WORLD = Path('mods') / 'loose' / 'Legendary41Q'
BIG = 16 * 1024 * 1024          # files this large are hard links, smaller ones are copies
EXE = 'game_scarlett_master.exe'
STORE_MARK = 'claude-textures.json'   # beside the play copy's stores: which of our pictures they hold
STORE_MIN = 2 ** 28                   # a built store smaller than this is not a store of this build
STORE_SPARE = 2 ** 29                  # free space kept beyond what the picture tool needs: twice the size of the stores it writes
PLUGINS = ('LegendaryFloor41.asi', 'LegendaryLights41.asi', 'LegendaryRotor41.asi', 'vicerpf_mods.dll')     # builds this folder's "mods" may replace
BESIDE = {'LegendaryLights41.asi': 'LegendaryLights41.txt'}     # a plugin build of this folder may bring its settings along

class Stop(Exception):
    pass


def say(*a):
    print(*a, flush=True)


def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for block in iter(lambda: f.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


PLAYER_EXES = ('vodka-continued.exe', 'vodka.exe')          # Vodka Continued has gone on with VODKA under a name of its own


def program(folder):
    """The player program in a VODKA folder, whichever of the two it is."""
    return next((folder / n for n in PLAYER_EXES if (folder / n).is_file()), None)


def vodka_running():
    if os.name != 'nt':
        return False
    exe = Path(os.environ.get('SystemRoot', r'C:\Windows')) / 'System32' / 'tasklist.exe'
    for name in PLAYER_EXES:
        try:
            out = subprocess.run([str(exe), '/FI', 'IMAGENAME eq ' + name, '/FO', 'CSV', '/NH'],
                                 capture_output=True, timeout=20, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
        except (OSError, subprocess.TimeoutExpired):
            raise Stop('Could not check whether VODKA is open. Close VODKA and try again.')
        if ('"%s"' % name).encode() in out.stdout.lower():
            return True
    return False


def system_tool(*parts):
    return str(Path(os.environ.get('SystemRoot', r'C:\Windows')).joinpath('System32', *parts))


def copy_pids(play):
    """Process ids of the game started from THIS copy's play folder (never the normal VODKA)."""
    if os.name != 'nt':
        return []
    script = ("Get-CimInstance Win32_Process -Filter 'Name=''vodka.exe''' | "
              "ForEach-Object { '{0}|{1}' -f $_.ProcessId, $_.ExecutablePath }")
    try:
        out = subprocess.run([system_tool('WindowsPowerShell', 'v1.0', 'powershell.exe'), '-NoProfile', '-NonInteractive',
                              '-Command', script], capture_output=True, text=True, timeout=40,
                             creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    except (OSError, subprocess.SubprocessError):
        return []
    want = os.path.normcase(str(play / 'vodka.exe'))
    pids = []
    for line in out.stdout.splitlines():
        pid, _, path = line.partition('|')
        if pid.strip().isdigit() and os.path.normcase(path.strip()) == want:
            pids.append(int(pid.strip()))
    return pids


def close_asked(local):
    """Local\\close-request.txt, written in the last five minutes and starting with "close"."""
    f = local / 'close-request.txt'
    try:
        return (f.is_file() and 0 <= time.time() - f.stat().st_mtime < 300
                and f.read_text(encoding='utf-8', errors='replace').strip().lower().startswith('close'))
    except OSError:
        return False


def close_hard(local):
    """The request says "close hard": a test copy that does not hear the closing may be ended."""
    try:
        return 'hard' in (local / 'close-request.txt').read_text(encoding='utf-8', errors='replace').lower().split()
    except OSError:
        return False


def ask_to_close(pid, hard=False):
    """Ask the game window to close, as Alt+F4 does. Ended by force only for an unattended test, never a normal VODKA."""
    try:
        subprocess.run([system_tool('taskkill.exe'), '/PID', str(pid)] + (['/F'] if hard else []), capture_output=True, timeout=30,
                       creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    except (OSError, subprocess.SubprocessError):
        pass


def close_copy(local, play):
    """Close a running test copy when there is a fresh close request. True when it is gone."""
    pids = copy_pids(play)
    hard = close_hard(local)
    for pid in pids:
        ask_to_close(pid)
    for n in range(40):
        left = copy_pids(play)
        if not left:
            break
        if hard and n == 6:
            for pid in left:
                ask_to_close(pid, True)
        time.sleep(1.5)
    gone = not copy_pids(play)
    try:
        (local / 'close-request.txt').write_text('done %s (%s)\n' % (datetime.datetime.now().isoformat(timespec='seconds'),
                                                 'closed' if gone and pids else 'nothing to close' if gone else 'still open'),
                                                 encoding='utf-8')
    except OSError:
        pass
    return gone


def read_json(path):
    with open(path, 'r', encoding='utf-8') as f:
        return json.load(f)


def chosen():
    try:
        return read_json(WHERE)
    except (OSError, ValueError):
        return {}


def choose(**new):
    """Remembers a choice for this PC."""
    WHERE.parent.mkdir(exist_ok=True)
    part = WHERE.with_suffix('.part')
    part.write_text(json.dumps({**chosen(), **new}, indent=1), encoding='utf-8')
    os.replace(part, WHERE)


def base_module(base):
    """The base build's own launcher with its folders set, as its main() does it."""
    spec = importlib.util.spec_from_file_location('legendary_base', base / 'launch.py')
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    kit = m.module('engine', m.ENGINE)
    kit.HOME, kit.ROOT = m.APP, m.BASE / 'Local'
    kit.PLAY = kit.ROOT / 'Play'
    kit.MOD = kit.PLAY / 'mods'
    return m, kit


def is_base(folder):
    return (folder / 'Local' / 'Play' / 'vodka.exe').is_file() and (folder / 'Local' / 'source.json').is_file()


def player_for_setup(src, files):
    """The setup of the base build knows the files of VODKA 0.8.1 by their sums, and that version cannot be had any more. Any newer one, Vodka Continued
    above all, is taken as it is: its files go into a folder of their own under the names the setup looks for, and the setup checks their own sums."""
    exe = program(src)
    if exe is None:
        raise Stop('There is no VODKA in that folder. It has to be the one with vodka-continued.exe (or vodka.exe) in it.')
    if exe.name == 'vodka.exe' and sha(exe) == files['runtime'].get('vodka.exe'):
        return src
    missing = [n for n in ('SDL3.dll', 'D3D12/D3D12Core.dll', 'shader-replace') if not (src / n).exists()]
    if missing:
        raise Stop('That VODKA is not complete yet (%s). Start its launcher once, let it fetch its runtimes, play the normal game for a moment, '
                   'close it and start this again.' % ', '.join(missing))
    view = BASE / 'Local' / 'vodka-setup'
    shutil.rmtree(view, ignore_errors=True)
    say('Taking the files of your VODKA (%s)...' % exe.name)
    take_program(src, view)
    files['runtime'] = {f.relative_to(view).as_posix(): sha(f) for f in sorted(view.rglob('*')) if f.is_file()}
    return view


def find_base():
    """The base build that is set up on this PC. Sets it up when there is none."""
    known = chosen().get('base')
    if known and is_base(Path(known)):
        return Path(known)
    own = BASE.parent / 'base'
    if is_base(own):
        return own
    if not (own / 'launch.py').is_file():
        raise Stop('The folder "base" is missing beside "resort". Take the whole download, not only a part of it.')
    m, kit = base_module(own)
    say('FIRST START. The base build is not set up on this PC yet.')
    say('  1   Set it up here from my own game (version 1.0.2.1) and Vodka Continued. About 30 GB free on this drive, some minutes.')
    say('  2   I have the 41Q Drive build (the ZIP of 20 December) set up on this drive already: use that one')
    answer = input('1 or 2 (Enter cancels)  ').strip()
    if answer == '2':
        folder = m.module('folder_picker', m.PICKER).pick('Choose the folder of the 41Q Drive build (it holds "App" and "Local")')
        if not is_base(folder):
            raise Stop('That folder is not a 41Q Drive build that has been set up.')
        choose(base=str(folder))
        return folder
    if answer != '1':
        raise Stop('Nothing was changed.')
    if shutil.disk_usage(str(own)).free < 26 * 1024 ** 3:
        raise Stop('Not enough free space on this drive: about 30 GB are needed (%.0f GB are free).' % (shutil.disk_usage(str(own)).free / 1e9))
    if own.joinpath('Local').exists():
        raise Stop('"base\\Local" is there but not complete. Delete that folder and start again.')
    try:
        with kit.exclusive():
            files, picker = kit.load(), m.module('folder_picker', m.PICKER)
            src = Path(picker.pick('Choose the folder of Vodka Continued (it holds vodka-continued.exe)'))
            m.prepare(kit, files, vodka=player_for_setup(src, files))
        note = BASE / 'Local' / 'vodka.txt'               # from now on an update of it comes along by itself
        if program(src).name != 'vodka.exe' and not note.is_file():
            note.parent.mkdir(parents=True, exist_ok=True)
            note.write_text('%s\n' % src, encoding='utf-8')
    except RuntimeError as e:
        raise Stop(str(e))
    finally:
        shutil.rmtree(BASE / 'Local' / 'vodka-setup', ignore_errors=True)
    return own


def patched(old, patch):
    """Our version of a file from the player's own one ("patchlib.py" in the source tells how the patches are made)."""
    if patch[:8] != b'LGPATCH1':
        raise Stop('A patch is damaged. Take the whole download again.')
    d = zlib.decompress(patch[8:])
    count, p, out = int.from_bytes(d[16:20], 'little'), 20, bytearray()
    word = lambda at: int.from_bytes(d[at:at + 4], 'little')
    for _ in range(count):
        kind = d[p]
        if kind == 0:
            n = word(p + 1)
            out += d[p + 5:p + 5 + n]
            p += 5 + n
        elif kind == 1:
            at, n = word(p + 1), word(p + 5)
            out += old[at:at + n]
            p += 9
        else:
            out += d[p + 1:p + 2] * word(p + 2)
            p += 6
    return bytes(out)


def assemble(src, game):
    """The files of "patches", made from the base build's and the game's own files into Local\\made. Returns how many are there."""
    folder = BASE / 'patches'
    if not (folder / 'patches.json').is_file():
        return 0
    rows, tool = read_json(folder / 'patches.json')['patches'], TOOL()
    keep = {row['file'] for row in rows}
    for f in [f for f in MADE.rglob('*') if f.is_file()] if MADE.is_dir() else []:      # of an earlier version, not wanted any more
        if f.relative_to(MADE).as_posix() not in keep:
            f.unlink()
    todo = [r for r in rows if not ((MADE / r['file']).is_file() and (MADE / r['file']).stat().st_size == r['size'] and sha(MADE / r['file']) == r['sha256'])]
    if todo:
        say('Putting %d map files together from your own files...' % len(todo))
    for r in todo:
        name, patch = r['file'].rsplit('/', 1)[-1], (folder / r['patch']).read_bytes()
        if hashlib.sha256(patch).hexdigest() != r['patch_sha256']:
            raise Stop('%s is damaged. Take the whole download again. (With git: the folder needs its .gitattributes file.)' % r['patch'])
        if r['from'] == 'base':
            old = (src / WORLD / 'stream' / name).read_bytes()
        else:
            archive, inner, loose = r['from']
            q = subprocess.run([str(tool), 'cat'] + (['--loose'] if loose else []) + ['--exe', str(game / EXE), '%s/%s' % (game / archive, inner)],
                               capture_output=True, timeout=300, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
            old = q.stdout
        if hashlib.sha256(old).hexdigest() != r['from_sha256']:
            raise Stop('%s cannot be made: your %s is another version than ours (1.0.2.1 and 41Q Drive are needed).' % (name, 'base build' if r['from'] == 'base' else 'game'))
        new = patched(old, patch)
        if hashlib.sha256(new).hexdigest() != r['sha256']:
            raise Stop('%s did not come out right. Please report this.' % name)
        (MADE / r['file']).parent.mkdir(parents=True, exist_ok=True)
        part = (MADE / r['file']).with_name(name + '.part')
        part.write_bytes(new)
        os.replace(part, MADE / r['file'])
    return len(rows)


def part_files(name):
    """The files of one part of this folder ("stream", "entrance", "new", "areas", "common"): our own ones and those made from the patches."""
    found = {}
    for root in (MADE / name, BASE / name):
        for f in sorted(root.rglob('*')) if root.is_dir() else []:
            if f.is_file():
                found[f.relative_to(root).as_posix()] = f
    return found


def TOOL():
    """The archive tool that comes with the base build."""
    base = Path(chosen().get('base') or BASE.parent / 'base')
    return base / 'App' / 'sdk' / 'vicerpf' / 'vicerpf.exe'


def save_summary(data):
    """Describe the files on disk without reading story contents or guessing mission progress."""
    try:
        files = save_files(data)
        if not files:
            return ''
        slots = {}
        for f in files:
            for part in f.relative_to(data / TITLE / 'saves').parts:
                if re.fullmatch(r'SARC\d{4}(?:~.*)?', part, re.I) and f.name.lower() not in ('manifest', 'blobs') and f.stat().st_size > 0:
                    slots[part[:8].upper()] = max(slots.get(part[:8].upper(), 0), f.stat().st_mtime)
        if not slots:
            return ''
        date = datetime.datetime.fromtimestamp(max(slots.values())).strftime('%Y-%m-%d')
        return '%s | %d slot%s' % (date, len(slots), 's' if len(slots)!=1 else '')
    except (OSError, ValueError, OverflowError):
        return ''


def choose_save(base, game):
    """The progress to copy for each run. Asked once; use Change save.cmd (or start with --progress) to be asked again."""
    known = chosen()
    if 'save' in known and '--progress' not in sys.argv:
        if known['save'] is None or save_summary(Path(known['save'])):
            return Path(known['save']) if known['save'] else None
    say('\nChoose the progress to COPY for each run. The save itself stays as it is. It has to be past the opening of the story.')
    found, app = [], os.environ.get('LOCALAPPDATA')
    places = [game.parent / 'data', base.parent / 'data', BASE.parent.parent / 'data'] + ([Path(app) / 'vodka' / 'data', Path(app) / 'larp' / 'data'] if app else [])
    try:
        loader = Path((LOCAL / 'vodka.txt').read_text(encoding='utf-8-sig').splitlines()[0].strip().strip('"'))
        if loader.is_absolute():
            places.insert(0, loader / 'data')
    except (OSError, IndexError, UnicodeError, ValueError):
        pass
    if known.get('save'):
        places.insert(0, Path(known['save']))
    for p in places:
        try:
            if not (p / TITLE / 'saves').is_dir() or p.resolve() in found:
                continue
            p = p.resolve()
            summary = save_summary(p)
        except (OSError, ValueError, RuntimeError):
            continue
        if not summary:
            continue
        found.append(p)
        say('  %d   %s' % (len(found), p))
        say('  Save option %d: %s' % (len(found), summary))
    say('  S   Select another folder\n  N   Start without any progress')
    answer = input('Number, S or N (Enter cancels)  ').strip().lower()
    if answer == 's':
        m, _ = base_module(base)
        folder = m.module('folder_picker', m.PICKER).pick('Choose your VODKA data folder, title folder or saves folder')
        folder = folder.parent if folder.name.lower() == 'saves' else folder
        folder = folder.parent if folder.name.upper() == TITLE else folder
        if not save_summary(folder):
            raise Stop('No story save was found. Select your usual data folder with progress past the opening.')
    elif answer == 'n':
        folder = None
    elif answer.isdigit() and 1 <= int(answer) <= len(found):
        folder = found[int(answer) - 1]
    else:
        raise Stop('No progress chosen. Nothing was started.')
    choose(save=str(folder) if folder else None)
    return folder


def warm_cache(base, game, save, cache):
    """Once: offers to copy shaders this PC's own VODKA has prepared already (the first start is much shorter with them)."""
    if chosen().get('cache_asked') or (cache.is_dir() and any(cache.iterdir())):
        return
    m, _ = base_module(base)
    try:
        helper = m.module('cache_local', 'a9640867172afd31c2b7b41a6083e3a1fc0b9ed3edc986abb7c3621d07f8474d')
        helper.optional(BASE, game, save, m.module('folder_picker', m.PICKER).pick)
    except (OSError, RuntimeError) as e:
        say('No shaders were copied (%s).' % e)
    choose(cache_asked=True)


def source_paths(base):
    """The base build's play folder and the game folder it was set up with."""
    src = base / 'Local' / 'Play'
    if not (src / 'vodka.exe').is_file():
        raise Stop('The base build is not set up at\n  %s' % base)
    game = Path(read_json(base / 'Local' / 'source.json')['game'])
    if not (game / EXE).is_file():
        raise Stop('The game folder of the base build was not found:\n  %s' % game)
    return src, game


def build_play(src, play):
    """A copy of the play folder: hard links for the very large files, copies for the rest."""
    part = play.with_name(play.name + '.part')
    if part.exists():
        shutil.rmtree(part)
    say('First start: making the test copy (large files are links, this takes about a minute)...')
    linked = copied = 0
    link_bytes = copy_bytes = 0
    for folder, dirs, names in os.walk(src):
        rel = Path(folder).relative_to(src)
        if rel == Path('mods'):
            dirs[:] = [d for d in dirs if d.lower() != 'rpf']     # the level archive of a base build set up before 30 Dec 2026: see lay_blocks
        (part / rel).mkdir(parents=True, exist_ok=True)
        for name in names:
            if name.lower().endswith('.log') or name.lower() == 'bindings.ini':
                continue                      # left by earlier sessions of the other build
            s, d = Path(folder) / name, part / rel / name
            size = s.stat().st_size
            if size >= BIG:
                try:
                    os.link(s, d)
                except OSError as e:
                    shutil.rmtree(part, ignore_errors=True)
                    raise Stop('Could not link %s (%s).\nThis folder has to be on the same drive as the base build.' % (name, e))
                linked += 1
                link_bytes += size
            else:
                shutil.copy2(s, d)
                copied += 1
                copy_bytes += size
    for must in ('vodka.exe', 'mods/vicerpf_mods.dll', 'mods/ViceHook.dll'):
        if not (part / must).is_file():
            shutil.rmtree(part, ignore_errors=True)
            raise Stop('The base build is missing %s.' % must)
    stores = list((part / WORLD / 'g' / 'data' / 'ttdb' / 'maps').glob('*.ttpf'))
    if len(stores) != 5 or len(list((part / WORLD / 'stream').iterdir())) != 120:
        shutil.rmtree(part, ignore_errors=True)
        raise Stop('The base build does not hold its 120 map files and 5 material stores.')
    if play.exists():                 # an unfinished copy from an earlier start
        shutil.rmtree(play)
    part.rename(play)
    say('  %d large files linked (%.1f GB, no extra space), %d files copied (%.0f MB).'
        % (linked, link_bytes / 1e9, copied, copy_bytes / 1e6))


def texstore():
    """texstore.py beside this file: the game's texture stores, read and written without any other program."""
    m = sys.modules.get('legendary_texstore')
    if m is None:
        spec = importlib.util.spec_from_file_location('legendary_texstore', Path(__file__).resolve().with_name('texstore.py'))
        m = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(m)
        sys.modules['legendary_texstore'] = m
    return m


def our_pictures(base):
    """Every picture of ours, {store: {key: file}}: ready-made for the store (".tex"), or a PNG where there is no ready-made one."""
    found = {}
    folder = base / 'finishes'
    for f in sorted(folder.glob('ttdb_maps_*_7.ttpf/*')) if folder.is_dir() else []:
        if f.suffix.lower() in ('.png', '.tex'):            # sorted: a ".tex" comes after the PNG of its name and takes its place
            found.setdefault(f.parent.name, {})[f.stem.lower()] = f
    return found


def picture_sum(f):
    """What the mark file remembers of a picture: the checksum of its PNG. A ready-made one has it written in its first lines."""
    return texstore().Tex(f).png if f.suffix.lower() == '.tex' else sha(f)


def stores_marked(play):
    """Some of our pictures are in this copy's stores already."""
    return (play / WORLD / 'g' / 'data' / 'ttdb' / 'maps' / STORE_MARK).is_file()


def stores_applied(base, play):
    """True when every picture in this folder's "finishes" is in the play copy's stores (the mark file says so)."""
    pics = our_pictures(base)
    if not pics:
        return False
    try:
        mark = json.loads((play / WORLD / 'g' / 'data' / 'ttdb' / 'maps' / STORE_MARK).read_text(encoding='utf-8'))
    except (OSError, ValueError):
        return False
    return all(mark.get(name, {}).get(key) == picture_sum(f) for name, own in pics.items() for key, f in own.items())


# Files of the game's own archives that this copy brings along loose. The base build has no file of this name:
#   am_parasols.ztyp    the parasols' definitions, which the game always knows, with those of our new models added
#   am_lights_int_wall.ztyp    those of its wall lamps, with our own lamps added: a light can only be written into a definition of that shape
ADDED = ('am_parasols.ztyp', 'am_lights_int_wall.ztyp')
# Files of the game itself, changed: the neighbour building without the part that stood inside the hotel wing, and the lists of far lamps without those of
# the old arena. The two "fakeint" are the rooms painted behind that building's windows; they stood
# in the steakhouse.
FROM_GAME = ('nm_38_encview.zdr', 'nm_38_encview_details.zdr', 'nm1_metadata_distlodlights_small.zmap', 'nm1_metadata_distlodlights_medium.zmap',
             'nm1_metadata_distlodlights_large.zmap', 'nm_38_encview_fakeint_01.zdr', 'nm_38_encview_fakeint_02.zdr',
             'vestnolapel_mr1_002_slim_c_full.zdd')     # the dealers' waistcoat, a centimetre further off the shirt (models/vest154)
ADDED += FROM_GAME


def in_pack(plugin):
    """Is this plugin in this folder's pack: a season that was taken out of it stays away, whatever the calendar says."""
    return (BASE / 'mods' / plugin).is_file()


def christmas(options=()):
    """The Christmas dressing is up from 1 December to 6 January by this PC's calendar, in a pack that has it (tools/season.py takes it out and
    puts it back). Option "noxmas" leaves it out, "xmas" puts it up at any time."""
    t = datetime.date.today()
    return in_pack('LegendaryHoliday90.asi') and 'noxmas' not in options and ('xmas' in options or t.month == 12 or (t.month == 1 and t.day <= 6))


def new_year(options=()):
    """New Year's Eve is on the pool deck from 24 December to 2 January by this PC's calendar, in a pack that has it. Option "nonye" leaves it out, "nye" puts it up at any time."""
    t = datetime.date.today()
    return in_pack('LegendaryMidnight93.asi') and 'nonye' not in options and ('nye' in options or (t.month == 12 and t.day >= 24) or (t.month == 1 and t.day <= 2))


def fix_folders(base, play, without=()):
    """Folders of fixed map and model files, the later ones on top. "entrance": the grand entrance from the drive (its
    collision and its openings belong together, so it is one folder; option "noentrance" leaves it out)."""
    return [MADE / 'stream', base / 'stream'] + ([] if 'noentrance' in without else [MADE / 'entrance', base / 'entrance']) + ([] if 'noxmas' in without else [MADE / 'xmas', base / 'xmas']) + ([] if 'nonye' in without else [MADE / 'nye', base / 'nye'])


def ensure_finishes(local, play, game, src):
    """The corrected surface maps ("finishes") in this copy's stores: put in once, and again when the pictures change.
    Only this copy's stores are replaced; the base build's files are read, never written."""
    pics = our_pictures(BASE)
    if not pics:
        return 'none in this folder'
    if stores_applied(BASE, play):
        return 'in this copy'
    raw = sum(f.suffix.lower() == '.png' for own in pics.values() for f in own.values())
    if stores_marked(play):
        say('Putting our new pictures into this copy...')
    elif raw:
        say('Putting our pictures into this copy: %d of them still have to be converted, about 20 seconds each. Leave the window open.' % raw)
    else:
        say('Putting our pictures into this copy, about a minute. Leave the window open.')
    out = BASE / 'texture-check'
    out.mkdir(exist_ok=True)
    with open(out / 'log-tools.txt', 'ab') as log:
        log.write(('\n==== %s (at a start)\n' % datetime.datetime.now().isoformat(timespec='seconds')).encode())
        ok = all(store_jobs(local, play, game, src, ['stores', step], log) for step in ('build', 'swap'))
    return 'put into this copy now' if ok and stores_applied(BASE, play) else 'NOT in this copy (see texture-check\\log-tools.txt)'


def lay_fix(base, play, without=()):
    """The fixed map and model files over the copied ones. Returns their names."""
    stream = play / WORLD / 'stream'
    names = []
    chosen = {}
    for fix in fix_folders(base, play, without):
        for f in sorted(fix.iterdir()) if fix.is_dir() else []:
            if f.is_file() and f.name.lower() not in ADDED and not NEW_NAME.fullmatch(f.name.lower()):
                chosen[f.name.lower()] = f
    for f in [chosen[k] for k in sorted(chosen)]:
        target = stream / f.name
        if not target.is_file():
            raise Stop('%s is not one of the build\'s 120 map files.' % f.name)
        with open(f, 'rb') as h:
            head = h.read(16)
        if head[:4] != b'RSC8' or f.stat().st_size != 16 + (int.from_bytes(head[8:12], 'little') & 0x7FFFFFF0) + (int.from_bytes(head[12:16], 'little') & 0xFFFFFFF0):
            raise Stop('%s is damaged (its header does not match its length). Nothing was started.' % f.name)
        if target.stat().st_size != f.stat().st_size or sha(target) != sha(f):
            if target.stat().st_nlink > 1:        # never write through a link into the other build
                target.unlink()
            shutil.copyfile(f, target)
        names.append(f.name)
    return names


def lay_areas(base, src, play, off=False):
    """Corrected area files ("areas"): small data files the game keeps inside its level archive. The mod loader finds
    the file to replace by the number of its name, so the last letters of these names are made up to give that number.
    Returns their names."""
    stream = play / WORLD / 'stream'
    mine = {n.lower(): f for n, f in part_files('areas').items() if re.fullmatch(r'legendary_[a-z0-9_]+\.zmt', n.lower())} if not off else {}
    for f in list(stream.glob('legendary_*.zmt')):      # put there by an earlier start, not wanted (any more)
        if f.name.lower() not in mine and not (src / WORLD / 'stream' / f.name).exists():
            f.unlink()
    for name in sorted(mine):
        f, target = mine[name], stream / name
        with open(f, 'rb') as h:
            head = h.read(4)
        if head != b'PSIN' or f.stat().st_size > 4 * 1024 * 1024 or (src / WORLD / 'stream' / name).exists():
            raise Stop('%s is not an area file for this copy. Nothing was started.' % name)
        if not target.is_file() or sha(target) != sha(f):
            shutil.copyfile(f, target)
    return sorted(mine)


def lay_common(base, src, play, off=False):
    """Files of the game's common archive that this copy brings along loose ("common": the list of light moods with those
    of the resort's own rooms added). The mod loader gives them to the game in place of its own. Returns their names."""
    there = play / WORLD / 'common'
    if (src / WORLD / 'common').exists():
        raise Stop('The base build has files of the common archive itself. Nothing was started.')
    mine = part_files('common') if not off else {}
    for f in [f for f in there.rglob('*') if f.is_file()] if there.is_dir() else []:   # of an earlier start, not wanted (any more)
        if f.relative_to(there).as_posix() not in mine:
            f.unlink()
    for rel in sorted(mine):
        f, target = mine[rel], there / rel
        if f.stat().st_size > 4 * 1024 * 1024 or f.read_bytes()[:5] != b'<?xml' or not f.read_bytes().rstrip().endswith(b'</timecycle_modifier_data>'):
            raise Stop('%s is damaged. Nothing was started.' % rel)
        if not target.is_file() or sha(target) != sha(f):
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(f, target)
    return sorted(mine)


NEW_NAME = re.compile(r'legendary_[a-z0-9_]{1,40}\.zdr')


def fnv(data):
    """FNV-1a 64, the sum the mod loader checks a range of the game's file with."""
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def block_rows(base):
    try:
        rows = read_json(base / 'blocks' / 'blocks.json')['blocks']
    except (OSError, ValueError, KeyError):
        return []
    return [r for r in rows if r.get('archive') == 'levels.rpf' and re.fullmatch(r'[a-z0-9_]{1,40}', str(r.get('name', '')))]


def lay_blocks(base, play, game, local, src, copy=False):
    """Water and parking ("blocks"). The base build used to make a changed copy of the game's level archive (76 GB, most of the
    110 GB and of the hours the first set-up took) for the sake of four small compressed blocks in it: one of the water's file,
    three of the parked cars'. The mod loader (0.2.7 and later) lays new bytes over the ones the game has just read from its own
    archive, so no copy is needed. Our folder "blocks" holds only the difference: each block is made here from the player's own
    file, checked before and after, and written as a patch file of the loader into this copy.
    copy: for one test run the old archive copy is used again, if the base build still has it. Returns the blocks' names."""
    there, rows = play / WORLD / 'patch' / 'levels.rpf', block_rows(base)
    old_base, old_play = src / 'mods' / 'rpf', play / 'mods' / 'rpf'
    if copy or not rows:
        if not (old_base / 'levels.rpf').is_file():
            raise Stop('The folder "blocks" is missing or damaged, and this base build has no copy of the level archive. Take the whole download again.')
        for name in ('levels.rpf', 'vicerpf-signed.txt'):         # back to the copy: links, as build_play made them
            if not (old_play / name).is_file():
                old_play.mkdir(parents=True, exist_ok=True)
                try:
                    os.link(old_base / name, old_play / name)
                except OSError:
                    shutil.copy2(old_base / name, old_play / name)
        if there.is_dir():
            for f in there.glob('*.bin'):
                f.unlink()
        return []
    archive = game / 'levels.rpf'
    if archive.stat().st_size != rows[0]['archive_size']:
        raise Stop('The game is not version 1.0.2.1 (levels.rpf has another size). Nothing was started.')
    there.mkdir(parents=True, exist_ok=True)
    keep = {r['name'] + '.bin' for r in rows}
    for f in list(there.iterdir()):
        if f.name not in keep:
            f.unlink()                                             # only this launcher ever puts anything there
    with open(archive, 'rb') as h:
        for r in rows:
            change = (base / 'blocks' / (r['name'] + '.change')).read_bytes()
            if hashlib.sha256(change).hexdigest() != r['change_sha256']:
                raise Stop('%s.change is damaged. Take the whole download again.' % r['name'])
            h.seek(r['offset'])
            old = h.read(r['length'])
            if hashlib.sha256(old).hexdigest() != r['from_sha256']:
                raise Stop('Water and parking cannot be made: your levels.rpf is not the original one of 1.0.2.1.')
            delta = zlib.decompress(change)
            if len(delta) != len(old):
                raise Stop('%s.change does not fit its block. Take the whole download again.' % r['name'])
            new = bytes(a ^ b for a, b in zip(old, delta))
            if hashlib.sha256(new).hexdigest() != r['sha256']:
                raise Stop('%s did not come out right. Please report this.' % r['name'])
            data = struct.pack('<8sQQIIQ', b'VPATCH01', r['offset'], r['archive_size'], len(new), 0, fnv(old)) + new
            target = there / (r['name'] + '.bin')
            if not target.is_file() or target.read_bytes() != data:
                target.write_bytes(data)
    # The loader opens a rebuilt archive in mods\rpf in place of the game's own, and then no block is laid. In a copy made before
    # 30 Dec 2026 that file is a link to the base build's: taking the link away loses nothing. A file that is no link is moved
    # out of the loader's sight and kept.
    if old_play.is_dir():
        for f in sorted(old_play.iterdir()):
            if f.is_file() and (f.stat().st_nlink > 1 or f.stat().st_size < BIG):
                f.unlink()
        if any(old_play.iterdir()):
            aside = play / 'level-archive-of-an-earlier-version'
            n = 1
            while aside.exists():
                n += 1
                aside = play / ('level-archive-of-an-earlier-version-%d' % n)
            old_play.rename(aside)
            say('The rebuilt level archive of an earlier version is not used any more. It was moved to\n  %s\nand can be deleted.' % aside)
        else:
            old_play.rmdir()
            say('The rebuilt level archive of an earlier version is not used any more (this copy only held a link to it).')
            if (old_base / 'levels.rpf').is_file():
                say('The 76 GB file itself is in the base build and can be deleted by hand when this build has run well:\n  %s' % (old_base / 'levels.rpf'))
    # VODKA keeps unpacked blocks of the archives in "dstorage" of its cache, up to 8 GB, and adds none once that is full. What it
    # kept for the rebuilt archive is of no use now, and would leave no room for the game's own. Put aside once, not deleted.
    cache, mark = local / 'Cache', local / 'Cache' / 'blocks-since.txt'
    if (cache / 'dstorage').is_dir() and not mark.is_file():
        aside = cache / 'dstorage-of-the-archive-copy'
        if not aside.exists():
            try:
                (cache / 'dstorage').rename(aside)
                say('The unpacked game data VODKA kept for the old archive copy was put aside (it can be deleted):\n  %s' % aside)
            except OSError as e:
                say('The unpacked game data of the old archive copy could not be put aside (%s). Nothing is wrong, loading is only slower.' % e)
    if cache.is_dir() and not mark.is_file():
        mark.write_text('Since %s this copy reads the game\'s own level archive with four changed blocks.\n'
                        % datetime.datetime.now().isoformat(timespec='seconds'), encoding='utf-8')
    return [r['name'] for r in rows]


def lay_added(base, src, play, without=()):
    """The files of ADDED, from "new" (left out with "nonew")."""
    stream, names = play / WORLD / 'stream', []
    for name in ADDED:
        off, target = 'nonew' in without, stream / name
        f = part_files('new').get(name, base / 'new' / name)
        if (src / WORLD / 'stream' / name).exists():
            continue                                           # the build has one of its own after all: leave it
        if off or not f.is_file():
            if target.is_file():
                target.unlink()                                # only this folder's launcher ever puts it there
            continue
        with open(f, 'rb') as h:
            head = h.read(16)
        if head[:4] != b'RSC8' or f.stat().st_size != 16 + (int.from_bytes(head[8:12], 'little') & 0x7FFFFFF0) + (int.from_bytes(head[12:16], 'little') & 0xFFFFFFF0):
            raise Stop('%s is damaged (its header does not match its length). Nothing was started.' % name)
        if not target.is_file() or target.stat().st_size != f.stat().st_size or sha(target) != sha(f):
            shutil.copyfile(f, target)
        names.append(name)
    return names


def lay_new(base, src, play, off=False, without=()):
    """New models (legendary_*.zdr in "new", loose or in a .zip, and in "entrance"): files the game does not have. Their
    definitions are in new\\am_parasols.ztyp. Returns their names."""
    stream, folder, mine = play / WORLD / 'stream', base / 'new', {}
    if (base / 'entrance').is_dir() and not off and 'noentrance' not in without:
        for f in sorted((base / 'entrance').glob('legendary_*.zdr')):
            if NEW_NAME.fullmatch(f.name.lower()) and f.stat().st_size <= 64 * 1024 * 1024:
                mine[f.name.lower()] = f.read_bytes()
    if folder.is_dir() and not off:
        for f in sorted(folder.glob('*.zip')):
            with zipfile.ZipFile(f) as z:
                for i in z.infolist():
                    if NEW_NAME.fullmatch(i.filename.lower()) and i.file_size <= 64 * 1024 * 1024:
                        mine[i.filename.lower()] = z.read(i)
        for f in sorted(folder.glob('legendary_*.zdr')):
            if NEW_NAME.fullmatch(f.name.lower()) and f.stat().st_size <= 64 * 1024 * 1024:
                mine[f.name.lower()] = f.read_bytes()
    for f in list(stream.glob('legendary_*.zdr')):      # put there by an earlier start, not wanted (any more)
        if f.name.lower() not in mine and not (src / WORLD / 'stream' / f.name).exists():
            f.unlink()
    for name in sorted(mine):
        b, target = mine[name], stream / name
        size = 16 + (int.from_bytes(b[8:12], 'little') & 0x7FFFFFF0) + (int.from_bytes(b[12:16], 'little') & 0xFFFFFFF0)
        if b[:4] != b'RSC8' or len(b) != size or (src / WORLD / 'stream' / name).exists():
            raise Stop('New model %s is damaged or has a name the build uses. Nothing was started.' % name)
        if not target.is_file() or target.stat().st_size != len(b) or target.read_bytes() != b:
            target.write_bytes(b)
    return sorted(mine)


OWN_PLUGINS = ('LegendaryArt41.asi', 'LegendaryDoors41.asi', 'LegendaryPoolBar43.asi', 'LegendarySlots45.asi',
               'LegendaryRoulette47.asi', 'LegendaryNeonSlots48.asi', 'LegendaryRoom49.asi',
               'LegendaryCabinets49.asi', 'LegendaryValet57.asi', 'LegendaryPenthouse62.asi',
               'LegendarySound67.asi', 'LegendaryFountains68.asi', 'LegendaryMoves78.asi',
               'LegendarySound76.asi', 'LegendaryFloor76.asi', 'LegendaryWalkers76.asi', 'LegendaryParty82.asi',
               'LegendaryCompany84.asi', 'LegendaryTelly138.asi', 'LegendaryAsk139.asi', 'LegendaryLoad139.asi', 'LegendarySuites85.asi', 'LegendaryClub86.asi', 'LegendaryBoard88.asi', 'LegendaryFinal87.asi', 'LegendaryPromenade88.asi', 'LegendaryHeadliner89.asi', 'LegendaryHoliday90.asi', 'LegendaryOasis91.asi', 'LegendaryVault92.asi', 'LegendaryMidnight93.asi', 'LegendarySpa94.asi', 'LegendaryBoutique95.asi', 'LegendaryLanes96.asi', 'LegendaryArcade99.asi', 'LegendarySky107.asi', 'LegendaryVenues114.asi', 'LegendaryVenues125.asi', 'LegendaryShopDoors136.asi', 'LegendaryLift114.asi', 'LegendaryGift157.asi')   # plugins the base build does not have
RETIRED = ('LegendarySound67.asi',)                                       # the next one took its place: never two of them at once
WITH_IT = {'LegendaryPoolBar43.asi': ('LegendaryPoolBar43.txt', 'music/day.wav', 'music/night.wav'),
           'LegendarySlots45.asi': ('LegendarySlots45.txt',), 'LegendaryRoulette47.asi': ('LegendaryRoulette47.txt',),
           'LegendaryNeonSlots48.asi': ('LegendaryNeonSlots48.txt',), 'LegendaryPenthouse62.asi': ('LegendaryPenthouse62.txt',),
           'LegendaryFountains68.asi': ('LegendaryFountains68.txt',),
           'LegendarySound76.asi': ('LegendarySound76.txt', 'sounds/resort/floor.wav', 'sounds/resort/lobby.wav', 'sounds/resort/pool.wav',
                                    'sounds/resort/wind.wav'),
           'LegendaryFloor76.asi': ('LegendaryFloor76.txt', 'sounds/slots/floor.wav') + tuple('sounds/slots/%02d.wav' % n for n in range(1, 41)),
           'LegendaryWalkers76.asi': ('LegendaryWalkers76.txt',), 'LegendaryParty82.asi': ('LegendaryParty82.txt',),
           'LegendaryCompany84.asi': ('LegendaryCompany84.txt',), 'LegendarySuites85.asi': ('LegendarySuites85.txt',), 'LegendaryClub86.asi': ('LegendaryClub86.txt',),
           'LegendaryBoard88.asi': ('LegendaryBoard88.txt',), 'LegendaryFinal87.asi': ('LegendaryFinal87.txt',), 'LegendaryPromenade88.asi': ('LegendaryPromenade88.txt',), 'LegendaryHeadliner89.asi': ('LegendaryHeadliner89.txt',), 'LegendaryHoliday90.asi': ('LegendaryHoliday90.txt',), 'LegendaryOasis91.asi': ('LegendaryOasis91.txt',), 'LegendaryVault92.asi': ('LegendaryVault92.txt',), 'LegendaryMidnight93.asi': ('LegendaryMidnight93.txt',), 'LegendarySpa94.asi': ('LegendarySpa94.txt',), 'LegendaryBoutique95.asi': ('LegendaryBoutique95.txt',), 'LegendaryLanes96.asi': ('LegendaryLanes96.txt',), 'LegendaryArcade99.asi': ('LegendaryArcade99.txt',), 'LegendarySky107.asi': ('LegendarySky107.txt',), 'LegendaryVenues114.asi': ('LegendaryVenues114.txt',), 'LegendaryVenues125.asi': ('LegendaryVenues125.txt',), 'LegendaryLift114.asi': ('LegendaryLift114.txt',)}   # what a plugin reads beside itself
TEST_PLUGINS = ('LegendaryBench44.asi', 'LegendaryPeek44.asi', 'LegendaryRadio82.asi', 'LegendaryProbe84.asi')   # test tools: never in a normal start


def lay_plugins(base, src, play, test_loader=False, without=()):
    """A plugin build from this folder's "mods" over the copied one; without one, the build's own again."""
    used = []
    for name in PLUGINS:
        own, stock, target = base / 'mods' / name, src / 'mods' / name, play / 'mods' / name
        if name in without:
            own = base / 'mods' / 'none'                       # for one test run: the build's own
        if test_loader and name == 'vicerpf_mods.dll':
            own = base / 'stream-tests' / 'loader' / name      # for one test run
        source = own if own.is_file() else stock
        if not source.is_file():
            raise Stop('%s was not found.' % name)
        if own.is_file():
            with open(own, 'rb') as h:
                head = h.read(2)
            if head != b'MZ' or not 100000 < own.stat().st_size < 64 * 1024 * 1024:
                raise Stop('%s in the "mods" folder is not a plugin file. Nothing was started.' % name)
        if not target.is_file() or target.stat().st_size != source.stat().st_size or sha(target) != sha(source):
            if target.is_file() and target.stat().st_nlink > 1:   # never write through a link into the other build
                target.unlink()
            shutil.copyfile(source, target)
        used.append('%s: %s (%s)' % (name, 'the build from this folder' if own.is_file() else "the base build's own",
                                     sha(source)[:12]))
        if name in BESIDE:                                     # its settings file, only together with this folder's build
            text, there = base / 'mods' / BESIDE[name], play / 'mods' / BESIDE[name]
            if own.is_file() and text.is_file():
                if text.stat().st_size > 64 * 1024:
                    raise Stop('%s in the "mods" folder is too long. Nothing was started.' % text.name)
                if not there.is_file() or sha(there) != sha(text):
                    shutil.copyfile(text, there)
                used.append('%s: settings from this folder (%s)' % (text.name, sha(text)[:12]))
            elif there.is_file() and not (src / 'mods' / there.name).exists():
                there.unlink()                                 # only this folder's launcher ever puts it there
    for name in OWN_PLUGINS:
        own, target = base / 'mods' / name, play / 'mods' / name
        if own.is_file() and name not in without and name not in RETIRED:
            with open(own, 'rb') as h:
                head = h.read(2)
            if head != b'MZ' or not 8000 < own.stat().st_size < 64 * 1024 * 1024:
                raise Stop('%s in the "mods" folder is not a plugin file. Nothing was started.' % name)
            if not target.is_file() or target.stat().st_size != own.stat().st_size or sha(target) != sha(own):
                shutil.copyfile(own, target)
            used.append('%s: from this folder, not in the base build (%s)' % (name, sha(own)[:12]))
            for more in WITH_IT.get(name, ()):
                f, there = base / 'mods' / more, play / 'mods' / more
                if not f.is_file() or f.stat().st_size > 64 * 1024 * 1024:
                    raise Stop('%s needs %s in the "mods" folder. Nothing was started.' % (name, more))
                if not there.is_file() or there.stat().st_size != f.stat().st_size or sha(there) != sha(f):
                    there.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(f, there)
        elif target.is_file():
            target.unlink()                                    # only this folder's launcher ever puts it there
            used.append('%s: left out' % name)
    if 'bench' not in without:
        for name in TEST_PLUGINS:
            if (play / 'mods' / name).is_file():
                (play / 'mods' / name).unlink()
                used.append("%s: test tool taken out" % name)
    return used


def lay_music(src, play):
    """The resort's music plugin reads the eight songs where the base build keeps them: its settings file is told where that is."""
    text = play / 'mods' / 'LegendarySound76.txt'
    songs = src.parents[1] / 'App' / 'package' / 'tools' / 'Sound' / 'Tracks'
    if not text.is_file():
        return 'left out'
    if not (songs / 'lobby.wav').is_file():
        return 'the songs of the base build were not found: rooms only'
    old = text.read_text(encoding='utf-8')
    new = re.sub(r'(?m)^tracks .*$', lambda m: 'tracks ' + str(songs), old)
    if new != old:
        text.write_text(new, encoding='utf-8', newline='\n')
    return '%d songs' % len(list(songs.glob('*.wav')))


def lay_sounds(base, play):
    """The sounds of this folder ("sounds\\tables", "pool", "home", "board"), beside the slot sounds of the copy. Returns how many."""
    n = 0
    for part in ('tables', 'pool', 'home', 'board', 'final', 'prom', 'steak', 'xmas', 'oasis', 'vault', 'nye', 'spa', 'shop', 'lanes', 'gift'):
        source, target = base / 'sounds' / part, play / 'mods' / 'Standing41D' / 'sounds' / part
        for f in sorted(source.glob('*.wav')) if source.is_dir() else []:
            target.mkdir(parents=True, exist_ok=True)
            with open(f, 'rb') as h:
                head = h.read(12)
            if head[:4] != b'RIFF' or head[8:12] != b'WAVE' or f.stat().st_size > 16 * 1024 * 1024:
                raise Stop('%s in "sounds" is not a sound file. Nothing was started.' % f.name)
            there = target / f.name
            if not there.is_file() or there.stat().st_size != f.stat().st_size or sha(there) != sha(f):
                shutil.copyfile(f, there)
            n += 1
    for pack in sorted((base / 'sounds').glob('*.zip')):      # a room with many sounds has them in one file: "arcade.zip"
        target = play / 'mods' / 'Standing41D' / 'sounds' / pack.stem
        with zipfile.ZipFile(pack) as z:
            for i in z.infolist():
                there = target / i.filename
                if not re.fullmatch(r'[a-z0-9_]+\.wav', i.filename) or i.file_size > 16 * 1024 * 1024:
                    raise Stop('%s in "%s" is not a sound file. Nothing was started.' % (i.filename, pack.name))
                if not (there.is_file() and there.stat().st_size == i.file_size and zlib.crc32(there.read_bytes()) == i.CRC):
                    data = z.read(i)
                    if data[:4] != b'RIFF' or data[8:12] != b'WAVE':
                        raise Stop('%s in "%s" is not a sound file. Nothing was started.' % (i.filename, pack.name))
                    target.mkdir(parents=True, exist_ok=True)
                    there.write_bytes(data)
                n += 1
    return n


def test_asked(local):
    """Local\\test-request.txt, written in the last 45 minutes: "test <set>" names a folder of stream-tests."""
    f = local / 'test-request.txt'
    try:
        if not (f.is_file() and 0 <= time.time() - f.stat().st_mtime < 45 * 60):
            return None
        words = f.read_text(encoding='utf-8', errors='replace').split()
    except OSError:
        return None
    if len(words) >= 2 and words[0].lower() == 'test' and len(words[1]) <= 24 and all(p.isalnum() for p in words[1].split('+')):
        return words[1]
    return None


HOLDABLE = ('spr_nm_38.zmt',)             # the region's spawn-point file the base build replaces


def test_options(local):
    """Words after the set's name in a fresh test request, e.g. "test D nospr"."""
    f = local / 'test-request.txt'
    try:
        if not (f.is_file() and 0 <= time.time() - f.stat().st_mtime < 45 * 60):
            return []
        words = f.read_text(encoding='utf-8', errors='replace').split()
    except OSError:
        return []
    return [w.lower() for w in words[2:12]] if len(words) > 2 and words[0].lower() == 'test' else []


def held_back(local, play):
    """A map file that was held out of the play copy for one test run goes back to its place. Returns how many."""
    held, n = local / 'held', 0
    if held.is_dir():
        for f in sorted(held.iterdir()):
            target = play / WORLD / 'stream' / f.name
            if f.name in HOLDABLE and f.is_file() and not target.exists():
                os.replace(f, target)
                n += 1
    return n


def hold_out(local, play, names):
    """For one test run: these loose map files leave the play copy (the game then uses its own). Only this copy's
    directory entry moves; the base build's file it is linked to is not touched."""
    held, out = local / 'held', []
    held.mkdir(exist_ok=True)
    for name in names:
        f = play / WORLD / 'stream' / name
        if name in HOLDABLE and f.is_file():
            os.replace(f, held / name)
            out.append(name)
    return out


TEST_KINDS = ('*.zdr', '*.ztyp', '*.zmap', '*.zbn')


def lay_tests(base, src, play, name, without=()):
    """Model files of one test set over the play copy, for one run. First every model file of the copy goes back to
    the build's own (or this folder's fixed one), so a test never stays in the copy. Returns (put back, laid)."""
    stream = play / WORLD / 'stream'
    back = []
    folders = fix_folders(base, play, without)[::-1]
    for target in sorted(t for kind in TEST_KINDS for t in stream.glob(kind)):
        own = next((d / target.name for d in folders if (d / target.name).is_file()), src / WORLD / 'stream' / target.name)
        if own.is_file() and (target.stat().st_size != own.stat().st_size or sha(target) != sha(own)):
            if target.stat().st_nlink > 1:        # never write through a link into the other build
                target.unlink()
            shutil.copyfile(own, target)
            back.append(target.name)
    laid = []
    chosen = {}                               # "D+F": the files of set D, then those of set F over them
    for part in name.split('+') if name else []:
        folder = base / 'stream-tests' / part
        for f in sorted(f for kind in TEST_KINDS for f in folder.glob(kind)) if folder.is_dir() else []:
            chosen[f.name.lower()] = f
    for f in [chosen[k] for k in sorted(chosen)]:
        target = stream / f.name
        if not target.is_file():
            raise Stop('Test file %s is not one of the build\'s map files. Nothing was started.' % f.name)
        with open(f, 'rb') as h:
            head = h.read(16)
        size = f.stat().st_size
        if (head[:4] != b'RSC8' or size > 64 * 1024 * 1024
                or size != 16 + (int.from_bytes(head[8:12], 'little') & 0x7FFFFFF0) + (int.from_bytes(head[12:16], 'little') & 0xFFFFFFF0)):
            raise Stop('Test file %s does not fit the file it replaces (size or header). Nothing was started.' % f.name)
        if target.stat().st_nlink > 1:
            target.unlink()
        shutil.copyfile(f, target)
        laid.append(f.name)
    return back, laid


def store_head(path, dest):
    """Copies a texture store's tables (all that lies before its first block of pixels) to dest. Only reads the store."""
    with open(path, 'rb') as f:
        first = f.read(32)
        if len(first) < 32 or first[:4] != b'RDS5':
            return 'not a store'
        count = int.from_bytes(first[4:8], 'little')
        end = (int.from_bytes(first[24:32], 'little') & 0xFFFFFF) << 8      # where the first block of pixels starts
        if not (3 <= count <= 4000000 and 4096 <= end <= 256 * 1024 * 1024):
            return 'unexpected tables (count %d, end %d)' % (count, end)
        f.seek(0)
        data = f.read(end)
    if len(data) != end:
        return 'short read'
    dest.write_bytes(data)
    return '%d bytes, %d table words' % (end, count)


def work_place(local, need):
    """Where new stores are built: beside the copy, or, when that drive is too full, in a folder of its own on another fixed drive."""
    own = local / 'store-work'
    if os.name != 'nt' or shutil.disk_usage(str(local)).free >= need:
        return own
    best = None
    try:
        import ctypes
        for letter in 'CDEFGHIJKLMNOPQRSTUVWXYZ':
            root = letter + ':\\'
            if letter == str(local)[:1].upper() or ctypes.windll.kernel32.GetDriveTypeW(root) != 3:
                continue
            free = shutil.disk_usage(root).free
            if free >= need and (best is None or free > best[0]):
                best = (free, root)
    except (OSError, AttributeError):
        pass
    return Path(best[1]) / 'Legendary-store-work' if best else own


def convert_pictures(tool, work, built, play, game, raw, w, log):
    """PNGs that have no ready-made form yet: the texture tool converts them, one after another on one core, and writes the new stores. Each one is saved
    back out of its new store for a check."""
    quiet = getattr(subprocess, 'CREATE_NO_WINDOW', 0)
    for name, files in raw.items():
        dest = work / 'src' / 'data' / 'ttdb' / 'maps' / name
        dest.mkdir(parents=True)
        for f in files:
            shutil.copyfile(f, dest / f.name.lower())
    cmd = [str(tool), 'mod', 'pack', str(play / WORLD / 'g'), str(work / 'src'), '--out', str(work / 'out'), '--loose', '--exe', str(game / EXE)]
    w('running: ' + ' '.join(cmd))
    t0 = time.time()
    try:                                        # 90 s a picture is six times what one takes on a slow core; an hour for all of them was too short
        rc = subprocess.run(cmd, cwd=str(work), stdout=log, stderr=subprocess.STDOUT, timeout=900 + 90 * sum(map(len, raw.values())), creationflags=quiet).returncode
    except (OSError, subprocess.SubprocessError) as e:
        w('failed: %s' % e)
        return False
    w('exit %d after %.0f s' % (rc, time.time() - t0))
    check = BASE / 'texture-check' / 'built'
    shutil.rmtree(check, ignore_errors=True)
    check.mkdir(parents=True)
    for name, files in raw.items():
        if not (built / name).is_file():
            w('  NOT built: %s' % name)
            return False
        w('  wrote %s %d bytes' % (name, (built / name).stat().st_size))
        for f in files:
            try:
                subprocess.run([str(tool), 'convert', '%s/%s' % (built / name, f.stem.lower()), '-o', str(check)], cwd=str(game),
                               stdout=log, stderr=subprocess.STDOUT, timeout=300, creationflags=quiet)
            except (OSError, subprocess.SubprocessError) as e:
                w('convert failed: %s' % e)
    return rc == 0


def store_jobs(local, play, game, src, parts, log):
    """Our pictures in the play copy's material stores, never in the base build's files. "stores plan": what
    is there (read only). "stores build": new stores are written into Local\\store-work from this copy's stores and
    the pictures in this folder's "finishes": the ready-made ones by copying (texstore.py), a PNG by the build's own
    texture tool, which converts it first; the copy is not changed. "stores swap": the built stores take the place of
    the copy's links.
    "stores restore": the build's own stores are linked again."""
    tool = TOOL()
    maps = play / WORLD / 'g' / 'data' / 'ttdb' / 'maps'
    named = local / 'store-work.txt'            # names the folder when the stores are built on another drive
    work = Path(named.read_text(encoding='utf-8').strip()) if named.is_file() else local / 'store-work'
    built = work / 'out' / 'g' / 'data' / 'ttdb' / 'maps'
    what = parts[1].lower() if len(parts) > 1 else 'plan'

    def w(text):
        log.write((text + '\n').encode('utf-8', 'replace'))
        log.flush()

    w('== stores %s' % what)
    wanted = {name: list(own.values()) for name, own in our_pictures(BASE).items()}
    free = shutil.disk_usage(str(local)).free
    w('free space %.1f GB; pictures: %s' % (free / 1e9, ', '.join('%s x%d' % (k, len(v)) for k, v in wanted.items()) or 'none'))
    for st in sorted(maps.glob('*.ttpf')):
        info = st.stat()
        w('  %s %d bytes, %s' % (st.name, info.st_size, "a link to the build's file" if info.st_nlink > 1 else "this copy's own file"))
    mark = maps / STORE_MARK
    try:
        applied = json.loads(mark.read_text(encoding='utf-8'))
    except (OSError, ValueError):
        applied = {}
    w('  applied now: %s' % (json.dumps(applied, sort_keys=True) if applied else 'nothing'))
    if what == 'plan':
        return True
    if what not in ('build', 'swap', 'restore'):
        w('unknown stores job')
        return False
    if vodka_running():
        w('refused: VODKA is open')
        return False
    if what in ('build', 'swap'):               # only what is new or changed: the rest is in this copy's stores already
        fresh = {}
        for name, files in wanted.items():
            own = (maps / name).is_file() and (maps / name).stat().st_nlink == 1
            there = applied.get(name, {}) if own else {}
            files = [f for f in files if there.get(f.stem.lower()) != picture_sum(f)]
            if files:
                fresh[name] = files
        wanted = fresh
        w('  new or changed: %s' % (', '.join('%s x%d' % (k, len(v)) for k, v in wanted.items()) or 'none'))
    if what == 'build':
        raw = {name: [f for f in files if f.suffix.lower() == '.png'] for name, files in wanted.items()}
        raw = {name: files for name, files in raw.items() if files}
        if not wanted or raw and not tool.is_file():
            w('refused: no tool or no pictures')
            return False
        sizes = {name: (maps / name).stat() for name in wanted if (maps / name).is_file()}
        need = 2 * sum(q.st_size for q in sizes.values()) + STORE_SPARE
        shutil.rmtree(work, ignore_errors=True)
        named.unlink(missing_ok=True)
        work = work_place(local, need)
        built = work / 'out' / 'g' / 'data' / 'ttdb' / 'maps'
        here = shutil.disk_usage(str(local)).free
        # a store that is this copy's own goes before the new one comes: only a linked one needs room beside it
        room = need if work.parent == local else sum(q.st_size for q in sizes.values() if q.st_nlink > 1) + STORE_SPARE // 2
        if len(sizes) < len(wanted) or here < room:
            w('refused: a store is missing, or less than %.1f GB free (now %.1f)' % (room / 1e9, here / 1e9))
            return False
        if work.parent != local:
            named.write_text(str(work), encoding='utf-8')
            w('  built in %s, there is more room' % work)
        shutil.rmtree(work, ignore_errors=True)
        built.mkdir(parents=True)
        ok = not raw or convert_pictures(tool, work, built, play, game, raw, w, log)
        ready = {name: [f for f in files if f.suffix.lower() == '.tex'] for name, files in wanted.items()}
        T = texstore()
        try:
            for name, files in ready.items():
                if not files or not ok:
                    continue
                t0 = time.time()
                source, new = built / name if name in raw else maps / name, built / (name + '.new')
                kept, added = T.write(T.Store(source), [T.Tex(f) for f in files], new)
                os.replace(new, built / name)
                w('  %s: %d ready pictures in, %d of them new to it, %.1f s' % (name, kept + added, added, time.time() - t0))
                say('  %s: %d pictures' % (name.split('.')[0].replace('ttdb_', ''), kept + added))
        except (OSError, ValueError, KeyError, T.Bad) as e:
            w('failed: %s: %s' % (type(e).__name__, e))
            ok = False
        return ok
    if what == 'swap':
        todo = [(built / name, maps / name, files) for name, files in wanted.items()]
        for new, target, _ in todo:
            with open(new, 'rb') if new.is_file() else open(os.devnull, 'rb') as h:
                head = h.read(4)
            if head != b'RDS5' or not target.is_file() or new.stat().st_size < STORE_MIN or new.stat().st_size % 256:
                w('refused: %s is not a built store for this copy' % new.name)
                return False
        for new, target, files in todo:
            before = applied.get(target.name, {}) if target.stat().st_nlink == 1 else {}
            target.unlink()                     # the copy's entry only: a link's other name, the build's file, stays
            try:
                os.replace(new, target)
            except OSError:                     # built on another drive
                try:
                    shutil.copyfile(new, target)
                except OSError as e:
                    target.unlink(missing_ok=True)
                    own = src / WORLD / 'g' / 'data' / 'ttdb' / 'maps' / target.name
                    if own.is_file():
                        os.link(own, target)
                    applied.pop(target.name, None)
                    mark.write_text(json.dumps(applied, sort_keys=True, indent=1), encoding='utf-8')
                    w('failed: %s could not be copied into this copy (%s); the build\'s own is linked again' % (target.name, e))
                    return False
            applied[target.name] = {**before, **{f.stem.lower(): picture_sum(f) for f in files}}
            mark.write_text(json.dumps(applied, sort_keys=True, indent=1), encoding='utf-8')
            w('  swapped in %s (%d bytes)' % (target.name, target.stat().st_size))
        shutil.rmtree(work, ignore_errors=True)
        named.unlink(missing_ok=True)
        return True
    done = 0                                    # restore
    for st in sorted(maps.glob('*.ttpf')):
        own = src / WORLD / 'g' / 'data' / 'ttdb' / 'maps' / st.name
        if st.stat().st_nlink == 1 and own.is_file():
            st.unlink()
            os.link(own, st)
            done += 1
            w('  linked the build\'s %s again' % st.name)
    try:
        mark.unlink()
    except OSError:
        pass
    w('restored %d stores' % done)
    return True


def press_a_if_front(pid):
    """Half a second of Shift (the layer's A button) for the first screen, and only when the front window belongs to
    the game this launcher started. Used in an unattended test run, until the game is in the world."""
    if os.name != 'nt':
        return False
    try:
        import ctypes
        from ctypes import wintypes
        user = ctypes.windll.user32
        user.GetForegroundWindow.restype = wintypes.HWND
        user.GetWindowThreadProcessId.argtypes = (wintypes.HWND, ctypes.POINTER(wintypes.DWORD))
        front = user.GetForegroundWindow()
        owner = wintypes.DWORD(0)
        if not front or not user.GetWindowThreadProcessId(front, ctypes.byref(owner)) or owner.value != pid:
            return False
        user.keybd_event(0x10, 0x2A, 0, 0)
        try:
            time.sleep(0.5)
        finally:
            user.keybd_event(0x10, 0x2A, 2, 0)
        return True
    except Exception:
        return False


def tools_asked(local):
    """Local\\tool-request.txt, written in the last ten minutes and starting with "tools"."""
    f = local / 'tool-request.txt'
    try:
        if not (f.is_file() and 0 <= time.time() - f.stat().st_mtime < 600):
            return None
        lines = [l.strip() for l in f.read_text(encoding='utf-8', errors='replace').splitlines() if l.strip()]
    except OSError:
        return None
    return lines[1:] if lines and lines[0].lower() == 'tools' else None


def rpf_grab(tool, game, spec, ext, target):
    """The entries of a nested archive (all, or one kind) as loose files in one zip. Reads only; writes the zip."""
    flags = dict(creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    r = subprocess.run([str(tool), 'ls', '-l', '--exe', str(game / EXE), spec], capture_output=True, timeout=300, **flags)
    names = [w.split()[-1].rsplit('/', 1)[-1] for w in r.stdout.decode('utf-8', 'replace').splitlines() if w.strip()]
    names = [n for n in names if ext == '*' or n.lower().endswith('.' + ext)][:4000]

    ways = [['--loose'], []]    # as a loose file; what has no loose form comes decoded

    def one(name):
        for way in list(ways):
            q = subprocess.run([str(tool), 'cat', *way, '--exe', str(game / EXE), '%s/%s' % (spec, name)], capture_output=True, timeout=120, **flags)
            if q.returncode == 0 and q.stdout:
                if way != ways[0]:
                    ways.reverse()
                return name, q.stdout
        return name, b''
    missed = 0
    with zipfile.ZipFile(target, 'w', zipfile.ZIP_DEFLATED) as z, concurrent.futures.ThreadPoolExecutor(8) as pool:
        for name, data in pool.map(one, names):
            if data:
                z.writestr(name, data)
            else:
                missed += 1
    return '%d entries, %d not read' % (len(names), missed)


def dds_small(data, most):
    """A picture without its biggest levels: a DDS with all its levels goes in, a small DDS comes out."""
    if data[:4] != b'DDS ' or len(data) < 148:
        return data
    num = lambda at: int.from_bytes(data[at:at + 4], 'little')
    h, w, levels, four = num(12), num(16), max(1, num(28)), data[84:88]
    dx, head = (num(128), 148) if four == b'DX10' else (0, 128)
    if dx in (70, 71, 72, 79, 80, 81) or four in (b'DXT1', b'ATI1', b'BC4U', b'BC4S'):
        block = 8
    elif 73 <= dx <= 84 or 94 <= dx <= 99 or four in (b'DXT3', b'DXT5', b'ATI2', b'BC5U', b'BC5S'):
        block = 16
    else:
        return data
    at = head
    while levels > 1 and max(w, h) > most:
        at += max(1, (w + 3) // 4) * max(1, (h + 3) // 4) * block
        w, h, levels = max(1, w // 2), max(1, h // 2), levels - 1
    first = bytearray(data[:head])
    first[12:16], first[16:20], first[28:32] = h.to_bytes(4, 'little'), w.to_bytes(4, 'little'), levels.to_bytes(4, 'little')
    first[20:24] = (max(1, (w + 3) // 4) * max(1, (h + 3) // 4) * block).to_bytes(4, 'little')
    return bytes(first) + data[at:]


def store_keys(folder):
    """Which store of the game holds which picture: {key: store}. Reads only the tables."""
    found = {}
    for path in sorted(folder.rglob('*.ttpf')):
        try:
            with open(path, 'rb') as f:
                first = f.read(32)
                if len(first) < 32 or first[:4] != b'RDS5':
                    continue
                f.seek((int.from_bytes(first[16:24], 'little') & 0xFFFFFFFF) << 8)
                top = f.read(16)
                n = int.from_bytes(top[8:12], 'little')
                if top[:4] != b'ETPF' or n > 4000000:
                    continue
                f.seek(16 * n, 1)
                keys = f.read(8 * n)
        except OSError:
            continue
        for k in range(len(keys) // 8):
            found.setdefault(keys[8 * k:8 * k + 8], path)
    return found


def run_set(tool, game, out, name):
    """"set <name>": the list KIT\\sets\\<name>.txt with lines "model <archive.rpf/path>", "picture <key>", "small <pixels>", "limit <count>",
    "nopictures". The models as loose files and small copies of every picture they name, in one zip (texture-check\\sets\\<name>.zip). Read only."""
    flags = dict(creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    models, wanted, small, limit, pictures = [], [], 512, 1500, True
    for line in (BASE / 'sets' / (name + '.txt')).read_text(encoding='utf-8').split('\n'):
        w = line.split()
        if len(w) == 2 and w[0] == 'model' and '..' not in w[1] and all(c.isalnum() or c in '/._-+@' for c in w[1]):
            models.append(w[1])
        elif len(w) == 2 and w[0] == 'picture' and len(w[1]) == 16:
            wanted.append(int(w[1], 16).to_bytes(8, 'little'))
        elif len(w) == 2 and w[0] in ('small', 'limit') and w[1].isdigit():
            small, limit = (int(w[1]), limit) if w[0] == 'small' else (small, int(w[1]))
        elif w == ['nopictures']:
            pictures = False
    where = store_keys(game / 'data' / 'ttdb')
    target = out / 'sets'
    work = target / ('work-' + name)
    work.mkdir(parents=True, exist_ok=True)
    notes = ['%d pictures in %d stores' % (len(where), len(set(where.values())))]

    def model(path):
        for way in (['cat', '--loose'], ['cat']):
            try:
                q = subprocess.run([str(tool)] + way + ['--exe', str(game / EXE), '%s/%s' % (game, path)], capture_output=True, timeout=200, **flags)
            except (OSError, subprocess.SubprocessError):
                continue
            if q.returncode == 0 and q.stdout:
                return path, q.stdout
        return path, b''

    def picture(key):
        text = '%016x' % int.from_bytes(key, 'little')
        folder = work / text
        try:
            subprocess.run([str(tool), 'convert', '--dds', '%s/%s' % (where[key], text), '-o', str(folder)], cwd=str(game), stdout=subprocess.DEVNULL,
                           stderr=subprocess.DEVNULL, timeout=200, **flags)
            files = [f for f in folder.rglob('*') if f.is_file()]
            data = dds_small(files[0].read_bytes(), small) if files else b''
        except (OSError, subprocess.SubprocessError):
            data = b''
        shutil.rmtree(folder, ignore_errors=True)
        return key, text, data
    missed = 0
    with zipfile.ZipFile(target / (name + '.tmp'), 'w', zipfile.ZIP_DEFLATED) as z, concurrent.futures.ThreadPoolExecutor(8) as pool:
        for path, data in pool.map(model, models):
            if not data:
                notes.append('not read: %s' % path)
                continue
            z.writestr('models/' + path.rsplit('/', 1)[-1], data)
            if pictures and data[:4] == b'RSC8':
                end = min(len(data), 16 + (int.from_bytes(data[8:12], 'little') & 0x7FFFFFF0))
                for at in range(16, end - 7, 8):
                    if data[at:at + 8] in where:
                        wanted.append(data[at:at + 8])
        wanted = [k for k in dict.fromkeys(wanted) if k in where][:limit]
        say('%d models read, %d pictures to look at...' % (len(models), len(wanted)))
        for key, text, data in pool.map(picture, wanted):
            if data:
                z.writestr('pictures/%s.dds' % text, data)
            else:
                missed += 1
        z.writestr('stores.json', json.dumps({'%016x' % int.from_bytes(k, 'little'): where[k].relative_to(game / 'data' / 'ttdb').as_posix() for k in wanted}))
        z.writestr('notes.txt', '\n'.join(notes))
    shutil.rmtree(work, ignore_errors=True)
    os.replace(target / (name + '.tmp'), target / (name + '.zip'))
    return '%d models, %d pictures, %d missed, %d bytes; %s' % (len(models), len(wanted), missed, (target / (name + '.zip')).stat().st_size, '; '.join(notes[:12]))


def blocks_job(src, game, dest, whole, dump=False):
    """Read-only. check: our blocks against the game's level archive, and against the rebuilt copy of it in the base build if that
    is still there. diff: besides, every place where the game's archive and that copy differ (reads both, 150 GB: some minutes).
    dump: besides, each block as the game has it and as the copy has it, as files beside the report (for looking at a block
    that does not agree; they are pieces of the player's own game and stay on his disk)."""
    dest.mkdir(parents=True, exist_ok=True)
    stock, copy, rows, lines = game / 'levels.rpf', src / 'mods' / 'rpf' / 'levels.rpf', block_rows(BASE), []
    lines.append('game archive %d bytes; copy %s; %d blocks listed' % (stock.stat().st_size, '%d bytes' % copy.stat().st_size if copy.is_file() else 'none', len(rows)))
    with open(stock, 'rb') as a:
        b = open(copy, 'rb') if copy.is_file() else None
        try:
            for r in rows:
                a.seek(r['offset'])
                old = a.read(r['length'])
                change = zlib.decompress((BASE / 'blocks' / (r['name'] + '.change')).read_bytes())
                new = bytes(x ^ y for x, y in zip(old, change))
                row = ['%s at %d +%d' % (r['name'], r['offset'], r['length']),
                       'game %s' % ('as listed' if hashlib.sha256(old).hexdigest() == r['from_sha256'] else 'OTHER BYTES'),
                       'made %s' % ('as listed' if len(change) == len(old) and hashlib.sha256(new).hexdigest() == r['sha256'] else 'OTHER BYTES')]
                for label, data in (('old', old), ('new', new)):       # one whole zlib stream each, of the same length in and out
                    d = zlib.decompressobj()
                    try:
                        n = len(d.decompress(data))
                        row.append('%s unpacks to %d with %d left over%s' % (label, n, len(d.unused_data), '' if d.eof else ', NOT WHOLE'))
                    except zlib.error as e:
                        row.append('%s is no zlib stream (%s)' % (label, e))
                if dump:
                    (dest / ('blocks-%s-game.bin' % r['name'])).write_bytes(old)
                if b:
                    b.seek(r['offset'])
                    has = b.read(r['length'])
                    row.append('the copy has %s' % ('the same block' if has == new else 'OTHER BYTES'))
                    if dump:
                        (dest / ('blocks-%s-copy.bin' % r['name'])).write_bytes(has)
                lines.append('; '.join(row))
            if whole and b and stock.stat().st_size == copy.stat().st_size:
                a.seek(0)
                b.seek(0)
                at, found, step, t0, outside = 0, [], 32 << 20, time.time(), 0
                while True:
                    x, y = a.read(step), b.read(step)
                    if not x:
                        break
                    if x != y:
                        for q in range(0, len(x), 4096):
                            xs, ys = x[q:q + 4096], y[q:q + 4096]
                            if xs != ys:
                                odd = [i for i in range(len(xs)) if xs[i] != ys[i]]
                                first, last = at + q + odd[0], at + q + odd[-1] + 1
                                outside += sum(1 for i in odd if not any(r['offset'] <= at + q + i < r['offset'] + r['length'] for r in rows))
                                if found and first - found[-1][1] < 64:
                                    found[-1][1] = last
                                else:
                                    found.append([first, last])
                    at += len(x)
                    if at % (8 << 30) < step:
                        say('  compared %.0f GB, %d places differ, %d s' % (at / 2 ** 30, len(found), time.time() - t0))
                lines.append('whole archives compared in %d s: %d places differ, %d differing bytes lie outside every block' % (time.time() - t0, len(found), outside))
                for first, last in found[:200]:
                    inside = [r['name'] for r in rows if r['offset'] <= first < r['offset'] + r['length'] or r['offset'] < last <= r['offset'] + r['length']]
                    lines.append('differs at %d +%d: %s' % (first, last - first, 'in ' + ', '.join(inside) if inside else 'OUTSIDE EVERY BLOCK'))
        finally:
            if b:
                b.close()
    (dest / 'blocks-report.txt').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return '%d lines in blocks-report.txt' % len(lines)


def run_tools(local, play, lines):
    """Read-only jobs that do not start the game: "texture|stock <store 0-7> <16 hex key>" (a picture),
    "head copy|stock <store 0-7>" (a store's tables), "bytes copy|stock <store> <hex start> <hex length>" (a piece of a
    store, at most 64 MB), "rpf ls|cat copy|stock <path inside levels.rpf>" (a listing, or one entry as a loose file),
    "rpf grab copy|stock <path of a nested .rpf> [kind]" (its entries as loose files in one zip),
    "find <pattern>" (which archive of the game holds an entry), "game ls|cat|convert <archive.rpf/path>" (any archive of the game),
    "native <16 hex>" (every use of one of the game's calls in its own scripts), "catalog items|weapons|props|interiors",
    "ttdb ls <folder>", "ttdb head <folder/store.ttpf>" and "ttdb tex <folder/store.ttpf> <16 hex key>" (any picture store of the game),
    "toolinfo" and "toolhelp <command>" (the texture tool's version and help)."""
    say('A check or a store job was asked for. The game is NOT started. A store job can take some minutes...')
    src, game = source_paths(find_base())
    tool = TOOL()
    maps = play / WORLD / 'g' / 'data' / 'ttdb' / 'maps'
    out = BASE / 'texture-check'
    out.mkdir(exist_ok=True)
    done = 0
    with open(out / 'log-tools.txt', 'ab') as log:
        log.write(('\n==== %s\n' % datetime.datetime.now().isoformat(timespec='seconds')).encode())
        for line in lines[:400]:
            parts = line.split()
            if (len(parts) == 3 and parts[0].lower() in ('texture', 'stock') and parts[1] in tuple('01234567')
                    and len(parts[2]) == 16 and all(c in '0123456789abcdefABCDEF' for c in parts[2]) and tool.is_file()):
                # "texture": this copy's store. "stock": the game's own store (read only), into texture-check\stock.
                stock = parts[0].lower() == 'stock'
                folder = (game / 'data' / 'ttdb' / 'maps') if stock else maps
                dest = (out / 'stock') if stock else out
                dest.mkdir(exist_ok=True)
                source = '%s/%s' % (folder / ('ttdb_maps_%s_7.ttpf' % parts[1]), parts[2].lower())
                log.write(('== %s store %s key %s\n' % (parts[0].lower(), parts[1], parts[2].lower())).encode())
                log.flush()
                try:
                    subprocess.run([str(tool), 'convert', source, '-o', str(dest)], cwd=str(game), stdout=log,
                                   stderr=subprocess.STDOUT, timeout=120,
                                   creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                    done += 1
                except (OSError, subprocess.SubprocessError) as e:
                    log.write(('failed: %s\n' % e).encode())
            elif (len(parts) == 3 and parts[0].lower() == 'head' and parts[1].lower() in ('copy', 'stock')
                    and parts[2] in tuple('01234567')):
                # the tables of one store (this copy's or the game's own), into texture-check\head. Read only.
                stock = parts[1].lower() == 'stock'
                folder = (game / 'data' / 'ttdb' / 'maps') if stock else maps
                dest = out / 'head'
                dest.mkdir(exist_ok=True)
                try:
                    note = store_head(folder / ('ttdb_maps_%s_7.ttpf' % parts[2]), dest / ('%s-%s.bin' % (parts[1].lower(), parts[2])))
                    done += 1
                except OSError as e:
                    note = 'failed: %s' % e
                log.write(('== head %s store %s: %s\n' % (parts[1].lower(), parts[2], note)).encode())
            elif (len(parts) == 5 and parts[0].lower() == 'bytes' and parts[1].lower() in ('copy', 'stock')
                    and parts[2] in tuple('01234567')):
                # a byte range of one store (this copy's or the game's own), into texture-check\bytes. Read only.
                stock = parts[1].lower() == 'stock'
                folder = (game / 'data' / 'ttdb' / 'maps') if stock else maps
                dest = out / 'bytes'
                dest.mkdir(exist_ok=True)
                try:
                    start, length = int(parts[3], 16), int(parts[4], 16)
                    if not (0 <= start and 0 < length <= 64 * 1024 * 1024):
                        raise ValueError('range')
                    with open(folder / ('ttdb_maps_%s_7.ttpf' % parts[2]), 'rb') as f:
                        f.seek(start)
                        data = f.read(length)
                    (dest / ('%s-%s-%X-%X.bin' % (parts[1].lower(), parts[2], start, length))).write_bytes(data)
                    note = '%d bytes' % len(data)
                    done += 1
                except (OSError, ValueError) as e:
                    note = 'failed: %s' % e
                log.write(('== bytes %s store %s at %s: %s\n' % (parts[1].lower(), parts[2], parts[3], note)).encode())
            elif len(parts) == 2 and parts[0].lower() == 'blocks' and parts[1].lower() in ('check', 'diff', 'dump'):
                # our blocks against the game's own level archive (and the base build's old copy of it). Read only.
                try:
                    note = blocks_job(src, game, out / 'entries', parts[1].lower() == 'diff', parts[1].lower() == 'dump')
                    done += 1
                except (OSError, ValueError, KeyError, zlib.error) as e:
                    note = 'failed: %s' % e
                log.write(('== blocks %s: %s\n' % (parts[1].lower(), note)).encode())
            elif (len(parts) == 4 and parts[0].lower() == 'rpf' and parts[1].lower() in ('ls', 'cat')
                    and parts[2].lower() in ('copy', 'stock') and tool.is_file()):
                # the level archive (this copy's rebuilt one, or the game's own): a listing of one nested archive, or one
                # entry as a loose file, into texture-check\entries. Read only.
                inner = parts[3].replace('\\', '/').strip('/') or '.'
                stock = parts[2].lower() == 'stock'
                archive = (game / 'levels.rpf') if stock or not (play / 'mods' / 'rpf' / 'levels.rpf').is_file() else (play / 'mods' / 'rpf' / 'levels.rpf')     # a copy without blocks has no archive of its own
                dest = out / 'entries'
                dest.mkdir(exist_ok=True)
                name = 'levels.rpf' if inner == '.' else inner.rsplit('/', 1)[-1]
                note = 'refused'
                if (archive.is_file() and '..' not in inner and len(inner) < 300
                        and all(c.isalnum() or c in '/._-+' for c in inner)):
                    listing = parts[1].lower() == 'ls'
                    target = dest / (('ls-%s-%s.txt' if listing else '%s-%s') % (parts[2].lower(), name))
                    args = ['ls', '-l'] if listing else ['cat', '--loose']
                    try:
                        with open(target, 'wb') as f:
                            r = subprocess.run([str(tool)] + args + ['--exe', str(game / EXE),
                                                                     str(archive) if inner == '.' else '%s/%s' % (archive, inner)],
                                               cwd=str(out), stdout=f, stderr=log, timeout=300,
                                               creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                        note = 'exit %s, %d bytes, sha256 %s' % (r.returncode, target.stat().st_size, sha(target)[:16])
                        done += 1
                    except (OSError, subprocess.SubprocessError) as e:
                        note = 'failed: %s' % e
                log.write(('== rpf %s %s %s: %s\n' % (parts[1].lower(), parts[2].lower(), inner, note)).encode())
            elif (len(parts) in (4, 5) and parts[0].lower() == 'rpf' and parts[1].lower() == 'grab'
                    and parts[2].lower() in ('copy', 'stock') and tool.is_file()):
                # every entry (or those of one kind) of one nested archive, as loose files in a zip. Read only.
                inner, ext = parts[3].replace('\\', '/').strip('/'), (parts[4].lower() if len(parts) == 5 else '*')
                stock = parts[2].lower() == 'stock'
                archive = (game / 'levels.rpf') if stock or not (play / 'mods' / 'rpf' / 'levels.rpf').is_file() else (play / 'mods' / 'rpf' / 'levels.rpf')     # a copy without blocks has no archive of its own
                note = 'refused'
                if (archive.is_file() and inner.endswith('.rpf') and '..' not in inner and len(inner) < 300 and (ext == '*' or ext.isalnum())
                        and all(c.isalnum() or c in '/._-+' for c in inner)):
                    (out / 'entries').mkdir(exist_ok=True)
                    target = out / 'entries' / ('grab-%s-%s-%s.zip' % (parts[2].lower(), inner.rsplit('/', 1)[-1], ext.replace('*', 'all')))
                    try:
                        note = '%s, %d bytes' % (rpf_grab(tool, game, '%s/%s' % (archive, inner), ext, target), target.stat().st_size)
                        done += 1
                    except (OSError, subprocess.SubprocessError) as e:
                        note = 'failed: %s' % e
                log.write(('== rpf grab %s %s %s: %s\n' % (parts[2].lower(), inner, ext, note)).encode())
            elif len(parts) >= 3 and parts[0].lower() == 'seek' and tool.is_file():
                # entries by their numbers, wherever they lie in one of the game's own archives: looks through every archive inside it. Read only.
                first, want = parts[1].replace('\\', '/').strip('/'), {q.lower() for q in parts[2:] if len(q) == 16 and all(c in '0123456789abcdef' for c in q.lower())}
                note, looked, got = 'refused', 0, []
                if first.lower().endswith('.rpf') and '..' not in first and all(c.isalnum() or c in '/._-' for c in first) and (game / first).is_file() and want:
                    (out / 'entries').mkdir(exist_ok=True)
                    flags, todo = dict(creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0)), [first]
                    while todo and want and looked < 3000:
                        spec, looked = todo.pop(), looked + 1
                        try:
                            r = subprocess.run([str(tool), 'ls', '-l', '--exe', str(game / EXE), '%s/%s' % (game, spec)], capture_output=True, timeout=120, **flags)
                        except (OSError, subprocess.SubprocessError):
                            continue
                        for w in r.stdout.decode('utf-8', 'replace').splitlines():
                            name = w.split()[-1].rsplit('/', 1)[-1] if w.strip() else ''
                            if name.lower().endswith('.rpf'):
                                todo.append('%s/%s' % (spec, name))
                            elif name.split('.')[0].lower() in want:
                                want.discard(name.split('.')[0].lower())
                                for way in (['--loose'], []):
                                    q = subprocess.run([str(tool), 'cat', *way, '--exe', str(game / EXE), '%s/%s/%s' % (game, spec, name)], capture_output=True, timeout=120, **flags)
                                    if q.returncode == 0 and q.stdout:
                                        (out / 'entries' / ('seek-' + name)).write_bytes(q.stdout)
                                        got.append('%s/%s %d' % (spec, name, len(q.stdout)))
                                        done += 1
                                        break
                    note = '%d archives looked through, %d found, %d not\n   %s' % (looked, len(got), len(want), '\n   '.join(got + sorted(want)))
                log.write(('== seek %s: %s\n' % (first, note)).encode())
            elif len(parts) == 2 and parts[0].lower() == 'set' and parts[1].replace('-', '').isalnum() and tool.is_file():
                try:
                    note = run_set(tool, game, out, parts[1])
                    done += 1
                except (OSError, ValueError, KeyError, zipfile.BadZipFile) as e:
                    note = 'failed: %s' % e
                log.write(('== set %s: %s\n' % (parts[1], note)).encode('utf-8', 'replace'))
            elif len(parts) == 2 and parts[0].lower() == 'find' and tool.is_file() and all(c.isalnum() or c in '_-./*' for c in parts[1]):
                # which archive of the game holds an entry: a list, into texture-check\entries. Read only.
                (out / 'entries').mkdir(exist_ok=True)
                target = out / 'entries' / ('find-%s.txt' % ''.join(c if c.isalnum() or c in '_-' else '_' for c in parts[1]))
                try:
                    with open(target, 'wb') as f:
                        r = subprocess.run([str(tool), 'find', '--exe', str(game / EXE), str(game), parts[1]], cwd=str(out), stdout=f, stderr=log,
                                           timeout=900, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                    note = 'exit %s, %d bytes' % (r.returncode, target.stat().st_size)
                    done += 1
                except (OSError, subprocess.SubprocessError) as e:
                    note = 'failed: %s' % e
                log.write(('== find %s: %s\n' % (parts[1], note)).encode())
            elif len(parts) == 2 and tool.is_file() and (parts[0].lower() == 'native' and len(parts[1]) == 16 and all(c in '0123456789abcdefABCDEF' for c in parts[1])
                    or parts[0].lower() == 'catalog' and parts[1].lower() in ('items', 'weapons', 'props', 'interiors')):
                # how the game's own scripts use one of its calls, or one of its lists: into texture-check\\entries. Read only.
                (out / 'entries').mkdir(exist_ok=True)
                target = out / 'entries' / ('%s-%s.txt' % (parts[0].lower(), parts[1].lower()))
                order = ['refs-native', '--exe', str(game / EXE), str(game), '0x' + parts[1].upper()] if parts[0].lower() == 'native' else ['catalog', '--exe', str(game / EXE), parts[1].lower(), str(game)]
                try:
                    with open(target, 'wb') as f:
                        r = subprocess.run([str(tool)] + order, cwd=str(out), stdout=f, stderr=log, timeout=900, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                    note = 'exit %s, %d bytes' % (r.returncode, target.stat().st_size)
                    done += 1
                except (OSError, subprocess.SubprocessError) as e:
                    note = 'failed: %s' % e
                log.write(('== %s %s: %s\n' % (parts[0].lower(), parts[1], note)).encode())
            elif len(parts) == 3 and parts[0].lower() == 'game' and parts[1].lower() in ('ls', 'cat') and tool.is_file():
                # any archive of the game's own ("base.rpf/data/..."): a listing, or one entry, into texture-check\entries. Read only.
                inner, note = parts[2].replace('\\', '/').strip('/'), 'refused'
                first = inner[:inner.lower().find('.rpf') + 4]
                if ('.rpf' in inner.lower() and '..' not in inner and len(inner) < 300 and all(c.isalnum() or c in '/._-+' for c in inner)
                        and (game / first).is_file()):
                    (out / 'entries').mkdir(exist_ok=True)
                    listing = parts[1].lower() == 'ls'
                    target = out / 'entries' / ('game-%s%s' % (inner.rsplit('/', 1)[-1], '.txt' if listing else ''))
                    for way in ([['ls', '-l']] if listing else [['cat', '--loose'], ['cat']]):
                        try:
                            with open(target, 'wb') as f:
                                r = subprocess.run([str(tool)] + way + ['--exe', str(game / EXE), '%s/%s' % (game, inner)], cwd=str(out), stdout=f,
                                                   stderr=log, timeout=300, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                            note = '%s: exit %s, %d bytes' % (' '.join(way), r.returncode, target.stat().st_size)
                            if r.returncode == 0 and target.stat().st_size:
                                done += 1
                                break
                        except (OSError, subprocess.SubprocessError) as e:
                            note = 'failed: %s' % e
                log.write(('== game %s %s: %s\n' % (parts[1].lower(), inner, note)).encode())
            elif (len(parts) in (3, 4) and parts[0].lower() == 'ttdb' and parts[1].lower() in ('ls', 'head', 'tex') and '..' not in parts[2]
                    and all(c.isalnum() or c in '/._-' for c in parts[2])):
                # any picture store of the game's own (data\\ttdb\\...): the files of a folder, a store's tables, one picture. Read only.
                here, note = game / 'data' / 'ttdb' / parts[2].strip('/'), 'refused'
                try:
                    if parts[1].lower() == 'ls' and here.is_dir():
                        note = '; '.join('%s %d' % (f.name, f.stat().st_size) for f in sorted(here.iterdir()))
                        done += 1
                    elif parts[1].lower() == 'head' and here.is_file():
                        (out / 'head').mkdir(exist_ok=True)
                        note = store_head(here, out / 'head' / ('stock-%s.bin' % here.stem))
                        done += 1
                    elif parts[1].lower() == 'tex' and here.is_file() and len(parts) == 4 and len(parts[3]) == 16 and tool.is_file():
                        (out / 'stock').mkdir(exist_ok=True)
                        r = subprocess.run([str(tool), 'convert', '%s/%s' % (here, parts[3].lower()), '-o', str(out / 'stock')], cwd=str(game), stdout=log,
                                           stderr=subprocess.STDOUT, timeout=180, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                        note = 'exit %s' % r.returncode
                        done += 1
                except (OSError, subprocess.SubprocessError) as e:
                    note = 'failed: %s' % e
                log.write(('== ttdb %s %s: %s\n' % (parts[1].lower(), ' '.join(parts[2:]), note)).encode())
            elif len(parts) == 3 and parts[0].lower() == 'game' and parts[1].lower() == 'convert' and tool.is_file():
                # one entry of any archive of the game's own in a form that can be read (XML, glTF), into texture-check\\entries\\converted. Read only.
                inner, note = parts[2].replace('\\', '/').strip('/'), 'refused'
                first = inner[:inner.lower().find('.rpf') + 4]
                if ('.rpf' in inner.lower() and '..' not in inner and len(inner) < 300 and all(c.isalnum() or c in '/._-+' for c in inner)
                        and (game / first).is_file()):
                    target = out / 'entries' / 'converted'
                    target.mkdir(parents=True, exist_ok=True)
                    try:
                        r = subprocess.run([str(tool), 'convert', '--exe', str(game / EXE), '%s/%s' % (game, inner), '-o', str(target)], cwd=str(out), stdout=log,
                                           stderr=subprocess.STDOUT, timeout=600, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                        note = 'exit %s' % r.returncode
                        done += 1
                    except (OSError, subprocess.SubprocessError) as e:
                        note = 'failed: %s' % e
                log.write(('== game convert %s: %s\n' % (inner, note)).encode())
            elif (len(parts) in (2, 3) and parts[0].lower() == 'toolhelp' and tool.is_file()
                    and all(w in ('cat', 'ls', 'info', 'find', 'refs', 'convert', 'extract', 'mod', 'fit', 'verify', 'pack', 'check',
                                  'install', 'live') for w in parts[1:])):
                log.write(('== tool %s --help\n' % ' '.join(parts[1:])).encode())
                log.flush()
                try:
                    subprocess.run([str(tool)] + parts[1:] + ['--help'], cwd=str(out), stdout=log, stderr=subprocess.STDOUT, timeout=60,
                                   creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                    done += 1
                except (OSError, subprocess.SubprocessError) as e:
                    log.write(('failed: %s\n' % e).encode())
            elif parts[0].lower() == 'promote' and len(parts) == 3 and parts[1].isalnum() and parts[2] in ('stream', 'stream-with-stores'):
                # a tested set of model files becomes this folder's fixed files: "promote <set> stream|stream-with-stores"
                log.write(('== promote %s to %s\n' % (parts[1], parts[2])).encode())
                source, dest, stream, n = BASE / 'stream-tests' / parts[1], BASE / parts[2], play / WORLD / 'stream', 0
                try:
                    files = sorted(source.glob('*.zdr'))
                    for f in files:
                        with open(f, 'rb') as h:
                            head = h.read(16)
                        if head[:4] != b'RSC8' or not (stream / f.name).is_file() or f.stat().st_size != (stream / f.name).stat().st_size:
                            raise Stop('%s does not fit its model' % f.name)
                    dest.mkdir(exist_ok=True)
                    for f in files:
                        shutil.copyfile(f, dest / f.name)
                        n += 1
                    log.write(('  %d model files copied\n' % n).encode())
                    done += 1
                except (OSError, Stop) as e:
                    log.write(('promote failed after %d files: %s\n' % (n, e)).encode('utf-8', 'replace'))
            elif parts[0].lower() == 'stores' and len(parts) <= 2:
                try:
                    if store_jobs(local, play, game, src, parts, log):
                        done += 1
                except (OSError, Stop) as e:
                    log.write(('stores job failed: %s\n' % e).encode('utf-8', 'replace'))
            elif len(parts) == 1 and parts[0].lower() == 'toolinfo' and tool.is_file():
                for arg in ('--version', '--help'):
                    log.write(('== tool %s\n' % arg).encode())
                    log.flush()
                    try:
                        subprocess.run([str(tool), arg], cwd=str(out), stdout=log, stderr=subprocess.STDOUT, timeout=60,
                                       creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
                    except (OSError, subprocess.SubprocessError) as e:
                        log.write(('failed: %s\n' % e).encode())
                done += 1
            else:
                log.write(('skipped: %s\n' % line[:80]).encode())
    try:
        (local / 'tool-request.txt').write_text('done %s (%d jobs)\n' % (datetime.datetime.now().isoformat(timespec='seconds'), done),
                                                encoding='utf-8')
    except OSError:
        pass
    say('Done: %d jobs. Results are in %s' % (done, out))


def guest_counts(hook_log):
    """How the floor plugin's people fared in this run, from ViceHook.log."""
    made = up = shown = gone = 0
    try:
        with open(hook_log, 'r', encoding='utf-8', errors='replace') as f:
            for line in f:
                if '41Q arrival ' in line:
                    made += 1
                    who = line.split('41Q arrival ', 1)[1].lstrip()
                    # Swimmers log their height against a request that is already lowered by the metre.
                    if not who.startswith('SW') and ('initial dz Some(0.99' in line or 'initial dz Some(1.0' in line):
                        up += 1
                elif 'Guests41Q ' in line:
                    if line.rstrip().endswith('standing at post'):
                        shown += 1
                    elif line.rstrip().endswith('departed'):
                        gone += 1
    except OSError:
        return None
    return made, up, shown, gone


def seed_saves(seed, data):
    src = seed / TITLE / 'saves'
    files = [p for p in src.rglob('*') if p.is_file()]
    if not files or len(files) > 20000 or sum(p.stat().st_size for p in files) > 2 ** 31:
        raise Stop('The test save folder looks wrong: %s' % src)
    for p in files:
        if p.suffix.lower() in PROGRAMS:
            raise Stop('The test save folder holds a program: %s' % p.name)
        d = data / TITLE / 'saves' / p.relative_to(src)
        d.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(p, d)
    return len(files)


PROGRAMS = ('.dll', '.exe', '.cmd', '.asi', '.bat', '.ps1', '.lnk')
SAVES_KEPT = 8                        # this many older states of the own progress stay beside the present one


def save_files(home):
    """The files of a data folder's saves when they are fit to be copied (no programs, not endless), else an empty list."""
    src = Path(home) / TITLE / 'saves'
    try:
        files = sorted(p for p in src.rglob('*') if p.is_file()) if src.is_dir() else []
        if len(files) > 20000 or sum(p.stat().st_size for p in files) > 2 ** 31 or any(p.suffix.lower() in PROGRAMS for p in files):
            return []
    except OSError:
        return []
    return files


def save_sums(home):
    src = Path(home) / TITLE / 'saves'
    return {p.relative_to(src).as_posix(): sha(p) for p in save_files(home)}


def swap_in(a, b):
    """Renames a folder. A virus scanner may hold a fresh file for a moment, so it is tried for a few seconds."""
    for k in range(20):
        try:
            os.replace(a, b)
            return
        except PermissionError:
            if k == 19:
                raise
            time.sleep(0.25)


def put_saves(source, target):
    """A checked copy of a data folder's saves at "target": all of it or nothing. The source is only read. Returns the number of files."""
    src, part = Path(source) / TITLE / 'saves', target.with_name(target.name + '.part')
    shutil.rmtree(part, ignore_errors=True)
    want = save_sums(source)
    for name in want:
        d = part / TITLE / 'saves' / name
        d.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src / name, d)
    if not want or save_sums(part) != want or save_sums(source) != want:      # read twice: nobody was writing meanwhile
        shutil.rmtree(part, ignore_errors=True)
        return 0
    swap_in(part, target)
    return len(want)


def step_aside(home):
    """The present state of the own progress is put away under its time. The newest few of them stay."""
    now = home / 'now'
    if now.is_dir():
        name = datetime.datetime.now().strftime('before-%Y%m%d-%H%M%S')
        old, k = home / name, 1
        while old.exists():
            k += 1
            old = home / ('%s-%d' % (name, k))
        swap_in(now, old)
    kept = sorted(p for p in home.iterdir() if p.is_dir() and p.name.startswith('before-') and not p.name.endswith('.part'))
    for p in kept[:-SAVES_KEPT]:
        shutil.rmtree(p, ignore_errors=True)


def bring_home(local, run):
    """After a game with the own progress: the run's saves become what the next start goes on from. Says what it did."""
    home, note = local / 'MySave', run / 'own-progress.json'
    try:
        info = read_json(note)
    except (OSError, ValueError):
        return ''
    if info.get('home'):
        return ''
    want = save_sums(run / 'data')
    if not want:
        said = 'Your progress of this game could not be read. The next start goes on from the one before.'
    elif want == save_sums(home / 'now'):
        said = 'Nothing new was saved in this game.'
    else:
        fresh = home / 'next'
        shutil.rmtree(fresh, ignore_errors=True)
        if put_saves(run / 'data', fresh):
            step_aside(home)
            swap_in(fresh, home / 'now')
            said = 'Your progress is kept. The next start goes on from here.'
        else:
            said = 'Your progress of this game could not be copied. It is still in ' + str(run / 'data')
    info.update(home=datetime.datetime.now().isoformat(timespec='seconds'), said=said)
    note.write_text(json.dumps(info, indent=1), encoding='utf-8')
    return said


def own_progress(local):
    """Local\\my-save.txt lets normal starts go on with the player's own progress; test runs never use it. Its first line is the
    data folder of the player's own VODKA (only read) or "off". The first start copies the saves from there to Local\\MySave, and
    every later one goes on from the state the last game left. Two more lines work once for each new word:
      again = WORD               take the saves of the own VODKA once more
      from = before-... WORD     go back to that older state in Local\\MySave
    Returns the folder to start from and what to say, or (None, '')."""
    try:
        lines = [x.strip() for x in (local / 'my-save.txt').read_text(encoding='utf-8-sig').splitlines() if x.strip() and not x.strip().startswith('#')]
    except (OSError, UnicodeDecodeError):
        return None, ''
    if not lines or lines[0].lower() == 'off':
        return None, ''
    asked = dict((k.strip().lower(), v.strip()) for k, _, v in (x.partition('=') for x in lines[1:]))
    home, now = local / 'MySave', local / 'MySave' / 'now'
    home.mkdir(parents=True, exist_ok=True)
    for run in sorted((local / 'Runs').glob('*/own-progress.json')):          # a game whose end this script did not see (the PC went off)
        bring_home(local, run.parent)
    try:
        done = read_json(home / 'done.json')
    except (OSError, ValueError):
        done = {}
    said = 'Your own progress goes on where you left it.'
    old = home / (asked.get('from', '').split() or ['?'])[0]
    if not now.is_dir() or (asked.get('again') and asked['again'] != done.get('again')):
        source, fresh = Path(lines[0]), home / 'next'
        shutil.rmtree(fresh, ignore_errors=True)
        if put_saves(source, fresh):
            step_aside(home)
            swap_in(fresh, now)
            said = 'Your main save was copied in. Your main itself stays as it is.'
        elif now.is_dir():
            said = 'Your main save could not be read. Going on where you left off here.'
        else:
            return None, 'Your main save could not be read, so this start uses the test save: ' + str(source / TITLE / 'saves')
    elif asked.get('from') and asked['from'] != done.get('from') and old.name.startswith('before-') and save_files(old):
        fresh = home / 'next'
        shutil.rmtree(fresh, ignore_errors=True)
        if put_saves(old, fresh):
            step_aside(home)
            swap_in(fresh, now)
            said = 'Your progress is back at the state of ' + old.name[7:]
    done.update({k: asked[k] for k in ('again', 'from') if asked.get(k)})
    (home / 'done.json').write_text(json.dumps(done, indent=1), encoding='utf-8')
    return now, said


def cache_dir(local):
    """The shader cache of this copy, or one that this PC named in Local\\where.json."""
    own, named = local / 'Cache', chosen().get('cache')
    if own.is_dir() and any(own.iterdir()):
        return own
    # "dstorage" is unpacked game data that VODKA reads in place of the archives: another copy's must not stand in for ours
    if named and (Path(named) / 'pipelines').is_dir() and not (Path(named) / 'dstorage').is_dir():
        return Path(named)
    own.mkdir(parents=True, exist_ok=True)
    return own


def session_env(play, game, data, cache):
    env = os.environ.copy()
    for key in list(env):
        if key.startswith(('LARP_', 'VICTORY_', 'VICERPF_', 'VICEHOOK_')):
            env.pop(key, None)
    env.update(VICTORY_HOME=str(play), LARP_MODS_DIR=str(play / 'mods'), LARP_DATA_DIR=str(data),
               LARP_CACHE_DIR=str(cache), LARP_DLSS_PATH=str(play / 'dlss'),
               LARP_STREAMLINE_DIR=str(play / 'streamline'), LARP_SHADER_REPLACE_DIR=str(play / 'shader-replace'),
               LARP_GAME_DIR=str(game), LARP_RESOLUTION='1920x1080', LARP_FRAME_RATE='60',
               LARP_ASYNC_COMPUTE='1', LARP_HOST_RAM_FLOOR_MB='1024', VICERPF_MODS_SIGNATURE='on')
    # the picture as the owner of this PC wants it: Local\picture.txt, a line each, for example "frame generation = 2x"
    named = {'frame generation': ('LARP_FRAME_GENERATION', r'off|[234]x'), 'resolution': ('LARP_RESOLUTION', r'\d{3,5}x\d{3,5}'),
             'frame rate': ('LARP_FRAME_RATE', r'\d{2,3}')}
    try:
        lines = (play.parent / 'picture.txt').read_text(encoding='utf-8-sig').lower().splitlines()
    except (OSError, UnicodeDecodeError):
        lines = []
    for line in lines:
        key, _, value = (x.strip() for x in line.partition('='))
        if key in named and re.fullmatch(named[key][1], value):
            env[named[key][0]] = value
    cmd = [str(play / 'vodka.exe'), 'run', str(game / EXE), '--execute', '--console', 'series-s', '--', '-skipToIIS']
    return env, cmd


def own_settings(local, data):
    """VODKA's settings as the owner of this PC wants them for the resort: Local\\settings.ini goes into each run's data
    folder (every run starts with a fresh one). VODKA adds the rest itself and leaves out what it does not know."""
    own = local / 'settings.ini'
    try:
        text = own.read_text(encoding='utf-8-sig') if own.is_file() and own.stat().st_size < 100_000 else ''
    except (OSError, UnicodeDecodeError):
        text = ''
    if '=' not in text:
        return 0
    n = 0
    for d in sorted(data.iterdir()) if data.is_dir() else []:
        if d.is_dir() and re.fullmatch(r'[0-9A-Fa-f]{8}', d.name) and not (d / 'settings.ini').is_file():
            (d / 'settings.ini').write_text(text, encoding='utf-8')
            n += 1
    if n:
        say('Your picture settings for the resort are in (Local\\settings.ini).')
    return n


VODKA_FILES = ('SDL3.dll', 'LICENSE', 'sdl3-license.txt')
VODKA_DIRS = ('D3D12', 'dlss', 'streamline', 'shader-replace', 'licenses')


def take_program(src, dst):
    """VODKA's own files from one folder into another. Folders are swapped whole, nothing of them is ever half there."""
    dst.mkdir(parents=True, exist_ok=True)
    for d in VODKA_DIRS:
        if not (src / d).is_dir():
            continue
        part, old = dst / (d + '.part'), dst / (d + '.old')
        for x in (part, old):
            if x.exists():
                shutil.rmtree(x)
        shutil.copytree(src / d, part)
        if (dst / d).exists():
            (dst / d).rename(old)
        part.rename(dst / d)
        shutil.rmtree(old, ignore_errors=True)
    # the program itself goes last, it is what the next look compares; in the play folder it is always called vodka.exe
    for f, n in [(src / n, n) for n in VODKA_FILES] + [(program(src), 'vodka.exe')]:
        if f and f.is_file():
            shutil.copy2(f, dst / (n + '.part'))
            os.replace(dst / (n + '.part'), dst / n)


def copy_many(src, dst):
    """A folder with very many small files into another one: with Windows' own copier, many at once, where there is one."""
    tool = Path(os.environ.get('SystemRoot', r'C:\Windows')) / 'System32' / 'robocopy.exe'
    if os.name == 'nt' and tool.is_file():
        try:
            rc = subprocess.run([str(tool), str(src), str(dst), '/E', '/MT:32', '/R:1', '/W:1', '/NFL', '/NDL', '/NJH', '/NJS', '/NP'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=3600).returncode
            if rc < 8:
                return
        except (OSError, subprocess.SubprocessError):
            pass
    shutil.copytree(src, dst, dirs_exist_ok=True)


def other_vodka(local, play):
    """Local\\vodka.txt names the folder of another VODKA, for example the one the player keeps up to date with its launcher: its program
    files go into the play folder. The ones that were there stay in Local\\VODKA-before\\<sum>, with the prepared shaders of that time.
    The name of such a folder in vodka.txt brings them back."""
    try:
        named = (local / 'vodka.txt').read_text(encoding='utf-8-sig').strip().splitlines()[0].strip().strip('"')
    except (OSError, IndexError, UnicodeDecodeError):
        return None
    before = local / 'VODKA-before'
    src = Path(named) if Path(named).is_absolute() else before / named
    if not program(src):
        return 'the folder named in vodka.txt holds no VODKA, nothing was changed'
    now, wanted = sha(play / 'vodka.exe'), sha(program(src))
    if now == wanted:
        return None
    keep, cache, back = before / now[:12], local / 'Cache', before / wanted[:12] / 'cache'
    names = [d for d in ('pipelines', 'shaders', 'images') if (cache / d).is_dir()]
    if not program(keep):
        take_program(play, keep)
    if back.is_dir() and any(back.iterdir()):           # it was here before: its shaders come back and the present ones wait in their place
        for d in names:
            shutil.rmtree(keep / 'cache' / d, ignore_errors=True)
            (keep / 'cache').mkdir(parents=True, exist_ok=True)
            (cache / d).rename(keep / 'cache' / d)
        for d in list(back.iterdir()):
            d.rename(cache / d.name)
    elif not (keep / 'cache').is_dir():                  # a new one goes on with the shaders of the one so far
        need = sum(os.path.getsize(os.path.join(a, f)) for d in names for a, _, fs in os.walk(cache / d) for f in fs)
        if need + 20 * 10 ** 9 < shutil.disk_usage(str(local)).free:
            say('Keeping the prepared shaders of the VODKA so far (%.1f GB)...' % (need / 1e9))
            for d in names:
                copy_many(cache / d, keep / 'cache' / d)
    take_program(src, play)
    return 'taken from %s. The one so far is kept as %s' % (src, now[:12])


def summarize(run, mods, fixed, plugins, rc, started, areas=(), new=(), blocks=()):
    """What the loader said about the map files, in a few lines."""
    lines = ['Legendary Resort, team build of ' + VERSION, 'Run ' + run.name, 'Exit ' + hex(rc & 0xFFFFFFFF)]
    lines += ['Plugin ' + p for p in plugins]
    log = ''
    for name in ('vicerpf_mods.log', 'ViceHook.log'):
        p = mods / name
        if p.is_file() and p.stat().st_mtime >= started - 2:
            shutil.copyfile(p, run / name)
            if name == 'vicerpf_mods.log':
                log = p.read_text(encoding='utf-8', errors='replace')
    seen, replaced, added = set(), set(), set()
    for line in log.splitlines():
        if not line.startswith('stream ') or ': ' not in line:
            continue
        head, what = line.split(': ', 1)
        name = head.replace('/', '\\').rsplit('\\', 1)[-1].lower()
        if what.startswith('replaces '):
            replaced.add(name)
            seen.add(name)
        elif what.startswith('added'):
            added.add(name)
            seen.add(name)
    lines.append('Map files the loader used: %d of 120 (%d replaced a game file directly, %d added first)'
                 % (len(seen - set(areas) - set(new)), len(replaced - added - set(areas) - set(new)), len(added - set(areas) - set(new))))
    if new:
        lines.append('New models the loader took in: %d of %d' % (len(seen & set(new)), len(new)))
    for name in areas:
        lines.append('Corrected area file %s: %s' % (name, 'used' if name in replaced else 'NOT USED (see the loader log)'))
    for name in blocks:
        mine = [line for line in log.splitlines() if line.startswith('patch ') and name + '.bin: ' in line]
        state = ('used' if any(': used,' in line for line in mine) else
                 'ready, not read in this run' if mine and ': ready,' in mine[-1] else
                 'NOT USED (%s)' % (mine[-1].split('.bin: ', 1)[1][:160] if mine else 'not in the loader log'))
        lines.append('Water and parking block %s: %s' % (name, state))
    for name in fixed:
        state = 'used' if name.lower() in seen else 'NOT SEEN in the loader log'
        lines.append('Fixed file %s: %s' % (name, state))
    try:
        held = json.loads((mods / 'loose' / 'Legendary41Q' / 'g' / 'data' / 'ttdb' / 'maps' / STORE_MARK).read_text(encoding='utf-8'))
        lines.append("Material stores with our pictures: %s" % ', '.join('%s (%d)' % (k[10:11], len(v)) for k, v in sorted(held.items())))
    except (OSError, ValueError):
        pass
    counts = guest_counts(run / 'ViceHook.log')
    if counts:
        lines.append('Staff and guests: %d created (%d of them a metre above their place), %d shown standing, %d removed'
                     % counts)
    game_log = run / 'game.log'
    if game_log.is_file():
        text = game_log.read_text(encoding='utf-8', errors='replace')
        for line in text.splitlines():
            if 'unhandled exception' in line:
                lines.append(line.strip()[:200])
                break
    (run / 'Summary.txt').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    return lines


def main():
    say('LEGENDARY RESORT    /    TEAM BUILD %s\n' % VERSION)
    if sys.maxsize < 2 ** 32:
        raise Stop('This needs 64-bit Python (use the .cmd beside this file).')
    local = BASE / 'Local'
    play = local / 'Play'
    jobs = tools_asked(local)
    if jobs is not None:
        run_tools(local, play, jobs)
        sys.exit(77)                      # the .cmd closes its window without waiting for a key
    if vodka_running():
        if close_asked(local):
            say('There is a request to close the running test copy. Asking its window to close (as Alt+F4 does)...')
            say('Closed.' if close_copy(local, play) else 'It is still open. Close the game window yourself.')
            return
        raise Stop('VODKA is open. Close the game normally, then start this again.')
    local.mkdir(exist_ok=True)
    drive = find_base()
    src, game = source_paths(drive)
    if not (play / 'vodka.exe').is_file():
        build_play(src, play)
    changed = other_vodka(local, play)
    if changed:
        say('VODKA of this copy: ' + changed)
    n = assemble(src, game)
    if n:
        say('Map files made from your own game: %d' % n)
    test = test_asked(local)
    options = test_options(local) if test else [w.lower() for w in sys.argv[1:] if w.lower() in ('xmas', 'noxmas', 'nye', 'nonye')]     # the season, by hand
    if not christmas(options):
        options = [*options, 'noxmas']
    if not new_year(options):
        options = [*options, 'nonye']
    fixed = lay_fix(BASE, play, options) + lay_added(BASE, src, play, options)
    say('Fixed map files in this copy: ' + (', '.join(fixed) if fixed else 'none'))
    if held_back(local, play):
        say('A map file held out for an earlier test run was put back.')
    finishes = ensure_finishes(local, play, game, src)
    say('Corrected surface maps: ' + finishes)
    areas = lay_areas(BASE, src, play, 'noarea' in options)
    say('Corrected area files in this copy: ' + (', '.join(areas) if areas else 'none'))
    moods = lay_common(BASE, src, play, 'nomoods' in options)
    say('Light moods of the rooms in this copy: ' + (', '.join(m.rsplit('/', 1)[-1] for m in moods) if moods else 'none'))
    new = lay_new(BASE, src, play, 'nonew' in options, options)
    say('New models in this copy: %d' % len(new))
    blocks = lay_blocks(BASE, play, game, local, src, bool(test) and 'copy' in options)
    say('Water and parking: %s' % ('%d changed blocks over the game\'s own level archive, no copy of it' % len(blocks) if blocks
                                   else 'the copy of the level archive (for this test run)'))
    left_out = {'noart': 'LegendaryArt41.asi', 'nodoors': 'LegendaryDoors41.asi', 'nolights': 'LegendaryLights41.asi', 'nobar': 'LegendaryPoolBar43.asi',
                'noslots': 'LegendarySlots45.asi', 'nowheels': 'LegendaryRoulette47.asi', 'noneon': 'LegendaryNeonSlots48.asi', 'noroom': 'LegendaryRoom49.asi',
                'nocabinets': 'LegendaryCabinets49.asi', 'novalet': 'LegendaryValet57.asi', 'nohome': 'LegendaryPenthouse62.asi', 'nomusic': 'LegendarySound76.asi',
                'nofountains': 'LegendaryFountains68.asi', 'nofloorsound': 'LegendaryFloor76.asi', 'nowalkers': 'LegendaryWalkers76.asi', 'nomoves': 'LegendaryMoves78.asi', 'noparty': 'LegendaryParty82.asi',
                'nocompany': 'LegendaryCompany84.asi', 'nosuites': 'LegendarySuites85.asi', 'noclub': 'LegendaryClub86.asi', 'noboard': 'LegendaryBoard88.asi', 'nofinal': 'LegendaryFinal87.asi', 'noprom': 'LegendaryPromenade88.asi', 'nooasis': 'LegendaryOasis91.asi', 'novault': 'LegendaryVault92.asi', 'nosteak': 'LegendaryHeadliner89.asi', 'noxmas': 'LegendaryHoliday90.asi', 'nonye': 'LegendaryMidnight93.asi', 'nospa': 'LegendarySpa94.asi', 'noshop': 'LegendaryBoutique95.asi', 'nolanes': 'LegendaryLanes96.asi', 'noarcade': 'LegendaryArcade99.asi', 'nosky': 'LegendarySky107.asi', 'novenues': 'LegendaryVenues114.asi', 'nocabin': 'LegendaryLift114.asi', 'noplaces': 'LegendaryVenues125.asi', 'nogift': 'LegendaryGift157.asi'}
    plugins = lay_plugins(BASE, src, play, 'loader' in options, [left_out[w] for w in options if w in left_out] + [w for w in options if w == 'bench'])
    for p in plugins:
        say('Plugin ' + p)
    sounds = lay_sounds(BASE, play)
    say('Sounds of tables, pool, penthouse and sportsbook: %d' % sounds)
    say('Music of the resort: ' + lay_music(src, play))
    if test:                              # a request is used once, whatever happens next
        try:
            (local / 'test-request.txt').write_text('done %s (set %s)\n'
                                                    % (datetime.datetime.now().isoformat(timespec='seconds'), test),
                                                    encoding='utf-8')
        except OSError:
            pass
    plain = bool(test) and test.upper() == 'OWN'         # the normal files; only the first screen passes by itself
    try:
        back, tests = lay_tests(BASE, src, play, None if plain else test, options)
    except Stop:
        lay_tests(BASE, src, play, None, options)  # a test set that does not fit: everything back to normal first
        raise
    if back and (plain or not test):
        say('Model files of an earlier test put back: %d' % len(back))
    if plain:
        say('\nA start with the normal files. The first screen passes by itself.\n')
    elif test:
        if not tests:
            raise Stop('Test set %s has no model files in stream-tests. Nothing was started.' % test)
        say('\nTEST SET %s is active for THIS RUN ONLY: %d model files are swapped for a check.' % (test, len(tests)))
        say('Parts of the resort will look wrong on purpose. The normal files come back when the game closes.\n')
    held = hold_out(local, play, HOLDABLE) if test and 'nospr' in options else []
    if held:
        say('For this run the game uses its own %s (the build\'s is held out and comes back afterwards).' % ', '.join(held))
    seed = choose_save(drive, game)
    warm_cache(drive, game, seed, local / 'Cache')
    run = local / 'Runs' / (datetime.datetime.now().strftime('%Y%m%d-%H%M%S') + '-' + os.urandom(3).hex())
    data = run / 'data'
    data.mkdir(parents=True)
    mine, said = None, ''
    if not test or 'mysave' in options:                   # a test run with "mysave" starts from it and never changes it
        try:
            mine, said = own_progress(local)
        except OSError as e:
            said = 'Your own progress could not be read (%s), so this start uses the test save. Nothing of yours was changed.' % e
    for w in options if test else ():
        if w.startswith('run:') and save_files(local / 'Runs' / Path(w[4:]).name / 'data'):
            mine, said = local / 'Runs' / Path(w[4:]).name / 'data', 'This test run starts where the run %s ended.' % Path(w[4:]).name
    if said:
        say(said)
    if mine:
        n = seed_saves(mine, data)
        if not test:
            (run / 'own-progress.json').write_text(json.dumps({'files': n, 'start': datetime.datetime.now().isoformat(timespec='seconds'), 'said': said}, indent=1),
                                                   encoding='utf-8')
    elif seed:
        n = seed_saves(seed, data)
        say('Save copied (%d files). Your own saves are not touched.' % n)
    else:
        say('Starting without progress.')
    cache = cache_dir(local)
    own_settings(local, data)
    env, cmd = session_env(play, game, data, cache)
    if 'times' in options:  # test runs only: the emulator writes what the graphics card spends its time on
        env['LARP_CARD_TIMES'] = '1'
    say('Run folder  ' + str(run))
    say('\nOn the first screen HOLD Shift for a moment (or press A on the pad) to continue as PLAYER.')
    say('In the game: press F7 twice to be in the lobby, from anywhere.')
    say('Leave this window open. Close the game normally when you are done.\n')
    started = time.time()
    with open(run / 'game.log', 'xb') as err, open(run / 'game.stdout', 'xb') as out:
        proc = subprocess.Popen(cmd, cwd=str(play), env=env, stdout=out, stderr=err)
        asked, hard = 0, False
        console, presses, in_world = play / 'mods' / 'ViceConsole.log', 0, False
        while True:
            try:
                rc = proc.wait(timeout=4)
                break
            except subprocess.TimeoutExpired:
                # A test run asked for passes the first screen by itself (nobody is at the PC to press A).
                if test and not in_world and 60 < time.time() - started < 900:
                    try:
                        in_world = console.stat().st_mtime > started
                    except OSError:
                        in_world = False
                    if not in_world and press_a_if_front(proc.pid):
                        presses += 1
                        if presses == 1:
                            say('Test run: the launcher holds A on the first screen by itself until the game is in the world.')
                # An unattended test can be ended by writing Local\close-request.txt ("close").
                if asked and hard and time.time() - asked > 12:      # a test game that does not hear it, for an unattended test only
                    ask_to_close(proc.pid, True)
                    hard = False
                if not asked and close_asked(local):
                    asked, hard = time.time(), close_hard(local) and bool(test)
                    say('Close request: asking the game window to close (as Alt+F4 does).')
                    ask_to_close(proc.pid)
                    try:
                        (local / 'close-request.txt').write_text('done %s (asked the game to close)\n'
                                                                 % datetime.datetime.now().isoformat(timespec='seconds'),
                                                                 encoding='utf-8')
                    except OSError:
                        pass
    time.sleep(1.0)
    lines = summarize(run, play / 'mods', fixed, plugins, rc, started, areas, new, blocks)
    lines.append('Corrected surface maps: %s.' % finishes)
    try:
        with open(run / 'Summary.txt', 'a', encoding='utf-8') as f:
            f.write(lines[-1] + '\n')
    except OSError:
        pass
    if mine and not test:
        try:
            said = bring_home(local, run)
        except OSError as e:
            said = 'Your progress of this game could not be copied (%s). The next start tries again.' % e
        lines.append('Own progress: ' + said)
        try:
            with open(run / 'Summary.txt', 'a', encoding='utf-8') as f:
                f.write(lines[-1] + '\n')
        except OSError:
            pass
    if held:
        note = 'Held out for this run (the game used its own): %s. Put back: %s.' % (', '.join(held), 'yes' if held_back(local, play) == len(held) else 'NOT ALL, the next start does it')
        lines.append(note)
        try:
            with open(run / 'Summary.txt', 'a', encoding='utf-8') as f:
                f.write(note + '\n')
        except OSError:
            pass
    if test:
        try:
            back, _ = lay_tests(BASE, src, play, None)
            note = 'Test set %s was active in this run (%s). Normal model files put back: %d of %d.' % (
                test, ', '.join(n[6:-4] for n in tests), len(back), len(tests))
        except (OSError, Stop) as e:
            note = 'Test set %s was active in this run. Putting the normal files back failed (%s); the next start does it.' % (test, e)
        lines.append(note)
        try:
            with open(run / 'Summary.txt', 'a', encoding='utf-8') as f:
                f.write(note + '\n')
        except OSError:
            pass
    for line in lines:
        say(line)
    say('\nSummary written to ' + str(run / 'Summary.txt'))


if __name__ == '__main__':
    try:
        main()
    except Stop as e:
        say('\nStopped. ' + str(e))
        sys.exit(1)
    except KeyboardInterrupt:
        say('\nStopped.')
        sys.exit(1)
