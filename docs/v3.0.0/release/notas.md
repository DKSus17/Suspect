## v3.0.0 · Dos motores: Suspect Native y Suspect Classic

Suspect 3.0.0 es un solo launcher con dos motores: Suspect Classic, el de siempre, y Suspect Native, que es una versión modificada de otro proyecto libre (GPL-3.0-or-later), nombrado en los [créditos](#créditos). El motor se elige en el launcher, sin instalar nada de nuevo. Cada motor tiene sus propios archivos, cachés, ajustes y partidas. Los nombres «VIctory Suspect» y «NVIDIA Edition» desaparecen: el proyecto se llama Suspect, y sus programas y su carpeta de datos tienen nombres nuevos. Mira [Nombres nuevos: qué cambia para ti](#nombres-nuevos-qué-cambia-para-ti).

### Antes de instalar

- **Permiso de administrador, una vez** — Si vienes de la 2.4.0 o de una anterior y tienes una tarjeta NVIDIA, el launcher te pedirá configurar otra vez el perfil del driver para Classic. Si aceptas, Windows pide permiso de administrador. El motivo es el nombre nuevo del archivo del juego. En el panel de NVIDIA, el perfil se llama «Suspect (shader heap)». Si ya tenías «VIctory Suspect (shader heap)», se añade a ese el nombre nuevo del juego.
- **Programas sin firmar** — Ni el launcher ni los motores están firmados: SmartScreen o tu antivirus pueden avisar al descargarlos o al abrirlos. No hemos medido si hay más o menos avisos que antes, ni hemos analizado Native con ningún antivirus. No desactives el tuyo: [comprueba el archivo](https://github.com/DKSus17/Suspect/blob/v3.0.0/docs/GUIA.md#descarga).

### Los dos motores

- **SUSPECT CLASSIC** — El motor de las versiones anteriores a la 3.0.0 (`suspect-classic.exe`, que hasta la 2.4.0 se llamaba `victory-suspect.exe`, con sus ajustes en `suspect.toml`). Funciona como antes, y sigue siendo solo para tarjetas NVIDIA: GTX 16, RTX 20 o posterior. Siempre está ahí como opción segura.
- **SUSPECT NATIVE** — Una versión modificada de otro proyecto libre (GPL-3.0-or-later, [créditos](#créditos)), compilada por nosotros a partir de su código, con el nombre, el icono, el aspecto y los textos de Suspect. Su versión es la 3.0.0, y es un solo archivo, `Suspect-Native-3.0.0.exe`. El launcher lo descarga y lo instala solo, y lo actualiza aparte del launcher y de Classic.

### Suspect Native

- **Tarjetas** — Tarjetas NVIDIA, AMD e Intel que ofrezcan todo esto: Direct3D 12 con nivel de características 12_0, Shader Model 6.6, resource binding de nivel 3, tiled resources de nivel 2, mesh shaders y enhanced barriers. Las enhanced barriers necesitan un driver reciente. El launcher se lo pregunta a la propia tarjeta y, cuando no puede con Native, dice por qué.
- **Resizable BAR** — No es obligatorio. Sin él solo sale un aviso.
- **Trazado de rayos** — Es opcional y necesita DXR 1.1.
- **Tarjetas NVIDIA RTX** — DLSS Super Resolution, DLAA, Ray Reconstruction y Reflex. Generación de fotogramas de DLSS en RTX 40 y 50.
- **Sin depender de la marca** — Escalado con FSR y generación de fotogramas de FSR (experimental).
- **XeSS** — No está en Native.
- **Primer arranque** — Native crea los programas del juego en tu PC, a partir de tus propios archivos del juego. Esa preparación es larga y puede seguir en el segundo arranque. En la única serie que hemos medido (Ryzen 5 5600X, RTX 3070, con el proyecto del que sale Native, sin nuestros cambios), el primer arranque tardó unos 12,5 minutos y el segundo unos 13 más, después de que parásemos la compilación en segundo plano. Sin nada pendiente, los siguientes tardaron de 7 a 9 segundos. En tu PC puede tardar más o menos. En la primera sesión puede haber tirones, porque parte de los pipelines se compila mientras juegas. Cuando cierras el juego, Native compila los pipelines que faltan. El launcher lo dice mientras dura, y puedes jugar mientras tanto. Al arrancar Classic, ese trabajo se detiene antes, para que los dos no compartan la tarjeta. Lo que ya está hecho se conserva.
- **Archivos de NVIDIA y de AMD** — DLSS, Streamline y FidelityFX no forman parte de Native. Con una tarjeta NVIDIA y una versión de Classic instalada, el launcher le da a Native los archivos de esa versión: DLSS, Ray Reconstruction, generación de fotogramas, Streamline y, desde Classic 3.0.0, el archivo de DLSS 5 de tu tarjeta. Native los conserva si borras Classic. Sin Classic, y para los de AMD, la página **Gráficos** tiene **Archivos de DLSS y FSR** mientras Native está en uso: Native los descarga entonces del GitHub de NVIDIA y de AMD (`suspect-native.exe get-dlss` y `get-fsr`) y los comprueba.
- **Sus opciones** — Native tiene su propio menú dentro del juego, en **F1**. Las páginas del launcher con opciones, controles y benchmarks son de Classic, y lo dicen mientras Native está en uso. La página **Mods** es de los dos.

### El launcher

- **Selector de motor** — La primera página tiene **SUSPECT NATIVE** y **SUSPECT CLASSIC**, y **Biblioteca → Versiones** también. El launcher recuerda el último motor que usaste.
- **Lo que puede hacer tu tarjeta** — El launcher le pregunta a la tarjeta lo que necesita cada motor, en vez de hacer una sola comprobación para tarjetas NVIDIA. Classic sigue siendo solo para tarjetas NVIDIA. En cada motor, el launcher muestra solo las funciones que tu tarjeta declara.
- **Si Native no puede arrancar** — El launcher dice por qué y ofrece **Cambiar a SUSPECT CLASSIC**.
- **La sesión entera** — El programa que arranca Native termina unos diez segundos después de que empiece el juego. El launcher sigue el proceso del propio juego hasta que lo cierras. **Jugar** no se ofrece mientras el juego está abierto, cada sesión tiene su duración y su resultado reales, y **Cancelar** solo termina la preparación, nunca el juego.
- **Sus propias actualizaciones** — **Biblioteca → Versiones** muestra los dos motores. Native se instala y se actualiza ahí por separado: Classic y tus partidas se quedan como están.
- **La carpeta de datos, donde quieras** — En una instalación nueva, mientras la carpeta de datos no tiene nada, la primera página tiene **Cambiar…** para guardar los motores, las cachés de shaders y las partidas en otra carpeta. La elección queda anotada en `%LOCALAPPDATA%\Suspect\home.txt`. El launcher no mueve nada que ya exista. Si esa carpeta no está, lo dice y no crea nada en otro sitio: borra `home.txt` para volver a la de siempre.
- **DLSS 5 en RTX 20, 30 y 40** — Para Classic 3.0.0, el launcher prepara en tu PC la compilación openNR del archivo de DLSS 5, con archivos que vienen con el motor, y la elige si no habías elegido ya. La compilación está hecha con [openNR](https://github.com/clshortfuse/openNR) (MIT), que es ajeno a este proyecto. Necesita el driver de NVIDIA 610.88 o posterior. DLSS 5 sigue apagado hasta que lo enciendes, y ahora está también en **Gráficos**.
- **Ray Reconstruction** — Viene encendido en las instalaciones nuevas con una tarjeta RTX: en Classic, y en Native si los archivos de Classic ya estaban antes de su primer arranque. Los ajustes que ya tenías no cambian.
- **Teclas de PC** — En las instalaciones nuevas de Classic, Espacio salta, Shift corre, Ctrl agacha, R recarga, y W y S aceleran y frenan. Están hechas para los controles del propio juego en **Predeterminado**. Si ya jugabas, tus teclas no cambian: el launcher te las ofrece una vez, y **Ajustes → Controles** puede deshacerlo. **Restaurar teclas** vuelve ahora a ellas.
- **Teclado o mando** — La primera página tiene **Automático / Teclado y ratón / Mando**. En Classic, **Teclado y ratón** hace que el juego muestre siempre teclas, pero no apaga el mando; **Mando** apaga el teclado y el ratón durante la partida. En Native, **Teclado y ratón** arranca sin mandos, **Mando** sin teclado ni ratón, y **Automático** deja lo que elegiste en su menú, en F1.
- **Idiomas** — Los mismos 13.

### Partidas

- **Las partidas de Classic no se tocan nunca.**
- Native empieza sin ninguna. **Biblioteca → Partidas** ofrece copiar las de Classic a Native. La copia solo se ofrece mientras Native no tiene ninguna, así que no se sobrescribe nada.
- Los dos motores guardan las partidas con la misma estructura, así que el formato es el mismo por estructura. No hemos probado todos los casos: mira [Sin confirmar](#sin-confirmar).

### Mods

- **El launcher ya no lleva mods.** El menú de **Insert** (SUSPECT Menu, que es VISE), Spotify Radio, VI Emotes y Kerosene salen de él: ni los lleva dentro, ni los descarga, ni los enlaza. Daban problemas con los antivirus. No hemos medido si ahora hay menos avisos.
- **Tus mods, en una sola carpeta** — `%LOCALAPPDATA%\Suspect\mods`, o `mods` en la carpeta de datos que elegiste, para los dos motores. Las actualizaciones no la tocan: ya no hay que mover los mods ni reinstalarlos con cada versión.
- **Añadir uno** — Suelta en el launcher su ZIP, su carpeta o su archivo `.asi` o `.dll`, o pulsa **Añadir mod…** en **Mods**. Antes de reemplazar algo, te lo enseña.
- **Saber si cargó** — Después de jugar, la fila de cada mod dice si cargó en la última partida y, si no, por qué.
- **Apagar y quitar** — Cada mod tiene su interruptor. **Quitar** no borra nada: los archivos van a la carpeta `backups`. **Jugar una vez sin mods** sirve para saber si un problema lo causa un mod. Con Native, una `winmm.dll` puesta junto a sus programas puede cargarse también en ese arranque: **Mods** te dice si hay una.
- **Mods en la carpeta de una versión** — Los que estén en `versions\v2.4.0\mods`, por ejemplo, solo los usa esa versión. **Mods** ofrece **Traerlos** a la carpeta común.
- **Con cuidado** — Los mods son programas hechos por otras personas. Usa solo los de confianza, en el modo historia y con una copia de tus partidas. No desactives el antivirus ni crees una exclusión para un mod.

**Si usabas los mods del launcher 2.x:** siguen en el motor 2.x que los tiene, y no vienen con el motor 3.0.0. Ahí, **Insert** no abre nada. Para usarlos, vuelve a ese motor en **Biblioteca → Versiones**. Con él elegido, **Mods** tiene un botón para apagar ese menú. **Quita Spotify Radio con su propio instalador, con el juego cerrado, antes de eliminar el motor que la tiene**: cambió archivos en la copia del juego que elegiste. Mientras siga instalada, el launcher 3.0.0 conserva el nombre `VIctorySuspect` de la carpeta de datos, te avisa y puedes jugar. La carpeta cambia de nombre en el primer arranque después de quitarla. Al eliminar un motor, los mods de su carpeta van a `backups`. [Los pasos](https://github.com/DKSus17/Suspect/blob/v3.0.0/docs/GUIA.md#si-tenías-los-mods-del-launcher-2x)

### Suspect Classic

El motor Classic de esta versión es el 3.0.0. Es el motor de la [2.4.0](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) con un número de versión nuevo, el nombre **Classic** donde ponía «NVIDIA Edition» (el título de la ventana, la cabecera de F10 y la descripción de su archivo), un nombre nuevo para ese archivo (`suspect-classic.exe` en vez de `victory-suspect.exe`) y dos arreglos pequeños de memoria, adaptados de Larp More Better v0.9.0 «Moonshot»:

- **Una textura a la que se le negó crecer** — Cuando una textura que se carga por partes no podía recibir más detalle, su siguiente petición dejaba fuera los niveles de la que se había negado. Ahora pide todos los niveles hasta el que está mostrando.
- **Memoria de reserva en tarjetas con poco margen** — En tarjetas con un presupuesto de memoria de menos de 10 GB, el motor devuelve ahora también su último bloque de reserva vacío para búferes cuando la memoria de la tarjeta está casi llena, tras la misma espera que antes. Ya no se le pide a Windows que rellene con ceros los bloques de búferes al crearlos.

No se ha medido nada con ellos: no prometemos ningún cambio en los FPS.

Si vienes de la 2.3.0, tienes también lo que traía la 2.4.0:

- **Beer RR en tarjetas de 8 y 10 GB** — Ahí se quedaba apagado. Ahora las texturas que necesita tienen su propia memoria, hasta 384 MB.
- **Beer RR en tarjetas de 12 y 16 GB** — Ya no se para cuando falta memoria.
- **Puede que veas Beer RR sin haberlo encendido** — Los ajustes **PS5 Pro** y **PC de gama alta** lo traen encendido, y **Calidad máxima** también en tarjetas de 10 GB. Apágalo en **F10 → NVIDIA y escalado** y reinicia. En las de 6 GB sigue apagado de serie.
- **Generación de fotogramas en Automático** — Donde la de NVIDIA no puede funcionar (RTX 20 y 30, o con la programación de GPU apagada), los fotogramas los crea ahora el generador propio del motor (MVFG) en vez de AMD FSR, de 2x a 6x. Si tenías guardado 3x o más, ahora se aplica, salvo con VSync a 60 Hz o menos. Con MVFG, las imágenes generadas siguen arrastrándose junto al coche al conducir rápido. Para volver a lo de antes, elige AMD FSR como generador de fotogramas (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Cierres, imagen y mandos** — Arreglos para el arranque que acababa en "Game Init", las escenas muy llenas, las pausas largas y las misiones, para los cristales bajo el agua y los cuadros oscuros al sol, y para la vibración de los mandos de PlayStation y las palancas gastadas.

[Las notas de la 2.4.0](https://github.com/DKSus17/Suspect/blob/v2.4.0/docs/v2.4.0/release/notas.md) cuentan más de cada cosa, y tienen lo que se midió con ese motor. Con la 3.0.0 no se ha vuelto a medir nada.

### Al actualizar desde la 2.3.0 o la 2.4.0

- **El launcher se actualiza solo, como antes.** Lee la misma lista firmada (`stable.json`). Suspect Native y el motor Classic 3.0.0 son entradas nuevas de esa lista, que los launchers 2.x no leen: un launcher 2.x solo ve que hay un launcher 3.0.0.
- **Todo lo de Classic se queda como está**: sus versiones, ajustes, partidas, tus propios mods, cachés e historial de sesiones. La carpeta de datos se llama ahora `%LOCALAPPDATA%\Suspect`: el launcher la renombra él solo, sin copiar nada.
- **El menú de Insert, Spotify Radio, VI Emotes y Kerosene no vienen con el motor 3.0.0.** Siguen en tu motor 2.x: mira [Mods](#mods).
- Native va en una carpeta propia dentro de ella (`native`).
- Actualiza primero el launcher. Después instala el motor Classic 3.0.0, Suspect Native o los dos, en **Biblioteca → Versiones**.
- **A mano**: cierra el juego y el launcher y sustituye `VIctory-Suspect-Launcher.exe` por el archivo de ese mismo nombre de esta versión. `Suspect-Launcher.exe` es el mismo programa, para instalaciones nuevas.

### Nombres nuevos: qué cambia para ti

Desde la 3.0.0 el proyecto se llama Suspect. Cambian de nombre la carpeta de datos, los programas y los archivos de la versión:

| Qué | Hasta la 2.4.0 | Desde la 3.0.0 |
| --- | --- | --- |
| Carpeta de datos | `%LOCALAPPDATA%\VIctorySuspect` | `%LOCALAPPDATA%\Suspect`, o la que elijas en una instalación nueva |
| Variable para usar otra carpeta | `VICTORY_SUSPECT_HOME` | `SUSPECT_HOME`. La antigua sigue valiendo. Si están las dos, gana `SUSPECT_HOME` |
| Launcher | `VIctory-Suspect-Launcher.exe` | `Suspect-Launcher.exe`. Esta versión trae también el mismo archivo con el nombre antiguo |
| Suspect Classic | `victory-suspect.exe` | `suspect-classic.exe` |
| Suspect Native | No existía | `suspect-native.exe` |
| ZIP del motor Classic | `VIctory-Suspect-Engine-2.4.0.zip` | `Suspect-Classic-3.0.0.zip` |
| Suspect Native, y su código fuente | No existían | `Suspect-Native-3.0.0.exe`, `Suspect-Native-3.0.0-source.zip` |
| Código fuente y licencias | `VIctory-Suspect-v2.4.0-source.zip`, `VIctory-Suspect-v2.4.0-licenses.zip` | `Suspect-v3.0.0-source.zip`, `Suspect-v3.0.0-licenses.zip` |

**El launcher no borra ni copia nada: solo cambia el nombre.** Aún no se ha probado desde un launcher 2.x publicado; haz antes una copia de tus partidas. La primera vez que abras el launcher después de actualizar, tu carpeta de datos pasa a llamarse `%LOCALAPPDATA%\Suspect` de una vez, sin copiar nada, con tus partidas, ajustes, versiones, cachés y mods dentro.

**El juego cambia de nombre** (`suspect-classic.exe`, `suspect-native.exe`), así que lo que estuviera atado al nombre o a la carpeta de antes hay que repetirlo una vez. Con tarjeta NVIDIA, acepta «Configurar el perfil» cuando el launcher lo pida (Windows pedirá permiso de administrador): sin él el juego puede cerrarse solo. Por tu cuenta, las exclusiones del antivirus y lo que tengas en RTSS, Afterburner, ReShade, OBS o en los ajustes por programa de NVIDIA y de Windows.

**No abras después un launcher 2.x:** vería una carpeta vacía. Si tienes uno, actualízalo desde dentro o sustituye `VIctory-Suspect-Launcher.exe` por el nuevo.

| Tema | Qué pasa | Qué hacer |
| --- | --- | --- |
| Perfil NVIDIA de Classic | El driver reconoce el juego por el nombre de su archivo, y el perfil que tenías solo tiene los nombres antiguos. Hasta que lo repitas, el juego tiene 512 MiB de montón de shaders | Acepta el aviso del launcher. Es un solo permiso de administrador, y el perfil lleva los nombres nuevos y los antiguos. Se llama «Suspect (shader heap)», o «VIctory Suspect (shader heap)» si ya tenías ese |
| Archivo del launcher tras actualizarse solo | Conserva el nombre `VIctory-Suspect-Launcher.exe`. Steam, los anclajes y los accesos directos siguen valiendo | Nada. Si quieres, «Cambiar el nombre» en **Ajustes → Carpetas**, y entonces rehacer Steam y los anclajes |
| Antivirus: exclusiones por carpeta | La de `VIctorySuspect` deja de cubrir las cachés | Si tenías una, repítela con la ruta nueva. Si no, no hace falta crear ninguna |
| Ajustes por programa (Panel de control o aplicación de NVIDIA, RTSS, Afterburner, Special K, ReShade, OBS, Discord añadido a mano, compatibilidad de Windows) | Están atados al archivo o a la ruta de antes | Rehazlos |
| Tarjeta gráfica elegida en Windows para el juego | Se hereda para los motores que ya tenías instalados | Nada |
| Caché de shaders del driver | Puede rehacerse una vez en el primer arranque. Las cachés propias del motor están dentro de la carpeta y se conservan | Nada. No está medido |
| Motores 2.x ya instalados | Siguen funcionando con su nombre. Ya no miran `VIctorySuspect\mods` como carpeta extra de mods, ni buscan allí sus marcadores de TrueKeys | No esperamos que haga falta nada. No está probado |
| Primera sesión después de que el launcher se actualice solo | Todavía usa `VIctorySuspect`. El cambio ocurre la siguiente vez que lo abres | Nada |
| Volver a un launcher 2.x | Vería una carpeta vacía | Cierra el juego y el launcher 3.x, y renombra la carpeta de vuelta o define `VICTORY_SUSPECT_HOME`. Los pasos están debajo |
| `Documentos\VIctory Suspect Backups` y `%LOCALAPPDATA%\com.suspect.victory.launcher` | No cambian | Nada |
| Carpeta movida a otro disco con una unión o un enlace | No se renombra sola | Los pasos a mano están en [Si tienes problemas](https://github.com/DKSus17/Suspect/blob/v3.0.0/docs/GUIA.md#la-carpeta-de-datos-tras-actualizar-a-la-300) |

**Para volver a un launcher 2.x**, cierra el juego y el launcher 3.x. Después, o renombra `%LOCALAPPDATA%\Suspect` a `VIctorySuspect`, o define `VICTORY_SUSPECT_HOME=%LOCALAPPDATA%\Suspect` (la variable de entorno, con la ruta completa de la carpeta). Un launcher 2.x no instala motores 3.0. No abras un launcher 2.x mientras el juego o el launcher 3.x estén abiertos: no sabe que hay un juego 3.0 en marcha.

### Probado

Tenemos un solo PC: Windows 11, un Ryzen 5 5600X y una RTX 3070 de 8 GB. Estas pruebas son del 26 de diciembre de 2026, con compilaciones anteriores a las que se publican. La de Native era todavía el proyecto del que sale, sin nuestros cambios.

| Qué | Resultado |
| --- | --- |
| Suspect Classic 3.0.0: arrancar, jugar y guardar | Arrancado desde la ventana del launcher y cerrado, con código de salida 0 y la sesión anotada como limpia. Las partidas quedaron idénticas byte a byte. Nadie ha seguido jugando ni ha guardado una partida con él todavía. |
| Suspect Native: descarga, primera preparación y arranque | Instalado desde el archivo del PC, no descargado: aún no hay nada publicado. La primera preparación y el arranque funcionaron. |
| Suspect Native: jugar, cerrar y los pipelines que se hacen después | Arrancado y cerrado varias veces, siempre con código de salida 0. La compilación de después de cerrar el juego empezó tras la primera sesión y la paramos: nadie la ha visto terminar. Nadie ha seguido jugando con él todavía. |
| Cambiar de motor, y **Cambiar a SUSPECT CLASSIC** tras un arranque fallido | Classic, Native, Classic y Native otra vez en la ventana: todos arrancaron, y el otro motor no se podía elegir con el juego abierto. El arranque fallido se forzó en una carpeta de pruebas, con un arrancador que termina al instante: salieron el mensaje y el botón, y el botón cambió a Classic. |
| Copia de las partidas de Classic a Native, y cargar una | Copiadas en una carpeta de pruebas con partidas reales: 14 archivos, todos iguales a los de Classic, que quedaron como estaban. Cargar una en Native: aún sin probar. |
| Actualizar desde la 2.3.0: launcher, ajustes de Classic, partidas y shaders | Ensayado con los launchers 2.3.0 y 2.4.0 y una lista de pruebas: ambos toman el launcher 3.0.0 y le dejan a él el motor 3.0.0. En este PC, el launcher 3.0.0 sobre una instalación con el motor 2.2.1 conservó los ajustes y las partidas, y Classic 3.0.0, probado con una copia de sus shaders, rehízo 2 shaders y 2 pipelines, de 19.318 y 88.659. Sin probar sobre la versión publicada: aún no hay ninguna. |

### Sin confirmar

- **Suspect Native en RTX 40 y 50**: no tenemos ninguna, así que nadie ha visto ahí la generación de fotogramas de DLSS.
- **Partidas copiadas desde Classic**: la estructura es la misma, pero eso no es una garantía probada. Las de Classic se quedan donde estaban, así que no se pierde nada si Native no carga alguna.
- **Los dos arreglos de memoria de Classic**: pasan sus pruebas automáticas. No se ha medido nada en el juego.
- **DLSS 5 con la compilación openNR**: no lo hemos probado en el juego en esta versión, ni Native con los archivos que le da el launcher.
- **Las teclas de PC y el selector de teclado o mando**: pasan sus pruebas automáticas, pero no los hemos probado jugando, en ninguno de los dos motores.
- **Mods**: con la 3.0.0 no hemos probado todavía ningún mod en el juego, con ninguno de los dos motores. Un mod hecho para un motor puede no funcionar en el otro, y uno que necesita su propio instalador o cargador puede no funcionar desde la carpeta de mods.
- **Los nombres nuevos**: nadie ha actualizado todavía desde un launcher 2.x publicado a esta versión con la carpeta y los archivos renombrados, porque aún no hay nada publicado. Tampoco se ha probado un motor 2.x ya instalado después del cambio de nombre de la carpeta, ni se ha medido si el primer arranque rehace alguna caché.
- Lo que estaba sin confirmar en la [2.4.0](https://github.com/DKSus17/Suspect/blob/v2.4.0/docs/v2.4.0/release/notas.md#sin-confirmar) y en la [2.3.0](https://github.com/DKSus17/Suspect/blob/v2.3.0/docs/v2.3.0/release/notas.md#sin-confirmar) sigue igual.
- **Linux**: nadie ha probado allí la 3.0.0.

### Instalar

Haz una copia en **Biblioteca → Partidas**. Actualiza primero el launcher. En **Biblioteca → Versiones**, instala el motor **v3.0.0** para Suspect Classic y comprueba que pone **En uso**, o pulsa **Instalar** en SUSPECT NATIVE, o las dos cosas. Después elige el motor en la primera página. Conserva tu carpeta de datos: tiene tus partidas, tus ajustes y tus shaders. Para instalar Classic a mano, pon `Suspect-Classic-3.0.0.zip` junto al launcher nuevo, sin descomprimirlo. Para volver atrás, pulsa **Usar** en la versión que tenías. Los pasos están en `LEEME.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Créditos

Esta versión lleva trabajo e ideas de otros proyectos libres. Gracias a toda su gente.

**Suspect Native** es una versión modificada de Darner, con nuestro nombre, icono, aspecto y textos. Todo lo demás es suyo:

- **[Darner](https://git.gtahub.st/TrustNo1/Darner)**, de TrustNo1 y sus colaboradores (GPL-3.0-or-later) — Suspect Native 3.0.0 es una versión modificada de Darner Native v2026.12.25.01 (commit `b71ed859`). Hemos cambiado los nombres y los textos que muestra, el aspecto de sus ventanas y menús, su icono y cómo arranca desde nuestro launcher. No es una versión publicada por Darner: sus autores no la han hecho ni responden de ella. Su `CREDITS.md` nombra a todos los que lo han escrito, y atribuye la mejora de fps de su versión nativa a mitto#8477.
- **Hustler**, de CoinTosser (GPL-3.0-or-later) — El juego como programa de Windows propio, sobre el que está hecha la versión nativa de Darner. Debajo, **larp**, de CNF, y **LarpCity** (GPL-3.0-or-later).
- **VIctory**, de Marvisak y sus colaboradores, y sus derivados (GPL-3.0-or-later), y **VI-Patch**, de ZiZc3.
- **TrueKeys**, de FiveNine (GPL-3.0-only) — Los controles de teclado y ratón. Con él, los Input Prompts de Kenney (CC0), el editor de teclas de ClearW0lf (GPL-3.0-or-later) y letras a partir de DejaVu Sans Bold (licencia Bitstream Vera).
- **Vodka**, de skuza (GPL-3.0-or-later) — Muchas partes, entre ellas Frame Warp, adaptado allí de **vodka-fw, de tomk134** (GPL-3.0-or-later), con lo que enseñó reflex2-framewarp-reshade, de **chasmlol** (MIT).
- **El arreglo de la lluvia de Enlil** (GPL-3.0-or-later), basado en el **Universal Rain Fix de KetcappDev** (MIT).
- **DropItLikeItsHot** (GPL-3.0-or-later) — Mejoras de velocidad del traductor de shaders.
- **SAS CNF LARP LAUNCHER**, de SASKOMANDO (GPL-3.0) — El límite de giro de la cámara.
- **ImpulseTriggersVI**, de okone1995 (GPL-3.0) — Los gatillos con vibración de Xbox.
- **worldsmith by worldsmithh** y los colaboradores de worldsmith (WorldSmithTrainerVI, GPL-3.0-or-later) — El trainer.
- **Menyoo DX12**, de joeplenty (MIT) — El modo en línea y la lista de armas del trainer.
- **Meritline**, de SumoNoir (MIT) — Los logros.
- Las constantes BC2 de BCPack, de los colaboradores de Xbox2Windows (MIT), NVIDIA Image Scaling SDK (MIT), AMD D3D12 Memory Allocator (MIT), libdeflate, de Eric Biggers (MIT), y Opus, de Xiph.Org y otros (BSD).

El `NOTICE.md` de Darner tiene muchos más nombres. Es la lista completa, y acompaña a Suspect Native.

**El launcher y Suspect Classic**:

- **[Polka](https://github.com/polka-port/polka)** (GPL-3.0-or-later) — Cómo un launcher le pasa un arranque a este motor y cuenta por dónde va, que es lo que estudiamos. Sus propios créditos nombran a LarpSandwich Native (MochaMishu) y Clyxly Native (tikD1337).
- **[Larp More Better v0.9.0 «Moonshot»](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — Cómo reconoce el launcher el fabricante, la familia y el driver de una tarjeta, y los dos arreglos de memoria de Classic.
- **[Tequila](https://github.com/recompdev/tequila)**, de recompdev (GPL-3.0-or-later) — El reparto de la iluminación, el arranque que se queda parado, el realce de las texturas, la protección del paracaídas y parte de la generación de fotogramas por encima de 2x.
- **[Coroq 1.5.1](https://git.gtahub.st/InternalEXE/coroq)**, de los colaboradores de Coroq, derivado de Kelvaroq, de los colaboradores de Kelvaroq (GPL-3.0-or-later) — El movimiento para la generación de fotogramas en RTX 40 y 50, las luces con DLSS 5, los datos que llegan tarde, las teclas especiales, la memoria que se vuelve a pedir y tres arreglos del launcher.
- **[Polka](https://github.com/tomk134/polka)**, de tomk134 (GPL-3.0-or-later) — La protección contra el cierre en la pantalla de título y la barra de progreso que va por el trabajo.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — El motor en el que se basa Classic. De sus pull requests: voiceovarian1-max y mattebad (779), brunofgmag (766 y 769), duykamke (822), davemathews12 (791, 792 y 796) y Amelo32, que encontró la causa del fallo del ritmo de fotogramas.
- **VODKA**, de skuzadev y sus colaboradores (GPL-3.0-or-later) — El reparto de la iluminación, con el trabajo de @uttogg y recompdev, y la regla de la espera de Reflex.

El trabajo de las versiones anteriores mantiene sus créditos: Kelvaroq-Resurrectum, Fidelity de 808squigg, PengVIn, larp-frontier de CuddlyBlanket, LarpCity, Darner, Jaxe, larp-huang, RenoDX y openNR de clshortfuse, y VI-Ultrawide de outcome.

GPL-3.0-or-later · Suspect Native es una versión modificada de Darner Native v2026.12.25.01, de TrustNo1 y sus colaboradores, y su código fuente va en esta versión como `Suspect-Native-3.0.0-source.zip` · Todos los créditos están en [el NOTICE.md del motor](https://github.com/DKSus17/Suspect/blob/v3.0.0/engine/NOTICE.md) y en [el del launcher](https://github.com/DKSus17/Suspect/blob/v3.0.0/launcher/NOTICE.md)
