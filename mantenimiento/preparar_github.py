# SPDX-License-Identifier: GPL-3.0-or-later
"""Prepara la carpeta que se sube a una release de GitHub, con la lista firmada que leen los launchers.

    python -I mantenimiento\\preparar_github.py --release dist\\release\\VIctory-Suspect-v2.0.0 ^
        --motor dist\\engine\\v2.0.0-final --clave "%LOCALAPPDATA%\\SuspectPublisher\\updates.key.dpapi"

Deja entrega\\github-v<version>\\ con los archivos que hay que subir y QUE-SUBIR.txt con los pasos. No sube nada.

La clave es la que hizo el publicador de la 1.2.0: 32 bytes que Windows guarda cifrados (DPAPI) para la cuenta que
la creó. Solo pasa por la memoria de este programa y no se escribe ni se muestra. Firma y comprueba el propio código
del launcher (la prueba `publishers_list` de launcher\\src-tauri\\src\\update.rs), así que se acepta aquí lo que
aceptará el launcher de un jugador. Hace falta cargo, como para compilar el launcher.

Sin --motor, si la release no trae motor, la lista conserva los motores que ya tenía.
"""
import argparse, ctypes as C, hashlib, json, os, re, shutil, subprocess as sp, sys, time, urllib.request, zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
CRATE = REPO / "launcher" / "src-tauri"
KEYS = CRATE / "update-keys.txt"
PAGE = "https://github.com/DKSus17/Suspect/releases/"
LAUNCHER = "VIctory-Suspect-Launcher.exe"
LIST = "stable.json"
# Dos años: pasado ese día todos los launchers dan error al buscar actualizaciones, hasta que haya otra lista.
LASTS = 2 * 365 * 86400
NO_WINDOW = 0x08000000
LOW = 0x00004000


class Wrong(Exception):
    pass


def need(ok, why):
    if not ok:
        raise Wrong(why)


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def order(version):
    """Como engine::version_key del launcher, para versiones terminadas (1.2.0)."""
    return tuple(int(n) for n in version.split("."))


# ---- la clave ----

class Blob(C.Structure):
    _fields_ = [("size", C.c_uint32), ("data", C.c_void_p)]


def dpapi(data, protect=False):
    """Cifra o descifra con la cuenta de Windows, sin preguntar nada."""
    crypt, kernel = C.WinDLL("crypt32", use_last_error=True), C.WinDLL("kernel32")
    kernel.LocalFree.argtypes = [C.c_void_p]
    held = C.create_string_buffer(data, len(data))
    source, target = Blob(len(data), C.cast(held, C.c_void_p)), Blob()
    work = crypt.CryptProtectData if protect else crypt.CryptUnprotectData
    if not work(C.byref(source), None, None, None, None, 1, C.byref(target)):
        raise Wrong("Windows no ha podido abrir la clave: solo la abre la cuenta y el PC donde se creó.")
    try:
        return C.string_at(target.data, target.size)
    finally:
        C.memset(target.data, 0, target.size)
        kernel.LocalFree(target.data)


# ---- el código del launcher, que firma y comprueba ----

def launcher_check():
    """El programa de pruebas del launcher, compilado con las reglas de ahora."""
    env = dict(os.environ)
    env.setdefault("CARGO_TARGET_DIR", str(REPO / "target" / "launcher-pruebas"))
    print("Compilando la comprobación del launcher (la primera vez tarda unos minutos)...", flush=True)
    r = sp.run(["cargo", "test", "--locked", "--lib", "--no-run", "--message-format=json"], cwd=CRATE, env=env,
               stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.PIPE, creationflags=NO_WINDOW | LOW)
    if r.returncode:
        raise Wrong("No compila la comprobación del launcher:\n" + r.stderr.decode("utf8", "replace")[-3000:])
    found = [m["executable"] for m in map(json.loads, r.stdout.splitlines())
             if m.get("reason") == "compiler-artifact" and m.get("executable") and m["target"]["name"] == "launcher_lib"]
    need(found, "cargo no ha dicho dónde está la comprobación del launcher")
    return found[-1]


SAID = {
    "LIST_KEY_IS_NOT_THE_PAIR": "Esa clave NO es la pareja de la clave pública que llevan los launchers (update-keys.txt). No se ha firmado nada.",
    "LIST_NO_KEY": "La clave no tiene 32 bytes.",
    "manifest_signature": "La firma de la lista no es de una clave que el launcher conozca.",
    "manifest_wrong": "El launcher rechazaría la lista: hay un nombre, una dirección o un dato que no admite.",
    "manifest_older": "La lista es más antigua que la publicada.",
    "manifest_expired": "La lista está caducada.",
}


def desk(program, what, file, keys, last=0, seed=None):
    need(seed is None or len(seed) == 32, SAID["LIST_NO_KEY"])
    env = dict(os.environ, SUSPECT_LIST=str(file), SUSPECT_LIST_KEYS=str(keys), SUSPECT_LIST_DO=what, SUSPECT_LIST_LAST=str(last))
    r = sp.run([program, "update::tests::publishers_list", "--exact", "--ignored", "--nocapture"], env=env,
               input=seed or b"", stdout=sp.PIPE, stderr=sp.STDOUT, creationflags=NO_WINDOW)
    said = r.stdout.decode("utf8", "replace")
    if r.returncode or "LIST_ACCEPTED" not in said:
        raise Wrong(next((text for code, text in SAID.items() if code in said), "La comprobación del launcher ha fallado:\n" + said[-1500:]))


# ---- lo que se publica ----

def checked_release(folder):
    """Los archivos de la release, cada uno como lo dice su SHA256SUMS.txt."""
    need(folder.is_dir(), f"No está la carpeta {folder}")
    named = re.fullmatch(r"VIctory-Suspect-v(\d+\.\d+\.\d+)", folder.name)
    need(named, f"La carpeta se tiene que llamar VIctory-Suspect-v<version>, sin nada detrás: {folder.name}")
    sums = {}
    for line in (folder / "SHA256SUMS.txt").read_text(encoding="utf-8-sig").splitlines():
        if line.strip():
            sha, name = line.split(maxsplit=1)
            sums[name.strip()] = sha.lower()
    here = {f.name for f in folder.iterdir()} - {"SHA256SUMS.txt"}
    need(here == set(sums), f"La carpeta no tiene lo que dice su SHA256SUMS.txt: {sorted(here ^ set(sums))}")
    for name, sha in sums.items():
        need(re.fullmatch(r"[A-Za-z0-9._-]+", name), f"GitHub cambia los nombres con espacios o acentos: {name}")
        need(sha256(folder / name) == sha, f"{name} no es el archivo que dice SHA256SUMS.txt")
    return named[1], sums


def program_version(path):
    """La versión que Windows lee en el .exe, sin abrirlo (dentro lleva otros programas, con la suya). El launcher
    que se actualiza la espera al arrancar el nuevo: si no coincide con la de la lista, vuelve al anterior."""
    dll = C.WinDLL("version")
    size = dll.GetFileVersionInfoSizeW(str(path), None)
    data, at, n = C.create_string_buffer(size or 1), C.c_void_p(), C.c_uint()
    if not size or not dll.GetFileVersionInfoW(str(path), 0, size, data) or not dll.VerQueryValueW(data, "\\", C.byref(at), C.byref(n)):
        return ""
    high, low = (C.c_uint32 * 13).from_address(at.value)[4:6]
    return f"{high >> 16}.{high & 0xFFFF}.{low >> 16}"


def entry(folder, name, sha, version, tag):
    return {"tag": f"v{version}", "version": version, "url": f"{PAGE}download/{tag}/{name}", "size": (folder / name).stat().st_size, "sha256": sha}


def engine_entry(release, sums, engine, tag, min_launcher):
    info = json.loads((engine / "package" / "build-info.json").read_text(encoding="utf-8-sig"))
    version = info["version"]
    need(info["project"] == "victory-suspect" and re.fullmatch(r"\d+\.\d+\.\d+", version), "El paquete del motor no es una versión terminada")
    need(info.get("dirty") is False, "El motor se compiló con cambios sin guardar")
    name = f"VIctory-Suspect-Engine-{version}.zip"
    need(name in sums, f"{name} no está en la carpeta de la release")
    need(sha256(engine / name) == sums[name], f"{name} no es el mismo en la release y en la carpeta del motor")
    with zipfile.ZipFile(release / name) as z:
        with z.open("victory-suspect.exe") as f:
            exe = hashlib.file_digest(f, "sha256").hexdigest()
        inside = json.loads(z.read("build-info.json").decode("utf-8-sig"))
    need(exe == info["sha256"].lower() == inside["sha256"].lower(), "victory-suspect.exe no es el que dice build-info.json")
    need(inside.get("shaders") == info.get("shaders"), "La palabra de los shaders no es la misma dentro del ZIP")
    e = entry(release, name, sums[name], version, tag)
    e["exe_sha256"] = exe
    if order(version) >= (2, 0, 0):
        # Los launchers 1.x no saben jugar con estos motores: así les piden actualizarse antes.
        e["min_launcher"] = min_launcher
        need(re.fullmatch(r"[0-9a-f]{64}", info.get("shaders", "")), "Al motor le falta la palabra de los shaders (build-info.json)")
        e["shaders"] = info["shaders"]
    return e


def previous(given, scratch, program, keys):
    """La lista publicada ahora, con su firma comprobada (aunque haya caducado)."""
    file = scratch / "anterior.json"
    for end in ("", ".sig"):
        if given:
            data = Path(f"{given}{end}").read_bytes()
        else:
            ask = urllib.request.Request(f"{PAGE}latest/download/{LIST}{end}", headers={"User-Agent": "curl"})
            with urllib.request.urlopen(ask, timeout=30) as r:
                data = r.read(1 << 20)
        Path(f"{file}{end}").write_bytes(data)
    desk(program, "previous", file, keys)
    return json.loads(file.read_bytes())


STEPS = """QUÉ SUBIR A GITHUB: VIctory Suspect {version}

Sube TODOS los archivos de esta carpeta menos este QUE-SUBIR.txt:

{files}

PASOS

1. Abre https://github.com/DKSus17/Suspect/releases/new
2. En «Choose a tag» escribe {tag} y elige «Create new tag: {tag} on publish».
   Tiene que ser {tag} exacto: las direcciones de la lista llevan ese nombre.
3. Pon el título (VIctory Suspect {version}) y el texto.
4. Arrastra los archivos de la lista de arriba y espera a que terminen de subir. No les cambies el nombre.
5. Deja «Set as a pre-release» SIN marcar y marca «Set as the latest release».
   Los launchers solo miran la release marcada como «latest».
6. Cuando estén todos arriba, pulsa «Publish release». Si vas a tardar, usa «Save draft» y publica después.

No borres las releases anteriores: sus motores siguen en la lista para poder volver atrás.
Si algún día publicas otra cosa en el repositorio, quítale la marca «latest»: GitHub la pone sola en cada release
nueva, y sin stable.json y stable.json.sig dentro ningún launcher encontraría actualizaciones.

CÓMO VER QUE FUNCIONA

1. Abre https://github.com/DKSus17/Suspect/releases/latest/download/stable.json
   Tiene que salir "serial": {serial}
2. Abre un launcher anterior y entra en Versiones > Comprobar en GitHub.
   Tiene que ofrecer {offers}.
{old}
La lista vale hasta el {until}. Antes de ese día tiene que haber otra publicación, o los launchers
dirán que la lista ha caducado (el juego se abre igual).
"""


def prepare(a):
    release = Path(a.release).resolve()
    version, sums = checked_release(release)
    tag = f"v{version}"
    out = Path(a.salida).resolve() if a.salida else REPO / "entrega" / f"github-{tag}"
    need(not out.exists(), f"{out} ya existe. Bórrala o cámbiale el nombre y vuelve a empezar.")
    keys = Path(a.claves).resolve()
    trusted = [l.strip() for l in keys.read_text(encoding="utf-8-sig").splitlines() if l.strip() and not l.startswith("#")]
    for name in ("LEEME.txt", "README.txt", f"{release.name}-source.zip", f"{release.name}-licenses.zip"):
        need(name in sums, f"Falta {name} en la carpeta de la release")
    engines = [n for n in sums if n.startswith("VIctory-Suspect-Engine-")]
    need(bool(engines) == bool(a.motor), "La release trae motor: di su carpeta con --motor" if engines else "La release no trae motor: quita --motor")
    need(engines or LAUNCHER in sums, "La release no trae ni launcher ni motor")

    program = launcher_check()
    work = out.with_name(out.name + ".haciendo")
    need(not work.exists(), f"Ha quedado {work} de un intento cortado: bórrala")
    scratch = work.with_name(work.name + ".tmp")
    need(not scratch.exists(), f"Ha quedado {scratch} de un intento cortado: bórrala")
    work.mkdir(parents=True)
    scratch.mkdir()
    try:
        old = previous(a.lista_anterior, scratch, program, keys)
        now = int(time.time())
        m = {"schema": 1, "project": "victory-suspect", "channel": "stable", "serial": max(now, old["serial"] + 1), "expires": now + LASTS}
        notes = []

        if LAUNCHER in sums:
            data = (release / LAUNCHER).read_bytes()
            own = program_version(release / LAUNCHER)
            need(own, f"No se lee la versión de {LAUNCHER}")
            need(any(k.encode() in data for k in trusted), f"{LAUNCHER} no lleva la clave pública de {keys.name}: no aceptaría esta lista ni las siguientes")
            m["launcher"] = entry(release, LAUNCHER, sums[LAUNCHER], own, tag)
            was = old.get("launcher") or {}
            need(not was or order(own) >= order(was["version"]), f"El launcher {own} es más antiguo que el publicado ({was.get('version')})")
            if was.get("version") == own and was["sha256"] != sums[LAUNCHER]:
                notes.append(f"El launcher {own} ya estaba publicado con otro contenido: quien lo tenga no recibirá este. Si cambia algo, súbele la versión.")
            if engines and not any(sums[n].encode() in data for n in engines):
                notes.append("El launcher no lleva dentro este motor (engine-release.json): lo ofrecerá por la lista.")
        elif old.get("launcher"):
            m["launcher"] = old["launcher"]

        kept = old["engines"]
        if a.motor:
            e = engine_entry(release, sums, Path(a.motor).resolve(), tag, a.launcher_minimo)
            need("launcher" in m and order(m["launcher"]["version"]) >= order(a.launcher_minimo), f"El motor pide el launcher {a.launcher_minimo} y la lista no lo ofrece")
            for o in kept:
                need(o["tag"] != e["tag"] or o["exe_sha256"] == e["exe_sha256"], f"El motor {e['version']} ya está publicado con otro programa. Quien lo tenga no podría cambiarlo: súbele la versión.")
                need(order(o["version"]) <= order(e["version"]), f"En la lista ya hay un motor más nuevo ({o['version']})")
            kept = [e] + [o for o in kept if o["tag"] != e["tag"]]
        m["engines"] = kept

        for name in sums:
            shutil.copyfile(release / name, work / name)
            need(sha256(work / name) == sums[name], f"{name} no se ha copiado bien")
        (work / LIST).write_text(json.dumps(m, indent=2) + "\n", encoding="utf8", newline="\n")
        desk(program, "sign", work / LIST, keys, old["serial"], dpapi(Path(os.path.expandvars(a.clave)).read_bytes()))
        # Otra vez, ya sin la clave: lo que hará el launcher de un jugador que vio la lista anterior.
        desk(program, "check", work / LIST, keys, old["serial"])

        total = dict(sums, **{n: sha256(work / n) for n in (LIST, LIST + ".sig")})
        (work / "SHA256SUMS.txt").write_text("".join(f"{s}  {n}\n" for n, s in sorted(total.items())), encoding="utf8", newline="\n")
        files = sorted([*total, "SHA256SUMS.txt"])
        newest = max(m["engines"], key=lambda e: order(e["version"]))
        offers = ([f"el launcher {m['launcher']['version']}"] if LAUNCHER in sums else []) + ([f"el motor {newest['version']}"] if a.motor else [])
        from_old = ("   Con un launcher 1.2.0 sale primero el launcher; el motor nuevo, después, ya con el launcher nuevo abierto.\n"
                    if a.motor and "min_launcher" in newest else "")
        text = STEPS.format(version=version, tag=tag, serial=m["serial"], offers=" y ".join(offers), old=from_old,
                            files="\n".join(f"   {n}" for n in files), until=time.strftime("%d/%m/%Y", time.localtime(m["expires"])))
        (work / "QUE-SUBIR.txt").write_bytes(b"\xef\xbb\xbf" + text.replace("\n", "\r\n").encode())
        work.rename(out)
    except BaseException:
        shutil.rmtree(work, ignore_errors=True)
        raise
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print(f"\nListo: {out}")
    for n in files:
        print(f"  {n}")
    print(f"Lista firmada y aceptada por el código del launcher: serial {m['serial']}, motores {', '.join(e['version'] for e in m['engines'])}.")
    for n in notes:
        print(f"OJO: {n}")
    print("No se ha subido nada. Los pasos están en QUE-SUBIR.txt.")


def main():
    p = argparse.ArgumentParser(description="Prepara la carpeta de una release de GitHub con su lista firmada. No sube nada.")
    p.add_argument("--release", required=True, help="dist\\release\\VIctory-Suspect-v<version>")
    p.add_argument("--motor", help="la carpeta del paquete del motor (dist\\engine\\...), con su ZIP y package\\build-info.json")
    p.add_argument("--clave", required=True, help="el archivo de la clave (updates.key.dpapi)")
    p.add_argument("--launcher-minimo", default="2.0.0", help="el launcher más antiguo que sabe jugar con este motor")
    p.add_argument("--lista-anterior", help="stable.json publicado, con su .sig al lado (si no, se lee de GitHub)")
    p.add_argument("--claves", default=str(KEYS), help="las claves públicas del launcher")
    p.add_argument("--salida", help="otra carpeta en lugar de entrega\\github-v<version>")
    try:
        prepare(p.parse_args())
    except (Wrong, OSError, KeyError, TypeError, ValueError, zipfile.BadZipFile) as e:
        print(f"NO SE HA PREPARADO NADA: {e if isinstance(e, Wrong) else f'{type(e).__name__}: {e}'}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf8", errors="replace")
    sys.exit(main())
