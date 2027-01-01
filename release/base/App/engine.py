"""Legendary 41Q-Drive. Build an isolated loose-file test next to this script.
Run through the .cmd files. No downloads or changes to an existing install.
"""
from pathlib import Path
import sys, os, json, hashlib, shutil, subprocess, time, zlib, stat, datetime, re
from contextlib import contextmanager
HOME=Path(__file__).resolve().parent
ROOT=HOME/'Local'
PLAY=ROOT/'Play'
MOD=PLAY/'mods'
WORLD='mods/loose/Legendary41Q'
TITLE='7952987A'
B=4*1024*1024
def require(ok,message):
    if not ok:raise RuntimeError(message)
def hashbytes(b):return hashlib.sha256(b).hexdigest()
def sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def read(path):return json.loads(path.read_bytes())
def clean(path):
    require(not (path.lstat().st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT),'Use an ordinary local folder without junctions or symlinks.')
    return path
def child(root,name):
    require(isinstance(name,str) and bool(name) and not any(c in name for c in ':\\') and not name.startswith('/') and all(x not in ('','.','..') for x in name.split('/')),'Invalid relative file name.')
    p=root/name
    require(p.resolve().is_relative_to(root.resolve()),'File outside test directory.')
    return p
def check(p,expected):
    require(p.is_file(),'Missing file '+p.name)
    clean(p)
    require(sha(p)==expected,'Wrong version or damaged file '+p.name+'. Check 00 Start here.txt.')
    return p
def put(path,content):
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('xb') as f:f.write(content)
def clone(p,out,expected):
    check(p,expected)
    out.parent.mkdir(parents=True,exist_ok=True)
    with p.open('rb') as src,out.open('xb') as dst:shutil.copyfileobj(src,dst,B)
    check(out,expected)
def xor(a,b):
    require(len(a)==len(b),'Change length mismatch.')
    return (int.from_bytes(a,'little')^int.from_bytes(b,'little')).to_bytes(len(a),'little')
def change(name,fp,n):
    blob=check(child(HOME/'changes',name+'.change'),fp).read_bytes()
    d=zlib.decompressobj()
    result=d.decompress(blob,n+1)
    require(len(result)==n and d.eof and not d.unused_data,'Invalid change stream '+name)
    return result
def choose(label,path):
    p=Path(path).resolve(strict=True)
    require(p.is_dir() and not HOME.parent.is_relative_to(p) and not p.is_relative_to(HOME.parent),'Extract the ZIP away from the game and VODKA. Use a new folder.')
    return p
def load():
    info=read(check(HOME/'manifest.json','fb2f9cbe912958f8da9c862c39fe7aebfadb285e417caf67e19bb65ddc5617a9'))
    require(info['id']=='41Q-Drive' and len(info['maps'])==120 and len(info['textures'])==5,'Incomplete manifest.')
    return info
def files(root):
    clean(root)
    for d,folders,names in os.walk(root,onerror=raise_io):
        for f in folders:clean(Path(d)/f)
        for f in names:yield clean(Path(d)/f)
def raise_io(e):raise e
def basecheck(game,info):
    check(game/'game_scarlett_master.exe',info['base'])
    require((game/'levels.rpf').is_file() and (game/'levels.rpf').stat().st_size==info['world_size'],'Use the original game folder for 1.0.2.1.')
def stream(game,tool,records,root):
    folder=root/WORLD/'stream'
    env=dict(os.environ,VICTORY_HOME=str(root))
    for var in ('VICERPF_PLUGINS','VICERPF_NAMES','LARP_MODS_DIR'):env.pop(var,None)
    for i,(key,before,n,after,delta) in enumerate(records,1):
        name=Path(key).name
        require(name.endswith(('.zdr','.ztyp','.zbn','.zmap','.zmt')) and key.startswith('levels.rpf/levels/americas/'),'Unexpected asset type.')
        r=subprocess.run([tool,'cat','--loose',child(game,key)],capture_output=True,cwd=root,timeout=90,env=env)
        require(r.returncode==0 and hashbytes(r.stdout)==before,'Cannot match '+name+' to your original 1.0.2.1 install.')
        data=xor(r.stdout[:n].ljust(n,b'\0'),change(name,delta,n))
        require(data.startswith(b'RSC8') and hashbytes(data)==after,'Map verification failed for '+name)
        put(folder/name,data)
        if i%20==0:print('  World files',i,'of',len(records),flush=True)
def textures(game,records,root):
    for i,(rel,(size,before,final,after,patch,spans)) in enumerate(records.items(),1):
        require(re.fullmatch(r'data/ttdb/maps/ttdb_maps_[02567]_7\.ttpf',rel),'Unexpected material name.')
        print('  Materials',i,'of 5. Checking and assembling',Path(rel).name,flush=True)
        src=child(game,rel)
        require(src.stat().st_size==size,'Wrong material size for '+src.name)
        check(src,before)
        total=sum(length for flag,pos,length in spans if flag)
        require(total<180*1024*1024 and sum(s[2] for s in spans)==final,'Invalid material plan.')
        diff=change(src.name,patch,total)
        target=child(root/WORLD/'g',rel);target.parent.mkdir(parents=True,exist_ok=True)
        j=0
        with src.open('rb') as orig,target.open('xb') as dst:
            for flag,pos,left in spans:
                require(flag in (0,1) and pos>=0 and left>0 and pos+left<=size,'Invalid material offset.')
                orig.seek(pos)
                while left:
                    count=min(left,B)
                    b=orig.read(count)
                    require(len(b)==count,'Source changed during setup.')
                    if flag:b=xor(b,diff[j:j+count]); j+=count
                    dst.write(b)
                    left-=count
        require(j==total and target.stat().st_size==final,'Incomplete materials.')
        check(target,after)
def setup(info,paths):
    require(not ROOT.exists(),'Local already exists. Use a new empty folder to repeat initial setup.')
    require(len(str(HOME))<=130,'Please unzip to a short local path such as C:\\ResortTest.')
    args=[*paths,None,None,None]
    game=choose('1 of 3 - Original game folder containing game_scarlett_master.exe',args[0])
    basecheck(game,info)
    vodka=choose('2 of 3 - VODKA 0.8.1 folder containing vodka.exe',args[1])
    sdk=clean(HOME/'sdk')
    require(shutil.disk_usage(HOME).free>20*1024**3,'Free at least 20 GiB on the drive holding this kit.')
    tool=check(sdk/'vicerpf/vicerpf.exe',info['tool'])
    print('Checking supplied files. Your normal installation stays untouched.',flush=True)
    for name,fp in info['runtime'].items():check(child(vodka,name),fp)
    for dest,(name,fp) in info['sdk'].items():check(child(sdk,name),fp)
    for name,fp in info['payload'].items():check(child(HOME/'package',name),fp)
    scratch=HOME/('staging-'+os.urandom(6).hex())
    scratch.mkdir()
    root=scratch/'Play'
    try:
        for name,fp in info['runtime'].items():clone(child(vodka,name),child(root,name),fp)
        for dest,(name,fp) in info['sdk'].items():clone(child(sdk,name),child(root,dest),fp)
        for name,fp in info['payload'].items():clone(child(HOME/'package',name),child(scratch,name),fp)
        put(root/'vodka-portable.txt',b'')
        put(root/'mods/ViceConsole.run',b'# No test active\n')
        stream(game,tool,info['maps'],root)
        textures(game,info['textures'],root)
        store_check(root,info)
        put(scratch/'source.json',json.dumps({'game':str(game)}).encode())
        verify(info,scratch,False)
        scratch.rename(ROOT)
    except BaseException:
        if scratch.parent==HOME and scratch.name.startswith('staging-') and scratch.exists():
            clean(scratch)
            shutil.rmtree(scratch)
        raise
    print('Setup complete. Keep the Local directory on this computer.')
def verify(info,local=ROOT,deep=True):
    require(local.is_dir(),'Open Play Legendary.cmd first.')
    clean(local)
    for sub in ('tools','Runs','Cache','Play'):
        if os.path.lexists(local/sub):clean(local/sub)
    root=local/'Play' 
    game=Path(read(clean(local/'source.json'))['game']).resolve(strict=True)
    basecheck(game,info)
    expected=dict(info['runtime'])
    expected.update({name:v[1] for name,v in info['sdk'].items()})
    for name,fp in info['payload'].items():
        if name.startswith('Play/'):expected[name[5:]]=fp
        else:check(child(local,name),fp)
    expected['vodka-portable.txt']=hashbytes(b'')
    expected['mods/ViceConsole.run']=hashbytes(b'# No test active\n')
    for key,_,_,fp,_ in info['maps']:expected[WORLD+'/stream/'+Path(key).name]=fp
    for rel,(_,_,n,fp,_,_) in info['textures'].items():
        name=WORLD+'/g/'+rel
        require(child(root,name).stat().st_size==n,'Material store changed.')
        expected[name]=fp
    if not deep:quick_check(root,info)
    for f in files(root):
        key=f.relative_to(root).as_posix()
        if key in expected:continue
        require(not key.lower().startswith(('mods/rpf/','mods/loose/')),'Unexpected mod data in isolated folder.')
        require(f.suffix.lower() not in ('.asi','.exe','.dll','.pyd','.bat','.cmd','.lua','.luau','.ts','.js','.cs','.py','.rpf','.ttpf') and not key.startswith(('mods/loose/','mods/rpf/','mods/Standing41D/')),'Extra runtime file detected: '+f.name+'. Use a clean extraction.')
    for name,fp in expected.items():
        if deep or not name.endswith(('.ttpf','.rpf')):check(child(root,name),fp)
    print('Drive 41Q | 120 world files | five material stores | 22 game screens | 3 plugins | test funds',flush=True)
    return game
def seed(data,home):
    src=home/TITLE/'saves'
    require(src.is_dir(),'Select your VODKA data folder containing '+TITLE+' or choose a fresh start.')
    selected=list(files(src))
    require(selected and len(selected)<20000 and sum(x.stat().st_size for x in selected)<2**31,'Unexpected save folder contents.')
    for file in selected:
        rel=file.relative_to(home).as_posix()
        require(file.suffix.lower() not in ('.dll','.exe','.cmd','.asi','.bat','.ps1','.lnk'),'Unexpected program in save data.')
        clone(file,child(data,rel),sha(file))
def session(info,game,source=None):
    run=ROOT/'Runs'/(datetime.datetime.now().strftime('%Y%m%d-%H%M%S')+'-'+os.urandom(3).hex())
    data=run/'data'
    data.mkdir(parents=True)
    if source:seed(data,source)
    env=os.environ.copy()
    for key in list(env):
        if key.startswith(('LARP_','VICTORY_','VICERPF_','VICEHOOK_')):env.pop(key,None)
    env.update(VICTORY_HOME=str(PLAY),LARP_MODS_DIR=str(MOD),LARP_DATA_DIR=str(data),
               LARP_CACHE_DIR=str(ROOT/'Cache'),LARP_DLSS_PATH=str(PLAY/'dlss'),
               LARP_STREAMLINE_DIR=str(PLAY/'streamline'),LARP_SHADER_REPLACE_DIR=str(PLAY/'shader-replace'),
               LARP_GAME_DIR=str(game),LARP_RESOLUTION='1920x1080',LARP_FRAME_RATE='60',
               LARP_ASYNC_COMPUTE='1',LARP_HOST_RAM_FLOOR_MB='1024')
    return run,env,[PLAY/'vodka.exe','run',game/'game_scarlett_master.exe','--execute','--console','series-s','--','-skipToIIS']
@contextmanager
def exclusive():
    import msvcrt
    with (HOME/'local.lock').open('a+b') as f:
        try:msvcrt.locking(f.fileno(),msvcrt.LK_NBLCK,1)
        except OSError:raise RuntimeError('Another tester setup or game session is open.')
        try:yield
        finally:msvcrt.locking(f.fileno(),msvcrt.LK_UNLCK,1)

def big_paths(root,info):
    return [child(root,WORLD+'/g/'+rel) for rel in sorted(info['textures'])]
def store_check(root,info):
    stat={}
    for p in big_paths(root,info):
        s=clean(p).stat()
        stat[p.name]=[s.st_size,s.st_mtime_ns,s.st_ino]
    put(root.parent/'local-files.json',json.dumps(stat,sort_keys=True).encode())
def quick_check(root,info):
    meta=read(clean(root.parent/'local-files.json'))
    for p in big_paths(root,info):
        s=clean(p).stat()
        require(meta.get(p.name)==[s.st_size,s.st_mtime_ns,s.st_ino],'Local map data changed. Start with a new extraction.')

