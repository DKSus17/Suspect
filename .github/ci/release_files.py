"""Validate a tag, generate bilingual fallback guides and check release bytes."""
import hashlib
import json
import os
import re
import sys
import tomllib
import zipfile
from pathlib import Path

GH = "https://github.com/DKSus17/Suspect"
VB = "https://git.victorybogdy.com/victory-bogdy/victory-suspect"
TAG = re.compile(r"v(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}(?:-(?:alpha|beta|rc)(?:\.[0-9]+)?)?")
LAUNCHER = "VIctory-Suspect-Launcher.exe"
MENU = "BogdyMenu-1.0.0-suspect-source.zip"


def names(tag):
    """The product, the launcher's names, the stem of the release, the engine ZIP and its program: of 3.0.0 on, or of before."""
    if int(tag[1:].split(".")[0]) >= 3:
        # Both launcher names are one file: the launchers 1.x and 2.x update only from the name of before.
        return "Suspect", ["Suspect-Launcher.exe", LAUNCHER], "Suspect-" + tag, f"Suspect-Classic-{tag[1:]}.zip", "suspect-classic.exe"
    return "VIctory Suspect", [LAUNCHER], "VIctory-Suspect-" + tag, f"VIctory-Suspect-{tag}.zip", "victory-suspect.exe"


def has_menu(tag):
    """Only the releases 1.x came with Bogdy Menu and its source."""
    return tag.startswith("v1.")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check(ok, message):
    if not ok:
        raise ValueError(message)


def version():
    engine = tomllib.loads(Path("engine/Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
    launcher = tomllib.loads(Path("launcher/src-tauri/Cargo.toml").read_text("utf8"))["package"]["version"]
    ui = json.loads(Path("launcher/src-tauri/tauri.conf.json").read_text("utf8"))["version"]
    tag = "v" + launcher
    npm = json.loads(Path("launcher/package.json").read_text("utf8"))
    lock = json.loads(Path("launcher/package-lock.json").read_text("utf8"))
    check(TAG.fullmatch(tag) and len(tag) <= 64
          and launcher == ui == npm["version"] == lock["version"] == lock["packages"][""]["version"],
          "Launcher, Tauri and npm must agree on the version")
    # A release that does not change Suspect Classic keeps it as it was, with its number: nobody downloads it again.
    number = lambda v: [int(n) for n in v.split("-")[0].split(".")]
    check(TAG.fullmatch("v" + engine) and number(engine) <= number(launcher), "The engine is of a later version than the launcher")
    if os.environ.get("GITHUB_EVENT_NAME") == "push" and os.environ.get("GITHUB_REF", "").startswith("refs/tags/"):
        check(os.environ["GITHUB_REF"] == "refs/tags/" + tag, "Tag does not match the source version")
    return tag


def notes(tag, base):
    folder = Path("docs") / tag / "release"
    url = f"{base}/releases/download/{tag}"
    _, launchers, _, engine, _ = names(tag)
    links = (f"[Launcher]({url}/{launchers[0]}) · [Engine ZIP]({url}/{engine}) · "
             f"[SHA-256]({url}/SHA256SUMS.txt) · [README]({url}/README.txt) · [LEEME]({url}/LEEME.txt)")
    parts = [links]
    for title, file, default in [
        ("English", "notes.md", "Open the launcher and choose **Versions → Download engine**." + " Press **F2** for Bogdy Menu." * has_menu(tag)),
        ("Español", "notas.md", "Abre el launcher y pulsa **Versiones → Descargar motor**." + " Abre Bogdy Menu con **F2**." * has_menu(tag))
    ]:
        path = folder / file
        body = path.read_text("utf-8-sig").strip() if path.is_file() else default
        parts.append(f"## {title}\n\n{body}")
    return "\n\n".join(parts)


def guides(tag):
    out = Path("dist/guides")
    out.mkdir(parents=True, exist_ok=True)
    product, (launcher, *_), _, name, _ = names(tag)
    for filename, text in [
        ("README.txt", f"""Open {launcher} on Windows x64. Choose your game folder in Settings.
Select Versions > Download engine. To install locally, select Add local ZIP
and choose {name} without extracting it. Apply a graphics profile and press Play.
{"F2 opens Bogdy Menu. " * has_menu(tag)}F9 shows performance. F10 opens graphics settings.
Compare your downloads with SHA256SUMS.txt."""),
        ("LEEME.txt", f"""Abre {launcher} en Windows x64. Elige la carpeta del juego en Ajustes.
Pulsa Versiones > Descargar motor. Para instalarlo manualmente, elige Añadir ZIP local
y selecciona {name} sin descomprimirlo. Aplica tu perfil gráfico y pulsa Jugar.
{"F2 abre Bogdy Menu. " * has_menu(tag)}F9 muestra el rendimiento. F10 abre los ajustes gráficos.
Comprueba las descargas con SHA256SUMS.txt.""")
    ]:
        custom = Path("docs") / tag / "release" / filename
        if custom.is_file():
            text = custom.read_text("utf-8-sig")
        (out / filename).write_text(f"{product} {tag}\n\n{text}\n\n{GH}/releases/tag/{tag}\n{VB}/releases/tag/{tag}\n", encoding="utf8")


def verify(folder, tag):
    check(TAG.fullmatch(tag), "Invalid version")
    _, launchers, stem, zipname, program = names(tag)
    required = {*launchers, zipname, stem + "-source.zip", stem + "-licenses.zip", "README.txt", "LEEME.txt"}
    if has_menu(tag):
        required.add(MENU)
    signed = tag == "v1.2.0"
    if signed:
        compact = {"VIctory-Suspect-Engine-1.2.0.zip", "VIctory-Suspect-Runtime-1.2.0.zip"}
        required.update(compact | {"stable.json", "stable.json.sig", "VIctory-Suspect-1.2.0-NVIDIA-fuentes.zip",
                                   "VIctory-Suspect-Launcher-1.2.0-source.zip"})
    rows = (folder / "SHA256SUMS.txt").read_text("ascii").splitlines()
    hashes = {name: digest for digest, name in (line.split("  ", 1) for line in rows)}
    check(len(rows) == len(required) and set(hashes) == required, "Incomplete checksum list")
    check({f.name for f in folder.iterdir()} == required | {"SHA256SUMS.txt"}, "Unexpected asset set")
    check(len({hashes[name] for name in launchers}) == 1, "The two launcher names must be one file")
    for f in folder.iterdir():
        check(f.is_file() and not f.is_symlink() and f.stat().st_size, "Invalid release file")
        if f.name in hashes:
            check(sha(f.read_bytes()) == hashes[f.name], "Wrong checksum for " + f.name)
        if f.suffix == ".zip" and not (signed and f.name in compact):
            with zipfile.ZipFile(f) as z:
                check(not z.testzip(), f"Damaged ZIP {f.name}")
    with zipfile.ZipFile(folder / (stem + "-source.zip")) as src:
        manifest = json.loads(src.read(stem + "-source/launcher/src-tauri/engine-release.json"))
    if signed:
        import runpy
        verify_parts = runpy.run_path(str(Path(__file__).with_name("signed_components.py")))["check_components"]
        verify_parts(folder, tag, hashes, manifest)
        hashes["SHA256SUMS.txt"] = sha((folder / "SHA256SUMS.txt").read_bytes())
        return hashes
    with zipfile.ZipFile(folder / zipname) as z:
        info = json.loads(z.read("build-info.json"))
        exe = sha(z.read(program))
        check(info["version"] == tag[1:] and not info["dirty"] and exe == info["sha256"], "Engine metadata mismatch")
        if os.getenv("GITHUB_SHA"):
            check(len(info["commit"]) >= 8 and os.environ["GITHUB_SHA"].startswith(info["commit"]), "Unexpected source revision")
        if has_menu(tag):
            check(sha(z.read(info["menu_zip"])) == info["menu_sha256"] and hashes[MENU] == info["menu_source_sha256"], "Bogdy Menu mismatch")
    check(manifest == dict(version=tag[1:], tag=tag, url=f"{VB}/releases/download/{tag}/{zipname}",
                           size=(folder / zipname).stat().st_size, sha256=hashes[zipname], exe_sha256=exe),
          "Bundled engine address or digest does not match")
    hashes["SHA256SUMS.txt"] = sha((folder / "SHA256SUMS.txt").read_bytes())
    print(f"Verified {len(hashes)} assets and the launcher manifest for {tag}")
    return hashes


if __name__ == "__main__":
    tag = version()
    if sys.argv[1] == "version":
        print(tag)
    elif sys.argv[1] == "guides":
        guides(tag)
    elif sys.argv[1] == "verify":
        verify(Path(sys.argv[2]), tag)
    else:
        sys.exit("Unknown step")
