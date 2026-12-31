# Experimental Proton client

This directory keeps the Linux and Steam client from revision 8cadb431, including
its shortcuts and Proton settings. From 2.1.0 on it starts the 2.x engines as the
Windows client does: `suspect.toml` through `--config`, the engine's own loading
screen and the `suspect-cache-2` cache (`src-tauri/src/toml_start.rs`). It also
starts Suspect Native (`src-tauri/src/native.rs`). It reads three files of the
Windows client, so both download the same engines and trust the same key:
`launcher/src-tauri/engine-release.json`, `native-release.json` and
`update-keys.txt`.

`scripts/prepare-version.py` sets its version with the other programs.

    suspect-launcher --doctor

says what a PC lacks for a start through Proton (`src-tauri/src/doctor.rs`). The
command that installs the client, from the repository root:

    bash launcher/linux/install.sh

The native Windows client in launcher/ has its own updater. Linux CI builds this
client on Ubuntu and on Arch and tests it. No start through Proton is tested there:
Linux support is experimental.
