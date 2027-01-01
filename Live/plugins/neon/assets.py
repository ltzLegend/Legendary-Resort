"""Build-time path interpolation and visual anchoring. No runtime file or JSON dependency."""
import hashlib, json, math, pathlib, re, sys
def vec(v):
    assert len(v)==3 and all(math.isfinite(x) for x in v)
    return '['+','.join(f'{x:.8f}' for x in v)+']'
def rgb(s):
    return list(bytes.fromhex(s.removeprefix('#'))) if isinstance(s,str) else s
timing={}
for row in pathlib.Path(__file__).with_name('timing45.tsv').read_text().splitlines():
    ident,index,cols=row.split()
    h=((int(index)*0x9e3779b9)&0xffffffff)^0x32ac1123
    h=((h^(h>>16))*0x845ec33b)&0xffffffff
    h^=h>>16
    p=10800+h%11730
    brake=225*(int(cols)-1)+700+240
    timing[ident]=p,(h>>9)%p,1620+h%1345+brake,brake
def station(s):
    ident=s['id']
    assert re.fullmatch('[A-Za-z0-9_.:+-]{1,48}',ident)
    seed=hashlib.sha256(('afterhours/'+ident).encode()).digest()
    phase=int.from_bytes(seed[:3],'big')/2**24
    pace=0.926+0.148*seed[3]/255
    colors=[rgb(a) for a in s['colors']]
    assert 2<=len(colors)<=3 and all(min(c)>=0 and max(c)<=255 for c in colors)
    if len(colors)==2: colors.append(colors[0])
    c=s['center']; f=s['front']
    assert abs(math.dist(f,[0,0,0])-1)<0.001
    paths=[]
    assert {'left','right','deck','frame','base','crown'} <= {p['kind'] for p in s['paths']}
    for p in s['paths']:
        pts=p['points'][:]
        assert 2<=len(pts)<=128 and all(math.dist(c,x)<4.0 for x in pts)
        if p['closed'] and pts[0]!=pts[-1]: pts.append(pts[0])
        arclength=[0.]
        for a,b in zip(pts,pts[1:]):
            assert math.dist(a,b)>0.0002
            arclength.append(arclength[-1]+math.dist(a,b))
        samples=','.join(f'({vec(x)},{v/arclength[-1]:.8f})' for x,v in zip(pts,arclength))
        tone=p['color'];assert tone in range(3)
        zone=int(p['kind'] in ('base','deck') or max(a[2] for a in pts)<c[2]-.2)
        paths.append('Path{samples:&['+samples+'],tint:'+str(tone)+',closed:'+str(p['closed']).lower()+',zone:'+str(zone)+'}')
    # Rays end just in front of the cabinet, not inside the collision.
    def probe(kind,dz):
        pts=next(p['points'] for p in s['paths'] if p['kind']==kind)
        margin=max(sum(v*(x-y) for x,y,v in zip(a,c,f)) for a in pts)+.064
        return [c[0]+margin*f[0],c[1]+margin*f[1],dz]
    low=min(p[2] for path in s['paths'] if path['kind']=='base' for p in path['points'])
    targets=[probe('frame',c[2]+.095),probe('deck',low+.52),s['carpet'],s['chair'] or s['carpet']]
    p,offset,motion,brake=timing.get(ident,(0,0,0,0))
    drums='Drums{period:%d,offset:%d,motion:%d,brake:%d}'%(p,offset,motion,brake)
    return ('Station{drums:'+drums+',id:b"'+ident+'",center:'+vec(c)+',front:'+vec(f)+',targets:['+
            ','.join(map(vec,targets))+'],colors:['+','.join(map(vec,colors))+
            f'],seed:{phase:.8f},pace:{pace:.8f},paths:&['+','.join(paths)+'],chair:'+str(bool(s['chair'])).lower()+'}')
if __name__=='__main__':
    src=pathlib.Path(__file__).with_name('neon.json').read_bytes()
    stations=json.loads(src)
    assert len(stations)==len({s['id'] for s in stations})==205
    assert len({s['title'] for s in stations})==22
    assert len(timing)==192 and timing.keys()<={s['id'] for s in stations}
    text='static STATIONS:[Station;N]=[\n'+',\n'.join(map(station,stations))+'\n];\n'
    pathlib.Path(sys.argv[1]).write_bytes(text.encode())
    print('Anchors:',len(stations),'cabinets,',sum(len(s['paths']) for s in stations),'paths. neon.json SHA256:',hashlib.sha256(src).hexdigest())

