# VIctory Suspect

VIctory Bogdy solo para tarjetas NVIDIA, con launcher propio. English: [README.md](README.source.md).

Es una versión modificada de [VIctory Bogdy](https://git.victorybogdy.com/victory-bogdy/victory-bogdy) V2.5.0, una capa de
compatibilidad para ejecutar el título en Windows x64. Necesitas tu propia copia del juego: no incluye ningún archivo del
juego ni los de DLSS, que son de NVIDIA.

- **Descargar**: `VIctory-Suspect-Launcher.exe`, en [Versiones](https://git.victorybogdy.com/victory-bogdy/victory-suspect/releases).
  El launcher descarga el motor él solo.
- Instalar y jugar: [docs/v1.0/LEEME.txt](../../docs/v1.0/LEEME.txt)
- Qué trae y qué falla todavía: [docs/v1.0/notas.md](../../docs/v1.0/notas.md)
- Qué se ha probado y medido: [TEST_RESULTS.md](../../TEST_RESULTS.md)
- Cambios: [CHANGELOG.md](../../CHANGELOG.md)
- Créditos: [engine/NOTICE.md](../../engine/NOTICE.md) y [launcher/NOTICE.md](../../launcher/NOTICE.md)
- Apóyanos: https://www.patreon.com/suspectproject

| Carpeta | Qué tiene |
|---|---|
| `engine` | El motor, `victory-suspect.exe` (Rust) |
| `launcher` | El launcher, `VIctory-Suspect-Launcher.exe` (Tauri 2, HTML sin más) |
| `menu` | Nuestro pequeño cambio a Bogdy Menu, el menú de mods opcional |
| `scripts` | Scripts para compilar y empaquetar |

## Compilar

Los pasos están en [README.md](README.source.md#build).

## Licencia

GPL-3.0 o posterior ([LICENSE](../../LICENSE)). No tiene relación con Rockstar Games, Take-Two, Microsoft ni NVIDIA.
