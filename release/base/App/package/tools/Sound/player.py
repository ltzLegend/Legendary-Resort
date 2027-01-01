"""Private Windows stereo player. No controller reads, game writes, sockets or system volume changes."""
import os,sys,ctypes as C,re,hashlib,json,time,wave,math,contextlib
from pathlib import Path
from ctypes import wintypes as W
from collections import deque
import numpy as np
assert sys.flags.isolated and sys.dont_write_bytecode and __debug__
X=Path(__file__).resolve().parent
F=44100
B=882
TRACKS=['lobby','latin','day','sunset','pulse','spa','casino','velvet']
LOG=X.parents[1]/'Play/mods/ViceHook.log'
CODE=re.compile(rb'^\[(\d\d):(\d\d):(\d\d)\.(\d\d\d)\] LGS1 (\d{5}) ([0-8]) (\d{3}) (\d{3}) (\d{3}) (\d{3})$')
SILENCE=(0,0,0,0,0)
def read_catalog():
    folder=X/'Tracks'
    raw=(folder/'manifest.json').read_bytes()
    assert hashlib.sha256(raw).hexdigest()=='38298fbc674a15168d2f71be7db05b9ba80d421714234c282c8c86566b86228a'
    meta=json.loads(raw)
    result={}
    for i,key in enumerate(TRACKS,1):
        path=folder/(key+'.wav')
        assert path.resolve()==path and path.is_file()
        with open(path,'rb') as f:assert hashlib.file_digest(f,'sha256').hexdigest()==meta[key]['sha256']
        with wave.open(str(path),'rb') as f:
            assert f.getparams()[:3]==(2,2,F) and f.getnframes()==meta[key]['frames']
        assert path.stat().st_size==44+meta[key]['frames']*4
        result[i]=np.memmap(path,mode='r',dtype='<i2',offset=44).reshape(-1,2)
    return result
def parse(raw,now):
    m=CODE.fullmatch(raw.rstrip(b'\r\n'))
    if not m:return
    h,mn,s,ms,seq,idx,gain,air,pan,duck=map(int,m.groups())
    if h>=24 or mn>=60 or s>=60 or seq>65535 or gain>70 or max(air,pan,duck)>100:return
    delta=(now-(h*3600+mn*60+s+.001*ms)+43200)%86400-43200
    if delta<-.25 or delta>1.4:return
    return seq,(idx,gain,air,pan,duck) if idx else SILENCE
def shared_log():
    # Never prevent the game from rotating an earlier log during startup.
    import msvcrt
    k=C.WinDLL('kernel32',winmode=0x800,use_last_error=True)
    k.CreateFileW.argtypes=[W.LPCWSTR,W.DWORD,W.DWORD,C.c_void_p,W.DWORD,W.DWORD,W.HANDLE]
    k.CreateFileW.restype=W.HANDLE
    handle=k.CreateFileW(str(LOG),0x80000000,7,None,3,0,None)
    if handle==W.HANDLE(-1).value:raise C.WinError(C.get_last_error())
    try:fd=msvcrt.open_osfhandle(handle,os.O_RDONLY|os.O_BINARY)
    except BaseException:
        k.CloseHandle(W.HANDLE(handle));raise
    return os.fdopen(fd,'rb',buffering=0)
class Feed:
    def __init__(self):
        self.h=None;self.retry=0.;self.partial=b'';self.seq=None;self.when=-100.;self.message=SILENCE
    def ingest(self,data,at,day):
        rows=(self.partial+data).split(b'\n')
        self.partial=rows.pop()[-128:]
        for row in rows:
            if b'LGS1 ' not in row:continue
            parsed=parse(row,day)
            if parsed is None:continue
            seq,mix=parsed
            if self.seq is not None and (seq-self.seq)%65536 not in range(1,32768):continue
            self.seq=seq;self.message=mix;self.when=at
    def fresh(self,at):
        return self.message if 0<=at-self.when<1.35 else SILENCE
    def read(self):
        now=time.monotonic()
        if self.h is None:
            try:
                self.h=shared_log();self.h.seek(0,2);self.retry=now+3.
            except OSError:self.close();return SILENCE
        prev=self.h.tell();end=self.h.seek(0,2)
        if end<prev:
            self.partial=b'';self.seq=None;self.message=SILENCE;prev=0
        if end==prev and now>self.retry:
            self.close();self.seq=None;self.message=SILENCE;self.partial=b''
            return SILENCE
        if end!=prev:
            self.retry=now+3.
            self.h.seek(max(prev,end-32768))
            wall=time.time();local=time.localtime(wall)
            day=local.tm_hour*3600+local.tm_min*60+local.tm_sec+wall%1
            self.ingest(self.h.read(end-self.h.tell()),now,day)
        return self.fresh(now)
    def close(self):
        if self.h is not None:self.h.close();self.h=None
class Mixer:
    def __init__(self,catalog,offset=0):
        self.tracks=catalog;self.pos=offset;self.levels=np.zeros(9)
        self.pan=np.zeros(9);self.air=np.ones(9)
        self.ramp=np.linspace(0,1,B,endpoint=False,dtype='f')
    def block(self,msg):
        idx,gain,bright,bal,duck=msg
        # Ease in and out. The current bar continues across room boundaries.
        bus=np.zeros((B,2),'f')
        for i in range(1,9):
            play=i==idx
            start=self.levels[i]
            if not play and start<.00003:self.levels[i]=0;continue
            target=gain*duck*.0001 if play else 0
            tau=(.086 if not idx else .15 if play and target<start else .68 if play else .45)
            end=target+(start-target)*math.exp(-B/(F*tau))
            level=start+(end-start)*self.ramp
            self.levels[i]=end
            if play:
                self.air[i]+=(bright/100-self.air[i])*.10
                self.pan[i]+=((bal-50)*.02-self.pan[i])*.105
            w=self.tracks[i];p=self.pos%len(w)
            # A short zero-phase weighted FIR rolls off distant speakers.
            if p>=8 and p+B+8<=len(w):a=w[p-8:p+B+8]
            else:a=w[np.arange(p-8,p+B+8)%len(w)]
            a=a.astype('f')*(1/32768)
            smooth=a
            for _ in range(2):
                smooth=(smooth[:-8]+2*smooth[1:-7]+3*smooth[2:-6]+4*smooth[3:-5]+5*smooth[4:-4]+4*smooth[5:-3]+3*smooth[6:-2]+2*smooth[7:-1]+smooth[8:])*.04
            stereo=smooth+(a[8:-8]-smooth)*float(self.air[i])**1.6
            pan=float(self.pan[i])
            stereo*=np.array([math.sqrt(1-pan),math.sqrt(1+pan)],'f')
            bus+=stereo*level[:,None]
        self.pos+=B
        return bus
def pcm(x):
    return np.rint(x.clip(-.97,.97)*32767).astype('<i2').tobytes()
class Format(C.Structure):
    _pack_=1
    _fields_=[('format',W.WORD),('channels',W.WORD),('rate',W.DWORD),('bytes',W.DWORD),('align',W.WORD),('bits',W.WORD),('extra',W.WORD)]
class Header(C.Structure):
    _fields_=[('data',C.c_void_p),('length',W.DWORD),('got',W.DWORD),('user',C.c_size_t),('flags',W.DWORD),('loops',W.DWORD),('next',C.c_void_p),('reserved',C.c_size_t)]
class Output:
    def __init__(self):
        self.dll=C.WinDLL('winmm',winmode=0x800)
        self.q=deque();self.device=W.HANDLE()
        for name,args in {
            'waveOutOpen':[C.POINTER(W.HANDLE),W.UINT,C.POINTER(Format),C.c_size_t,C.c_size_t,W.DWORD],
            'waveOutReset':[W.HANDLE],'waveOutClose':[W.HANDLE],
            **{k:[W.HANDLE,C.POINTER(Header),W.UINT] for k in ('waveOutPrepareHeader','waveOutUnprepareHeader','waveOutWrite')}
        }.items():
            fn=getattr(self.dll,name);fn.argtypes=args;fn.restype=W.UINT
        self.format=Format(1,2,F,F*4,4,16,0)
    def open(self,query=False):
        # WAVE_FORMAT_QUERY only inspects support. No output handle is created.
        status=self.dll.waveOutOpen(None if query else C.byref(self.device),0xffffffff,C.byref(self.format),0,0,1 if query else 0)
        if status:raise OSError('waveOutOpen',status)
    def op(self,name,h):
        status=getattr(self.dll,name)(self.device,C.byref(h),C.sizeof(h))
        if status:raise OSError(name,status)
    def drain(self):
        while self.q and self.q[0][0].flags&1:
            self.op('waveOutUnprepareHeader',self.q[0][0]);self.q.popleft()
    def send(self,chunk):
        assert len(chunk)==4*B
        buf=C.create_string_buffer(chunk,len(chunk));h=Header(C.addressof(buf),len(chunk))
        self.op('waveOutPrepareHeader',h)
        self.q.append((h,buf));self.op('waveOutWrite',h)
    def close(self):
        if self.device.value:
            self.dll.waveOutReset(self.device)
            while self.q:
                self.op('waveOutUnprepareHeader',self.q[0][0]);self.q.popleft()
            self.dll.waveOutClose(self.device);self.device=W.HANDLE()
def run(parent):
    # The private launcher owns this player's lifetime. Never attach to game memory.
    k=C.WinDLL('kernel32',winmode=0x800,use_last_error=True)
    k.OpenProcess.argtypes=[W.DWORD,W.BOOL,W.DWORD];k.OpenProcess.restype=W.HANDLE
    k.WaitForSingleObject.argtypes=[W.HANDLE,W.DWORD];k.WaitForSingleObject.restype=W.DWORD
    k.CloseHandle.argtypes=[W.HANDLE]
    k.CreateMutexW.argtypes=[C.c_void_p,W.BOOL,W.LPCWSTR];k.CreateMutexW.restype=W.HANDLE
    singleton=k.CreateMutexW(None,False,'Local\\LegendaryPoolSound41')
    if not singleton or C.get_last_error()==183:raise RuntimeError('Only one private score player')
    host=k.OpenProcess(0x00100000,False,parent)
    if not host:raise RuntimeError('Launcher closed')
    feed=Feed();out=Output()
    try:
        mixer=Mixer(read_catalog(),int(time.time()%480*F))
        last=0.;msg=SILENCE
        print('Local 41 music ready. Waiting for fresh LGS1 updates.',flush=True)
        while k.WaitForSingleObject(host,0)==258:
            now=time.monotonic()
            if now-last>=.04:
                msg=feed.read();last=now
            out.drain()
            if not msg[0] and mixer.levels.max()<.00003:
                if not out.q:out.close()
                time.sleep(.04);continue
            if not out.device.value:out.open()
            while len(out.q)<5:out.send(pcm(mixer.block(msg)))
            time.sleep(.006)
    finally:
        feed.close();out.close();k.CloseHandle(host);k.CloseHandle(singleton)
if __name__=='__main__':
    if len(sys.argv)==3 and sys.argv[1]=='--parent' and sys.argv[2].isdecimal():run(int(sys.argv[2]))
    elif sys.argv[1:]==['--query']:
        assert len(read_catalog())==8
        Output().open(True);print('Stereo PCM format supported. Query only.')
    else:raise SystemExit('Use the private test launcher.')

