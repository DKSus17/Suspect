<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

<p align="center"><strong>VIctory Suspect v2.4.0 · NVIDIA Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Juego 1.0.2.1 &nbsp; · &nbsp; Gráfica NVIDIA</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect?label=release&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release"></a>
  <a href="https://github.com/DKSus17/Suspect/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect/total?label=asset%20downloads&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Total release asset downloads"></a>
  <a href="https://github.com/DKSus17/Suspect"><img src="https://img.shields.io/github/stars/DKSus17/Suspect?label=stars&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="GitHub stars"></a>
  <a href="https://github.com/DKSus17/Suspect/releases/latest"><img src="https://img.shields.io/github/release-date/DKSus17/Suspect?label=released&amp;labelColor=161D25&amp;color=B6FA38&amp;style=flat" alt="Latest release date"></a>
</p>

<p align="center"><a href="README.md">English</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect/">Web oficial</a> &nbsp; · &nbsp; <a href="#instalación-y-actualización">Instalación</a> &nbsp; · &nbsp; <a href="#novedades-de-la-240">Novedades</a> &nbsp; · &nbsp; <a href="#importar-una-partida-de-vodka">Importar de VODKA</a> &nbsp; · &nbsp; <a href="docs/GUIA.md#preguntas-frecuentes">Preguntas frecuentes</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Galería</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md">Pruebas</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Launcher.exe">Launcher para Windows</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Engine-2.4.0.zip">Motor v2.4.0 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v2.4.0">Notas de la versión</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-v2.4.0-source.zip">Código fuente completo (ZIP)</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v2.4.0/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

VIctory Suspect es un motor y un launcher para Windows que ejecutan tu propia copia del juego, optimizados para tarjetas NVIDIA. Es gratis y de código abierto. No se incluye ningún archivo del juego.

| | Qué necesitas |
| --- | --- |
| **PC** | Windows 10 u 11 de 64 bits y un procesador con AVX2 (x86-64-v3) |
| **Tarjeta gráfica** | NVIDIA GTX 16, RTX 20 o posterior |
| **Juego** | Tu propia copia, versión 1.0.2.1 |
| **Disco** | Unos 10 GB libres para la caché. La descarga del motor pesa unos 371 MB |

## Instalación y actualización

1. Descarga el [launcher](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Launcher.exe) y ábrelo. No está firmado, así que Windows puede mostrar un aviso. Antes puedes [comprobar el archivo](docs/GUIA.md#descarga).
2. Ve a **Ajustes → Carpeta del juego** y elige la carpeta que contiene `game_scarlett_master.exe`.
3. En **Biblioteca → Versiones**, pulsa **Descargar motor**. Comprueba que la 2.4.0 pone **En uso**.
4. Revisa tu perfil en **Gráficos** y pulsa **Jugar**. El primer arranque prepara los shaders y puede tardar **30 minutos o más**.

**¿Vienes de la 1.2.0 o de una posterior?** Actualiza primero el launcher. Tras el reinicio, abre **Biblioteca → Versiones**, instala el motor y comprueba que la **v2.4.0** pone **En uso**. Actualiza los dos. Tus partidas y ajustes se conservan, y también el motor anterior por si quieres volver.

**¿Prefieres instalarlo a mano?** Deja el [ZIP del motor](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Engine-2.4.0.zip) junto al launcher, sin extraerlo, y pulsa **Añadir ZIP local** en **Versiones**.

[Guía de instalación](docs/GUIA.md) · [Si tienes problemas](docs/GUIA.md#si-tienes-problemas) · [Linux (experimental)](launcher/linux/README.md)

### DLSS y DLSS 5

DLSS, Ray Reconstruction, Frame Generation, Reflex y Streamline vienen con el motor, y también el modelo de DLSS 5 de NVIDIA para las RTX 50. No hay que descargar ni importar nada. Son 13 archivos de NVIDIA, contando sus licencias, sin modificar y con la licencia de NVIDIA.

| Tu tarjeta | Escalado | Generación de fotogramas | DLSS 5 (experimental) |
| --- | --- | --- | --- |
| **RTX 50** | DLSS | NVIDIA | Incluido. No tenemos ninguna RTX 50, así que no lo hemos visto funcionar |
| **RTX 40** | DLSS | NVIDIA | Necesita la compilación openNR, que no viene incluida |
| **RTX 20 y 30** | DLSS | El propio del motor (MVFG) | Necesita la compilación openNR, que no viene incluida |
| **GTX 16** | FSR | Sin modo documentado | No disponible |

DLSS 5 está apagado hasta que lo enciendes en **F10 → NVIDIA y escalado**. La compilación openNR no es de NVIDIA. Si ya la tienes en el PC, el launcher la encuentra solo y la coloca, y también puedes soltarla en la ventana. [Más sobre cada tarjeta](docs/GUIA.md#gráficos)

## Novedades de la 2.4.0

- **Beer RR en tarjetas de 8 y 10 GB** — Ahí se quedaba apagado. Ahora funciona, con hasta 384 MB para las texturas que necesita.
- **Beer RR en tarjetas de 12 y 16 GB** — Ya no se para cuando falta memoria.
- **Ajustes por tarjeta** — PS5 Pro y PC de gama alta traen Beer RR encendido, así que puede que lo veas sin haberlo tocado. Puedes apagarlo en **F10 → NVIDIA y escalado**.
- **Generación de fotogramas en Automático** — Donde la de NVIDIA no puede funcionar (RTX 20 y 30, o con la programación de GPU apagada), los fotogramas los crea ahora el generador propio del motor (MVFG) en vez de AMD FSR, de 2x a 6x. Si tenías guardado 3x o más, ahora se aplica, salvo con VSync a 60 Hz o menos. Con MVFG, las imágenes generadas siguen arrastrándose junto al coche al conducir rápido. Para volver a lo de antes, elige AMD FSR como generador de fotogramas (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Procesadores de 6 núcleos y 12 hilos** — La imagen se graba ahora con seis hilos en vez de cinco. En un Ryzen 5 5600X con una RTX 3070 de 8 GB, nuestra ruta de prueba dio 27,5 FPS con este motor y 25,5 con el de la 2.3.0, una pasada de cada uno, con Beer RR funcionando en este. Los procesadores con menos de 12 hilos y los de núcleos P y E siguen como estaban. `SUSPECT_SUBRENDER_WORKERS=5` lo deja como antes.
- **Cierres, imagen y mandos** — Arreglos para el arranque que acababa en "Game Init", las escenas muy llenas, las pausas largas y las misiones, para los cristales bajo el agua y los cuadros oscuros al sol, y para la vibración de los mandos de PlayStation y las palancas gastadas. [Todos, y lo que está sin confirmar](docs/v2.4.0/release/notas.md).

Lleva también todo lo de la [2.3.0](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0):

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

Conservas tus shaders, tus partidas y tus ajustes. [Todo lo nuevo](docs/v2.4.0/release/notas.md)

### Fallos conocidos

- Los cuadros rosas y el parpadeo de noche pueden seguir ahí.
- Con la generación de fotogramas, las sombras pueden salir dobles y los iconos pueden saltar. Si te molesta, apágala en F10.
- Calidad máxima solo la podemos probar con 8 GB. Si tu tarjeta tiene más, dinos cómo te va.
- No sabemos si todos los minijuegos se pueden terminar con teclado y ratón.
- Beer RR ya puede funcionar en tarjetas de 8 y 10 GB. Si los reflejos se ven mal o el juego da tirones, apágalo en F10.
- Nadie ha probado todavía la 2.4.0 en Linux.

[Todo lo que está sin confirmar](docs/v2.4.0/release/notas.md#sin-confirmar) · [Cuéntanos qué ves](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml)

## Qué puedes hacer

| [![Página Gráficos del launcher 2.2.1: modo de imagen, texturas, trazado de rayos y distancia de visión](docs/media/v2.2.1/graphics-es.webp)](docs/media/v2.2.1/graphics-es.webp) | [![Página Ajustes NVIDIA del launcher 2.2.1: DLSS, Ray Reconstruction, Reflex y generación de fotogramas](docs/media/v2.2.1/nvidia-es.webp)](docs/media/v2.2.1/nvidia-es.webp) |
| :---: | :---: |
| **Gráficos** | **Gráficos → Ajustes NVIDIA** |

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
- Teclas propias, conducción con teclado, y mando y teclado a la vez.
- Menú de mods VISE 0.9.5 con el estilo de Suspect, en Insert. El antiguo de F2 ya no está.
- **Kerosene 0.14.0** — Descarga opcional en **Mods** para el modo historia. Falta probarlo en partida.
- **Sonido 5.1 y 7.1** — Está apagado hasta que elijas **Salida de sonido → Envolvente (5.1 / 7.1)**. Un jugador nos ha dicho que el 5.1 funciona.

**Launcher**

- 13 idiomas. Los nombres de las opciones del motor están en inglés y español.
- El launcher guarda una copia de las partidas nuevas o cambiadas al terminar cada sesión. Recupera una anterior en **Biblioteca → Partidas**.
- Actualizaciones del launcher y del motor desde GitHub. Puedes tener varios motores y cambiar de uno a otro.
- Espacio en disco, informes de sesión, benchmarks y tu propia música.

## Durante la partida

| Tecla | Función |
| :---: | --- |
| <kbd>Insert</kbd> | Abre VISE 0.9.5 en el modo historia. Haz una copia de tu partida antes de probar mods. |
| <kbd>F9</kbd> | Alterna entre el monitor compacto, avanzado, de desarrollador y oculto. |
| <kbd>F10</kbd> | Abre los ajustes y **Optimizar mi PC**. Revisa las teclas personalizadas. |
| <kbd>Fin</kbd> | Apaga el teclado y el ratón durante la partida, para jugar con mando. Púlsala otra vez para recuperarlos. |

## Importar una partida de VODKA

1. Cierra el juego. En VODKA, consulta **Settings → Launcher → Folders** para ver dónde se guardan las partidas. En Windows, prueba a pegar `%APPDATA%\app.skuza.vodka\data\7952987A\saves` en el Explorador de archivos. Si usas una carpeta de datos personalizada o portátil, busca `7952987A\saves` dentro de ella. En instalaciones antiguas, prueba con `%LOCALAPPDATA%\larp\data\7952987A\saves`.
2. Copia la carpeta `saves` completa a un lugar seguro. En VIctory Suspect, abre **Biblioteca → Partidas**. Si ya tienes progreso aquí, pulsa **Hacer una copia** y ponle el nombre `Antes de VODKA`.
3. Pulsa **Importar carpeta** y selecciona la copia de `saves`. Si la has comprimido en un ZIP, pulsa **Importar ZIP**. La importación añade una copia a la biblioteca y deja intactas las partidas en uso.
4. En **Copias**, comprueba el número de partidas de la nueva entrada `Imported: …`. Pulsa **Usar** y confirma. **Esto sustituye las partidas en uso sin mezclar las ranuras.** Inicia el juego y comprueba tu progreso en el menú de carga.

**¿No encuentra partidas?** Busca en la copia carpetas con nombres como `SARC0001~abcdef`. Selecciona la carpeta que las contiene o la carpeta `saves` completa. Conserva los nombres originales. Si tienes varios perfiles, elige solo la carpeta que contiene las partidas del perfil que quieres importar.

**Para volver atrás**, cierra el juego y pulsa **Usar** junto a `Antes de VODKA` en **Copias**.

## Rendimiento

Son medidas anteriores. No las hemos repetido con la 2.4.0, y los resultados varían de un PC a otro.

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
| **v2.4.0** | [Beer RR en tarjetas con menos memoria](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) | [Ver v2.4.0](https://github.com/DKSus17/Suspect/tree/v2.4.0) |
| **v2.3.0** | [Generación de fotogramas, luces rotas y ajustes de otros launchers](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0) | [Ver v2.3.0](https://github.com/DKSus17/Suspect/tree/v2.3.0) |
| **v2.2.1** | [Calidad máxima, reflejos y arreglos al guardar](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) | [Ver v2.2.1](https://github.com/DKSus17/Suspect/tree/v2.2.1) |
| **v2.1.0** | [Ajuste automático, códigos de ajustes y copias de partidas](https://github.com/DKSus17/Suspect/releases/tag/v2.1.0) | [Ver v2.1.0](https://github.com/DKSus17/Suspect/tree/v2.1.0) |
| **v2.0.1** | [Streamline, HDR y ultrapanorámico](https://github.com/DKSus17/Suspect/releases/tag/v2.0.1) | [Ver v2.0.1](https://github.com/DKSus17/Suspect/tree/v2.0.1) |
| **v2.0.0** | [Motor NVIDIA, Beer RR y VISE](https://github.com/DKSus17/Suspect/releases/tag/v2.0.0) | [Ver v2.0.0](https://github.com/DKSus17/Suspect/tree/v2.0.0) |
| v1.2.0 | [Launcher, FPS reales y opciones de Discord](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0) | [Ver v1.2.0](https://github.com/DKSus17/Suspect/tree/v1.2.0) |

[Todas las versiones](https://github.com/DKSus17/Suspect/releases) · [Guía anterior](https://github.com/DKSus17/Suspect/blob/v1.2.0/LEEME.md) · [Colaboraciones](README.md#contribute) · [Informar de un problema](https://github.com/DKSus17/Suspect/issues/new/choose)

### Comprobaciones del proyecto

<p align="center">
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows CI"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/docs.yml/badge.svg?branch=main" alt="Documentation"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/releases.yml/badge.svg?branch=main" alt="Release integrity"></a>
  <a href="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml"><img src="https://github.com/DKSus17/Suspect/actions/workflows/pages.yml/badge.svg?branch=main" alt="GitHub Pages"></a>
</p>

### Créditos

Esta versión lleva trabajo e ideas de otros proyectos libres. Gracias a todos los que participan en ellos:

- **[larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — El motor en el que se basa el nuestro, con arreglos suyos posteriores. Se basa en larp-frontier, de CuddlyBlanket.
- **VODKA**, de skuzadev y sus colaboradores (GPL-3.0-or-later) — Arreglos de cierres, memoria y carga, los colores del pelo, los datos del agua para Ray Reconstruction y parte de DLSS 5.
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)**, de los colaboradores de Kelvaroq (GPL-3.0-or-later) — La espera de memoria de DLSS 5 en RTX 50 y, con VODKA, sus estilos; parte de los datos de agua y barniz para Ray Reconstruction; parte de la iluminación global ultra; ajustes gráficos ocultos del juego; la idea del preset Calidad máxima; y la protección contra uno de los cierres.
- **[Fidelity 1.7.2](https://git.gtahub.st/808squigg/Fidelity)**, de 808squigg (GPL-3.0-or-later) — Los datos de suelo mojado y barniz para Ray Reconstruction, la luz indirecta y correcciones de la imagen del juego, algunas de PengVIn.
- **LarpCity, el larp de Amelo32, Darner, Jaxe, Tequila y larp-huang** (GPL-3.0) — El movimiento de las sombras en la generación de fotogramas y otros arreglos.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, de letilav0 (MIT) — El menú de mods, con nuestro nombre y colores.
- **RenoDX y openNR, de clshortfuse, y VI-Ultrawide, de outcome** (MIT) — El método de HDR, la compilación de DLSS 5 para RTX 20, 30 y 40 (no viene incluida) y las imágenes de carga en pantallas anchas.
- **[klizas](https://github.com/klizas)** — El launcher de Linux, sus arreglos con Proton y sus comprobaciones en GitHub, en [propuestas a este proyecto](https://github.com/DKSus17/Suspect/pulls?q=is%3Apr+author%3Aklizas+is%3Amerged).

GPL-3.0-or-later · Motor basado en larp-more-better v0.8.1, con arreglos posteriores suyos y de VODKA · VISE 0.9.5 de letilav0 (MIT). [Créditos y licencias](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-v2.4.0-licenses.zip) · [Código fuente](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-v2.4.0-source.zip)

[Licencia](LICENSE) · [Avisos del motor](engine/NOTICE.md) · [Avisos del launcher](launcher/NOTICE.md)

**Créditos de la serie 1.x**

VIctory Suspect se basa en VIctory Bogdy. El menú adapta Bogdy Menu de ByBogdy, basado en Kerosene de ACDevkit, y usa ViceHook de Ethan Aldrich. La modificación opcional FSR 4 INT8 es de fsr4xyz. [Licencia](LICENSE) · [Avisos del motor](legacy/1.x/engine/NOTICE.md) · [Avisos del launcher](legacy/1.x/launcher/NOTICE.md) · [Colaboraciones](README.md#contribute)

VIctory Suspect es un proyecto independiente. No tiene relación con Rockstar Games, Take-Two, Microsoft, NVIDIA, AMD ni Intel.
