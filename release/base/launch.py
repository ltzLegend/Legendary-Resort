"""One-click resort tester. Keep local game resources, settings, saves and plugins isolated."""
from pathlib import Path
import hashlib,os,sys,subprocess,re,time,json,shutil,contextlib,importlib.util
BASE=Path(__file__).resolve().parent
APP=BASE/'App'
def guard(ok,why):
    if not ok: raise RuntimeError(why)
def fingerprint(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def module(name,fp):
    path=APP/(name+'.py')
    guard(fingerprint(path)==fp,'Re-extract the whole ZIP. '+name+' did not verify.')
    spec=importlib.util.spec_from_file_location(name,path)
    m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
    return m
def prepare(kit,files,game=None,vodka=None):
    picker=module('folder_picker',PICKER)
    home=Path.home()
    if not game:
        game=picker.choose_install('Select the original game directory','game_scarlett_master.exe',
            [BASE.parent/'GameFolder',home/'Desktop/Legend Package/GameFolder',BASE.parent/'Game',BASE.parent.parent/'GameFolder'])
    kit.basecheck(game,files)
    if not vodka:
        vodka=picker.choose_install('Select the extracted Windows VODKA 0.8.1 folder','vodka.exe',
            [BASE.parent/'VODKA', BASE.parent/'VODKA-0.8.1',game.parent/'VODKA',game.parent/'larp',BASE.parent,game.parent])
    src=APP/'sdk'
    print('Building your own local test copy. Please leave this open.',flush=True)
    kit.setup(files,[str(game),str(vodka),str(src)])
def running():
    exe=Path(os.environ['SystemRoot'])/'System32/tasklist.exe'
    status=subprocess.run([str(exe),'/FI','IMAGENAME eq vodka.exe','/FO','CSV','/NH'],capture_output=True,timeout=16,creationflags=subprocess.CREATE_NO_WINDOW)
    guard(status.returncode==0,'Cannot check VODKA sessions. Close VODKA and try again.')
    return b'"vodka.exe"' in status.stdout.lower()
def source_for_run(kit,game,manual=False):
    path=kit.ROOT/'save-source.json'
    if not manual and path.is_file():
        last=kit.read(kit.clean(path))['folder']
        if last is None:return None
        selected=Path(last)
        if (selected/kit.TITLE/'saves').is_dir():return selected
    print('Choose the progress to COPY. Your usual save stays in place.')
    choices=[]
    for p in [game.parent/'data',Path(os.environ['LOCALAPPDATA'])/'larp/data',
              Path(os.environ['LOCALAPPDATA'])/'vodka/data',BASE.parent/'data']:
        if (p/kit.TITLE/'saves').is_dir() and p.resolve() not in choices:
            choices.append(p.resolve())
            print(f'  {len(choices)}   {p.resolve()}')
    print('  S   Select another save folder\n  N   Start a fresh test without existing progress')
    response=input('Number, S or N (Enter cancels)  ').strip().lower()
    if response=='s':
        selected=module('folder_picker',PICKER).pick('Choose your VODKA data folder, title folder or saves folder')
        if selected.name.lower()=='saves':selected=selected.parent
        if selected.name==kit.TITLE:selected=selected.parent
    elif response=='n':selected=None
    elif response.isnumeric() and 1<=int(response)<=len(choices):selected=choices[int(response)-1]
    else:raise RuntimeError('No progress chosen. Nothing launched.')
    if selected:
        guard((selected/kit.TITLE/'saves').is_dir() and not selected.is_relative_to(BASE),'Choose the folder containing your original 7952987A/saves.')
        kit.clean(selected)
    if path.exists():kit.clean(path)
    file=path.with_suffix('.'+os.urandom(5).hex())
    kit.put(file,json.dumps({'folder':str(selected) if selected else None}).encode())
    os.replace(file,path)
    return selected
def events(text,hook,info):
    mapped={Path(r[0]).name.lower() for r in info['maps']}
    textures={Path(k).name.lower() for k in info['textures']}
    seen=set()
    matched=set()
    materials=set()
    for line in text.splitlines():
        l=line.lower()
        if l.startswith('stream ') and (': replaces ' in l or ': added' in l):
            f=Path(l.split(': ',1)[0]).name
            if f in mapped:
                seen.add(f)
                if ': replaces ' in l:matched.add(f)
        if l.strip().startswith('-> '):
            name=Path(l.strip()[3:].strip()).name
            if name in textures:materials.add(name)
    plugin=all('plugin '+s+'.asi loaded' in hook for s in ('LegendaryFloor41','LegendaryLights41','LegendaryRotor41'))
    trial='41Q Drive trial' in hook
    globals_seen=any(line.strip().lower().startswith('-> ') and Path(line.strip()[3:]).name.lower()=='levels.rpf' for line in text.splitlines())
    cast='41Q cast online' in hook
    floor='41Q site ' in hook
    lines=[f'Map loader events {len(seen)}/{len(mapped)}   Matched {len(matched)}   Materials {len(materials)}/{len(textures)}',
           f'All three plugins {plugin}   Floor running {trial}   Guests {cast}   On site {floor}']
    missing=sorted(mapped-seen)
    if missing:lines.append('First missing events  '+', '.join(missing[:4]))
    optional={'nm.zmt'}
    lines.append(f'Water and parking file opened {globals_seen}')
    if (mapped-matched)==optional:lines.append('Vehicle scenario added. No original vehicle entry matched yet.')
    ready=plugin and trial and cast and not missing and not ((mapped-matched)-optional) and materials==textures and globals_seen
    return ready,lines
def run(kit,info,game,source):
    guard(not running(),'VODKA is open. Exit it normally, then open this launcher again.')
    folder,env,cmd=kit.session(info,game,source)
    env['VICERPF_MODS_SIGNATURE']='on'
    print('Disposable test   '+folder.name)
    print('Choose PLAYER. Stay at home until the map check below finishes.',flush=True)
    def latest(name,n):
        p=kit.MOD/name
        try:
            if p.is_file() and p.stat().st_mtime_ns>=folder.stat().st_ctime_ns:
                with p.open('rb') as f:return f.read(n).decode('utf8','replace')
        except OSError:pass
        return ''
    def sample():
        return events(latest('vicerpf_mods.log',24*1024**2),latest('ViceHook.log',3*1024**2),info)
    music=None
    with (folder/'game.log').open('xb') as err,(folder/'game.stdout').open('xb') as out,(folder/'music.log').open('xb') as sound:
        try:
            music=subprocess.Popen([sys.executable,'-IB',kit.ROOT/'tools/Sound/player.py','--parent',str(os.getpid())],
                cwd=kit.ROOT/'tools/Sound',env=env,stdout=sound,stderr=sound,creationflags=subprocess.CREATE_NO_WINDOW)
            with subprocess.Popen(cmd,cwd=kit.PLAY,env=env,stdout=out,stderr=err) as proc:
                prev=None;advised=False;active=None
                while proc.poll() is None:
                    if not advised:
                        ok,lines=sample()
                        if lines[:2]!=prev:
                            print('  '+lines[0]+'\n  '+lines[1],flush=True);prev=lines[:2]
                        if ok:
                            print('Map files matched. Drive to the south entrance and check for the guitar tower.',flush=True)
                            advised=True
                        elif 'Floor running True' in lines[1]:
                            if active is None:active=time.monotonic()
                            if time.monotonic()-active>60:
                                print('STOP. Incomplete map check. No need to drive. Exit normally and share the summary.',flush=True);advised=True
                    try:proc.wait(timeout=3)
                    except subprocess.TimeoutExpired:pass
                rc=proc.returncode
        finally:
            if music and music.poll() is None:music.terminate();music.wait(timeout=8)
    good,lines=sample()
    log=(folder/'game.log').read_text(errors='replace')
    ex=re.search(r'unhandled exception (0x[\da-f]+) at ([a-z0-9_.-]+)\+(0x[\da-f]+)',log,re.I)
    report=['Legendary 41Q  /  Drive  /  Windows 0.8.1','Run '+folder.name,'Exit '+hex(rc&0xffffffff),*lines]
    if ex:report.append('Exception '+' '.join(ex.groups()))
    report.append('Please describe what actually appeared on the south approach and inside the lobby.')
    path=folder/'Summary.txt'
    kit.put(path,('\n'.join(report)+'\n').encode('utf8'))
    print('\n'.join(report),'\nReport   '+str(path))
    guard(rc==0 and good,'This run did not pass. Share only Summary.txt with the team.')
def main():
    print('LEGENDARY    /    RESORT 41Q    /    DRIVE\n')
    guard(os.name=='nt' and sys.maxsize>2**32 and __debug__ and sys.flags.isolated and sys.dont_write_bytecode,'Use Play Legendary.cmd on Windows x64.')
    kit=module('engine',ENGINE)
    kit.HOME=APP
    kit.ROOT=BASE/'Local'
    kit.PLAY=kit.ROOT/'Play'
    kit.MOD=kit.PLAY/'mods'
    args=sys.argv[1:]
    guard(args in ([],['verify'],['progress'],['setup']) or (len(args)==3 and args[0]=='setup'),'Unknown launcher option.')
    with kit.exclusive():
        info=kit.load()
        if args!=['verify']:guard(not running(),'Please close VODKA first. This launcher will not close your game.')
        if not kit.ROOT.exists():
            guard(args!=['verify'],'Run Play Legendary.cmd once to prepare this folder.')
            prepare(kit,info,*[Path(x).resolve(strict=True) for x in args[1:]])
        if args[:1]==['setup']:return
        print('Verifying local resort files before launch...',flush=True)
        game=kit.verify(info,kit.ROOT,args==['verify'])
        if args==['verify']:return
        progress=source_for_run(kit,game,args==['progress'])
        module('cache_local','a9640867172afd31c2b7b41a6083e3a1fc0b9ed3edc986abb7c3621d07f8474d').optional(BASE,game,progress,module('folder_picker',PICKER).pick)
        run(kit,info,game,progress)
ENGINE='a9e01bcef2fedd7f10a943fe5a1cf4bcf1982f49ce91e9d7cbaca8d66dc9ded7'
PICKER='8b16bc9c7cd800df0969b629e7c2988fae39d745003f3952ed2e501885070058'
if __name__=='__main__':
    try:main()
    except (Exception,KeyboardInterrupt) as exc:
        print('\nStopped. '+str(exc),flush=True)
        sys.exit(1)

