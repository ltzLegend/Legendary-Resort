"""Optional local shader copy. Adapted from Tester41Q/optional-cache/cache_prep.py."""
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path
import ctypes, os, re, shutil, stat

GIB = 1024**3
INDEX = {"created-pipelines.bin","created-shaders.bin","drawn-pipelines.txt","quad-pipelines.txt"}

def need(value, reason):
    if not value:
        raise RuntimeError(reason)

def ordinary(path):
    s = path.lstat()
    need(not s.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT, f"Linked path refused: {path}")
    return s

def local(path):
    p = Path(path).absolute()
    need(len(p.drive)==2 and '..' not in p.parts and ctypes.windll.kernel32.GetDriveTypeW(p.anchor)==3,
         "Use a local drive and a direct path.")
    for part in (*reversed(p.parents),p):
        if os.path.lexists(part):
            ordinary(part)
    return p.resolve()

def inspect_dir(folder, subtree, files):
    if not os.path.lexists(folder):
        return set()
    need(stat.S_ISDIR(ordinary(folder).st_mode),f"Folder expected: {folder}")
    seen=set()
    with os.scandir(folder) as entries:
        for e in entries:
            s=e.stat(follow_symlinks=False)
            need(not s.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT,
                 f"Linked entry refused: {e.name}")
            if stat.S_ISDIR(s.st_mode):
                if subtree=='pipelines' and e.name=='blobs':
                    inspect_dir(Path(e.path),'pipelines/blobs',files)
                elif subtree in ('shaders','pipelines/blobs') and re.fullmatch('[0-9a-f]{2}',e.name):
                    inspect_dir(Path(e.path),subtree+'/'+e.name,files)
                continue
            if not (stat.S_ISREG(s.st_mode) and s.st_size):
                continue
            if subtree=='pipelines':
                accept=e.name in INDEX
            elif subtree=='pipelines/blobs':
                accept=re.fullmatch(r'warm-manifest-v(?:1|2-[a-f0-9]{64})\.bin',e.name)
            elif subtree.startswith('shaders/'):
                accept=re.fullmatch('[a-f0-9]{62}',e.name)
            else:
                accept=subtree.startswith('pipelines/blobs/') and re.fullmatch('[a-f0-9]{30}',e.name)
            if accept:
                files.setdefault(subtree,{})[e.name]=s.st_size
                seen.add(e.name)
    return seen

def plan(source,kit):
    source=local(source)
    kit=local(kit)
    dest=local(kit/'Local'/'Cache')
    need(source.is_dir() and not (kit.is_relative_to(source) or source.is_relative_to(kit)),
         'Select your separate VODKA cache, outside this kit.')
    groups={}
    inspect_dir(source/'shaders','shaders',groups)
    need(groups,'No recognized shader files in this folder. Choose the cache directory.')
    indices=inspect_dir(source/'pipelines','pipelines',groups)
    need({'created-shaders.bin','created-pipelines.bin'}<=indices,'No matching pipeline index. Choose a prepared cache.')
    for sub in list(groups):
        folder=dest/sub
        local(folder)
        if folder.is_dir():
            with os.scandir(folder) as files:
                for e in files:
                    need(not e.stat(follow_symlinks=False).st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT,
                         f"Linked destination refused: {e.name}")
                    groups[sub].pop(e.name.lower(),None)
        if not groups[sub]:
            del groups[sub]
    return source,dest,groups

def transfer(source,dest,sub,rows):
    src=local(source/sub)
    dst=local(dest/sub)
    need(src.is_relative_to(source) and dst.is_relative_to(dest),'Cache path changed.')
    dst.mkdir(parents=True,exist_ok=True)
    local(dst)
    tmp=dst/('partial-'+os.urandom(12).hex())
    for name,size in rows.items():
        f=src/name
        s=ordinary(f)
        need(stat.S_ISREG(s.st_mode) and s.st_size==size,'Source changed. Close VODKA and retry.')
        with f.open('rb') as inp:
            header=inp.read(64)
            if header.startswith(b'MZ') and len(header)==64:
                inp.seek(int.from_bytes(header[60:64],'little'))
                need(inp.read(4)!=b'PE\x00\x00',f'Unexpected executable header: {name}')
                inp.seek(64)
            out=tmp.open('xb')
            try:
                with out:
                    out.write(header)
                    shutil.copyfileobj(inp,out,1024*1024)
                    need(out.tell()==size and os.fstat(inp.fileno()).st_mtime_ns==s.st_mtime_ns,
                         'Source changed during copy. Close VODKA and retry.')
                # On Windows rename fails if another process created the final file.
                tmp.rename(dst/name)
            finally:
                tmp.unlink(missing_ok=True)
    return len(rows)

def prepare(src,kit,confirm):
    print("Scanning cache. Large folders can take a minute.",flush=True)
    src,dst,groups=plan(src,kit)
    count=sum(map(len,groups.values()))
    if count==0:
        print("All matching files already exist. Existing files left intact.")
        return 0
    amount=sum(((size+4095)//4096)*4096 for group in groups.values() for size in group.values())
    free=shutil.disk_usage(kit).free
    print(f"From {src}\nInto {dst}\n{count:,} missing files. Estimated space {amount/GIB:.2f} GiB. Free {free/GIB:.2f} GiB.")
    need(free>amount+256*1024**2,'Insufficient free space for a cache copy.')
    if confirm("Copy missing shader and pipeline files? [y/N] ").strip().lower() not in ('yes','y'):
        print("Skipping the cache copy.")
        return 0
    # Create parents before concurrent transfers. Windows may resolve a
    # newly created folder with an extended prefix during a mkdir race.
    for sub in sorted(groups,key=lambda x:x.count('/')):
        folder=local(dst/sub)
        need(folder.is_relative_to(dst),'Cache path changed.')
        folder.mkdir(parents=True,exist_ok=True)
        need(local(folder)==folder,'Cache path changed.')
    copied=0
    with ThreadPoolExecutor(max_workers=8) as pool:
        tasks=[pool.submit(transfer,src,dst,sub,rows) for sub,rows in groups.items()]
        try:
            for task in as_completed(tasks):
                copied+=task.result()
                print(f"\rCopied {copied:,} of {count:,}",end='',flush=True)
        finally:
            for task in tasks:
                task.cancel()
    print("\nCache copied. VODKA may still prepare some shaders.")
    return copied


def _ready(path):
    return ((path / 'shaders').is_dir()
            and (path / 'pipelines/created-shaders.bin').is_file()
            and (path / 'pipelines/created-pipelines.bin').is_file())


def _candidates(kit, game, source):
    folders = []
    if source:
        folders.append(Path(source).parent / 'cache')
    folders.extend([game.parent / 'cache', kit.parent / 'cache'])
    if os.environ.get('LOCALAPPDATA'):
        app = Path(os.environ['LOCALAPPDATA'])
        folders.extend([app / 'larp/cache', app / 'vodka/cache'])
    found = []
    for folder in folders:
        try:
            p = local(folder)
            if (p not in found and not p.is_relative_to(kit)
                    and not kit.is_relative_to(p) and _ready(p)):
                found.append(p)
        except (RuntimeError, ValueError, OSError):
            continue
    return found


def optional(kit_root: Path, game: Path, source: Path | None, pick=None) -> int:
    """Called under the launcher's lock, after verifying the kit and closing VODKA."""
    try:
        kit = local(kit_root)
        if _ready(local(kit / 'Local/Cache')):
            return 0
        print("\nFirst launch can take several minutes while VODKA prepares shaders.")
        print("Optional speedup: copy only missing shaders and pipelines from this PC's")
        print("own VODKA 0.8.1 cache with the same graphics settings. No saves or settings.")
        print("You will see a disk estimate before copying. Large copies can also take minutes.")
        folders = _candidates(kit, Path(game), source)
        for n, folder in enumerate(folders, 1):
            print(f"  {n}   {folder}")
        print("  S   Select a cache folder containing shaders and pipelines")
        answer = input("Choose a number or S. Press Enter to skip.  " if folders
                       else "S to select, or press Enter to skip.  ").strip().lower()
        if answer == "s":
            label = "Select your VODKA 0.8.1 cache folder containing shaders and pipelines"
            chosen = pick(label) if pick else input(label + " (paste path)  ").strip().strip('"')
            if not chosen:
                return 0
        elif answer.isdecimal() and 1 <= int(answer) <= len(folders):
            chosen = folders[int(answer)-1]
        else:
            if answer:
                print("Unknown cache selection. Skipping the copy.")
            return 0
        return prepare(Path(chosen), kit, input)
    except (OSError, ValueError, RuntimeError, EOFError) as exc:
        print("Optional cache copy stopped.", exc)
        print("Continuing with local shader preparation.")
        return 0
