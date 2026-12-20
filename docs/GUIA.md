# VIctory Suspect v1.2.0 para Windows

[Inicio](../LEEME.md) · [English](INSTALLATION.md) · [Galería](GALLERY.md) · [Descargas de GitHub](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0)

## Descarga

Necesitas Windows x64, una gráfica NVIDIA y tu propia copia del juego 1.0.2.1. El paquete del motor no incluye los archivos del juego ni las bibliotecas DLSS de NVIDIA.

| Archivo | Para qué sirve |
| --- | --- |
| [VIctory-Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe) | Abre y configura el launcher. Si ya tenías una versión, ciérrala antes de sustituir el archivo. |
| [VIctory-Suspect-v1.2.0.zip](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0.zip) | Instala el motor sin descomprimir el ZIP. |
| [SHA256SUMS.txt](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/SHA256SUMS.txt) | Permite comprobar que el archivo coincide con el de la versión publicada. |

Antes de abrir los archivos, ejecuta en PowerShell desde la carpeta de descarga los comandos correspondientes y compara los 64 caracteres de cada resultado con la línea del mismo archivo. Si hay diferencias, detente y revisa la descarga.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\VIctory-Suspect-Launcher.exe
Get-FileHash -Algorithm SHA256 -LiteralPath .\VIctory-Suspect-v1.2.0.zip
```

## Instalación

1. Abre el launcher y pulsa el engranaje. En **Ajustes → Carpeta del juego**, elige la carpeta que contiene `game_scarlett_master.exe`.
2. En **Biblioteca → Versiones**, pulsa **Comprobar en GitHub**. Cuando aparezca la versión 1.2.0, pulsa **Descargar motor**. Si ya tienes el ZIP, usa **Añadir ZIP local** y selecciónalo directamente.
3. En los motores instalados, busca **En uso** junto a la versión 1.2.0. Para cambiar de versión pulsa **Usar** en la que quieras probar. El launcher se actualiza por separado.
4. Si tienes una GeForce RTX compatible y quieres DLSS, sigue los pasos de [Gráficos](#gráficos). Comprueba también tus [ajustes de privacidad](#privacidad-en-discord).
5. Pulsa **JUGAR**. El primer inicio prepara los shaders y las instrucciones de dibujo. Puede tardar varios minutos. Si el contador avanza, espera a que el juego arranque automáticamente.

[Ver la pantalla de versiones](media/v1.2.0/versions-es.png) · [Ver la carpeta del juego](media/v1.2.0/settings-es.png)

## Gráficos

**DLSS.** Instala primero el motor. En **Herramientas → Ajustes NVIDIA → Archivos de NVIDIA**, usa la página de descarga de NVIDIA para obtener el [SDK Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16). Pulsa **Elegir ZIP** y revisa si queda algún archivo pendiente. Ya en partida, comprueba el reescalado activo con **F10**.

**FSR.** El proveedor predeterminado en **Gráficos → Proveedor de FSR** es **FSR oficial**. El modo opcional **FSR 4 INT8** de fsr4xyz es una modificación de la comunidad sin firma ni certificación. Su inclusión no acredita compatibilidad oficial con NVIDIA ni una mejora de rendimiento. El cambio de proveedor se aplica al reiniciar el juego y deja DLSS como estaba. Para volver al original, elige **FSR oficial** y reinicia el juego.

**Pantallas.** Si la imagen aparece demasiado blanca, comprueba qué monitor usa el juego y si el HDR de Windows coincide con ese monitor. En una pantalla sin HDR utiliza SDR antes de ajustar el brillo.

## Menús y controles

| Tecla | Uso |
| --- | --- |
| **F2** | Abre SUSPECT Menu en el modo historia. Actívalo o desactívalo en **Mods → Menú de mods en el juego** antes de iniciar la partida. Guarda una copia de tu partida antes de hacer cambios. |
| **F9** | Cambia la vista del monitor de rendimiento. **Real FPS** también aparece en la barra de la ventana y cuenta los fotogramas que dibuja el motor antes de generar otros adicionales. |
| **F10** | Permite revisar los gráficos y los controles durante la partida. Con mando pulsa **Vista + Menú** a la vez. |

## Privacidad en Discord

Para desactivar la integración, selecciona **Ajustes → Juego → Mostrar en Discord → Desactivado** antes de jugar. [Ver el ajuste en español](media/v1.2.0/discord-es.png).

Si quieres compartir actividad, abre Discord en el PC y permite compartirla en sus ajustes. Para esta función necesitas PowerShell 7 y que Windows encuentre `pwsh.exe` en `PATH`. El juego funciona sin esta integración.

La actividad puede incluir el personaje, el modo de desplazamiento, la zona aproximada del mapa y las estrellas de búsqueda si el menú F2 está cargado y dispone de los datos. El texto sigue el idioma de Windows cuando hay una traducción disponible. El ajuste del launcher controla la integración de SUSPECT. Revisa también los ajustes de actividad de Discord si el cliente detecta el juego por su cuenta.

## Si tienes problemas

- **Falla la descarga.** Comprueba que has elegido el ZIP del motor. Los paquetes de código fuente o licencias se distribuyen por separado.
- **No aparece F2.** Comprueba el interruptor de Mods, reinicia y prueba en el modo historia. Si el fallo empezó al activar un mod, desactívalo y repite los mismos pasos.
- **Quiero comparar los FPS.** Deja terminar la primera carga. Repite el mismo recorrido y conserva la resolución, la generación de fotogramas, el tráfico, la distancia de dibujo y los programas abiertos. Anota por separado los FPS reales y los mostrados.
- **Necesito ayuda.** [Describe el fallo](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) con la versión, el equipo y los pasos para reproducirlo. Oculta nombres de usuario, identificadores y rutas personales. Evita adjuntar partidas, archivos del juego o volcados de memoria.

[Créditos](../LEEME.md#créditos) · [Pruebas realizadas](../TEST_RESULTS.md#v120) · [Guías en inglés](README.md)
