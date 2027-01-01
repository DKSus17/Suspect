![Suspect · Player guide](media/play.svg)

[Inicio](../LEEME.md)  ·  [Guías en inglés](README.md)  ·  [Descargas](https://github.com/DKSus17/Suspect/releases)

# Guía de Suspect 3.3.1

[Descarga](#descarga) · [Instalación](#instalación) · [Actualizar](#actualizar) · [Gráficos](#gráficos) · [Mods](#mods) · [Controles](#menús-y-controles) · [Discord](#privacidad-en-discord) · [Preguntas](#preguntas-frecuentes) · [Problemas](#si-tienes-problemas) · [English](INSTALLATION.md)

## Descarga

Suspect 3.0.0 es un solo launcher con dos motores: **Suspect Native**, que es una versión modificada de otro proyecto libre (GPL-3.0-or-later, [créditos](../LEEME.md#créditos)), y **Suspect Classic**. Hasta la versión 2.4.0 el proyecto se llamaba VIctory Suspect. Necesitas Windows 10 u 11 de 64 bits y tu propia copia del juego: el launcher te avisa si su versión no es la compatible. No se incluye ningún archivo del juego. Lo demás depende del motor:

- **Suspect Classic** — Una NVIDIA GTX 16, RTX 20 o posterior, un procesador con AVX2 y unos 10 GB libres para la caché. Con una GTX 16 los interiores salen mal de luz: usa Native.
- **Suspect Native** — Una NVIDIA GTX 16, RTX 20 o posterior, una AMD RX 6000 o posterior, o una Intel Arc. No sirven: GTX 10 y anteriores, RX 5000, RX 500 y anteriores. Lo que pide a la tarjeta: Direct3D 12 de nivel de características 12_0, Shader Model 6.6, resource binding de nivel 3, tiled resources de nivel 2, mesh shaders y enhanced barriers, que necesitan un driver reciente. Resizable BAR no es obligatorio. Solo lo hemos probado en Windows 11.

No hace falta que busques los datos de tu tarjeta: el launcher se lo pregunta a ella y dice, para cada motor, si puede funcionar y, si no, por qué. Donde esta guía habla de F10, de las opciones del motor o de sus shaders, habla de Suspect Classic. Suspect Native tiene su propio menú dentro del juego, en **F1**.

| Archivo de la [v3.3.1](https://github.com/DKSus17/Suspect/releases/tag/v3.3.1) | Para qué sirve |
| --- | --- |
| [Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Launcher.exe) | Empieza por aquí si es una instalación nueva. El launcher descarga el motor que elijas, Suspect Native o Suspect Classic. |
| [VIctory-Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe) | El mismo launcher, byte a byte, con el nombre que tenía hasta la 2.4.0. Úsalo para [sustituir a mano un launcher anterior](#actualizar). También es el archivo que descargan los launchers 2.x para actualizarse. |
| [Suspect-Classic-3.2.1.zip](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Classic-3.2.1.zip) | Solo si quieres instalar Suspect Classic a mano. Pesa unos 380 MB. No lo extraigas. |
| `Suspect-Native-3.3.1.exe` | Suspect Native 3.3.1, una versión modificada de otro proyecto libre ([créditos](../LEEME.md#créditos)), con la identidad de Suspect. El launcher lo descarga, lo comprueba y lo pone en su sitio él solo. Su código fuente va aparte, en `Suspect-Native-3.3.1-source.zip`. |
| [SHA256SUMS.txt](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/SHA256SUMS.txt) | Para comprobar que una descarga es el archivo publicado. |
| Archivos que acaban en `-source.zip` o `-licenses.zip` | Para leer o compilar el código y revisar las licencias: `Suspect-v3.3.1-source.zip` y `Suspect-v3.3.1-licenses.zip`. No se pueden instalar como motor. |

Los archivos de las versiones hasta la 2.4.0 conservan los nombres con los que se publicaron, como `VIctory-Suspect-Engine-2.4.0.zip`.

> [!IMPORTANT]
> Los ejecutables no están firmados, así que SmartScreen o tu antivirus pueden avisar. No desactives el antivirus. Para comprobar una descarga, ejecuta esto en PowerShell desde su carpeta y compara el resultado entero con la línea del mismo archivo en la lista. Si no coinciden, no lo abras. Suspect Native crea además su propio programa en tu PC, a partir de tu copia del juego: `suspect-native.exe`, que se llama `suspect-native.new` mientras se escribe. Tampoco está firmado, y tu antivirus puede avisar de él en el primer arranque.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\Suspect-Launcher.exe
```

## Instalación

1. Abre `Suspect-Launcher.exe`. En **Ajustes → Carpeta del juego**, elige la carpeta que contiene `game_scarlett_master.exe`.
2. En **Biblioteca → Versiones**, instala tu motor. Puedes tener los dos.
   - **Suspect Native** — Pulsa **Instalar** en SUSPECT NATIVE.
   - **Suspect Classic** — Pulsa **Descargar motor**. Para instalarlo a mano, pulsa **Añadir ZIP local** y elige `Suspect-Classic-3.2.1.zip` sin extraerlo. Comprueba que la 3.2.1 pone **En uso**.
3. Elige **SUSPECT NATIVE** o **SUSPECT CLASSIC** en la primera página. El launcher recuerda el último que usaste.
4. Solo Suspect Classic: en **Gráficos → Ajustes avanzados**, aplica el **Punto de partida** de tu tarjeta.
5. Solo Suspect Classic, recomendado: en **Herramientas → Windows y PC → Perfil del driver**, pulsa **Configurar el perfil**. Sin él, el juego puede cerrarse solo. Cambia un único valor del driver, solo para el archivo del propio juego (`suspect-classic.exe` y los nombres que tenía antes), y Windows pide permiso de administrador. El driver reconoce el juego por el nombre de su archivo, así que si pusiste el perfil en una versión anterior hay que repetirlo una vez al pasar a la 3.0.0.
6. Pulsa **Jugar**. Con Classic, el primer arranque prepara los shaders y puede tardar 30 minutos o más. Con Native, el primer arranque crea los programas del juego a partir de tus propios archivos del juego. Es largo y puede seguir en el segundo arranque. En la única serie que hemos medido (Ryzen 5 5600X, RTX 3070), el primero tardó unos 12,5 minutos y el segundo unos 13 más, después de que parásemos la compilación en segundo plano. En tu PC puede tardar más o menos. No lo cierres: el juego se abre solo cuando están listos.

Con Classic, pulsa **F10** en el juego para ver qué ajustes están funcionando de verdad. Native tiene su propio menú, en **F1**.

### Elegir la carpeta de datos

Los motores, las cachés de shaders y las partidas van en `%LOCALAPPDATA%\Suspect`. En una instalación nueva, mientras no haya nada dentro, la primera página del launcher lo dice y tiene **Cambiar…**: elige otro sitio, y el launcher crea ahí una carpeta `Suspect` y se vuelve a abrir. Tiene que estar en una unidad de este PC, fuera de la carpeta del juego. Hazlo antes de instalar un motor: después el botón ya no sale, y el launcher no mueve nada que ya exista.

Tu elección queda anotada en `%LOCALAPPDATA%\Suspect\home.txt`. En AppData se quedan esa nota, unos archivos pequeños del launcher y los datos de WebView2. Si la carpeta que elegiste no está, por ejemplo porque su unidad no está conectada, el launcher lo dice y no crea nada en otro sitio. Para volver a la carpeta de siempre, borra `home.txt`: con eso no se borra ningún dato tuyo.

## Actualizar

Antes de nada, haz una copia en **Biblioteca → Partidas → Hacer una copia**.

**Desde la 3.3.0.** Actualiza primero el launcher y después Suspect Native, en **Biblioteca → Versiones**, a la 3.3.1. El orden importa: el launcher 3.3.0 no guarda la versión que tienes, y sin ella no hay botón para volver. Suspect Classic sigue en la 3.2.1. La ventana de preparar shaders saldrá una vez más, y solo crea lo que falta. En nuestro Ryzen 5 5600X tardó 1 minuto; en una Intel Arc calculamos de 3 a 8, según el procesador, sin medir. Si no quieres esperar, pulsa **Jugar ya**: el resto se crea más tarde, y la ventana puede volver a salir hasta que termine.

**Desde la 3.2.1 o la 3.2.2.** Actualiza el launcher y después Suspect Native, en **Biblioteca → Versiones**, a la 3.3.1. Suspect Classic sigue en la 3.2.1. Después pulsa **Preparar shaders ahora** y déjalo terminar: el juego no se abre. En Windows, con una Intel se crean todos otra vez, y la primera preparación es larga. Con una NVIDIA o una Radeon solo se rehacen unos pocos.

**Desde la 3.1.0, la 3.1.1 o la 3.2.0.** Actualiza el launcher y después tus motores, en **Biblioteca → Versiones**: Suspect Native a la 3.3.1, Suspect Classic a la 3.2.1, o los dos. Los shaders de Classic no cambian, así que no los esperas otra vez. El primer arranque de Suspect Native puede tardar más, porque prepara otra vez todos los shaders; con una NVIDIA que venga de la 3.2.0, solo unos pocos. Déjalo abierto, o hazlo antes con **Preparar shaders ahora**.

**Desde la 1.2.0 o una posterior.** Actualiza primero el launcher. Tras el reinicio, abre **Biblioteca → Versiones**, instala el motor Classic y comprueba que la **v3.2.1** pone **En uso**, o instala Suspect Native, o las dos cosas. Todo lo de Classic se conserva: sus versiones, ajustes, partidas, tus propios mods, cachés e historial de sesiones. Los mods que ponía el launcher 2.x, como el menú de Insert, [no vienen con el motor 3.0.0](#si-tenías-los-mods-del-launcher-2x).

**Desde una anterior, o a mano.** Cierra el juego y el launcher, sustituye `VIctory-Suspect-Launcher.exe` por el [archivo de ese mismo nombre](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe) e instala tu motor en **Biblioteca → Versiones**. Tus accesos directos, tus anclajes y tu entrada de Steam siguen valiendo, porque el archivo conserva su nombre. `Suspect-Launcher.exe` es el mismo programa, para instalaciones nuevas. Si lo pones junto a un `VIctory-Suspect-Launcher.exe` anterior, el launcher lo dice y ofrece sustituirlo por esta versión, porque tus accesos directos y Steam pueden seguir abriendo el anterior.

**Los dos con un botón, en las próximas versiones.** Desde el launcher 3.3.1, cuando haya una versión nueva de los dos, **Biblioteca → Versiones** tendrá **Launcher y SUSPECT NATIVE**. Pulsa ahí **Actualizar y reiniciar**: actualiza el launcher, que se cierra y se vuelve a abrir, y después Suspect Native. El launcher 3.3.0 no lo tiene, así que para pasar a la 3.3.1 se actualizan por separado.

- Conserva tu carpeta de datos. Tiene tus partidas, tus ajustes y tus shaders.
- Si vienes de la 1.x, revisa tus teclas en F10. El launcher puede [recuperar las que tenías](#cómo-recupero-mis-teclas-de-la-1x).
- Si usabas el preset **PC de gama alta**, elígelo otra vez. Basta con una vez.

### Nombres nuevos en la 3.0.0

Desde la 3.0.0 el proyecto se llama Suspect, y su carpeta y sus programas tienen nombres nuevos. El launcher no borra ni copia nada: solo cambia el nombre. Aún no se ha probado desde un launcher 2.x publicado; haz antes una copia de tus partidas.

- **Carpeta de datos.** Ahora es `%LOCALAPPDATA%\Suspect`, salvo que hayas elegido otra. La primera vez que abras el launcher después de actualizar, renombra `%LOCALAPPDATA%\VIctorySuspect` de una vez, sin copiar nada, con tus partidas, ajustes, versiones, cachés y mods dentro, y te lo dice una vez. Cuando un launcher se actualiza solo, esa primera sesión todavía usa `VIctorySuspect`: la carpeta cambia de nombre la siguiente vez que abras el launcher. Si todavía no se puede renombrar, el launcher sigue usándola y lo intenta en el siguiente arranque: mira [Si tienes problemas](#la-carpeta-de-datos-tras-actualizar-a-la-300).
- **Los archivos del juego.** Ahora son `suspect-classic.exe` y `suspect-native.exe`. Los motores 2.x que ya tienes conservan sus nombres.
- **Perfil del driver de NVIDIA.** Con una tarjeta NVIDIA, acepta **Configurar el perfil** cuando el launcher lo pida, y Windows pedirá permiso de administrador, una vez. Es para Classic: sin ese perfil, el juego puede cerrarse solo. En el panel de NVIDIA se llama «Suspect (shader heap)», o «VIctory Suspect (shader heap)» si ya tenías ese.
- **Lo que tienes que repetir tú, una vez.** Las exclusiones del antivirus y lo que tengas puesto por programa o por carpeta en RTSS, Afterburner, ReShade, OBS o en los ajustes por programa de NVIDIA y de Windows. [La lista entera](v3.0.0/release/notas.md#nombres-nuevos-qué-cambia-para-ti).
- **El archivo del launcher.** Un launcher que se actualiza solo conserva su nombre, `VIctory-Suspect-Launcher.exe`. En **Ajustes → Carpetas** puedes cambiárselo a `Suspect-Launcher.exe`. Después tienes que rehacer tu entrada de Steam, tus anclajes y tus reglas del cortafuegos.
- **Una carpeta de datos propia.** La nombra `SUSPECT_HOME`. `VICTORY_SUSPECT_HOME` sigue valiendo, y si están las dos gana `SUSPECT_HOME`. Una carpeta nombrada así no se renombra nunca. Sin ninguna variable, se usa la carpeta elegida en la primera página de una instalación nueva: mira [Elegir la carpeta de datos](#elegir-la-carpeta-de-datos).
- **No abras después un launcher 2.x.** Vería una carpeta vacía. Si tienes uno, actualízalo desde dentro o sustituye `VIctory-Suspect-Launcher.exe` por el archivo nuevo de ese nombre.

**Para volver a un motor anterior**, pulsa **Usar** junto a la versión que tenías, en **Motores instalados**. En Windows, el launcher guarda también el Suspect Native de antes de la última actualización, solo ese, y solo si la hizo el launcher 3.3.1 o uno posterior. Cierra el juego y pulsa **Volver a** en **Biblioteca → Versiones**, en SUSPECT NATIVE: te pregunta antes y no descarga nada. Tus partidas y ajustes no se tocan, y puedes regresar al más nuevo ahí mismo. El siguiente arranque puede tardar más. Haz antes una copia de tus partidas: no hemos probado que una guardada con la versión nueva se abra en la anterior.

**Para volver a un launcher 2.x**, cierra antes el juego y el launcher 3.x: un launcher 2.x no sabe cuándo hay un juego 3.0 en marcha. Después, o renombra `%LOCALAPPDATA%\Suspect` a `VIctorySuspect`, o define la variable de entorno `VICTORY_SUSPECT_HOME` con la ruta completa de `%LOCALAPPDATA%\Suspect`. Un launcher 2.x no instala motores 3.0.

**Para cambiar de motor**, elige el otro en la primera página o en **Biblioteca → Versiones**. Cada motor tiene sus propios archivos, cachés, ajustes y partidas. **Biblioteca → Partidas** las pasa de cualquiera de los dos al otro: antes se guarda una copia de las que se sustituyen, y te avisa si son las más nuevas.

## Gráficos

**Suspect Native.** En tarjetas NVIDIA RTX: DLSS Super Resolution, DLAA, Ray Reconstruction y Reflex, y generación de fotogramas de DLSS en RTX 40 y 50. En cualquier tarjeta: escalado con FSR, y generación de fotogramas con FSR (2x, experimental), con Intel XeSS (2x, y hasta 4x en las de Intel) o con MVFG, que viene incluido (de 2x a 6x, experimental). XeSS SR es opcional en tarjetas compatibles y requiere `libxess.dll` por separado. El trazado de rayos es opcional y necesita DXR 1.1. Los archivos de NVIDIA, de AMD y de Intel no forman parte de Native: con una tarjeta NVIDIA y una versión de Classic instalada, el launcher le da los de esa versión (DLSS, Ray Reconstruction, generación de fotogramas, Streamline y, desde Classic 3.0.0, el archivo de DLSS 5 de tu tarjeta), y Native los conserva si borras Classic. Sin Classic, y para los de AMD e Intel, la página **Gráficos** tiene **Archivos de DLSS y FSR** mientras Native está en uso. Si faltan los de NVIDIA, la primera página lo dice y tiene el mismo botón **Descargar**. El archivo de DLSS 5 no viene en esa descarga. No lo hemos probado en una RTX 40 o 50.

**Generación de fotogramas en Suspect Native.** Se elige en **F1 → Imagen → Tipo de frame gen** o en el launcher, en **Gráficos → Avanzado**.

- **MVFG (experimental)** — Viene incluido: de 2x a 6x en cualquier tarjeta y sin archivos aparte. Los bordes y las cosas finas pueden verse borrosos o parpadear, y cuanto más alto es el número, más tiempo de la tarjeta gasta: a 4K pueden bajar tus FPS reales. Nunca se activa por su cuenta, y necesita DLSS, FSR o XeSS SR como escalador.
- En compilaciones con XeSS SR, pon `libxess.dll` de Intel junto al ejecutable interno `native/suspect-native.exe` y elige **XeSS** en F1 o escribe `upscaler = xess`. Es independiente de la generación de fotogramas de Intel y de su descarga. Automático sigue probando DLSS y después FSR. Si falta la biblioteca, F1 conserva tu elección e indica que se usa el escalador del juego.
- **FSR** — 2x en cualquier tarjeta, con los archivos de AMD. También se usa si eliges DLSS en una tarjeta que no la tiene: si faltan los archivos de AMD, F1 te ofrece descargarlos. A 4K en una tarjeta de 8 GB baja mucho los FPS.
- **Intel XeSS** — 2x en cualquier tarjeta, y hasta 4x en las de Intel, con los archivos de Intel. No lo hemos probado en tarjetas AMD ni Intel.
- **DLSS en RTX 20 y 30** — Solo con tu propio MFG Unlocker, que eliges en el launcher. Suspect ni lo incluye ni lo descarga. Necesita la programación de GPU activada en Windows y Frame Warp apagado.
- **DLSS a 3x o más en RTX 40** — Si al arrancar está elegido 3x o más y VSync está apagado, debería activarse solo el desbloqueo incluido en Suspect Native, que viene de Darner, salvo que ya tengas otro desbloqueador como mod. No es la vía oficial de NVIDIA, y no lo hemos probado en una RTX 40.
- **A 4K** — Si activas la generación de fotogramas mientras juegas, reinicia el juego una vez: hasta entonces el HUD puede parpadear.

**Recomendado para tu PC.** En Windows, con Suspect Native en uso y el juego cerrado, este botón está en sus páginas de opciones. Propone ajustes según tu tarjeta, tu memoria, tu procesador y tu pantalla, y enseña cada cambio con su motivo. No cambia nada hasta que pulsas **Aplicar**, y **Deshacer: Recomendado para tu PC** deja las opciones como estaban. Es un punto de partida, no una prueba de tu PC. La generación de fotogramas queda apagada: actívala después si la quieres. Solo tenemos medidas de una RTX 3070.

**Compartir estos ajustes.** Está en **Gráficos**, en Windows y con Suspect Native en uso. **Guardar en un archivo** guarda tus opciones gráficas en un archivo pequeño para otro jugador. **Abrir un archivo** abre uno suyo y te enseña cada cambio antes de aplicarlo. El archivo no lleva nada de tu PC, ni tu resolución, ni tus límites de FPS, ni tus teclas. Si quieres poder volver atrás, guarda antes los tuyos en un archivo.

**Suspect Classic.** Lo que tiene cada tarjeta NVIDIA, y el resto de este apartado:

| Tarjeta | Escalado | Ray Reconstruction | Generación de fotogramas | DLSS 5 (experimental) |
| --- | --- | --- | --- | --- |
| **RTX 50** | DLSS | Sí | NVIDIA | El modelo de NVIDIA viene con el motor |
| **RTX 40** | DLSS | Sí | NVIDIA | Con la compilación openNR, que prepara el launcher |
| **RTX 20 y 30** | DLSS | Sí | MVFG, incluido en el motor | Con la compilación openNR, que prepara el launcher |
| **GTX 16** | FSR | No | Sin modo documentado | No |

Lo probamos en una RTX 3070 de 8 GB. No tenemos ninguna RTX 50, así que no hemos visto DLSS 5 funcionar ahí. Tampoco hemos probado en el juego, en esta versión, DLSS 5 con la compilación openNR.

**DLSS y Reflex.** Vienen con el motor desde la 2.2.1: no hay que descargar ni importar nada. Solo si el launcher dice que faltan archivos, instala el motor otra vez, o entra en **Gráficos → Ajustes NVIDIA → Ajustes avanzados → Archivos de NVIDIA** y elige con **Elegir ZIP** el [SDK Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16). En una instalación nueva con una tarjeta RTX, Ray Reconstruction viene encendido. Los ajustes que ya tenías no cambian.

**DLSS 5.** Está apagado hasta que enciendes **DLSS 5 (Neural Rendering)** en **Gráficos**, en el launcher, o **DLSS 5 Neural Rendering (exp.)** en **F10 → NVIDIA y escalado**. Gasta FPS y memoria de vídeo. En una RTX 20, 30 o 40 necesitas la compilación openNR de `nvngx_dlssnr.dll` y el driver 610.88 o posterior. Esa compilación es el modelo de NVIDIA cambiado con [openNR](https://github.com/clshortfuse/openNR) (MIT), que es ajeno a este proyecto. El motor 3.0.0 trae el modelo de NVIDIA y un archivo pequeño con las diferencias. Con los dos, el launcher crea la compilación en tu PC, la comprueba y la coloca. Ocupa unos 276 MB. También elige **openNR** en **Modelo de Neural Rendering**, una sola vez, si no habías elegido ya. Si restableces esa página, vuelve a elegir **openNR**. DLSS 5 se detiene mientras un MFG Unlocker externo genera fotogramas.

Si falta el archivo, por ejemplo con un motor anterior, el launcher busca tu propia copia al abrirse. También puedes soltar el archivo, su ZIP o su carpeta en la ventana, o pulsar **Buscar DLSS 5 en este PC** en **Gráficos → Ajustes NVIDIA**. El launcher lo comprueba y no descarga nada.

**FSR.** El proveedor predeterminado en **Gráficos → Proveedor de FSR** es **FSR oficial**. **FSR 4 INT8**, de fsr4xyz, es una modificación opcional sin firma ni certificación. Venía con el motor 1.2.0 y no viene con los motores 2.x. Con ellos, el launcher dice que falta el archivo opcional y usa el FSR oficial. El proveedor de FSR no toca DLSS.

**Nitidez.** RCAS es el filtro de serie. Para probar NIS con DLSS o FSR, elígelo en **F10** y sube la nitidez por encima de cero. Empieza por 0,1 y compara los bordes al mover la cámara.

**HDR.** El motor lee el HDR y el brillo del monitor donde está el juego. Si la imagen sale demasiado blanca, comprueba el HDR de Windows en ese monitor. En una pantalla sin HDR, usa SDR.

## Benchmarks con VIrage

**Benchmarks** tiene [VIrage](https://github.com/VIrage-bench/VIrage), un benchmark abierto para este juego hecho por otro proyecto (GPL-3.0-or-later). Vale para Suspect Classic y Suspect Native desde la 3.1.0.

- **Pruebas** — Rápida: una ruta de 60 segundos, cerca de 1 min 30 s. Referencia: las siete pasadas, cada una tras un vuelo de calentamiento, unos 24 min. La opción de PortWatch son esas mismas siete como las pide PortWatch: con calentamiento y con las sombras con trazado de rayos en Bajo, unos 25 min. Deja el juego delante mientras dura, porque VIrage le hace capturas.
- **La primera vez** — Se descarga VIrage (5,2 MB) y se copia para él la caché de tu motor (unos 5 GB por motor, o lo que ocupe la tuya). Si no has jugado antes con ese motor, la primera prueba es mucho más larga. **Almacenamiento** permite borrar esas copias.
- **Si usaste VIrage antes de la 3.3.0** — El launcher usa ahora VIrage 1.1.2, y lo descarga otra vez. Los resultados anteriores no se pueden comparar con los nuevos.
- **Perfiles** — Series S (salida 1080p) y Series X (salida 4K). Series X solo se valida en una pantalla 4K.
- Necesita DLSS o FSR. No usa generación de fotogramas ni desenfoque de movimiento, y no cambia tus ajustes, mods ni partidas.
- **No se sube nada.** **Exportar a PortWatch** copia los archivos y una captura a una carpeta; los envías tú, y PortWatch decide si los acepta.

## Mods

Suspect no trae mods, ni los descarga ni recomienda ninguno. Los pones tú, y los dos motores leen la misma carpeta: `%LOCALAPPDATA%\Suspect\mods`, o `mods` en la [carpeta de datos que elegiste](#elegir-la-carpeta-de-datos). Actualizar el launcher o los motores no la toca, así que no tienes que mover tus mods ni volver a instalarlos.

1. Suelta el mod en la ventana del launcher: su ZIP, `.7z` o `.rar` sin descomprimir, su carpeta o su archivo `.asi` o `.dll`. Puedes soltar varios a la vez. También puedes pulsar **Añadir mod…** en **Mods**.
2. Si el mod va a reemplazar algo, o trae archivos que no se copian, el launcher te lo enseña antes. Elige **Añadir** o **Cancelar**.
3. Juega. Después, la fila del mod en **Mods** dice si cargó en la última partida y, si no, por qué. Que haya cargado no significa que todo lo que lleva funcione.

> [!WARNING]
> Los mods son programas hechos por otras personas. Usa solo los de confianza, solo en el modo historia, y haz antes una copia en **Biblioteca → Partidas**. No desactives el antivirus ni crees una exclusión para un mod. Si el antivirus quita un archivo, el launcher no lo vuelve a poner.

- **Apagar uno.** Cada mod tiene su interruptor. Se aplica en el siguiente arranque.
- **Quitar uno.** **Quitar** no borra nada: los archivos van a la carpeta `backups` de los datos de Suspect.
- **Actualizar uno.** Suelta la versión nueva. Los archivos anteriores van a `backups`, y los archivos de ajustes que habías cambiado se conservan.
- **Saber cuál da problemas.** Pulsa **Jugar una vez sin mods**. Si el problema desaparece, apaga tus mods uno a uno. Un MFG Unlocker externo va aparte de tus mods, y puede cargarse también en ese arranque. Con Native, lo mismo puede pasar con una `winmm.dll` puesta junto a sus programas: **Mods** te dice si hay una. Desde la 3.2.0, ese arranque deja fuera un `xinput1_4.dll` puesto junto a `suspect-native.exe`.
- **Las teclas de Suspect Native.** En **Mods → Teclas y controles en SUSPECT NATIVE** puedes dejar F1 a F4 para tus mods, y entonces el menú se abre con F10. O hacer que F10 no lo abra, y usar F1. También puedes dejar el teclado y el ratón a otro programa. Se aplica a partir del próximo arranque.
- **`.7z` y `.rar`.** Los abre el propio Windows. Si el archivo está dañado, tiene contraseña o Windows no lo entiende, descomprímelo tú y suelta la carpeta.
- **Instaladores y otros programas.** El launcher nunca ejecuta ni copia un `.exe`, un `.msi`, un `.bat` o un `.ps1` que venga con un mod. Los `.js` y `.py` del mod sí se copian. Un mod que necesita su propio instalador o su propio cargador puede no funcionar así: sigue las instrucciones de su autor.
- **Dos motores.** Un mod hecho para un motor puede no funcionar en el otro, y una versión nueva de un motor puede romper un mod.
- **Mods en la carpeta de una versión.** Los de `versions\v2.4.0\mods`, por ejemplo, solo se cargan con esa versión. **Mods** te lo dice y ofrece **Traerlos**, que los mueve a la carpeta común.

Cierra el juego antes de añadir, apagar o quitar un mod.

### Si tenías los mods del launcher 2.x

Los launchers 2.x ponían o descargaban cuatro mods: el menú de **Insert** (SUSPECT Menu, que es VISE), Spotify Radio, VI Emotes y Kerosene. El launcher 3.0.0 no lleva ninguno, y no vienen con el motor 3.0.0. Ahí, **Insert** no abre nada.

- **Los mods que pusiste tú en la carpeta `mods`** se quedan donde están, y los motores siguen leyéndolos.
- **Esos cuatro se quedan en el motor 2.x que los tiene.** Para usarlos, pulsa **Usar** en esa versión, en **Biblioteca → Versiones**. El launcher no los lleva al motor nuevo.
- **Para apagar ese menú**, elige el motor 2.x y abre **Mods**. **Menú que ponía el launcher** tiene **Apagarlo** y **Encenderlo**. Los otros tres dependen del menú.
- **Quita Spotify Radio con su propio instalador, con el juego cerrado.** Cambió archivos en la copia del juego que elegiste. El instalador es `SUSPECT-SpotifyRadioSetup-2.0.1.exe`, en la carpeta `versions\<versión>\community` de los datos del launcher. Mientras siga instalada, el launcher 3.0.0 conserva el nombre `VIctorySuspect` de la carpeta de datos, te avisa y puedes jugar. La carpeta cambia de nombre en el primer arranque después de quitarla. Hazlo **antes de eliminar el motor que la tiene**. Si el instalador da un error porque el juego se actualizó o se verificó después, verifica los archivos del juego en tu tienda y luego elimina ese motor. Los originales están al lado de los archivos cambiados, terminados en `.spotify-radio-original`.
- **Al eliminar un motor**, los mods de su carpeta no se borran: van a `backups`, y el instalador de la radio con ellos.

## Menús y controles

Estas son las teclas de Suspect Classic. Suspect Native tiene su propio menú, en <kbd>F1</kbd>.

| Tecla | Uso |
| :---: | --- |
| <kbd>F9</kbd> | Alterna entre el monitor compacto, avanzado, de desarrollador y oculto. |
| <kbd>F10</kbd> | Abre los ajustes y **Optimizar mi PC**. Con mando, Vista + Menú a la vez. |
| <kbd>Fin</kbd> | Apaga el teclado y el ratón durante la partida, para jugar con mando. Púlsala otra vez para recuperarlos. |

## Privacidad en Discord

Si lo permites, Discord muestra que juegas a Suspect, con qué motor y desde hace cuánto. Para apagarlo en el launcher: **Ajustes → Mostrar en Discord** con Suspect Native, y la opción de Discord de **Ajustes → General** con Suspect Classic. Discord tiene además su propia detección de actividad, con su propio ajuste.

Necesita Discord abierto en el PC, con la actividad compartida. Suspect Classic necesita además PowerShell 7 como `pwsh.exe` en `PATH`. El juego funciona sin ello.

## Preguntas frecuentes

- [¿Sirve mi tarjeta?](#sirve-mi-tarjeta)
- [¿Qué motor estoy usando?](#qué-motor-estoy-usando)
- [¿Pierdo mis partidas al actualizar?](#pierdo-mis-partidas-al-actualizar)
- [¿Puedo traer mis ajustes de otro launcher?](#puedo-traer-mis-ajustes-de-otro-launcher)
- [¿Tengo que mover mis mods cuando actualizo?](#tengo-que-mover-mis-mods-cuando-actualizo)
- [¿Dónde está el menú de Insert de la 2.x?](#dónde-está-el-menú-de-insert-de-la-2x)
- [¿Puedo arrancar desde Steam o desde el escritorio?](#puedo-arrancar-desde-steam-o-desde-el-escritorio)
- [¿Por qué tarda la primera carga?](#por-qué-tarda-la-primera-carga)
- [¿Por qué se preparan los shaders otra vez?](#por-qué-se-preparan-los-shaders-otra-vez)
- [¿Por qué falta shader-replace o falla el comando prepare?](#por-qué-falta-shader-replace-o-falla-el-comando-prepare)
- [¿Por qué faltan complementos al copiar una partida?](#por-qué-faltan-complementos-al-copiar-una-partida)
- [¿Qué pruebo si no oigo la lluvia?](#qué-pruebo-si-no-oigo-la-lluvia)
- [¿Qué hago si la imagen se distorsiona solo con DLSS Equilibrado?](#qué-hago-si-la-imagen-se-distorsiona-solo-con-dlss-equilibrado)
- [¿Dónde están los PNG del modo foto?](#dónde-están-los-png-del-modo-foto)
- [¿Por qué salto con Mayús en vez de correr?](#por-qué-salto-con-mayús-en-vez-de-correr)
- [¿Elegir el archivo de MFG Unlocker confirma que se ha cargado?](#elegir-el-archivo-de-mfg-unlocker-confirma-que-se-ha-cargado)
- [¿Cómo recupero mis teclas de la 1.x?](#cómo-recupero-mis-teclas-de-la-1x)
- [¿Hace falta Alt en los minijuegos?](#hace-falta-alt-en-los-minijuegos)
- [¿Cómo vuelvo a tercera persona?](#cómo-vuelvo-a-tercera-persona)
- [¿Por qué se ven luces quemadas o de varios colores con DLSS 5?](#por-qué-se-ven-luces-quemadas-o-de-varios-colores-con-dlss-5)
- [¿Ayuda desactivar la generación de fotogramas si hay parpadeos?](#ayuda-desactivar-la-generación-de-fotogramas-si-hay-parpadeos)
- [¿Por qué aparecen dos resoluciones en F10?](#por-qué-aparecen-dos-resoluciones-en-f10)
- [¿Por qué el HUD está centrado en mi ultrapanorámico?](#por-qué-el-hud-está-centrado-en-mi-ultrapanorámico)
- [¿Qué puedo probar si las sombras parpadean en 4K?](#qué-puedo-probar-si-las-sombras-parpadean-en-4k)
- [¿Cómo compruebo las estelas en movimiento con DLSS?](#cómo-compruebo-las-estelas-en-movimiento-con-dlss)
- [¿Cómo compruebo si la mano tiembla en primera persona?](#cómo-compruebo-si-la-mano-tiembla-en-primera-persona)
- [¿Cómo informo de cambios en el detalle de la carretera?](#cómo-informo-de-cambios-en-el-detalle-de-la-carretera)
- [¿Conviene usar solo los P-cores?](#conviene-usar-solo-los-p-cores)
- [¿Por qué veo dos cifras de FPS?](#por-qué-veo-dos-cifras-de-fps)
- [¿Cómo envío un informe de la partida?](#cómo-envío-un-informe-de-la-partida)
- [¿Cómo actualizo el launcher de Linux desde la 1.1.0?](#cómo-actualizo-el-launcher-de-linux-desde-la-110)

### ¿Sirve mi tarjeta?

- **Con los dos motores** — NVIDIA RTX 20 o posterior.
- **Con Suspect Native** — NVIDIA GTX 16, AMD RX 6000 o posterior, e Intel Arc. Suspect Classic también arranca con una GTX 16, pero los interiores salen mal de luz.
- **No sirven** — NVIDIA GTX 10 y anteriores, y AMD RX 5000, RX 500 y anteriores. No tienen mesh shaders, que los dos motores necesitan.

Todo lo que pide cada motor está en [Descarga](#descarga). No hace falta que lo busques: el launcher se lo pregunta a tu tarjeta y dice, para cada motor, si puede funcionar y, si no, por qué. Que un motor funcione con tu tarjeta no dice a cuántos FPS irá.

### ¿Qué motor estoy usando?

La primera página muestra cuál de los dos motores está elegido, SUSPECT NATIVE o SUSPECT CLASSIC, y el launcher recuerda el último que usaste. Para la versión de Classic, abre **Biblioteca → Versiones → Motores instalados**. La fila que pone **En uso** es el motor que arrancará. El launcher tiene su propia versión. Si te falta una opción después de actualizar el launcher, mira primero esa fila.

### ¿Pierdo mis partidas al actualizar?

No, si conservas tu carpeta de datos. En la 3.0.0 el launcher le cambia el nombre de `%LOCALAPPDATA%\VIctorySuspect` a `%LOCALAPPDATA%\Suspect` él solo, sin copiar nada, con tus partidas dentro. Además, el launcher guarda una copia de las partidas nuevas o cambiadas al terminar cada sesión. Para volver a una anterior, abre **Biblioteca → Partidas** y elige **Usar esta copia**. En Windows, **Abrir carpeta** te lleva a donde están. Antes de probar mods, pulsa ahí **Hacer una copia**. Cada motor tiene sus propias partidas: Native no toca nunca las de Classic.

### ¿Puedo traer mis ajustes de otro launcher?

Sí, desde la 2.3.0. Con un motor posterior al 2.0.0-beta en uso y el juego cerrado, abre **Ajustes → Importar de otro launcher**. Ahí salen los que encuentra en este PC. Si el tuyo es portable o tienes un archivo de otro PC, usa **Elegir carpeta** o **Elegir archivo**.

| Launcher | Qué lee |
| --- | --- |
| **Tequila** 0.6 | Opciones de arranque, opciones de F10, teclas y el archivo que exportas con **Compartir ajustes** |
| **VODKA** | Opciones de arranque, opciones de F10 y teclas |
| **larp-more-better** 0.7 y 0.8 | `lmb.toml`, con todo lo que lleva |
| **larp-more-better** 0.6 y anteriores | Sus archivos `.ini`. Elige la carpeta del launcher |
| **VIctory Bogdy** 2.5 | Opciones de arranque, opciones de F10 y teclas |
| **Coroq** 1.5 | `graphics.json`, `overlay.toml` y la carpeta del juego. Si varios juegos tienen sus propias opciones, las del último que jugaste |
| **Kelvaroq** | Los mismos archivos que Coroq. Aún no se ha probado con uno real: si algo llega mal, dínoslo |

Ves cada cambio antes de hacerlo: lo que se trae, lo que se queda como está porque tu tarjeta no puede usarlo y lo que no tiene sitio en este motor. Puedes dejar fuera **Gráficos y pantalla** o **Controles y teclas**. La carpeta del juego solo se toma si no tienes ninguna o si la activas.

- Si te pregunta por el ajuste de controles del juego, míralo en los ajustes del propio juego. Esas teclas dependían de él.
- No se traen las opciones que el otro launcher tenía por defecto. Si alguna pudo escribirla él solo, la lista te lo dice.
- No se trae el blanco del papel en HDR de Tequila, Coroq y Kelvaroq: allí solo cambia la interfaz y aquí, toda la imagen.
- La tecla de una acción nativa (cambiar de hombro, bucear, lanzamiento rápido) se queda como la tienes aquí si la que usabas ya tiene otro uso en este motor. Elige otra en **Controles**.
- De Coroq y Kelvaroq, las teclas que cambiaste a pie vienen con el resto de esa distribución. Las de vehículos, aeronaves y menús no, y tampoco un límite de FPS usado con generación de frames: allí cuenta los frames que se ven y aquí, los que hace el juego.
- Tampoco se traen variables de entorno, cuentas, complementos que allí se activan solos, mods ni shaders. Las partidas [se traen aparte](#puedo-traer-mis-partidas-de-otro-launcher).
- Los archivos del otro launcher solo se leen. Antes se guarda una copia de tus ajustes, y **Deshacer** revierte la importación. La carpeta del juego va aparte: cámbiala en **Ajustes → Carpeta del juego**.

### ¿Puedo traer mis partidas de otro launcher?

Sí, en Windows. Cierra el juego, elige el motor donde las quieres y abre **Biblioteca → Partidas**. **Partidas de otros launchers** enseña las que encuentra en este PC.

1. Si ya tienes progreso aquí, pulsa antes **Hacer una copia**.
2. Pulsa **Traer una copia**. Las originales solo se leen, y se quedan donde están.
3. El launcher te pregunta si quieres usar la copia. Si la usas, sustituye a las partidas que tienes en uso. Si no, se queda en **Copias** para cuando quieras.

Si falta alguno, pulsa **Importar carpeta** y elige la carpeta de sus datos, la que tiene `saves` dentro. Las carpetas coinciden, pero aún no hemos cargado en el juego ninguna partida de otro launcher: conserva las originales y cuéntanos cómo va.

### ¿Tengo que mover mis mods cuando actualizo?

No, si están en la carpeta común, `%LOCALAPPDATA%\Suspect\mods` (o `mods` en la [carpeta de datos que elegiste](#elegir-la-carpeta-de-datos)). Es donde los pone el launcher, y ninguna actualización la toca. Los que están dentro de la carpeta de una versión sí se quedan atrás: **Mods** te lo dice y ofrece **Traerlos**. [Cómo se añade un mod](#mods).

### ¿Dónde está el menú de Insert de la 2.x?

Ya no viene con Suspect, y tampoco Spotify Radio, VI Emotes ni Kerosene. Siguen en el motor 2.x que los tenía. [Qué hacer si los usabas](#si-tenías-los-mods-del-launcher-2x).

### ¿Puedo arrancar desde Steam o desde el escritorio?

Sí, cuando ya hayas jugado una vez desde el launcher. Para el escritorio, usa **Ajustes → Arrancar sin el launcher → Crear acceso directo**. Para Steam, añade el archivo del launcher como juego que no es de Steam y pon `--play` en **Propiedades → Parámetros de lanzamiento**. El archivo es `Suspect-Launcher.exe` en una instalación nueva. Un launcher que se actualizó solo desde una versión anterior conserva el nombre `VIctory-Suspect-Launcher.exe`, así que la entrada de Steam que ya tenías sigue valiendo. Si le cambias el nombre al archivo en **Ajustes → Carpetas**, haz la entrada de Steam otra vez. Si hay que preparar shaders, se abre el launcher, enseña el progreso y después arranca el juego. Desde la 3.2.0 lo hace también con Suspect Native. Si se abrió así, Steam muestra el juego en marcha hasta que cierras el launcher.

### ¿Por qué tarda la primera carga?

Suspect Classic prepara los shaders, y puede tardar 30 minutos o más. Mientras el contador avance, déjalo terminar. Si se para, dinos el último paso que ves y cuánto tiempo estuvo parado.

Suspect Native crea los programas del juego en tu PC, a partir de tus propios archivos del juego. Es largo y puede seguir en el segundo arranque. En la única serie que hemos medido (Ryzen 5 5600X, RTX 3070), el primero tardó unos 12,5 minutos y el segundo unos 13 más, después de que parásemos la compilación en segundo plano. Sin nada pendiente, los siguientes tardaron de 7 a 9 segundos. En tu PC puede tardar más o menos. Cuando cierras el juego, Native compila los pipelines que faltan, y el launcher lo dice mientras dura.

### ¿Por qué se preparan los shaders otra vez?

Un motor, una tarjeta o un driver nuevos, otra resolución u otros ajustes gráficos pueden necesitar más trabajo. Conserva la carpeta de caché y no borres AppData. Si se prepara todo otra vez en dos arranques seguidos con los mismos ajustes, mándanos los informes de las dos sesiones en la [#12](https://github.com/DKSus17/Suspect/issues/12).

### ¿Por qué falta shader-replace o falla el comando prepare?

Los dos avisos salen al usar un launcher antiguo con un motor 2.x. Actualiza el launcher. Si añadiste el motor como carpeta, instálalo otra vez con **Añadir ZIP local** y el ZIP original.

### ¿Por qué faltan complementos al copiar una partida?

La partida guarda tu progreso. El launcher comprueba por separado si cada uno de los dos paquetes de contenido adicional está instalado en la carpeta del juego seleccionada. Revisa la ruta y el estado de ambos antes de tocar la partida. No necesitas ejecutar órdenes de PowerShell de los comentarios. Si detecta los dos paquetes, indica en [#32](https://github.com/DKSus17/Suspect/issues/32) qué objeto falta. No subas tu partida.

### ¿Qué pruebo si no oigo la lluvia?

Anota la **Salida de sonido** actual, selecciona **Estéreo** y reinicia el juego. Cuando llueva, sal a pie a la calle y comprueba si oyes el tráfico y la lluvia. El estéreo usa los dos canales delanteros. Así puedes comprobar si influye la distribución de los altavoces. Después puedes recuperar el modo anterior y reiniciar. Indica en [#36](https://github.com/DKSus17/Suspect/issues/36) el resultado y el modo original.

### ¿Qué hago si la imagen se distorsiona solo con DLSS Equilibrado?

En [#37](https://github.com/DKSus17/Suspect/issues/37), a un jugador de la 2.4.0 le fallaba **Equilibrado** y le funcionaban **Calidad** y **Rendimiento**. A otro le fallaba **Calidad** y le funcionaban **Equilibrado** y **Ultra calidad**. Mantén la resolución, elige un modo que funcione y reinicia. Si puedes repetir el fallo, indica con qué modo ocurre tras reiniciar y comparte su código de ajustes. La causa sigue en estudio. Conserva la caché de shaders.

### ¿Dónde están los PNG del modo foto?

Abre **Ajustes → Carpetas → Capturas**. Classic guarda las capturas del modo foto como `photo-*.png`. Esta carpeta no exporta las fotos que ya tenías en el álbum del móvil del juego. La petición de galería y exportación en grupo está en [#43](https://github.com/DKSus17/Suspect/issues/43).

### ¿Por qué salto con Mayús en vez de correr?

El juego y Suspect tienen distribuciones independientes. Para saltar con Espacio, correr con Mayús y agacharte con Ctrl, usa una de estas combinaciones. Los nombres son los del launcher de Windows.

| Mando en el menú del juego | Suspect 3.0.0 Classic | Suspect 2.4.0 |
| --- | --- | --- |
| Predeterminado | Teclas de PC | Clásica |
| Clásico | Las de versiones anteriores | Estándar |

Si personalizaste la distribución Estándar en la 2.4.0, mantén **La tuya** y prueba primero a cambiar solo el mando del juego a **Clásico**. Guarda una copia de tus teclas antes de aplicar otra distribución. Si tras reiniciar sigue apareciendo un icono incorrecto, indica en [#45](https://github.com/DKSus17/Suspect/issues/45) la acción, la tecla que aparece y la que funciona.

### ¿Elegir el archivo de MFG Unlocker confirma que se ha cargado?

El launcher puede mostrar la versión del archivo antes de arrancar el motor. En las RTX 20 y 30 con la 2.4.0, revisa el generador de fotogramas, el ajuste de MFG Unlocker y si tienes Frame Warp activo. Con la configuración habitual del launcher, Frame Warp impide cargar el complemento externo. El motor reconoce el nombre original de la DLL en su carpeta `mfg`. Evita duplicarla. Para [#48](https://github.com/DKSus17/Suspect/issues/48) basta con el mensaje de arranque correspondiente, sin rutas personales.

### ¿Cómo recupero mis teclas de la 1.x?

Abre **Controles** en el launcher con el juego cerrado. **Tus teclas de 1.x** las recupera. Si ves dos botones, elige el que coincida con el ajuste de controles del menú del propio juego, porque la 1.x movía correr, saltar, agacharse y recargar según ese ajuste. **Deshacer** lo revierte.

**Restaurar teclas** pone las teclas de PC: Espacio salta, Shift corre, Ctrl agacha, R recarga, y W y S aceleran y frenan. Esas y las de VODKA están hechas para el ajuste **Predeterminado** del juego. **Las de versiones anteriores**, en **Distribución de las teclas**, son las que tenía Suspect antes de la 3.0.0, hechas para el ajuste **Clásico**. Con el otro ajuste, la misma tecla hace otra cosa. Los nombres de las teclas en pantalla cambian en el siguiente arranque. Para volver a las teclas que hiciste en el juego, elige **La tuya** en **Distribución de las teclas**.

### ¿Hace falta Alt en los minijuegos?

No, desde la 2.2.1. En los minijuegos que el motor conoce, como abrir cerraduras y coches, hacer un puente, abrir cajas fuertes y pescar, el ratón mueve por sí solo el stick derecho. Al terminar vuelve a la cámara.

Alt sigue funcionando: si un minijuego no va, mantén Alt y mueve el ratón. El stick se queda donde lo dejas, y con dos pulsaciones de Alt sigue activo sin mantener la tecla. Otras dos devuelven el ratón a la cámara. Con el stick en reposo también puedes usar **I / J / K / L** como arriba, izquierda, abajo y derecha.

Si el ratón deja de mover la cámara donde no hay ningún minijuego, añade `SUSPECT_MINIGAME_MOUSE = "0"` dentro de `[overrides]` en suspect.toml y dinos dónde te pasó. Para probar la emulación del stick en todo el juego, cierra el juego y el launcher, guarda una copia de suspect.toml y añade `SUSPECT_MOUSE_CAMERA = "stick"` en esa misma sección. Créala solo si falta. Para volver, quita la línea y reinicia.

### ¿Cómo vuelvo a tercera persona?

Cierra los menús y pulsa **F7** una vez. SUSPECT tiene su propia primera persona, aparte de la que pueda añadir un mod. Para alternar entre las cámaras normales del juego, mantén pulsada la **flecha abajo** y toca **Espacio**. Son las teclas predeterminadas.

### ¿Por qué se ven luces quemadas o de varios colores con DLSS 5?

Prueba primero **Estándar** en la opción nueva **Estilo de Neural Rendering**. Si no basta, desactiva solo **F10 → NVIDIA y escalado → DLSS 5 Neural Rendering (exp.)**, reinicia y mira las mismas luces. En la 2.0.1, [un jugador con una RTX 5070](https://github.com/DKSus17/Suspect/issues/25) recuperó así los colores normales, con Beer RR activo. No sabemos si la 3.0.0 lo arregla: cuéntanoslo, por favor.

### ¿Ayuda desactivar la generación de fotogramas si hay parpadeos?

Puede ayudar. Con ella, las sombras pueden salir dobles y los iconos pueden saltar, así que prueba en el mismo sitio con ella apagada en F10. A [un jugador](https://github.com/DKSus17/Suspect/issues/21) también le ayudó apagar Ray Reconstruction. Con los [semáforos lejanos](https://github.com/DKSus17/Suspect/issues/20) o las [hojas](https://github.com/DKSus17/Suspect/issues/22), dinos si el brillo cambia con la cámara quieta.

### ¿Por qué aparecen dos resoluciones en F10?

Con el escalado activo, la cabecera de **F10** muestra la resolución interna, el escalador en uso y la resolución de salida. Con DLSS en Calidad a 4K, el juego puede dibujar a **2560 × 1440** y mostrar **3840 × 2160**. Si la última cifra no es la que elegiste, dinos las dos y el modo de ventana.

### ¿Por qué el HUD está centrado en mi ultrapanorámico?

**Con Suspect Native**, desde la 3.1.1 el HUD, los menús y el mapa usan todo el ancho de la imagen. En **F1 → Imagen**, elige la **Resolución** de tu pantalla, deja **Compatibilidad ultrapanorámica** en **auto** y reinicia el juego. **Escala de interfaz ultrapanorámica** cambia el tamaño del HUD y los menús. Si aplicas uno de los **Preajustes**, vuelve a elegir después tu resolución: ponen una de 16:9. Solo lo hemos probado en una pantalla 16:9.

**Con Suspect Classic**, elige primero el perfil de imagen. Después ajusta la resolución a la del monitor, selecciona **Ultrapanorámico → Auto** y reinicia el juego. El radar va por defecto al borde. Si guardaste **Centrado**, se respeta: prueba **F10 → Juego → Posición del HUD → Bordes de la pantalla** y reinicia. Para reducir la carga, elige una resolución 16:9 inferior y activa el modo ultrapanorámico. Si usas varias pantallas, Windows debe mostrarlas como una sola. Si [sigue centrado](https://github.com/DKSus17/Suspect/issues/23), dinos qué elementos y la resolución de salida que muestra F9.

### ¿Qué puedo probar si las sombras parpadean en 4K?

En la [incidencia #14](https://github.com/DKSus17/Suspect/issues/14), un jugador vio parpadeos en Calidad tanto con DLSS como con FSR. Prueba el modo equilibrado en la misma escena y vuelve a Calidad. Anota las resoluciones que muestra **F10** en cada modo y si vuelve el parpadeo. Seguimos buscando la causa.

### ¿Cómo compruebo las estelas en movimiento con DLSS?

Desactiva **Generación de fotogramas** en **F10** y gira la cámara frente a un objeto fino, como una antena. Mira si la estela desaparece al parar. Desactiva **Desenfoque de movimiento** y repite el giro. Si aún ves estelas en **Calidad**, cambia solo **Modo del escalador** a **Ultra calidad**. Cuéntanos en la [incidencia #16](https://github.com/DKSus17/Suspect/issues/16) qué cambió.

### ¿Cómo compruebo si la mano tiembla en primera persona?

Aparca y deja la cámara quieta. Mira la mano del volante con el teléfono abierto y con el teléfono guardado. Repite con la generación de fotogramas desactivada en **F10**. Cuéntanos en una [incidencia nueva](https://github.com/DKSus17/Suspect/issues) en qué caso tiembla y si usaste **F7** o un mod de cámara.

### ¿Cómo informo de cambios en el detalle de la carretera?

Detén el coche y deja la cámara quieta unos segundos. Después inclina la cámara sin mover el coche. Dinos en la [incidencia #29](https://github.com/DKSus17/Suspect/issues/29) si el asfalto gana nitidez mientras esperas o si la zona de transición se mueve con la cámara. Incluye tu tarjeta y el código de ajustes de **F10 → Pantalla**. El código no lleva los límites de memoria: si los cambiaste, dilo aparte.

### ¿Conviene usar solo los P-cores?

Empieza con la afinidad predeterminada y con Hyper-Threading o SMT activado. Si tu procesador tiene núcleos de los dos tipos, SUSPECT puede usar los P-cores para el juego y los E-cores para tareas de fondo, como la descompresión. Limitar todo a los P-cores lo impide. Para comparar, cambia un solo ajuste y repite el mismo recorrido.

### ¿Por qué veo dos cifras de FPS?

**Real FPS**, en el título de la ventana, cuenta los fotogramas antes de la generación de fotogramas. El contador de pantalla puede incluir los generados. Si notas tirones, dinos las dos cifras, la resolución, el modo de DLSS o FSR y dónde ocurrió.

### ¿Cómo envío un informe de la partida?

1. Cierra el juego después de la partida. El launcher guarda los registros solo.
2. Ve a **Herramientas → Diagnóstico → Informe para compartir** y pulsa **Crear ZIP**. Deja fuera el volcado de memoria.
3. Se abre la carpeta de informes. Revisa el ZIP antes de enviarlo en privado. Di el minuto aproximado, qué estabas haciendo y si se repite.

El informe lleva las últimas partidas, de Suspect Classic y, desde la 3.1.1, también de Suspect Native. El launcher quita nombres y rutas personales. No publiques registros originales, partidas, archivos del juego ni volcados de memoria.

### ¿Puedo jugar en Linux con una Radeon?

Sí, de forma experimental. El [launcher de Linux](../launcher/linux/README.md) instala Suspect Native, lo abre con Proton y pone él solo la variable del paso 4, también con una Intel que tenga mesh shaders. Los pasos de abajo son para abrirlo desde Steam sin ese launcher. **Con una Radeon iba a unos 5 FPS.** La 3.3.0 enciende el arreglo de un probador cuando está puesta la variable del paso 4: sin ella sigue yendo así de lento. No lo hemos confirmado. En las RX 7000 y posteriores, los cristales y los carteles ya no deberían parpadear en verde y rojo. Nosotros no hemos probado estos pasos. La tarjeta necesita mesh shaders: una Radeon RX 6000 o posterior, con Mesa actualizado.

1. Instala un Proton: GE-Proton 11-19 o posterior, desde [sus descargas](https://github.com/GloriousEggroll/proton-ge-custom/releases), extraído en la carpeta `compatibilitytools.d` de Steam, o Proton Experimental desde Steam. No uses GE-Proton 11-18: su autor lo retiró. Reinicia Steam después de extraerlo.
2. Descarga [`Suspect-Native-3.3.1.exe`](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Native-3.3.1.exe) y ponlo en la carpeta del juego, junto a `game_scarlett_master.exe`. Ahí crea una carpeta llamada `native`.
3. En Steam, elige **Juegos → Añadir un juego que no es de Steam a mi biblioteca → Examinar**, selecciona ese archivo y añádelo.
4. Abre las **Propiedades** de la nueva entrada. En **Compatibilidad**, fuerza el uso de una herramienta de compatibilidad y elige el Proton del paso 1. En **Parámetros de lanzamiento**, escribe `radv_wait_for_vm_map_updates=true %command%`: sin eso, a un probador con una RX 9070 se le quedaba la pantalla en negro al poco de cargar el mundo.
5. Pulsa **Jugar** en Steam. El primer arranque crea los programas del juego a partir de tus propios archivos y compila sus shaders, y eso tarda mucho. Deja que termine.
6. En el juego, F1 abre el menú. Cierra el juego desde ahí, no con **Detener** en Steam.

Steam no actualiza Native: para actualizarlo, cambia el archivo por el nuevo y corrige su nombre en las **Propiedades** de la entrada. Después comprueba otra vez la herramienta de compatibilidad. Si algo falla, crea un ZIP de los registros en el menú de F1, revísalo antes de compartirlo y [cuéntanoslo](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) con tu tarjeta y las versiones de Mesa y Proton.

Con una NVIDIA, el launcher de Linux arranca Suspect Classic si no eliges Native en **Versiones**. Los probadores que han usado ahí Suspect Native ven que puede parar la tarjeta gráfica y que da tirones. No tiene arreglo.

### ¿Cómo actualizo el launcher de Linux desde la 1.1.0?

Actualiza el repositorio con `git pull`, vuelve a ejecutar el [script de instalación](../launcher/linux/install.sh) y reinicia el launcher. **Ajustes → Acerca de** muestra su versión. Después pulsa **Versiones → Descargar motor** y comprueba qué motor pone **En uso**. Tus partidas se conservan. El motor 2.x guarda sus ajustes en un archivo propio, así que ponlos una vez con **F10**.

## Si tienes problemas

- **El launcher no se abre.** Si Windows dice que falta `vcruntime140.dll` o `msvcp140.dll`, instala [Microsoft Visual C++ x64](https://aka.ms/vs/17/release/vc_redist.x64.exe). Si en Windows 10 no aparece la ventana, revisa [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).
- **Falla la descarga.** Descarga el ZIP del motor a mano y añádelo con **Añadir ZIP local**. Los paquetes de código fuente o licencias no se pueden instalar como motor.
- **Suspect Native no arranca.** El launcher dice por qué y ofrece **Cambiar a SUSPECT CLASSIC**. Si dice que el driver gráfico es demasiado antiguo, actualízalo y vuelve a abrir el launcher.
- **Suspect Native se cierra.** En Windows, la primera página del launcher dice por qué terminó mal la última partida, si el registro da la causa, y qué hacer. Si no se sabe, también lo dice: pulsa **Crear ZIP** y mándanos el informe. Si empezó al actualizar, puedes [volver a la versión anterior](#actualizar). En Radeon e Intel Arc puede cerrarse al entrar en el mundo del juego, y la 3.3.1 no lo arregla: su registro guarda más datos para buscar la causa.
- **Sale el error «no low addresses are to be had».** Actualiza Suspect Native en **Biblioteca → Versiones**. Si sigue saliendo, abre **Seguridad de Windows → Control de aplicaciones y navegador → Protección contra vulnerabilidades** y activa **Aleatorizar asignaciones de memoria (ASLR ascendente)**, también para `suspect-native.exe` si está en la lista de programas. Después reinicia el PC. Si no basta, saca `winmm.dll` de la carpeta de `suspect-native.exe`, si hay una, y cierra los programas que muestran algo encima de los juegos. No lo hemos confirmado en un PC que lo tuviera.
- **Dice que faltan archivos del juego.** Desde la 3.2.0, Suspect Native dice antes de arrancar cuáles faltan o tienen otro nombre, y te pregunta si quieres seguir. Recupéralos de tu propia copia del juego.
- **El juego se cierra solo, con Classic.** Comprueba el **Perfil del driver** en **Herramientas → Windows y PC**. Si empezó al actualizar a la 3.0.0, pon el perfil otra vez: el driver reconoce el juego por el nombre de su archivo, que es nuevo en la 3.0.0, así que hay que repetirlo una vez. Si empezó al cambiar un ajuste, usa **Recuperar ajustes estables** en **Diagnóstico**.
- **Falta un escalador.** Con Classic, los archivos de NVIDIA vienen con el motor: cierra el juego e instala el motor otra vez. Con Native, mira **Archivos de DLSS y FSR** en **Gráficos**.
- **Un mod no hace nada.** Mira qué dice su fila en **Mods** después de jugar. Si no cargó, ahí pone por qué: por ejemplo, que le falta otra DLL o que es de 32 bits. Si falta uno de sus archivos y no lo has quitado tú, mira el historial del antivirus. No desactives el antivirus.
- **Falla desde que añadí un mod.** Pulsa **Jugar una vez sin mods** en **Mods** y repite los mismos pasos. Si así va bien, apaga tus mods uno a uno. Con Native, mira también si **Mods** avisa de una `winmm.dll` junto a sus programas: puede cargarse aunque los mods estén apagados. Si sigue fallando, dinos la versión del motor y qué mods tienes encendidos.
- **Insert no abre ningún menú.** Es normal en la 3.0.0: [ese menú ya no viene con Suspect](#si-tenías-los-mods-del-launcher-2x).
- **Quiero comparar los FPS.** Deja terminar la primera carga. Repite el mismo recorrido con la misma partida y los mismos ajustes, sin generación de fotogramas.
- **Necesito ayuda.** [Cuéntanos el fallo](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) con la versión, tu equipo y los pasos para repetirlo, o pregunta en [Fluxer](https://fluxer.gg/yH120KAu). Quita nombres de usuario y rutas personales. No adjuntes partidas, archivos del juego ni volcados de memoria.

### La carpeta de datos tras actualizar a la 3.0.0

Desde la 3.0.0 la carpeta de datos es `%LOCALAPPDATA%\Suspect`, salvo que hayas [elegido otra](#elegir-la-carpeta-de-datos). El launcher renombra `%LOCALAPPDATA%\VIctorySuspect` él solo. Al renombrarla nunca copia, mezcla ni borra nada. **Ajustes → Carpetas** muestra la carpeta en uso y, mientras siga siendo la anterior, por qué.

- **Dice que tus datos están ahora en `%LOCALAPPDATA%\Suspect`.** La carpeta ha cambiado de nombre, y no se ha copiado ni borrado nada. Lo ves una vez. Si una exclusión del antivirus u otro programa nombraba la carpeta anterior, dale la nueva.
- **El launcher sigue usando `VIctorySuspect`.** La carpeta solo cambia de nombre cuando nada más la usa: no mientras hay otro launcher o el juego abiertos, ni mientras un programa tiene un archivo abierto dentro, ni en la sesión en la que un launcher 2.x acaba de actualizarse, ni mientras Spotify Radio esté instalada en uno de tus motores. Ciérralos, o [quita Spotify Radio](#si-tenías-los-mods-del-launcher-2x), y abre el launcher otra vez: lo intenta en cada arranque.
- **Te pide que saques el launcher de la carpeta.** El archivo del propio launcher está dentro de `%LOCALAPPDATA%\VIctorySuspect`. Ciérralo, mueve el archivo a otra carpeta y ábrelo desde ahí.
- **Moviste la carpeta a otro disco con una unión o un enlace simbólico.** El launcher no renombra un enlace, y sigue usando `%LOCALAPPDATA%\VIctorySuspect`. Puedes dejarlo así. Para usar el nombre nuevo, cierra el juego y el launcher y renombra tú el enlace a `Suspect`, en `%LOCALAPPDATA%`. Una unión *dentro* de la carpeta que lleva a otro sitio de ella por su ruta completa de antes deja de responder cuando la carpeta cambia de nombre: vuelve a crearla con la ruta nueva.
- **Dice que la carpeta de datos está en una unidad que no responde.** La carpeta es un enlace a una unidad que no está. El launcher no crea ninguna carpeta nueva. Conecta la unidad y vuelve a abrir el launcher.
- **Dice que la carpeta de datos que elegiste no está.** La elegiste en la primera página, y su unidad no está conectada o la carpeta se movió. El launcher no crea nada en otro sitio. Conecta la unidad y vuelve a abrir el launcher. Para volver a la carpeta de siempre, borra `%LOCALAPPDATA%\Suspect\home.txt`: con eso no se borra ningún dato tuyo. Haz lo mismo si dice que la nota no se puede leer.
- **Dice que una carpeta llamada `Suspect` impide el traslado.** Ya había una `%LOCALAPPDATA%\Suspect` sin ninguna instalación dentro: de otro programa, o la que dejó un launcher que se abrió antes de que tu carpeta estuviera ahí. Tus datos siguen en `VIctorySuspect`, y el launcher lo dice en cada arranque. Abre esa carpeta con el botón, comprueba que no tiene nada tuyo y bórrala o cámbiale el nombre.
- **Hay datos en `Suspect` y en `VIctorySuspect`.** `Suspect` tiene una instalación que ningún launcher 3.0.0 ha usado todavía: por ejemplo, renombraste la carpeta a mano y un launcher 2.x volvió a crear `VIctorySuspect`. El launcher usa `VIctorySuspect` y no cambia ninguna de las dos. Ciérralo, mira las dos y borra o renombra la que no quieras: el launcher usa la que quede.
- **Dice que un launcher antiguo ha vuelto a crear `VIctorySuspect`.** Se abrió un launcher 2.x después del traslado. Lo que hayas configurado o jugado con él está en esa carpeta, y aquí no se usa. El aviso desaparece cuando borras o renombras esa carpeta.
- **Un launcher 2.x muestra una instalación vacía.** Busca en `%LOCALAPPDATA%\VIctorySuspect`, que ahora tiene otro nombre. No se ha perdido nada: tus datos están en `%LOCALAPPDATA%\Suspect`. Actualiza ese launcher desde dentro, o sustituye `VIctory-Suspect-Launcher.exe` por el [archivo nuevo de ese nombre](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe). Para seguir usando un launcher 2.x, mira [cómo volver](#nombres-nuevos-en-la-300).

La guía de Linux y la solución de sus problemas están [en inglés](TROUBLESHOOTING.md#the-game-will-not-start-on-linux).

---

[Créditos](../LEEME.md#créditos) · [Pruebas realizadas](../TEST_RESULTS.md) · [Guía de la 1.2.0](https://github.com/DKSus17/Suspect/blob/v1.2.0/docs/GUIA.md)
