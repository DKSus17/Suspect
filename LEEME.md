<p align="center"><img src="docs/media/banner.png" width="100%" alt="Suspect"></p>

<p align="center"><strong>Suspect v3.3.1</strong><br>
Windows x64 &nbsp; · &nbsp; Gráficas NVIDIA &nbsp; · &nbsp; AMD e Intel: solo Suspect Native</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=091727&amp;color=9AE2FF&amp;style=flat" alt="Latest release date"></a>
</p>

<p align="center"><a href="README.md">English</a> &nbsp; · &nbsp; <a href="https://suspect.es/?lang=es">Web oficial</a> &nbsp; · &nbsp; <a href="#instalación-y-actualización">Instalación</a> &nbsp; · &nbsp; <a href="#novedades-de-la-331">Novedades</a> &nbsp; · &nbsp; <a href="#importar-una-partida-de-vodka">Importar de VODKA</a> &nbsp; · &nbsp; <a href="docs/GUIA.md#preguntas-frecuentes">Preguntas frecuentes</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Galería</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Pruebas</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Launcher.exe">Launcher para Windows</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Classic-3.2.1.zip">Motor Suspect Classic v3.2.1 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v3.3.1">Notas de la versión</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-v3.3.1-source.zip">Código fuente completo (ZIP)</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v3.3.1/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a>
  <a href="https://buymeacoffee.com/dksuspect"><img src="docs/buttons/coffee.svg" alt="Apoya a Suspect en Buy Me a Coffee"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

Suspect es un launcher para Windows con dos motores que ejecutan tu propia copia del juego. El motor se elige en el launcher, sin instalar nada de nuevo. Es gratis y de código abierto. No se incluye ningún archivo del juego. Hasta la versión 2.4.0 el proyecto se llamaba VIctory Suspect.

- **SUSPECT CLASSIC** — El motor de las versiones anteriores a la 3.0.0. Solo funciona en tarjetas NVIDIA, y siempre está ahí como opción segura.
- **SUSPECT NATIVE** — Una versión modificada de otro proyecto libre (GPL-3.0-or-later), con el nombre, el icono, el aspecto y los textos de Suspect. Los [créditos](#créditos) nombran ese proyecto y a sus autores. Tiene código para tarjetas NVIDIA, AMD e Intel.

Cada motor tiene sus propios archivos, cachés, ajustes y partidas.

| | Suspect Classic | Suspect Native |
| --- | --- | --- |
| **PC** | Windows 10 u 11 de 64 bits y un procesador con AVX2 (x86-64-v3) | Windows de 64 bits. Solo lo hemos probado en Windows 11 |
| **Tarjeta gráfica** | NVIDIA GTX 16, RTX 20 o posterior. Con una GTX 16 los interiores salen mal de luz: usa Native | NVIDIA GTX 16, RTX 20 o posterior; AMD RX 6000 o posterior; Intel Arc. No sirven: GTX 10 y anteriores, RX 5000, RX 500 y anteriores. Lo que pide a la tarjeta: Direct3D 12 de nivel de características 12_0, Shader Model 6.6, resource binding de nivel 3, tiled resources de nivel 2, mesh shaders y enhanced barriers (un driver reciente) |
| **Trazado de rayos** | Desactivado, ligero o completo | Opcional. Necesita DXR 1.1 |
| **Juego** | Tu propia copia. El launcher te avisa si su versión no es la compatible | Lo mismo |
| **Disco** | Unos 10 GB libres para la caché. La descarga del motor pesa unos 380 MB | Sitio para sus propias cachés. Es un solo archivo, que descarga el launcher |

No hace falta que busques los datos de tu tarjeta: el launcher se lo pregunta a ella y dice, para cada motor, si puede funcionar y, si no, por qué. Native no exige Resizable BAR: sin él solo sale un aviso.

## Instalación y actualización

1. Descarga el [launcher](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Launcher.exe) y ábrelo. Ninguno de nuestros programas está firmado: SmartScreen o tu antivirus pueden avisar. Antes puedes [comprobar el archivo](docs/GUIA.md#descarga).
2. Ve a **Ajustes → Carpeta del juego** y elige la carpeta que contiene `game_scarlett_master.exe`.
3. Abre **Biblioteca → Versiones** e instala tu motor. Para Suspect Native, pulsa **Instalar** en SUSPECT NATIVE. Para Suspect Classic, pulsa **Descargar motor** y comprueba que la 3.2.1 pone **En uso**. Puedes tener los dos.
4. Elige **SUSPECT NATIVE** o **SUSPECT CLASSIC** en la primera página. El launcher recuerda el último que usaste.
5. Pulsa **Jugar**. Con Classic, revisa antes tu perfil en **Gráficos**: su primer arranque prepara los shaders y puede tardar **30 minutos o más**. Con Native, el primer arranque crea los programas del juego a partir de tus propios archivos del juego. Esa preparación es larga y puede seguir en el segundo arranque. En la única serie que hemos medido (Ryzen 5 5600X, RTX 3070), el primer arranque tardó unos 12,5 minutos y el segundo unos 13 más, después de haber parado la compilación en segundo plano. Sin nada pendiente, los siguientes tardaron de 7 a 9 segundos. En tu PC puede tardar más o menos.

**¿Vienes de la 1.2.0 o de una posterior?** Actualiza primero el launcher: se actualiza solo, como antes. Tras el reinicio, abre **Biblioteca → Versiones**, instala el motor Classic y comprueba que la **v3.2.1** pone **En uso**, o instala Suspect Native, o las dos cosas. Todo lo de Classic se conserva: sus versiones, ajustes, partidas, tus propios mods, cachés e historial de sesiones, y también el motor anterior por si quieres volver. Los mods que ponía el launcher 2.x, como el menú de Insert, [no vienen con el motor 3.0.0](docs/GUIA.md#si-tenías-los-mods-del-launcher-2x).

**Nombres nuevos.** La carpeta de datos se llama ahora `%LOCALAPPDATA%\Suspect`: el launcher renombra `%LOCALAPPDATA%\VIctorySuspect` él solo, sin copiar nada. En una instalación nueva puedes [elegir otra carpeta](docs/GUIA.md#elegir-la-carpeta-de-datos) en la primera página. Los archivos del juego son ahora `suspect-classic.exe` y `suspect-native.exe`. Con una tarjeta NVIDIA, acepta **Configurar el perfil** cuando el launcher lo pida: el perfil del driver para Classic hay que ponerlo otra vez, una sola vez, y Windows pide permiso de administrador. Un launcher que se actualiza solo conserva el nombre de su archivo, `VIctory-Suspect-Launcher.exe`. Para actualizar a mano, sustituye ese archivo por el [archivo de ese mismo nombre](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/VIctory-Suspect-Launcher.exe): `Suspect-Launcher.exe` es para instalaciones nuevas. [Todo lo que cambia para ti](docs/v3.0.0/release/notas.md#nombres-nuevos-qué-cambia-para-ti)

**¿Prefieres instalar Classic a mano?** Deja el [ZIP del motor](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Classic-3.2.1.zip) junto al launcher, sin extraerlo, y pulsa **Añadir ZIP local** en **Versiones**.

**¿Linux con una Radeon?** El launcher de Linux instala Suspect Native y lo abre con Proton, también con una Radeon o una Intel. Es experimental, y nosotros no lo hemos probado en Linux. [Pasos y fallos conocidos](docs/GUIA.md#puedo-jugar-en-linux-con-una-radeon)

[Guía de instalación](docs/GUIA.md) · [Si tienes problemas](docs/GUIA.md#si-tienes-problemas) · [Linux (experimental)](launcher/linux/README.md)

### Partidas

Cada motor tiene sus propias partidas. **Biblioteca → Partidas** enseña las del motor en uso. Ahí puedes traer las del otro motor, o llevarle estas, y te avisa si las que se sustituirían son más nuevas. Antes se guarda una copia de las que se sustituyen, y las de origen solo se leen.

### DLSS, FSR y DLSS 5

**Suspect Native** — En tarjetas NVIDIA RTX: DLSS Super Resolution, DLAA, Ray Reconstruction y Reflex, y generación de fotogramas de DLSS en RTX 40 y 50. En cualquier tarjeta: escalado con FSR, y generación de fotogramas con FSR (2x, experimental), con Intel XeSS (2x, y hasta 4x en las de Intel) o con MVFG, que viene incluido (de 2x a 6x, experimental). XeSS SR es opcional en tarjetas compatibles y requiere `libxess.dll` por separado. Los archivos de NVIDIA, de AMD y de Intel no forman parte de Native. Con una tarjeta NVIDIA y una versión de Classic instalada, el launcher le da los archivos de esa versión: DLSS, Ray Reconstruction, generación de fotogramas, Streamline y, desde Classic 3.0.0, el archivo de DLSS 5 de tu tarjeta. Native los conserva si borras Classic. Sin Classic, y para los de AMD e Intel, la página **Gráficos** tiene **Archivos de DLSS y FSR** mientras Native está en uso: Native los descarga entonces del GitHub de NVIDIA, de AMD o de Intel y los comprueba.

| Tu tarjeta | Escalado en Native | Generación de fotogramas en Native |
| --- | --- | --- |
| **RTX 50** | DLSS, FSR o XeSS SR* | DLSS, FSR, XeSS o MVFG |
| **RTX 40** | DLSS, FSR o XeSS SR* | DLSS, FSR, XeSS o MVFG. DLSS a 3x o más, con VSync apagado, usa el desbloqueo incluido en Suspect Native, que viene de Darner y no es la vía oficial de NVIDIA |
| **RTX 20 y 30** | DLSS, FSR o XeSS SR* | FSR, XeSS o MVFG. DLSS solo con tu propio MFG Unlocker, que Suspect ni incluye ni descarga |
| **Las demás que pueden con Native** | FSR o XeSS SR* | FSR, XeSS o MVFG |

\* Requiere una tarjeta compatible y tu propia biblioteca de escalado. Las versiones originales de la 3.2.0 a la 3.3.1 solo incluyen XeSS para generar fotogramas.

Solo tenemos una RTX 3070: las demás filas no las hemos probado nosotros, y [los resultados](TEST_RESULTS.md) dicen qué se ha probado en la nuestra.

**Suspect Classic** — DLSS, Ray Reconstruction, Frame Generation, Reflex y Streamline vienen con el motor, y también el modelo de DLSS 5 de NVIDIA para las RTX 50. No hay que descargar ni importar nada. Son 13 archivos de NVIDIA, contando sus licencias, sin modificar y con la licencia de NVIDIA.

| Tu tarjeta, en Classic | Escalado | Generación de fotogramas | DLSS 5 (experimental) |
| --- | --- | --- | --- |
| **RTX 50** | DLSS | NVIDIA | Incluido. No tenemos ninguna RTX 50, así que no lo hemos visto funcionar |
| **RTX 40** | DLSS | NVIDIA | Con la compilación openNR, que prepara el launcher |
| **RTX 20 y 30** | DLSS | MVFG, incluido en el motor | Con la compilación openNR, que prepara el launcher |
| **GTX 16** | FSR | Sin modo documentado | No disponible |

En Suspect Classic, Ray Reconstruction viene encendido en las instalaciones nuevas con una tarjeta RTX. DLSS 5 está apagado hasta que lo enciendes en **Gráficos**, en el launcher, o en **F10 → NVIDIA y escalado**. La compilación openNR es el modelo de NVIDIA cambiado con [openNR](https://github.com/clshortfuse/openNR) (MIT), que es ajeno a este proyecto. El paquete del motor trae solo lo que la compilación tiene de distinto, y el launcher la crea en tu PC. Necesita el driver de NVIDIA 610.88 o posterior. En esta versión no hemos probado DLSS 5 en el juego con ella. [Más sobre cada tarjeta](docs/GUIA.md#gráficos)

## Novedades de la 3.3.1

Una actualización pequeña para Suspect Native y el launcher.

- **Volver a la versión anterior** — Si una actualización de Suspect Native te va peor, cierra el juego y pulsa **Volver a** en **Biblioteca → Versiones**. No descarga nada. Solo se guarda una versión, y solo si actualizas Suspect Native desde el launcher 3.3.1: actualiza primero el launcher.
- **Por qué se cerró** — Si la última partida con Suspect Native acabó mal, la primera página te dice la causa, si el registro la da, y qué hacer. Si no se sabe, lo dice y te deja crear el informe.
- **Más shaders antes de jugar** — Suspect Native prepara más, 329 en nuestro PC, con sus variantes, para evitar parones la primera vez que salen algunos objetos transparentes. Si nunca has jugado, se preparan después de tu primera partida. En nuestro PC no salieron en 14 recorridos, que son pocos para asegurarlo; en otras tarjetas falta comprobarlo. No quita los demás tirones.
- **Recomendado para tu PC** — Un botón nuevo en las opciones de Suspect Native. Propone ajustes según tu tarjeta, tu memoria, tu procesador y tu pantalla. Ves cada cambio antes de aplicarlo y puedes deshacerlo. Es un punto de partida, no una prueba de tu PC.
- **Partidas de otros launchers** — **Biblioteca → Partidas** enseña las que encuentra en tu PC y te deja traer una copia. Las originales no se tocan.
- **Compartir estos ajustes** — En **Gráficos**, guarda tus opciones gráficas de Suspect Native en un archivo para otro jugador, o abre uno suyo. El archivo no lleva nada de tu PC.
- **Generación de fotogramas en F1** — Si pides más de lo que hace el tipo elegido, F1 te dice que MVFG viene incluido y llega a 6x en cualquier tarjeta. Sigue siendo experimental. F1 también te avisa si se hacen más imágenes de las que tu pantalla puede mostrar.
- **La ventana de preparar shaders sale una vez más** — Solo crea lo que falta. En nuestro Ryzen 5 5600X tardó 1 minuto; en una Intel Arc calculamos de 3 a 8, sin medir. Puedes pulsar **Jugar ya**.

Lo nuevo del launcher es para Windows. En el launcher de Linux solo cambia el número de versión.

Esta versión no arregla los cierres al entrar en el mundo del juego en Radeon e Intel Arc. Si te pasa, mándanos el informe: ahora lleva más datos para buscar la causa.

Una parte [está sin confirmar](docs/v3.3.1/release/notas.md#sin-confirmar). Suspect Classic no cambia: sigue en la 3.2.1. [Todo lo que cambia](docs/v3.3.1/release/notas.md)

## Novedades de la 3.3.0

Una actualización grande para Suspect Native y el launcher.

- **Preparar shaders ahora** — En Windows, con Suspect Native, este botón del launcher crea los shaders sin abrir el juego. Puedes pararlo sin perder lo hecho, o hacer que apague el PC al terminar.
- **Las teclas, en el launcher** — En Windows, **Ajustes → Controles** tiene 69 acciones de Suspect Native. Pulsa una y aprieta la tecla nueva.
- **Suspect Native en el launcher de Linux** — Lo instala y lo abre con Proton, también con una Radeon o una Intel. No lo hemos probado en Linux.
- **Cierres** — Si el controlador cierra el juego mientras crea un shader, el siguiente arranque prueba ese a solas, para apartar solo el que falla. Si tres fotogramas seguidos tardaban mucho, el juego podía cerrarse a propósito: Suspect Native ya se salta esa parada.
- **PC con 16 GB de RAM** — Suspect Native guarda más shaders mientras quede memoria libre. Antes tiraba algunos que iba a necesitar enseguida y los volvía a crear.
- **Radeon** — En Windows, cambios contra los cuadros de colores en el suelo en las RX 7000, y contra los cierres y cuelgues. En Linux, el arreglo de un probador para los 5 FPS se enciende solo con nuestro launcher. Nadie los ha confirmado en esta versión.
- **Intel** — Las gráficas de los Core Ultra 300 llevan el mismo cambio contra cierres que las Arc de la serie B. Falta que alguien lo confirme.
- **RTX 40** — DLSS en Calidad y Equilibrado usa el modelo K, más ligero que el M. No lo hemos probado en una RTX 40. En movimiento, la imagen puede quedar algo más blanda. Con **Modelo de DLSS > M** en F1 vuelve a ser el de antes.
- **Imagen** — Los cables de la luz vuelven a ser finos: desde la 3.2.0 se veían demasiado gruesos. También hemos cambiado la luz del agua de noche, los reflejos sin Ray Reconstruction y los cuadros negros detrás de persianas, pero falta verlo en el juego.
- **VSync con la generación de fotogramas de NVIDIA** — F1, F2 y el launcher te dicen cuántos fotogramas reales deja tu pantalla y qué cambiar.
- **La primera preparación es larga en algunas tarjetas** — En Windows, las Intel crean otra vez todos sus shaders. Las NVIDIA y las Radeon que vienen de la 3.2.1 o la 3.2.2, solo unos pocos.

Una parte [está sin confirmar](docs/v3.3.0/release/notas.md#sin-confirmar). Suspect Classic no cambia: sigue en la 3.2.1. [Todo lo que cambia](docs/v3.3.0/release/notas.md)

## Novedades de la 3.2.2
Un solo arreglo, para Suspect Native.

- **Radeon, en Windows** — Suspect Native 3.2.1 podía cerrarse al arrancar, con el aviso de AMD de que el controlador no responde. En las Radeon se ha deshecho el cambio que creemos que lo causa. Aquí no tenemos ninguna Radeon, así que no lo hemos probado en una.

Suspect Classic no cambia: sigue en la 3.2.1. Si vienes de la 3.2.1, los shaders no se crean otra vez. [Todo lo que cambia](docs/v3.2.2/release/notas.md)

## Novedades de la 3.2.1

Una versión de arreglos, para los dos motores y para el launcher.

- **Intel Arc, en Windows** — En Suspect Native, las lámparas iluminan toda la pantalla y no solo la parte izquierda. Lo ha confirmado un probador con una Arc B580. Ese probador, además, ya entra en el juego y juega: hay varios arreglos para la serie B contra el cierre al cargar el mundo. En la serie A no los ha probado nadie.
- **Radeon, en Windows** — En Suspect Native, el juego podía quedarse congelado a los pocos minutos en las RX 7000, las luces de los coches daban destellos y en las RX 6000 la lluvia tenía rayas de colores. Hay arreglos para las tres cosas, pero nadie los ha confirmado todavía.
- **Radeon, en Linux** — En Suspect Native, los cristales y los carteles ya no deberían parpadear en verde y rojo en las RX 7000 y posteriores. El arreglo viene de un probador.
- **MVFG, en los dos motores** — Con la cámara mirando atrás al conducir, bajo tu coche parpadeaba una franja clara de asfalto. Arreglado. Nuestras pruebas dan bien ese caso; en el juego no hemos conducido mirando atrás para verlo.
- **Un aviso en F1** — Suspect Native te dice cuándo se generan fotogramas a partir de menos de 20 reales por segundo, que es cuando salen rotos.
- **Pelo más fino con DLSS** — Un interruptor nuevo en **F1 → Imagen**. Apagado, el pelo se ve como antes de la 3.2.0.
- **Espejos con Ray Reconstruction** — En Suspect Native, con un espejo a la vista, la memoria de la tarjeta se iba llenando. Arreglado, pero no lo ha probado ningún probador.
- **Arrancar con mods** — Un mod que cambia el código del mando del juego ya no impide que Suspect Native arranque.
- **Partidas, en los dos sentidos** — **Biblioteca → Partidas** las pasa de cualquiera de los dos motores al otro, y te avisa si las que se sustituirían son más nuevas.
- **PortWatch en Benchmarks** — VIrage pasa a la 1.0.1, con los perfiles de PortWatch de Series X y Series S. Si ya tenías VIrage, se descarga otra vez.
- **El primer arranque** — Suspect Native prepara otra vez todos sus shaders en las Intel, y en Linux con una RX 7000 o 9000. En las demás Radeon, una parte. Tarda mucho: déjalo abierto.

Algunos arreglos [están sin confirmar](docs/v3.2.1/release/notas.md#sin-confirmar). Suspect Classic pasa a la 3.2.1 solo con el arreglo de MVFG: sus shaders no cambian, así que si vienes de la 3.1.0 no los esperas otra vez. [Todo lo que cambia](docs/v3.2.1/release/notas.md)

## Novedades de la 3.2.0

- **Más generación de fotogramas en Suspect Native** — MVFG, que viene incluido, genera de 2x a 6x en cualquier tarjeta y sin archivos aparte. Es experimental: los bordes y las cosas finas pueden verse borrosos o parpadear. Intel XeSS genera a 2x en cualquier tarjeta, y hasta 4x en las de Intel, donde no lo hemos probado. Si eliges la de DLSS en una tarjeta que no la tiene, la hace FSR.
- **Si ya tenías MVFG elegido** — Hasta ahora Suspect Native no hacía caso de esa elección. Ahora sí lo usa. Para volver a lo de antes, elige DLSS o FSR en **F1 → Imagen → Tipo de frame gen**.
- **Puntos azules en las Radeon RX 9000** — Los puntos de la niebla, sobre todo en árboles y casas lejanos, ya no salen en la RX 9070 XT de un probador.
- **Cristales rotos en las RTX 50** — Podían parar la tarjeta y cerrar el juego. Suspect Native deja fuera ahora el efecto que lo causa.
- **Opciones nuevas en F1** — Silenciar en segundo plano, apuntar con el giroscopio, acelerador gradual con teclado, un campo de visión para cada cámara y las fotos del teléfono en JPG, entre otras.
- **El maletero, en la U** — Con teclado y ratón, en Suspect Native, el menú del maletero se abre con la U y ya no con la R.
- **Caché de texturas en la memoria del PC** — Viene encendida en Suspect Native y puede usar hasta un cuarto de tu memoria. Se apaga en **F1 → Memoria**.
- **Página de mods** — Suelta varios a la vez, en ZIP, 7z o rar. Puedes dejar para tus mods las teclas de Suspect Native, y dice por qué no cargó uno.
- **Shaders antes de abrir el juego** — Si arrancas Suspect Native desde Steam o desde un acceso directo y hay shaders que crear, se abre el launcher y enseña el progreso.
- **Letra más pequeña en el launcher** — Los textos y los botones se veían demasiado grandes. Ahora son más pequeños, y una ventana más grande enseña más ajustes en vez de ampliarlo todo.
- **El primer arranque tarda más** — Tras actualizar, Suspect Native prepara otra vez lo que ha cambiado. Déjalo abierto.

Algunas correcciones de la imagen [aún no se han visto en el juego](docs/v3.2.0/release/notas.md#sin-confirmar). Suspect Classic no cambia: sigue en la 3.1.0. [Todo lo que cambia](docs/v3.2.0/release/notas.md)

## Novedades de la 3.1.1

- **Sombras del sol en Suspect Native** — Con **Sombras del sol con trazado** por encima de bajo ya no salen filas de cuadros sin luz del sol en el suelo, las paredes y los árboles.
- **Pantallas ultrapanorámicas en Suspect Native** — El HUD, los menús, el mapa y las marcas del mundo usan todo el ancho de la imagen en 21:9 y 32:9, y también toman su forma en 16:10 y 4:3. En F1 puedes apagarlo y cambiar el tamaño de la interfaz. Aquí solo lo hemos probado en una pantalla 16:9.
- **Resoluciones nuevas** — 3840x1200 y 3840x1080 en F1 y en el launcher, y 5120x2160 en el launcher. Si no has elegido ninguna y tu pantalla es 21:9, 32:9 o 16:10, la imagen toma esa forma sola, menos con los ajustes de Series S. Si ya jugabas con una versión anterior, elige tu resolución una vez en **F1 → Imagen**.
- **Puntos azules en las Radeon RX 9000** — La rejilla se oculta sola en esas tarjetas. No hemos podido comprobarlo en una.
- **Launcher** — Ya no ofrece una versión de Suspect Native anterior a la que tienes, y el ZIP de **Diagnóstico** lleva también el registro y los ajustes de Native.

Suspect Classic no cambia: sigue en la 3.1.0. [Todo lo que cambia](docs/v3.1.1/release/notas.md)

## Novedades de la 3.1.0

- **VIrage en Benchmarks** — Un benchmark abierto de [otro proyecto](https://github.com/VIrage-bench/VIrage) (GPL-3.0-or-later), el mismo para los dos motores: una prueba rápida de cerca de 1 min 30 s y la de referencia, de siete pasadas, cada una tras un vuelo de calentamiento, unos 24 min. Se descarga cuando lo pides; no va en el launcher.
- **La primera prueba es larga** — Sobre todo si no has jugado antes con ese motor.
- **Series X solo se valida en una pantalla 4K.**
- **Los resultados no se suben solos** — Tú decides si los envías a PortWatch.
- **Suspect Classic 3.1.0 y Suspect Native 3.1.0** — VIrage necesita el motor en la 3.1.0.
- **Correcciones en Suspect Native** — Del proyecto del que sale: el ritmo de fotogramas en automático llega en segundos a la cadencia de tu PC, con DLSS o FSR las texturas se leen con el detalle que pide el juego, y se corrige un cierre poco después de un teletransporte.
- **Menos parones al volver** — Menos parones en Suspect Native al volver a zonas por las que ya has pasado. En zonas nuevas puede haberlos.
- **Dos opciones nuevas en Suspect Native** — Filtro de niebla y humo y Filtro de reflejos del agua: dos opciones nuevas de Suspect Native, en el menú F1, apagadas de serie.

No se ha probado en Linux. [Todo lo que cambia](docs/v3.1.0/release/notas.md)

## Novedades de la 3.0.1

- **Tus contenidos adicionales en Suspect Native** — Los dos motores ya reconocen los paquetes instalados. En la 3.0.0 solo los reconocía Suspect Classic.
- **Un interruptor para cada uno con Native** — En **Ajustes → Contenido adicional**. Activa uno solo si lo tienes.
- **Tus partidas, en cualquiera de los dos motores** — **Biblioteca → Partidas** las trae de Classic a Native y de Native a Classic. Antes se guarda una copia de las que sustituye.
- **Copias de las partidas de Native** — El launcher hace una cada vez que terminas de jugar, como ya hacía con Classic.
- **Mandos de Xbox en Suspect Native** — En coche, el motor ya no hace vibrar el mando a tope todo el tiempo.
- **Discord muestra Suspect Native** — Como con Classic y sin PowerShell. **Ajustes → Mostrar en Discord** lo apaga.

Suspect Classic no cambió en la 3.0.1. [Todo lo que cambia](docs/v3.0.1/release/notas.md)

## Novedades de la 3.0.0

- **Dos motores en un solo launcher** — La primera página tiene **SUSPECT NATIVE** y **SUSPECT CLASSIC**. Cambias de motor sin instalar nada de nuevo, y cada uno tiene sus propios archivos, cachés, ajustes y partidas.
- **Suspect Native** — Su versión es la 3.0.0. Es una versión modificada de otro proyecto libre ([créditos](#créditos)), con la identidad de Suspect. Tiene código para tarjetas NVIDIA, AMD e Intel. El launcher lo descarga y lo instala solo, y lo actualiza aparte del launcher y de Classic.
- **Suspect Classic** — Nuestro motor, tal como era, para tarjetas NVIDIA. Siempre está ahí como opción segura.
- **Un nombre nuevo** — El proyecto se llama ahora Suspect. «VIctory Suspect» y «NVIDIA Edition» desaparecen, y los programas y la carpeta de datos tienen nombres nuevos. [Qué cambia para ti](docs/v3.0.0/release/notas.md#nombres-nuevos-qué-cambia-para-ti).
- **El launcher mira tu tarjeta** — Muestra en cada motor solo las funciones que la tarjeta declara, y ofrece **Cambiar a SUSPECT CLASSIC** cuando Native no puede arrancar.
- **La sesión entera** — Con Native, el launcher sigue el proceso del propio juego hasta que lo cierras: **Jugar** no se ofrece mientras el juego está abierto, cada sesión tiene su duración y su resultado reales, y **Cancelar** solo termina la preparación, nunca el juego.
- **Partidas** — Las de Classic no se tocan nunca. Puedes copiarlas a Native mientras Native no tiene ninguna.
- **Tus propios mods, en una sola carpeta** — Suelta un ZIP, una carpeta, un `.asi` o una `.dll` en el launcher. Los dos motores leen la misma carpeta, y las actualizaciones no la tocan. [Cómo añadir mods](docs/GUIA.md#mods).
- **El launcher ya no lleva mods** — El menú de Insert, Spotify Radio, VI Emotes y Kerosene salen de él, porque daban problemas con los antivirus. [Qué hacer si los usabas](docs/GUIA.md#si-tenías-los-mods-del-launcher-2x).
- **Dos arreglos de memoria en Classic** — Adaptados de Larp More Better v0.9.0 «Moonshot»: una textura que se carga por partes y a la que se le negó crecer vuelve a pedir todos sus niveles, y las tarjetas con un presupuesto de memoria de menos de 10 GB devuelven su último bloque de reserva vacío para búferes. No se ha medido nada con ellos.

Suspect Classic 3.0.0 es el motor de la [2.4.0](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) con esos dos arreglos y el nombre Classic. Si vienes de la 2.3.0, tienes también lo que traía la 2.4.0:

- **Beer RR en tarjetas de 8 y 10 GB** — Ahí se quedaba apagado. Ahora funciona, con hasta 384 MB para las texturas que necesita.
- **Beer RR en tarjetas de 12 y 16 GB** — Ya no se para cuando falta memoria.
- **Ajustes por tarjeta** — PS5 Pro y PC de gama alta traen Beer RR encendido, así que puede que lo veas sin haberlo tocado. Puedes apagarlo en **F10 → NVIDIA y escalado**.
- **Generación de fotogramas en Automático** — Donde la de NVIDIA no puede funcionar (RTX 20 y 30, o con la programación de GPU apagada), los fotogramas los crea ahora MVFG, que viene incluido en el motor, en vez de AMD FSR, de 2x a 6x. Si tenías guardado 3x o más, ahora se aplica, salvo con VSync a 60 Hz o menos. Con MVFG, las imágenes generadas siguen arrastrándose junto al coche al conducir rápido. Para volver a lo de antes, elige AMD FSR como generador de fotogramas (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Procesadores de 6 núcleos y 12 hilos** — La imagen se graba ahora con seis hilos en vez de cinco. En un Ryzen 5 5600X con una RTX 3070 de 8 GB, nuestra ruta de prueba dio 27,5 FPS con el motor 2.4.0 y 25,5 con el de la 2.3.0, una pasada de cada uno, con Beer RR funcionando en el 2.4.0. No se ha vuelto a medir con la 3.0.0. Los procesadores con menos de 12 hilos y los de núcleos P y E siguen como estaban. `SUSPECT_SUBRENDER_WORKERS=5` lo deja como antes.
- **Cierres, imagen y mandos** — Arreglos para el arranque que acababa en "Game Init", las escenas muy llenas, las pausas largas y las misiones, para los cristales bajo el agua y los cuadros oscuros al sol, y para la vibración de los mandos de PlayStation y las palancas gastadas. [Todos, y lo que está sin confirmar](docs/v2.4.0/release/notas.md).

Classic lleva también todo lo de la [2.3.0](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0):

- **Luces rotas en procesadores de 8 núcleos o más** — El motor prepara la iluminación en varias partes a la vez, y unas podían pisar los datos de otras. Ahora cada una tiene los suyos.
- **Generación de fotogramas en RTX 40 y 50** — La de NVIDIA recibía el movimiento en una unidad equivocada, y lo que va rápido dejaba un rastro. No tenemos ninguna RTX 40 ni 50: cuéntanos cómo se ve.
- **3x y 4x con la generación de NVIDIA en RTX 20 y 30** — Siguen necesitando un MFG Unlocker externo. El motor mantiene el multiplicador que pides cuando puede, y baja de uno en uno cuando no.
- **Importar de otro launcher** — En **Ajustes**, trae tus opciones y teclas de VODKA, Tequila, larp-more-better, VIctory Bogdy, Coroq o Kelvaroq. Ves cada cambio antes y puedes deshacerlo.
- **Sin bordes en pantallas ultrapanorámicas** — Una imagen 16:9 en una pantalla 21:9 o 32:9 ya no se ve borrosa.
- **Cierres** — Arreglos para la pantalla de título y para la parte del paracaídas de una misión.
- **Shaders** — La barra y el tiempo que queda van por el trabajo que falta. Un arranque parado durante 240 segundos sigue adelante.
- **DLSS 5** — Las lámparas y los carteles mantienen su brillo de noche.
- **Mayúsculas cinco veces** — Windows ya no abre su pregunta de las teclas especiales encima del juego.
- **Intel de 13.ª y 14.ª generación** — El launcher te avisa si tu procesador no tiene el microcódigo que corrige su inestabilidad.

Conservas tus partidas, tus ajustes y tus cachés. [Todo lo nuevo](docs/v3.0.0/release/notas.md)

### Probado

Tenemos un solo PC: Windows 11, un Ryzen 5 5600X y una RTX 3070 de 8 GB. Qué se ha probado: [en la 3.3.1](docs/v3.3.1/release/notas.md#probado), [en la 3.3.0](docs/v3.3.0/release/notas.md#probado) y [en la 3.2.1](docs/v3.2.1/release/notas.md#probado)

### Fallos conocidos

- No tenemos ninguna RTX 40 o 50, así que no hemos visto ahí la generación de fotogramas de DLSS en Suspect Native.
- La primera sesión de Suspect Native puede dar tirones, porque parte de su trabajo se hace mientras juegas.
- En compilaciones con XeSS SR, pon `libxess.dll` de Intel junto al ejecutable interno `native/suspect-native.exe` y elige **XeSS** en F1 o escribe `upscaler = xess`. Es independiente de la generación de fotogramas de Intel y de su descarga. Automático sigue probando DLSS y después FSR. Si falta la biblioteca, F1 conserva tu elección e indica que se usa el escalador del juego.
- Con MVFG en Suspect Native, los bordes y las cosas finas pueden verse borrosos o parpadear.
- Con MVFG puede seguir saliendo una franja clara bajo otros coches mientras se mueven, y las señales muy cercanas salen rotas.
- En tarjetas Intel Arc, Suspect Native va lento: una Arc B580 se queda en unos 25 FPS a 1080p, en nuestra única medida. Con el trazado de rayos encendido, la luz sale mal. Al atardecer, hay zonas demasiado claras.
- En tarjetas Intel Arc sin trazado de rayos, los reflejos del agua salían a bloques. La 3.2.1 lleva un arreglo que nadie ha visto todavía en una Arc.
- En Radeon e Intel Arc, Suspect Native puede cerrarse al entrar en el mundo del juego. Si te pasa, mándanos el informe.
- Pueden salir puntos o manchas raras en los reflejos del agua. En Suspect Native, con FSR los coches pueden dejar una estela o verse dobles.
- El juego puede quedarse con la pantalla negra al abrirlo desde Steam. En Suspect Native, algunas texturas pueden tardar en llegar.
- Con DLSS o FSR, los cables de la luz lejanos pueden verse deshilachados o con huecos en Suspect Native.
- En Suspect Native, con las sombras de las lámparas por trazado de rayos en Ultra, una pared iluminada puede verse con puntos blancos y negros, y con el borde de la sombra en escalones. La 3.2.2 hace lo mismo.
- En una RTX 50, el parabrisas de un coche puede verse raro en Suspect Native.
- En Suspect Native a 3840x2160, el HUD puede parpadear o verse doble si activas la generación de fotogramas mientras juegas. Reinicia el juego una vez.
- En Suspect Native, la generación de fotogramas con FSR a 4K en una tarjeta de 8 GB baja mucho los FPS. A 1080p va bien.
- Series X gasta mucha memoria. En nuestro PC de 16 GB, la prueba de siete pasadas con Classic dejó Windows casi sin memoria libre: cierra otros programas.
- Series X no queda validada sin una pantalla 4K.
- En Suspect Classic, conduciendo muy rápido hay tirones. Pasa igual en la 3.0.0.
- VIrage con Suspect Classic no arranca si la carpeta de datos de Suspect está dentro de una carpeta llamada mods, plugins o mfg.
- En Suspect Native, VIrage con sus ajustes de serie puede dar cifras bastante más bajas de lo que ves al jugar. Viene de cómo mide el benchmark, no pasa jugando. En Classic no lo hemos notado.

En Suspect Classic:

- Los cuadros rosas y el parpadeo de noche pueden seguir ahí.
- Con la generación de fotogramas, las sombras pueden salir dobles y los iconos pueden saltar. Si te molesta, apágala en F10.
- Calidad máxima solo la podemos probar con 8 GB. Si tu tarjeta tiene más, dinos cómo te va.
- No sabemos si todos los minijuegos se pueden terminar con teclado y ratón.
- Beer RR ya puede funcionar en tarjetas de 8 y 10 GB. Si los reflejos se ven mal o el juego da tirones, apágalo en F10.

En Linux, que sigue siendo experimental, hay probadores que han usado Suspect Native con una Radeon y con una NVIDIA:

- Con una Radeon iba a unos 5 FPS. En la 3.3.0, el arreglo de un probador se enciende solo cuando lo abre nuestro launcher. No lo hemos confirmado.
- Con una NVIDIA puede parar la tarjeta gráfica, y da tirones. No tiene arreglo.

[Todo lo que está sin confirmar](docs/v3.3.1/release/notas.md#sin-confirmar) · [Cuéntanos qué ves](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml)

## Qué puedes hacer

Esto es lo que tienen Suspect Classic y el launcher. Suspect Native tiene su propio menú dentro del juego, en **F1**, y mientras está en uso las páginas Gráficos, Pantalla, NVIDIA, Rendimiento y Controles del launcher tienen sus opciones y sus teclas. **Benchmarks** y **Mods** son de los dos.

| [![Primera página del launcher 3.2.0: el motor, Native o Classic, la tarjeta gráfica y el botón Jugar](docs/media/v3.0.0/play-es.webp)](docs/media/v3.0.0/play-es.webp) | [![Página Gráficos del launcher 3.0.0: modo de imagen, texturas, trazado de rayos y distancia de visión](docs/media/v3.0.0/graphics-es.webp)](docs/media/v3.0.0/graphics-es.webp) |
| :---: | :---: |
| **Jugar** | **Gráficos → Calidad** |
| [![Pestaña Avanzado de Gráficos en el launcher 3.0.0: escalador, Ray Reconstruction, DLSS 5 y modo de latencia](docs/media/v3.0.0/nvidia-es.webp)](docs/media/v3.0.0/nvidia-es.webp) | [![Página Mods del launcher 3.0.0: suelta un ZIP, una carpeta o archivos .asi y .dll](docs/media/v3.0.0/mods-es.webp)](docs/media/v3.0.0/mods-es.webp) |
| **Gráficos → Avanzado** | **Mods** |

Las imágenes llevan datos de ejemplo. [Todas las páginas del launcher](docs/GALLERY.md)

*Launcher 2.2.1 con datos de ejemplo. [Ver la galería](docs/GALLERY.md).*

**Imagen**

- DLSS, Ray Reconstruction, Reflex y generación de fotogramas. **Beer RR (Raw Reflections)** es opcional en tarjetas RTX.
- Trazado de rayos desactivado, ligero o completo. HDR con brillo máximo, blanco de papel y mapeo de tonos ajustables.
- Modos de imagen: Series S, Series X, PS5 Pro, 1080p y 1440p. Presets para consolas, tarjetas de 8 GB y PC de gama alta.
- Opciones separadas para sombras, reflejos, agua, texturas, distancia de dibujado, tráfico, peatones y ultrapanorámico.

**Encontrar tus ajustes**

- **Ajuste automático** — En F10 → **Optimizar mi PC**, elige los FPS que quieres y quédate quieto. El juego mide tu PC y propone ajustes. No se guarda nada hasta que pulses **Aplicar**.
- **Ajustes con un código corto** — Copia los tuyos, o usa los de otra persona, en F10 → **Pantalla** o en el launcher, en **Ajustes → Presets y copias**.
- **Antes y después en una imagen** — Prepara un cambio en F10 y pulsa **Comparar** en **Benchmark**. Pulsa **F3** para alternar entre los dos mientras juegas.
- **Buscar qué opción estropea la imagen** — En F10 → **Imagen**, el juego cambia unas pocas opciones cada vez y te pregunta si se ve mejor.

**Jugar**

- El DualSense admite vibración háptica, gatillos adaptativos, altavoz y barra de luz.
- Teclas de PC en las instalaciones nuevas de Classic (Espacio salta, Shift corre, Ctrl agacha, R recarga), teclas propias, conducción con teclado, y mando y teclado a la vez. Elige **Teclado y ratón** o **Mando** en la primera página.
- **Tus propios mods** — Una sola carpeta para los dos motores, un interruptor por mod y un arranque sin mods para saber cuál da problemas. Suspect no trae ninguno. Para el modo historia, y con una copia de tus partidas antes.
- **Sonido 5.1 y 7.1** — Está apagado hasta que elijas **Salida de sonido → Envolvente (5.1 / 7.1)**. Un jugador nos ha dicho que el 5.1 funciona.

**Launcher**

- Un selector de motor en la primera página: **SUSPECT NATIVE** y **SUSPECT CLASSIC**. En cada uno, el launcher muestra solo las funciones que tu tarjeta declara.
- 13 idiomas. Los nombres de las opciones del motor están en inglés y español.
- El launcher guarda una copia de las partidas nuevas o cambiadas al terminar cada sesión. Recupera una anterior en **Biblioteca → Partidas**, o, en Windows, trae ahí una de las **Partidas de otros launchers** que encuentre en tu PC.
- En Windows, con Suspect Native en uso: **Recomendado para tu PC**, un punto de partida que ves antes de aplicarlo, y **Compartir estos ajustes**, un archivo con tus opciones gráficas para otro jugador.
- Actualizaciones del launcher y del motor desde GitHub. Suspect Native tiene sus propias actualizaciones. Puedes tener varios motores Classic y cambiar de uno a otro, y, en Windows, volver al Suspect Native de antes de la última actualización, si la hizo el launcher 3.3.1 o uno posterior.
- Espacio en disco, informes de sesión, benchmarks y tu propia música.

## Durante la partida

Estas son las teclas de Suspect Classic. Suspect Native tiene su propio menú, en <kbd>F1</kbd>.

| Tecla | Función |
| :---: | --- |
| <kbd>F9</kbd> | Alterna entre el monitor compacto, avanzado, de desarrollador y oculto. |
| <kbd>F10</kbd> | Abre los ajustes y **Optimizar mi PC**. Revisa las teclas personalizadas. |
| <kbd>Fin</kbd> | Apaga el teclado y el ratón durante la partida, para jugar con mando. Púlsala otra vez para recuperarlos. |

## Importar una partida de VODKA

Lo más corto en Windows, desde la 3.3.1: cierra el juego y abre **Biblioteca → Partidas**. Si en **Partidas de otros launchers** sale VODKA, pulsa **Traer una copia**. Las de VODKA solo se leen. Después el launcher te pregunta si quieres usar la copia: pulsa **Cancelar** para mirarla antes. Aún no hemos cargado ninguna partida de otro launcher: conserva las de VODKA.

Si no sale en esa lista:

1. Cierra el juego. En VODKA, consulta **Settings → Launcher → Folders** para ver dónde se guardan las partidas. En Windows, prueba a pegar `%APPDATA%\app.skuza.vodka\data\7952987A\saves` en el Explorador de archivos. Si usas una carpeta de datos personalizada o portátil, busca `7952987A\saves` dentro de ella. En instalaciones antiguas, prueba con `%LOCALAPPDATA%\larp\data\7952987A\saves`.
2. Copia la carpeta `saves` completa a un lugar seguro. En Suspect, abre **Biblioteca → Partidas**. Si ya tienes progreso aquí, pulsa **Hacer una copia** y ponle el nombre `Antes de VODKA`.
3. Pulsa **Importar carpeta** y selecciona la copia de `saves`. Si la has comprimido en un ZIP, pulsa **Importar ZIP**. La importación añade una copia a la biblioteca y deja intactas las partidas en uso. Después el launcher te pregunta si quieres usarla: pulsa **Cancelar** para mirarla antes.
4. En **Copias**, comprueba el número de partidas de la nueva entrada `Imported: …`. Pulsa **Usar** y confirma. **Esto sustituye las partidas en uso sin mezclar las ranuras.** Inicia el juego y comprueba tu progreso en el menú de carga.

**¿No encuentra partidas?** Busca en la copia carpetas con nombres como `SARC0001~abcdef`. Selecciona la carpeta que las contiene o la carpeta `saves` completa. Conserva los nombres originales. Si tienes varios perfiles, elige solo la carpeta que contiene las partidas del perfil que quieres importar.

**Para volver atrás**, cierra el juego y pulsa **Usar** junto a `Antes de VODKA` en **Copias**.

## Rendimiento

Son medidas anteriores de nuestro propio motor, que ahora es Suspect Classic. No las hemos repetido con la 3.0.0 ni con las siguientes, y los resultados varían de un PC a otro. Lo que hemos medido con Suspect Native está en [los resultados](TEST_RESULTS.md).

En la v1.2.0, **SUSPECT consiguió la mayor media de FPS reales**, un 2,43 % más que VODKA y un 15,49 % más que LMB. LMB registró los saltos más pequeños entre fotogramas.

| Motor | FPS reales ↑ | Saltos grandes entre fotogramas ↓ | Fotogramas de más de 65 ms ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25,98** | 24,70 ms | **4** |
| VODKA 0.8.1 | 25,36 | 32,60 ms | 12 |
| LMB 0.7.0 Experimental | 22,49 | **8,30 ms** | Sin datos |

*Una prueba por motor en nueve tramos comunes, a 1920 × 1080 y sin generación de fotogramas, con un Ryzen 5 5600X, una RTX 3070 de 8 GB y 16 GB DDR4-3200.* [Método y límites de la prueba](TEST_RESULTS.md#nine-interval-comparison) · [Prueba con y sin PGO](TEST_RESULTS.md#v200-pgo-comparison)

## Versiones

| Versión | Cambios y descargas | Código |
| --- | --- | --- |
| **v3.3.1** | [Volver al Suspect Native anterior, saber por qué se cerró y preparar más shaders antes de jugar](https://github.com/DKSus17/Suspect/releases/tag/v3.3.1) | [Ver v3.3.1](https://github.com/DKSus17/Suspect/tree/v3.3.1) |
| **v3.3.0** | [Preparar los shaders sin abrir el juego, cambiar las teclas desde el launcher y muchos cambios para Radeon e Intel](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0) | [Ver v3.3.0](https://github.com/DKSus17/Suspect/tree/v3.3.0) |
| **v3.2.2** | [Un arreglo para el cierre de Suspect Native al arrancar en Radeon](https://github.com/DKSus17/Suspect/releases/tag/v3.2.2) | [Ver v3.2.2](https://github.com/DKSus17/Suspect/tree/v3.2.2) |
| **v3.2.1** | [Toda la pantalla iluminada en Intel Arc, y arreglos para Radeon y la generación de fotogramas](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1) | [Ver v3.2.1](https://github.com/DKSus17/Suspect/tree/v3.2.1) |
| **v3.2.0** | [Más formas de generar fotogramas en Suspect Native, y una página de mods más cómoda](https://github.com/DKSus17/Suspect/releases/tag/v3.2.0) | [Ver v3.2.0](https://github.com/DKSus17/Suspect/tree/v3.2.0) |
| **v3.1.1** | [Sombras sin rayas y pantallas ultrapanorámicas en Suspect Native](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1) | [Ver v3.1.1](https://github.com/DKSus17/Suspect/tree/v3.1.1) |
| **v3.1.0** | [VIrage en Benchmarks, y los dos motores al día](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) | [Ver v3.1.0](https://github.com/DKSus17/Suspect/tree/v3.1.0) |
| **v3.0.1** | [Tus contenidos adicionales en Suspect Native](https://github.com/DKSus17/Suspect/releases/tag/v3.0.1) | [Ver v3.0.1](https://github.com/DKSus17/Suspect/tree/v3.0.1) |
| **v3.0.0** | [Dos motores: Suspect Native y Suspect Classic](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0) | [Ver v3.0.0](https://github.com/DKSus17/Suspect/tree/v3.0.0) |
| **v2.4.0** | [Beer RR en tarjetas con menos memoria](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) | [Ver v2.4.0](https://github.com/DKSus17/Suspect/tree/v2.4.0) |
| **v2.3.0** | [Generación de fotogramas, luces rotas y ajustes de otros launchers](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0) | [Ver v2.3.0](https://github.com/DKSus17/Suspect/tree/v2.3.0) |
| **v2.2.1** | [Calidad máxima, reflejos y arreglos al guardar](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) | [Ver v2.2.1](https://github.com/DKSus17/Suspect/tree/v2.2.1) |
| **v2.1.0** | [Ajuste automático, códigos de ajustes y copias de partidas](https://github.com/DKSus17/Suspect/releases/tag/v2.1.0) | [Ver v2.1.0](https://github.com/DKSus17/Suspect/tree/v2.1.0) |
| **v2.0.1** | [Streamline, HDR y ultrapanorámico](https://github.com/DKSus17/Suspect/releases/tag/v2.0.1) | [Ver v2.0.1](https://github.com/DKSus17/Suspect/tree/v2.0.1) |
| **v2.0.0** | [Motor NVIDIA, Beer RR y VISE](https://github.com/DKSus17/Suspect/releases/tag/v2.0.0) | [Ver v2.0.0](https://github.com/DKSus17/Suspect/tree/v2.0.0) |
| v1.2.0 | [Launcher, FPS reales y opciones de Discord](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0) | [Ver v1.2.0](https://github.com/DKSus17/Suspect/tree/v1.2.0) |

[Todas las versiones](https://github.com/DKSus17/Suspect/releases) · [Guía anterior](https://github.com/DKSus17/Suspect/blob/v1.2.0/LEEME.md) · [Colaboraciones](README.md#contribute) · [Informar de un problema](https://github.com/DKSus17/Suspect/issues/new/choose) · [Apoya el desarrollo en Buy Me a Coffee](https://buymeacoffee.com/dksuspect)

### Comprobaciones del proyecto

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows CI"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml/badge.svg?branch=main" alt="Documentation"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml/badge.svg?branch=main" alt="Release integrity"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml/badge.svg?branch=main" alt="GitHub Pages"></a>
</p>

### Créditos

Esta versión lleva trabajo e ideas de otros proyectos libres. Gracias a todos los que participan en ellos.

**Suspect Native** es una versión modificada de Darner, con nuestro nombre, icono, aspecto y textos. Todo lo demás es suyo, salvo lo que se nombra en Nuevo en la 3.3.0, Nuevo en la 3.2.1 y Nuevo en la 3.2.0:

- **[Darner](https://git.gtahub.st/TrustNo1/Darner)**, de TrustNo1 y sus colaboradores (GPL-3.0-or-later) — Suspect Native 3.3.1 es una versión modificada de Darner Native v2026.12.28.01, compilada por nosotros a partir de su código en esa etiqueta (commit `738fa445bb6b646a024bc0aa9401339d7f14f081`). Hemos cambiado los nombres y los textos que muestra, el aspecto de sus ventanas y menús, su icono y cómo arranca desde nuestro launcher. También hemos añadido MVFG, el movimiento de las sombras con FSR, correcciones de la imagen de otros ports y unos pocos ajustes y mensajes. La interfaz ultrapanorámica, de LooN, y el cursor del mapa, de LazyRedCat, vienen de Darner. La interfaz ancha y el mapa siguen a VI-Ultrawide, de outcome (MIT). [El NOTICE.md del launcher](launcher/NOTICE.md) enumera cada cambio. No es una versión publicada por Darner: sus autores no la han hecho ni responden de ella. El código con esos cambios es un archivo aparte de la versión, `Suspect-Native-3.3.1-source.zip`, junto a `Suspect-Native-3.3.1.exe`. Su `CREDITS.md` nombra a todos los que lo han escrito, y atribuye la mejora de fps de su versión nativa a mitto#8477.
- **Nuevo en la 3.3.0** (GPL-3.0) — El arreglo de los FPS de las Radeon en Linux, de uno de los probadores de Suspect.
- **Nuevo en la 3.2.1** (GPL-3.0) — Las tarjetas Intel, de Mandy (OreoFR y underlight3d), con trabajo de MaxiMaster3557 (cnf-larp-arc-b580) y Zum0DePapaya, e ideas de los colaboradores de Coroq. Las Radeon en Windows, de Xiaohu Launcher, de larpxiaohu. Las Radeon en Linux, de uno de los probadores de Suspect. Los espejos con Ray Reconstruction, de Zenka para Darner. La caché de texturas, la luz sin trazado de rayos y el arranque con mods que cambian el código del mando, de versiones posteriores de Darner.
- **Nuevo en la 3.2.0** (GPL-3.0) — MVFG, de [ps5-mvfg](https://github.com/Swordpdf/ps5-fgng), de Swordpdf. La generación de fotogramas de XeSS, de Vodka y de jaxe, de MrEikka. El movimiento de las sombras con FSR, de LarpCity y del larp de Amelo32. El HUD a 4K, a partir del trabajo de lixonik para Vodka. El pelo, de LarpSandwich Native, de MochaMishu. La luz indirecta estable, de Beer. La simulación rápida y el agua, de los colaboradores de PengVIn. Los cristales estrechos, de YourDevil54 y ClemEsBot1. El Steam Controller, de SMT. El limitador de velocidad, de StuartVoid y Chris346logo. Los disparos en los gatillos, de gravel-owl y SkullboyNL. Las fotos del teléfono, a partir de los colaboradores de Coroq. Las correcciones de la imagen, de WingVIn, Mandy (OreoFR y underlight3d), clancy-larp (ka1qux), Tequila (recompdev) y yotikz (Kosko4578).
- **Hustler**, de CoinTosser (GPL-3.0-or-later) — El juego como programa de Windows propio, sobre el que está hecha la versión nativa de Darner. Debajo, **larp**, de CNF, y **LarpCity** (GPL-3.0-or-later).
- **VIctory**, de Marvisak y sus colaboradores, y sus derivados (GPL-3.0-or-later), y **VI-Patch**, de ZiZc3.
- **TrueKeys**, de FiveNine (GPL-3.0-only) — Los controles de teclado y ratón. Con él, los Input Prompts de Kenney (CC0), el editor de teclas de ClearW0lf (GPL-3.0-or-later) y letras a partir de DejaVu Sans Bold (licencia Bitstream Vera).
- **Vodka**, de skuza (GPL-3.0-or-later) — Muchas partes, entre ellas Frame Warp, adaptado allí de **vodka-fw, de tomk134** (GPL-3.0-or-later), con lo que enseñó reflex2-framewarp-reshade, de **chasmlol** (MIT).
- **El arreglo de la lluvia de Enlil** (GPL-3.0-or-later), basado en el **Universal Rain Fix de KetcappDev** (MIT), también en Suspect Classic.
- **DropItLikeItsHot**, de ParkerMcI (RicerBoy/DropItLikeItsHot, GPL-3.0-or-later) — Mejoras de velocidad del traductor de shaders.
- **SAS CNF LARP LAUNCHER**, de SASKOMANDO (GPL-3.0) — El límite de giro de la cámara.
- **ImpulseTriggersVI**, de okone1995 (GPL-3.0) — Los gatillos con vibración de Xbox.
- **worldsmith by worldsmithh** y los colaboradores de worldsmith (WorldSmithTrainerVI, GPL-3.0-or-later) — El trainer.
- **Menyoo DX12**, de joeplenty (MIT) — El modo en línea y la lista de armas del trainer.
- **Meritline**, de SumoNoir (MIT) — Los logros.
- Las constantes BC2 de BCPack, de los colaboradores de Xbox2Windows (MIT), NVIDIA Image Scaling SDK (MIT), AMD D3D12 Memory Allocator (MIT), libdeflate, de Eric Biggers (MIT), y Opus, de Xiph.Org y otros (BSD).

El `NOTICE.md` de Darner tiene muchos más nombres. Es la lista completa, y acompaña a Suspect Native. Los archivos de DLSS y Streamline de NVIDIA, los de FidelityFX de AMD, los de XeSS de Intel y SDL3 no vienen en Suspect Native. El runtime de Direct3D 12 de Microsoft (Agility SDK) va dentro de su archivo, con la licencia de Microsoft.

**El launcher**, nuevo en la 3.0.0:

- **[Polka](https://github.com/polka-port/polka)**, de tomk134 y GASBOGAMES (GPL-3.0-or-later) — Cómo un launcher le pasa un arranque a este motor y cuenta por dónde va, que es lo que estudiamos. Sus propios créditos nombran a LarpSandwich Native (MochaMishu) y Clyxly Native (tikD1337).
- **[Larp More Better v0.9.0 «Moonshot»](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — Cómo reconoce el launcher el fabricante, la familia y el driver de una tarjeta, y los dos arreglos de memoria de Suspect Classic.

**Suspect Classic y el launcher**:

- **[larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — El motor en el que se basa el nuestro, con arreglos suyos posteriores. Se basa en larp-frontier, de CuddlyBlanket.
- **VODKA**, de skuzadev y sus colaboradores (GPL-3.0-or-later) — Arreglos de cierres, memoria y carga, los colores del pelo, los datos del agua para Ray Reconstruction y parte de DLSS 5.
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)**, de los colaboradores de Kelvaroq (GPL-3.0-or-later) — La espera de memoria de DLSS 5 en RTX 50 y, con VODKA, sus estilos; parte de los datos de agua y barniz para Ray Reconstruction; parte de la iluminación global ultra; ajustes gráficos ocultos del juego; la idea del preset Calidad máxima; y la protección contra uno de los cierres.
- **[Fidelity 1.7.2](https://git.gtahub.st/808squigg/Fidelity)**, de 808squigg (GPL-3.0-or-later) — Los datos de suelo mojado y barniz para Ray Reconstruction, la luz indirecta y correcciones de la imagen del juego, algunas de PengVIn.
- **LarpCity, el larp de Amelo32, Darner, Jaxe (de MrEikka), Tequila (de recompdev) y larp-huang** (GPL-3.0) — El movimiento de las sombras en la generación de fotogramas y otros arreglos.
- **[ps5-mvfg](https://github.com/Swordpdf/ps5-fgng)**, de Swordpdf (GPL-3.0-or-later) — MVFG, la generación de fotogramas para cualquier tarjeta, traída al PC por Yve (Omnicrash).
- **RenoDX y openNR, de clshortfuse, y VI-Ultrawide, de outcome** (MIT) — El método de HDR, la compilación de DLSS 5 para RTX 20, 30 y 40 (la prepara el launcher en tu PC) y las imágenes de carga en pantallas anchas.
- **[klizas](https://github.com/klizas)** — El launcher de Linux, sus arreglos con Proton y sus comprobaciones en GitHub, en [propuestas a este proyecto](https://github.com/DKSus17/Suspect/pulls?q=is%3Apr+author%3Aklizas+is%3Amerged).
- **rohKane** — Los shaders de Suspect Native en la carpeta que elijas, y el MFG Unlocker en un PC con dos tarjetas gráficas. **sikrohytv125** — Restablecer todo, poder deshacerlo y sus copias, y la detección automática según la forma del monitor.

GPL-3.0-or-later · Suspect Native es una versión modificada de Darner Native v2026.12.28.01, de TrustNo1 y sus colaboradores · Suspect Classic se basa en larp-more-better v0.8.1, con arreglos posteriores suyos y de VODKA. [Créditos y licencias](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-v3.3.1-licenses.zip) · [Código fuente](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-v3.3.1-source.zip) · [Código fuente de Suspect Native](https://github.com/DKSus17/Suspect/releases/download/v3.3.1/Suspect-Native-3.3.1-source.zip)

[Licencia](LICENSE) · [Avisos de Suspect Classic](engine/NOTICE.md) · [Avisos del launcher y de Suspect Native](launcher/NOTICE.md)

**Créditos de la serie 1.x**

VIctory Suspect se basa en VIctory Bogdy. El menú adapta Bogdy Menu de ByBogdy, basado en Kerosene de ACDevkit, y usa ViceHook de Ethan Aldrich. La modificación opcional FSR 4 INT8 es de fsr4xyz. [Licencia](LICENSE) · [Avisos del motor](legacy/1.x/engine/NOTICE.md) · [Avisos del launcher](legacy/1.x/launcher/NOTICE.md) · [Colaboraciones](README.md#contribute)

Suspect es un proyecto independiente. No está afiliado a los desarrolladores o editores del juego ni a Microsoft, NVIDIA, AMD ni Intel.
