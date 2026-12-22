"""SUSPECT release helper for Windows. No network, publishing or game files."""
from pathlib import Path, PurePosixPath
import argparse, ctypes as C, hashlib, json, os, re, secrets, shutil, subprocess as sp, time, zipfile
base=Path(__file__).resolve().parent
key_file=Path(os.environ['LOCALAPPDATA'])/'SuspectPublisher'/'updates.key.dpapi'
trust=base.parent/'launcher/src-tauri/update-keys.txt'
signer=Path(os.environ.get('SUSPECT_SIGNER',base/'target/release/suspect-release-signer.exe'))
url='https://github.com/DKSus17/Suspect/releases/download/'
name='VIctory-Suspect-Launcher.exe'
class Blob(C.Structure):
    _fields_=[('size',C.c_uint32),('data',C.c_void_p)]
def protect(data, decrypt=False):
    inp=C.create_string_buffer(data)
    source=Blob(len(data),C.cast(inp,C.c_void_p))
    target=Blob()
    fn=C.windll.crypt32.CryptUnprotectData if decrypt else C.windll.crypt32.CryptProtectData
    if not fn(C.byref(source),None,None,None,None,1,C.byref(target)): raise C.WinError()
    try: return C.string_at(target.data,target.size)
    finally:
        C.memset(target.data,0,target.size)
        C.windll.kernel32.LocalFree(C.c_void_p(target.data))
def invoke(op,data):
    r=sp.run([str(signer),op],input=data,stdout=sp.PIPE,stderr=sp.DEVNULL)
    if r.returncode:raise ValueError('Signature rejected or signer unavailable')
    return r.stdout
def published_keys():
    return [l.strip().lower() for l in trust.read_text(encoding='utf-8-sig').splitlines() if l.strip() and not l.strip().startswith('#')]
def publisher(init=False):
    if init and not key_file.exists():
        if published_keys():raise ValueError('Already configured for a different publisher. Generate on a fresh checkout only.')
        key_file.parent.mkdir(parents=True,exist_ok=True)
        seed=secrets.token_bytes(32)
        protected=protect(seed)
        if protect(protected,True)!=seed:raise ValueError('Windows key protection unavailable')
        with key_file.open('xb') as f:f.write(protected)
    seed=protect(key_file.read_bytes(),True)
    if len(seed)!=32:raise ValueError('Invalid publisher key')
    key=invoke('public',seed)
    if len(key)!=32:raise ValueError('Invalid verification key')
    if init and not published_keys():
        trust.write_text('# SUSPECT update verification keys. No private material here.\n'+key.hex()+'\n',encoding='utf-8')
    if key.hex() not in published_keys():raise ValueError('The local publisher does not match the launcher')
    return key,seed
def signed(msg):
    public,seed=publisher()
    signature=invoke('sign',seed+msg)
    if len(signature)!=64:raise ValueError('Signature length')
    invoke('verify',public+signature+msg)
    return signature.hex()
def verify(msg,sig):
    for k in published_keys():
        try:invoke('verify',bytes.fromhex(k)+bytes.fromhex(sig)+msg);return
        except ValueError:pass
    raise ValueError('Untrusted manifest')
def digest(data):return hashlib.sha256(data).hexdigest()
def release(path,version,tag):
    return dict(tag=tag,version=version,url=url+tag+'/'+path.name,size=path.stat().st_size,sha256=digest(path.read_bytes()))
def xz_component(dest, libs):
    """Write a verified launcher component with ZIP method 95 (XZ).
    Only the VS updater consumes these assets. The manual ZIP is unchanged.
    """
    import struct, lzma, zlib
    directory=bytearray()
    with dest.open('xb') as out:
        for path, data in sorted(libs.items()):
            offset=out.tell()
            name=path.encode('ascii')
            packed=lzma.compress(data,format=lzma.FORMAT_XZ,preset=5 if path.startswith('fsr-int8/') else 2)
            if lzma.decompress(packed)!=data:raise ValueError('XZ round trip failed')
            crc=zlib.crc32(data)
            fields=(63,0,95,0,33,crc,len(packed),len(data),len(name),0)
            out.write(struct.pack('<I5H3I2H',0x04034b50,*fields)+name+packed)
            directory.extend(struct.pack('<I6H3I5H2I',0x02014b50,63,*fields,0,0,0,0,offset)+name)
        start=out.tell()
        out.write(directory)
        out.write(struct.pack('<I4H2IH',0x06054b50,0,0,len(libs),len(libs),len(directory),start,0))
    with zipfile.ZipFile(dest) as z:
        if set(z.namelist())!=set(libs):raise ValueError('Bad component index')
        with dest.open('rb') as raw:
            for entry in z.infolist():
                raw.seek(entry.header_offset)
                header=struct.unpack('<I5H3I2H',raw.read(30))
                if header[0]!=0x04034b50 or header[3]!=95:raise ValueError('Bad XZ entry')
                raw.seek(header[-1]+header[-2],1)
                data=lzma.decompress(raw.read(entry.compress_size))
                if data!=libs[entry.filename] or zlib.crc32(data)!=entry.CRC:
                    raise ValueError('Component failed readback')

def prepare_engine(src,dest,rt):
    # Only split out the five shared libraries. All remaining files are
    # required to be byte-identical to the complete package, including F2.
    required={'victory-suspect.exe','build-info.json','default-settings.ini','NOTICE.md','LICENSE','SOURCE.txt'}
    libraries={'SDL3.dll','D3D12/D3D12Core.dll'}|{'fsr/amd_fidelityfx_'+s+'_dx12.dll' for s in ('loader','upscaler','framegeneration')}
    discord = 'discord-app-id.txt'
    app_id = b'1584291924133683434\n'
    int8 = 'fsr-int8/amd_fidelityfx_upscaler_dx12.dll'
    int8_hash = '0dd77d9c78d1ef9bc330cf4697ab3ffe24bc1aa7850e4130263dc922107fbd75'
    # Optional, byte-pinned core files. Never move these into the shared runtime.
    extra_sizes = {discord: len(app_id), int8: 34_013_696}
    allowed = required | libraries | set(extra_sizes)
    libs={}
    hashes={}
    seen=set()
    import io
    scratch=io.BytesIO()
    with zipfile.ZipFile(src) as z, zipfile.ZipFile(scratch,'w',zipfile.ZIP_STORED) as out:
        for i in z.infolist():
            n=i.filename
            p=PurePosixPath(n)
            if i.is_dir():continue
            if (n!=p.as_posix() or p.is_absolute() or '..' in p.parts or '\\' in n or ':' in n or n.casefold() in seen or (i.external_attr>>16)&0o170000==0o120000):raise ValueError('Unsafe input path')
            seen.add(n.casefold())
            if n not in allowed and not n.startswith(('licenses/','shader-replace/','mods/')):raise ValueError('Unexpected file in release')
            if n not in allowed and p.suffix.lower() in ['.dll','.exe','.asi','.ps1','.bat','.cmd','.lnk']:raise ValueError('Unexpected executable')
            if n in extra_sizes and i.file_size != extra_sizes[n]: raise ValueError('Unexpected optional component size')
            data=z.read(i)
            hashes[n]=digest(data)
            if n == discord and data != app_id: raise ValueError('Unexpected Discord application ID')
            if n == int8 and hashes[n] != int8_hash: raise ValueError('Unexpected INT8 upscaler')
            if n in libraries: libs[n]=data
            else:out.writestr(n,data)
    if set(libs)!=libraries:raise ValueError('Missing shared component')
    with zipfile.ZipFile(scratch) as z:
        if not required.issubset(z.namelist()) or not any(n.startswith('shader-replace/') for n in z.namelist()):raise ValueError('Incomplete engine')
        info=json.loads(z.read('build-info.json').decode('utf-8-sig'))
        menu=info['menu_zip'].replace('\\','/')
        if not re.fullmatch(r'mods/BogdyMenu-[a-zA-Z0-9.-]+-suspect\.zip',menu):raise ValueError('Invalid menu')
        if {n for n in z.namelist() if n.startswith('mods/')}!={menu,menu+'.sha256'}:raise ValueError('Unexpected mod or missing F2')
        if not hashes[menu]==info['menu_sha256'].lower()==z.read(menu+'.sha256').decode().split()[0].lower():raise ValueError('Menu verification failure')
        exe=hashes['victory-suspect.exe']
        if info['sha256'].lower()!=exe:raise ValueError('Engine SHA256 does not match build-info')
        if hashes!={**{n:digest(z.read(n)) for n in z.namelist()},**{n:digest(b) for n,b in libs.items()}}:raise ValueError('Final components do not match')
        core={n:z.read(n) for n in z.namelist()}
    xz_component(dest,core)
    xz_component(rt,libs)
    print('Compared',len(hashes),'files with the original, including F2 and all libraries.')
    return exe,{n:hashes[n] for n in sorted(libs)}
def read_prev(path,channel):
    data=path.read_bytes()
    verify(data,Path(str(path)+'.sig').read_text().strip())
    m=json.loads(data)
    if m['project']!='victory-suspect' or m['channel']!=channel or m['schema']!=1: raise ValueError('Wrong manifest')
    return m
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('action',choices=['init','check','build'])
    parser.add_argument('--version')
    parser.add_argument('--launcher',type=Path)
    parser.add_argument('--engine',type=Path)
    parser.add_argument('--out',type=Path)
    parser.add_argument('--channel',choices=['stable','experimental'],default='experimental')
    parser.add_argument('--previous',type=Path)
    args=parser.parse_args()
    if args.action=='init':
        publisher(True)
        print('Local publisher ready. Only the public key was placed in the launcher.')
        return
    if args.action=='check':
        msg=b'SUSPECT signed update self-test'
        sig=signed(msg)
        verify(msg,sig)
        try:verify(msg+b'!',sig)
        except ValueError:print('Signature accepted, modified payload rejected.');return
        raise ValueError('Unexpected verification success')
    v=args.version or ''
    if not re.fullmatch(r'\d+\.\d+\.\d+(?:-[a-zA-Z0-9.-]+)?',v) or '..' in v:raise ValueError('Use a version such as 1.2.0')
    if args.channel=='stable' and '-' in v:raise ValueError('Do not publish test builds on the stable channel')
    if not args.launcher and not args.engine:raise ValueError('Pass --engine or --launcher')
    if not args.out:raise ValueError('Pass a new output directory')
    tag='v'+v
    now=int(time.time())
    m=read_prev(args.previous,args.channel) if args.previous else dict(schema=1,project='victory-suspect',channel=args.channel,engines=[])
    m.update(serial=max(now,m.get('serial',0)+1),expires=now+90*86400)
    args.out.mkdir(parents=True,exist_ok=False)
    if args.engine:
        dest=args.out/('VIctory-Suspect-Engine-'+v+'.zip')
        rt=args.out/('VIctory-Suspect-Runtime-'+v+'.zip')
        exe,libs=prepare_engine(args.engine,dest,rt)
        runtime=dict(url=url+tag+'/'+rt.name,size=rt.stat().st_size,sha256=digest(rt.read_bytes()),files=libs)
        entry=dict(release(dest,v,tag),exe_sha256=exe,runtime=runtime)
        m['engines']=[entry]+[e for e in m['engines'] if e['tag']!=tag]
    if args.launcher:
        if args.launcher.read_bytes()[:2]!=b'MZ':raise ValueError('Expected Windows launcher')
        dest=args.out/name
        shutil.copyfile(args.launcher,dest)
        m['launcher']=release(dest,v,tag)
    data=(json.dumps(m,indent=2)+'\n').encode()
    sig=signed(data)
    verify(data,sig)
    p=args.out/(args.channel+'.json')
    p.write_bytes(data)
    Path(str(p)+'.sig').write_text(sig+'\n',encoding='ascii')
    read_prev(p,args.channel)
    print('Local release files prepared and verified. Nothing uploaded.')
if __name__=='__main__':main()
