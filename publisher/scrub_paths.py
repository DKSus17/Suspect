"""Remove MSVC's local source directory from two liblzma diagnostic strings
in our own unsigned release build before checksums or code signing.
Usage: python scrub_paths.py input.exe output.exe
"""
from pathlib import Path
import re, struct, sys
def prepare(src,dest):
    old=src.read_bytes()
    assert old[:2]==b'MZ'
    pe=struct.unpack_from('<I',old,60)[0]
    assert old[pe:pe+4]==b'PE\0\0' and struct.unpack_from('<H',old,pe+24)[0]==523
    assert struct.unpack_from('<II',old,pe+24+112+4*8)==(0,0),'Do not edit signed artifacts'
    assert struct.unpack_from('<I',old,pe+24+64)[0]==0
    count,opthdr=[struct.unpack_from('<H',old,pe+i)[0] for i in [6,20]]
    slices=[]
    for j in range(count):
        off=pe+24+opthdr+40*j
        if old[off:off+8].rstrip(b'\0')==b'.rdata':
            size,at=struct.unpack_from('<II',old,off+16)
            assert not (struct.unpack_from('<I',old,off+36)[0]&0xA0000000)
            slices.append((at,at+size))
    assert len(slices)==1
    root=str(Path.home())
    buf=bytearray(old)
    matches=list(re.finditer(re.escape(root.encode('utf-16-le')),old,re.I))
    if matches:
        assert len(matches)==2
        allowed={r'src\liblzma\common\index.h',r'src\liblzma\lzma\lzma_common.h'}
        for m in matches:
            i=m.start()
            assert i%2==0
            name=old[i:i+512].decode('utf-16-le',errors='ignore').split('\0')[0]
            assert name.startswith(root+'\\.cargo\\registry\\')
            suffix='\\'.join(Path(name).parts[-4:])
            allowed.remove(suffix)
            replacement='C:\\source\\'+suffix
            assert len(replacement)<len(name)
            a=name.encode('utf-16-le')
            b=replacement.encode('utf-16-le').ljust(len(a),b'\0')
            assert slices[0][0]<=i<i+len(a)<=slices[0][1]
            assert old[i:i+len(a)+2]==a+b'\0\0'
            buf[i:i+len(a)]=b
        assert not allowed
    assert len(buf)==len(old)
    for encoding in ['utf-8','utf-16-le']:
        assert root.encode(encoding).lower() not in buf.lower()
    assert src.resolve()!=dest.resolve() and not dest.exists()
    with dest.open('xb') as f:f.write(buf)
    assert dest.read_bytes()==buf
    print('Local diagnostic paths removed',len(matches),'output size',len(buf))
if __name__=='__main__':prepare(Path(sys.argv[1]),Path(sys.argv[2]))
