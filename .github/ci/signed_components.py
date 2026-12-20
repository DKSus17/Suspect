"""Verify the independently signed Windows launcher and the two download components."""
import io
import json
import lzma
import re
import struct
import subprocess
import time
import zipfile
import zlib
from pathlib import Path
from hashlib import sha256

DOMAIN = "https://github.com/DKSus17/Suspect/releases/download/"
KEYS = Path("launcher/src-tauri/update-keys.txt")
CHECK = """
const fs = require('node:fs');
const {verify} = require('node:crypto');
const [key, file, sig] = process.argv.slice(1);
const spki = Buffer.from('302a300506032b6570032100' + key, 'hex');
if (!verify(null, fs.readFileSync(file), {key:spki, format:'der', type:'spki'}, Buffer.from(sig, 'hex'))) process.exit(1);
"""


def require(ok, message):
    if not ok:
        raise ValueError(message)


def digest(data):
    return sha256(data).hexdigest()


def verified_manifest(folder):
    path = folder / 'stable.json'
    sig = (folder / 'stable.json.sig').read_text('ascii').strip()
    require(re.fullmatch(r'[a-fA-F0-9]{128}', sig), 'Bad signature format')
    keys = [k for k in KEYS.read_text().splitlines() if re.fullmatch(r'[a-fA-F0-9]{64}', k)]
    require(any(subprocess.run(['node', '-e', CHECK, k, str(path), sig], check=False).returncode == 0
                for k in keys), 'Signature verification failed')
    data = json.loads(path.read_bytes())
    require(data['project'] == 'victory-suspect' and data['schema'] == 1
            and data['channel'] == 'stable' and data['expires'] > int(time.time()), 'Invalid or expired channel')
    return data


def xz_entries(path, names):
    # The compact packages use ZIP compression method 95. Verify each member
    # directly, including on Python versions whose zipfile cannot read XZ.
    with zipfile.ZipFile(path) as archive, path.open('rb') as src:
        require(len(archive.infolist()) == len(names) and set(archive.namelist()) == set(names),
                'Unexpected file in component')
        for entry in archive.infolist():
            name = entry.filename
            size, checksum = names[name]
            require(entry.compress_type == 95 and entry.file_size == size, 'Invalid XZ size or method')
            src.seek(entry.header_offset)
            header = struct.unpack('<I5H3I2H', src.read(30))
            require(header[0] == 0x04034b50 and header[3] == 95 and header[8] == size,
                    'Header and directory differ')
            require(src.read(header[-2]).decode('ascii') == name, 'Unexpected local filename')
            src.seek(header[-1], 1)
            dec = lzma.LZMADecompressor(format=lzma.FORMAT_XZ, memlimit=128 << 20)
            data = dec.decompress(src.read(entry.compress_size), max_length=size + 1)
            require(dec.eof and not dec.unused_data and len(data) == size and digest(data) == checksum
                    and zlib.crc32(data) == entry.CRC, 'Component payload mismatch for ' + name)


def check_components(folder, tag, hashes, pin):
    manifest = verified_manifest(folder)
    version = tag[1:]
    manual = f'VIctory-Suspect-{tag}.zip'
    core = f'VIctory-Suspect-Engine-{version}.zip'
    runtime = f'VIctory-Suspect-Runtime-{version}.zip'
    launcher = 'VIctory-Suspect-Launcher.exe'
    require(manifest['launcher']['tag'] == tag and manifest['launcher']['version'] == version, 'Launcher version mismatch')
    require(pin == manifest['engines'][0] == json.loads(Path('launcher/src-tauri/engine-release.json').read_bytes())
            and pin['tag'] == tag and pin['version'] == version, 'Unexpected engine descriptor')
    for item, name in [(manifest['launcher'], launcher), (pin, core), (pin['runtime'], runtime)]:
        require(item['url'] == DOMAIN + tag + '/' + name and item['sha256'] == hashes[name]
                and item['size'] == (folder / name).stat().st_size, 'Unexpected component ' + name)
    require(pin['sha256'].encode() in (folder / launcher).read_bytes(), 'Launcher does not embed this core')
    with zipfile.ZipFile(folder / manual) as archive:
        files = {f.filename: (f.file_size, digest(archive.read(f))) for f in archive.infolist()}
        require(len(files) == len(archive.infolist()), 'Duplicate manual file')
        info = json.loads(archive.read('build-info.json'))
        require(info['version'] == version and info['channel'] == 'stable'
                and files['victory-suspect.exe'][1] == info['sha256'].lower() == pin['exe_sha256'], 'Engine identity mismatch')
        require(info['menu_source_sha256'].lower() == hashes[info['menu_source']]
                and info['local_source_sha256'].lower() == hashes[info['local_source']]
                and info['menu_sha256'].lower() == files[info['menu_zip']][1], 'Source or menu checksum mismatch')
        require(files['fsr-int8/amd_fidelityfx_upscaler_dx12.dll'][1] == info['fsr_int8']['sha256']
                and archive.read('discord-app-id.txt') == b'1584291924133683434\n', 'Optional component mismatch')
        with zipfile.ZipFile(io.BytesIO(archive.read(info['menu_zip']))) as menu:
            require(info['asi_sha256'].lower() == digest(menu.read('BogdyMenu.asi')) and
                    info['vicehook_sha256'].lower() == digest(menu.read('ViceHook.dll')), 'F2 payload mismatch')
    shared = {n: files.pop(n) for n in pin['runtime']['files']}
    require(len(shared) == 5 and all(v[1] == pin['runtime']['files'][k] for k, v in shared.items()), 'Shared DLL mismatch')
    xz_entries(folder / core, files)
    xz_entries(folder / runtime, shared)
    print(f'Verified signature, launcher, engine, F2 and {len(files) + len(shared)} files in both installation paths')
