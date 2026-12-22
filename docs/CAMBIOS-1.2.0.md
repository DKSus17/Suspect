# VIctory Suspect v1.2.0 · Cambios frente a la v1.1.0

[English](UPGRADE-1.2.0.md) · [Instalar o actualizar](GUIA.md) · [Pruebas](../TEST_RESULTS.md#v120) · [Comparar las dos versiones en GitHub](https://github.com/DKSus17/Suspect/compare/v1.1.0...v1.2.0)

**Lo que verás al jugar.** Hay cambios en las sombras del sol, las luces lejanas, los reflejos y la salida SDR en equipos con varios monitores. El título muestra los FPS reales. Discord puede mostrar qué haces en la partida. Se conservan el arreglo opcional de la lluvia y los menús habituales.

**Qué hemos comprobado.** Esta guía compara el código, los ajustes de serie y los paquetes de ambas versiones. Distingue los cambios automáticos, las opciones, los casos que dependen del equipo y las funciones que ya existían. De las 28 pruebas específicas, 11 comprueban código gráfico. Falta comparar ambas versiones en la misma escena para cuantificar los FPS o el parpadeo. El 38,8 % corresponde a la descarga del motor desde el launcher de Windows.

1. [Imagen e iluminación](#imagen-e-iluminación)
2. [DLSS, FSR, generación de fotogramas y Reflex](#dlss-fsr-generación-de-fotogramas-y-reflex)
3. [Renderizado y trabajo del procesador](#renderizado-y-trabajo-del-procesador)
4. [Memoria de vídeo, texturas y estabilidad](#memoria-de-vídeo-texturas-y-estabilidad)
5. [Arranque, carga de datos y sonido](#arranque-carga-de-datos-y-sonido)
6. [Controles, panel de rendimiento y Discord](#controles-panel-de-rendimiento-y-discord)
7. [Launcher e instalación en Windows](#launcher-e-instalación-en-windows)
8. [Lluvia y funciones que se conservan](#lluvia-y-funciones-que-se-conservan)
9. [Distribución, compatibilidad y documentación](#distribución-compatibilidad-y-documentación)

## Imagen e iluminación

- **Sombras del sol.** Se corrige un error de muestreo que podía dibujar cuadrados oscuros en suelo iluminado. Otro arreglo que conserva dos valores al guardar los datos de las sombras solares pasa de opcional a activo de serie.
- **Reflejos.** Se desactiva de serie una optimización asociada a estelas en los reflejos. El traductor de shaders también conserva el orden de lectura cuando varios hilos comparten datos.
- **Luces lejanas.** Seis programas de iluminación ahora seleccionan el perfil de luz adecuado en superficies, en la niebla y bajo el agua. Tres cálculos de sombras aprovechan una ruta específica para gráficas que procesan grupos de 32 hilos, incluidas las sombras del pelo y las trazadas por rayos.
- **Efectos submarinos.** Los grupos que dibujan un volumen bajo el agua usan límites comunes para evitar huecos y solapamientos. Se corrige además el espacio que ocupan los niveles pequeños de las texturas 3D.
- **Trazado de rayos.** El motor comprueba que el rayo haya alcanzado un triángulo antes de consultar sus datos. Los programas gráficos de sustitución correspondientes aplican la misma comprobación.
- **Distancia de dibujado.** Al bajarla mucho, el motor protege el detalle de los objetos. Con una base de 1,0 y distancia al 20 %, el detalle de objetos se queda como mínimo en 0,5. La hierba y el descarte de objetos pequeños siguen escalando por separado. Se respetan los ajustes individuales.
- **SDR y HDR.** El motor consulta el monitor elegido o el que contiene la ventana del juego. En equipos con pantallas distintas puede empezar en SDR hasta identificar la correcta. En la prueba con la BenQ SDR se corrigieron los blancos quemados. Queda por comprobar la imagen en HDR.
- **Nitidez en HDR.** Los filtros RCAS y CAS con DLSS ajustan el tratamiento de las zonas luminosas y limitan los picos excesivos. El cambio afecta a la ruta de imagen HDR correspondiente.
- **NIS opcional.** En la interfaz inglesa elige **F10 → Picture → DLSS sharpener → NIS** y sube **Upscaler sharpening** por encima de cero. Funciona después de DLSS o FSR aunque F10 pueda indicar «solo DLSS». RCAS sigue de serie en DLSS y CAS está disponible con DLSS. Al desactivar el filtro se libera su memoria auxiliar.

*Archivos de referencia* · [rounded_point_samples.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/by_hash/rounded_point_samples.rs) · [cube_arrays.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/by_hash/cube_arrays.rs) · [lower.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/lower.rs) · [rayquery.rs](../legacy/1.x/engine/crates/bogdy-shader/src/emit/rayquery.rs) · [hdr.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/hdr.rs) · [sharpen.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/sharpen.rs) · [settings.rs](../legacy/1.x/engine/crates/bogdy-hle/src/settings.rs)

## DLSS, FSR, generación de fotogramas y Reflex

- **DLSS.** Tras reiniciar la reconstrucción de rayos, el motor tiene en cuenta la memoria y el estado actual antes de volver a preparar Super Resolution. Al volver a importar los archivos de NVIDIA, se comprueba su contenido aunque el tamaño coincida y se pueden reparar copias dañadas desde un origen válido.
- **FSR.** Se ordenan las copias de las máscaras de imagen y se recupera el estado de los recursos gráficos tras un fallo. Si NIS no puede prepararse con FSR, sigue disponible la nitidez integrada.
- **INT8 experimental.** FSR oficial sigue de serie. **Gráficos → Proveedor de FSR** ofrece FSR4xyz 4.1.1b INT8, una modificación comunitaria sin firma del autor. Reinicia el juego tras cambiar de proveedor. En una RTX, elige también FSR en F10. Cambiar solo el proveedor conserva DLSS si lo estabas usando. No se probó la compatibilidad ni el rendimiento de INT8 en la RTX 3070 de referencia.
- **Generación de fotogramas.** Las comprobaciones distinguen qué generador está disponible y cuál está funcionando. Se identifican los cambios de generación XeSS que requieren reinicio. El reescalado se elige por separado.
- **NVIDIA Reflex.** Las marcas de tiempo distinguen la entrega de imágenes del juego de la que hace el hilo de generación. Streamline puede evitar una espera adicional cuando se generan fotogramas sin límite. La versión estable mantiene la espera normal del procesador. El ajuste automático según la carga es opcional en la ruta NVAPI compatible.
- **Ritmo y límites.** Tras un retraso, el motor reajusta el reloj para evitar que el intervalo siguiente se acorte al intentar recuperar tiempo. Se corrige cómo se respeta el límite de 120 FPS ya existente cuando el juego pide 60. Las cinemáticas mantienen su ritmo. Los valores manuales no válidos generan un aviso más claro.
- **Ajustes avanzados.** Hay controles internos para la cola de presentación, los búferes de intercambio y el trabajo en segundo plano de Direct3D. Se unifica la ubicación de las marcas de Reflex y se retiran los antiguos parámetros `SUSPECT_REFLEX_MARKERS` y `SUSPECT_REFLEX_FG_OPTIMIZE`.

*Archivos de referencia* · [dlss.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/dlss.rs) · [live.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/dlssfg/live.rs) · [fsr.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/fsr.rs) · [reflex.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/reflex.rs) · [frame.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/frame.rs) · [nvfiles.rs](../legacy/1.x/launcher/src-tauri/src/nvfiles.rs)

## Renderizado y trabajo del procesador

- **Iluminación en paralelo.** En el juego 1.0.2.1 se activan de serie el reparto de la iluminación, la división de otra fase del dibujo y una selección más rápida de tareas. El reparto considera el coste de cada tarea y conserva los datos de los espejos en la vista correcta.
- **Órdenes gráficas.** Los hilos libres pueden asumir trabajo pendiente. El hilo que envía las órdenes prioriza listas cortas. En envíos diferidos compatibles, la tarjeta recibe las órdenes que ya están listas, en orden y sin esperar al lote completo. Se respetan las dependencias.
- **Dibujos repetidos.** El motor reutiliza vistas de recursos, tablas de descriptores, estados y consultas anteriores cuando siguen siendo válidos. Evita repetir copias, cálculos y descartes de datos sin cambios.
- **Actualizaciones de recursos.** Se pueden usar bloques ya preparados sin esperar escrituras ajenas. El motor agrupa transferencias, localiza tramos modificados y utiliza copias optimizadas cuando el procesador lo admite. Las escrituras sobre un mismo bloque mantienen el orden.
- **Registros de dibujo.** En configuraciones de memoria compatibles hay espacio para 40.000 registros de serie y almacenamiento provisional por hilo si se agota. Esta cifra describe el trabajo gráfico. La revisión del código de población no muestra recortes de personajes.

*Archivos de referencia* · [subrender.rs](../legacy/1.x/engine/apps/bogdy/src/subrender.rs) · [hooks.rs](../legacy/1.x/engine/apps/bogdy/src/hooks.rs) · [record_room.rs](../legacy/1.x/engine/apps/bogdy/src/record_room.rs) · [thin.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/list/thin.rs) · [queue.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/queue.rs) · [stage.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/descriptor/stage.rs) · [draw.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/draw.rs)

## Memoria de vídeo, texturas y estabilidad

- **Presupuesto de memoria.** El motor respeta el límite que comunica Windows, reduce la presión cuando queda poco espacio y vuelve a elevar su presupuesto de forma gradual. El diagnóstico local permite seguir el uso por grupos de recursos. La espera básica para relajar un nivel de presión pasa de 450 a 150 fotogramas tranquilos. Si la presión vuelve, el plazo puede ampliarse.
- **Gráficas de menos de 10 GiB.** Sin límite manual, el cálculo de texturas en Windows parte de la mitad del menor valor entre memoria dedicada y presupuesto disponible. Hay protecciones para tarjetas pequeñas y tramos concretos de memoria. NVIDIA en Proton sigue otra política. Algunas cargas pequeñas pueden usar memoria de acceso directo en equipos compatibles.
- **Texturas y geometría.** El motor agrupa subidas conservando los niveles de detalle, gestiona lecturas incompletas y reparte las comprobaciones a lo largo del tiempo. La geometría puede ocupar bloques más pequeños. Los recursos se liberan cuando la gráfica termina de utilizarlos.
- **Memoria del trazado de rayos.** Las estructuras compactadas se alojan por separado. La memoria temporal se reutiliza y puede devolverse cuando escasea. Desactivar Frame Warp también libera sus recursos temporales.
- **Recuperación.** Hay más comprobaciones al cambiar de uso los recursos, al fallar una espera de memoria y al liberar trabajo enviado. Los informes de errores gráficos limitan las esperas. Se evita elegir como destino de la imagen una ventana auxiliar de un mod.
- **Opciones avanzadas.** La división adaptativa de órdenes indirectas, la subida asíncrona de texturas, determinadas formas de agrupación de memoria y algunas cachés o barreras de trazado de rayos requieren activación explícita. Su presencia en el código no demuestra una ganancia de serie.
- **Diagnóstico.** Las mediciones locales ofrecen más detalle sobre las colas de órdenes, las subidas de texturas, los grupos de memoria y la latencia. También se distinguen los multiplicadores de generación admitidos y el generador que realmente está funcionando.

*Archivos de referencia* · [cardmem.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/cardmem.rs) · [pager.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/pager.rs) · [directslab.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/directslab.rs) · [texevents.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/texevents.rs) · [rt.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/rt.rs) · [host.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/host.rs)

## Arranque, carga de datos y sonido

- **Caché gráfica.** El motor comprueba la gráfica, el controlador, los ajustes y una muestra de velocidad antes de saltarse trabajo. Prioriza la preparación interrumpida y puede encontrar la caché del controlador si se ha movido. El primer arranque o un cambio importante aún pueden tardar.
- **Historial de shaders.** Se validan tamaño, ámbito y suma de comprobación para detectar registros dañados. Los archivos temporales protegen las escrituras. La clave incluye las reglas de traducción pertinentes y evita volver a compilar por algunos cambios ajenos.
- **Preparación.** Los hilos adicionales para una caché existente se ajustan según el procesador y la RAM disponible. Se retiran si la caché está vacía. Durante la preparación se puede intentar liberar memoria compartida. La pantalla de arranque refleja el perfil Series S o X elegido.
- **Carga durante la partida.** El grupo automático de lectura protege las solicitudes urgentes frente a esperas excesivas en determinados procesadores de hasta 12 hilos lógicos sin núcleos de eficiencia. Se evitan avisos innecesarios cuando no hay trabajo y se atienden las lecturas pendientes.
- **Recuperación de archivos.** Si falla la descompresión, se puede releer el archivo sin pasar por la caché en unidades Windows compatibles. Hay una alternativa si la unidad lo rechaza. La escritura a disco comparte datos descomprimidos verificados con la caché de RAM y contabiliza toda la memoria hasta liberarla.
- **Audio.** Se agiliza la lectura de códigos XMA y se optimiza la decodificación Opus en procesadores con AVX2 y FMA. Los demás conservan la ruta básica. Las colas de sonido sin medición evitan un bloqueo redundante.

*Archivos de referencia* · [prepare.rs](../legacy/1.x/engine/apps/bogdy/src/translate/prepare.rs) · [make.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/pipeline/make.rs) · [dstorage.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/dstorage.rs) · [inflate_cache.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/dstorage/inflate_cache.rs) · [xma.rs](../legacy/1.x/engine/crates/bogdy-formats/src/xma.rs) · [lib.rs](../legacy/1.x/engine/crates/bogdy-opus/src/lib.rs)

## Controles, panel de rendimiento y Discord

- **FPS reales.** El título de la ventana indica NVIDIA Edition, v1.2.0 y los fotogramas que el juego dibuja por segundo antes de generar los adicionales. F9 conserva el desglose. F9 y F10 mantienen el diseño habitual.
- **Teclado y ratón.** F10 deja de recibir controles de juego cuando la ventana pierde el foco. La cámara suelta el ratón al abrir el menú. Al restablecer las teclas se conserva el estilo guardado de los iconos si había un ajuste temporal activo.
- **Mandos PlayStation.** Por USB y Bluetooth, ambas palancas marcan exactamente cero en el centro físico y alcanzan los dos extremos. Se corrige la lectura de la señal. Un mando con desgaste físico puede seguir desviándose.
- **Idiomas.** Se amplían los textos en español e inglés de F10, del panel de rendimiento y del arranque. El launcher conserva sus 13 idiomas.
- **Discord Rich Presence.** SUSPECT ya tiene una aplicación activa con el logotipo VS. En la versión compatible del juego, el menú del modo historia cargado puede identificar a Jason, Lucia o Mandy e indicar si vas a pie, conduciendo o de pasajero. Se pueden añadir una zona aproximada y de una a cinco estrellas de búsqueda si se conocen.
- **Privacidad.** La zona se estima mediante puntos conocidos del mapa. El menú usa una lista de 59 nombres de zona y omite la zona si hay dudas. Las coordenadas y las etiquetas personales se quedan en el menú. Si los datos faltan o han caducado, se muestra actividad genérica. Puedes desactivarla antes de jugar en **Ajustes → Juego → Mostrar en Discord** o desde F10.
- **Requisitos de Discord.** Se necesita Discord de escritorio con la actividad permitida y PowerShell 7 disponible como `pwsh.exe`. El texto sigue el idioma de Windows en inglés, español, francés, portugués, alemán, italiano, ruso, polaco, turco, chino, japonés y coreano. Los demás usan inglés. Discord controla el idioma de su interfaz. El juego funciona sin esta integración.

*Archivos de referencia* · [branding.rs](../legacy/1.x/engine/crates/bogdy-gpu/src/branding.rs) · [gameinput.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/gameinput.rs) · [playstation.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/gameinput/playstation.rs) · [mnk.rs](../legacy/1.x/engine/crates/bogdy-hle/src/modules/gameinput/mnk.rs) · [discord_presence.ps1](../legacy/1.x/engine/crates/bogdy-hle/src/discord_presence.ps1) · [suspect_presence.cpp](../legacy/1.x/menu/source/src/suspect_presence.cpp)

## Launcher e instalación en Windows

- **Primer cambio de versión.** Cierra el launcher 1.1.0 y abre el nuevo **VIctory-Suspect-Launcher.exe** de GitHub. Conserva el motor anterior instalado. Entra en **Biblioteca → Versiones**. Este primer paso es importante porque la versión anterior carecía de la clave activa de actualizaciones.
- **Diseño.** El distintivo VS verde identifica las dos aplicaciones. La animación transparente de llenado da paso a la nueva portada con opciones de inicio, navegación y enlaces a X, TikTok y Patreon. Los desplegables compactos tienen animación de apertura. Los selectores redondeados siguen la selección y funcionan con el teclado.
- **Navegación.** Inicio muestra estado, versión, gráfica y FPS de la última sesión. Biblioteca agrupa partidas, almacenamiento, versiones y noticias. Herramientas incluye NVIDIA, pruebas, diagnóstico y Discord. El diseño se adapta a ventanas estrechas y a la preferencia de movimiento reducido.
- **Versiones.** Se distinguen las versiones instaladas y disponibles, se comprueban los requisitos del launcher y se muestran el progreso, la cancelación y el tamaño adicional si faltan bibliotecas. El botón principal también permite instalar el primer motor.
- **Actualizaciones independientes.** El launcher consulta por separado su propia versión y la del motor en GitHub. Verifica la lista firmada y los archivos, se reinicia al aplicar los cambios y comprueba que la nueva instancia esté lista. Si el reinicio falla, puede recuperar el launcher o la selección de motor anterior. Comprueba la versión y el proceso esperados durante un máximo de 30 segundos.
- **Tamaño de descarga.** En una instalación limpia, los datos de motor que descarga el launcher pasan de **81,75 MB a 50,01 MB**, un **38,8 % menos**. Si ya hay cinco bibliotecas compartidas verificadas, basta el núcleo de **23,64 MB**. Estas bibliotecas son independientes de los archivos DLSS de NVIDIA.
- **Instalación manual.** El ZIP completo de **101,40 MB** incluye el motor, las bibliotecas compartidas y el menú del modo historia. Selecciónalo sin extraer en **Añadir ZIP local**. Los tamaños se expresan en MB decimales y excluyen el launcher, el juego y las descargas de NVIDIA.
- **Verificación.** El launcher puede usar los datos de instalación incluidos para la primera descarga. Se vuelven a verificar los archivos en caché antes de usarlos. Se validan el programa, el menú y las bibliotecas compartidas al seleccionar el motor. La firma de la lista de actualizaciones es independiente de la firma del editor en Windows.
- **Aislamiento de proveedores.** El launcher prepara el módulo opcional INT8 en una sesión separada con su propia clave de preparación. Si falta un archivo o falla la verificación, se conserva el proveedor oficial. Una suma de comprobación identifica el archivo previsto, pero no certifica el módulo de terceros. El modo seguro y los motores antiguos usan el proveedor normal. El launcher reserva ahora `SUSPECT_FSR_PATH`, por lo que las opciones personalizadas de inicio ya no pueden sustituir esa ruta.
- **Protecciones de actualización.** Las descargas se limitan a los orígenes previstos de GitHub y a los componentes identificados. El launcher comprueba el canal, la caducidad y el orden de versiones, evita instalaciones simultáneas o en plena partida y puede activar un motor verificado sin volver a descargarlo.

*Archivos de referencia* · [vs-intro.js](../legacy/1.x/launcher/ui/vs-intro.js) · [motion.js](../legacy/1.x/launcher/ui/motion.js) · [component.rs](../legacy/1.x/launcher/src-tauri/src/component.rs) · [component_runtime.rs](../legacy/1.x/launcher/src-tauri/src/component_runtime.rs) · [selfupdate.rs](../legacy/1.x/launcher/src-tauri/src/selfupdate.rs) · [update.rs](../legacy/1.x/launcher/src-tauri/src/update.rs) · [fsr4xyz.rs](../legacy/1.x/launcher/src-tauri/src/fsr4xyz.rs)

## Lluvia y funciones que se conservan

- **Arreglo de la lluvia.** La corrección opcional que devuelve la lluvia al mundo abierto en el juego 1.0.2.1 ya estaba en la 1.1.0. Se activa en **Ajustes → Juego → Arreglo de la lluvia** o en **F10 → Picture → Rain Fix** en inglés. F10 aplica el cambio al instante. El valor predeterminado recupera lo elegido en el launcher. Las misiones y cinemáticas mantienen su propia lluvia.
- **Menús.** Si está activado, F2 sigue abriendo SUSPECT Menu en el modo historia. La conexión con Discord sí es nueva. F9, F10, la reasignación de teclas, DLSS, los controles HDR, la opción de 120 FPS y la vista previa del campo visual ya estaban disponibles.
- **Alcance.** La actualización conserva la resolución y el perfil gráfico elegidos. La comparación del código no encontró un recorte nuevo de la actividad de personajes ni de la densidad de tráfico. Las funciones internas sin conexión al menú y los experimentos quedan fuera de la lista de controles disponibles.

*Archivos de referencia* · [settings.rs](../legacy/1.x/engine/crates/bogdy-game/src/settings.rs) · [menu.rs](../legacy/1.x/engine/crates/bogdy-hle/src/settings/menu.rs) · [options.rs](../legacy/1.x/launcher/src-tauri/src/options.rs) · [README.md](../legacy/1.x/menu/README.md)

## Distribución, compatibilidad y documentación

- **Entrega en GitHub.** La entrega de Windows incluye índices de componentes, canal de actualización firmado, sumas SHA-256, ZIP manual completo, fuentes y avisos. Esta versión se distribuye solo en GitHub. Se excluye la 1.2.0 del flujo de publicación en otras plataformas.
- **Compilación y verificación.** Se incorporan validaciones de entrega, firma sin conexión, limpieza de rutas, comprobaciones de componentes y pruebas de recuperación de actualizaciones. Se evita contar dos veces los perfiles combinados de optimización.
- **Wine y Proton.** Se ajustan la vida útil de recursos, la sincronización de copias de trazado de rayos y la conversión para reconstrucción de rayos. El launcher experimental de Linux tiene código separado, sigue en la 1.1.0 y utiliza el motor de Windows mediante Proton. Para este motor usa la importación manual del ZIP. El actualizador de Windows solo corresponde a Windows.
- **Instalación experimental en Linux.** El cliente separado permite instalar para el usuario, crear accesos de escritorio, localizar Proton, detectar la gráfica y la pantalla, comprobar dependencias y usar un entorno propio. Desinstalar el cliente conserva las partidas, los motores y las cachés.
- **Diagnóstico en Proton y Steam.** La preparación tiene en cuenta la versión de Proton, el controlador y el ajuste de descriptores. Hay registros separados, informes con datos personales ocultos, un modo opcional de descriptores y accesos de Steam con copia de seguridad. Este cliente carece de las opciones de actualización e INT8 propias de Windows.
- **Documentación.** Se actualizan las capturas del launcher, las guías de instalación y compatibilidad, la resolución de problemas, las notas en inglés y español y la comparación web de FPS reales, variación en tiempos de fotograma y fotogramas lentos. Las descargas de la web dependen del catálogo publicado y los datos ausentes se indican.

*Archivos de referencia* · [release_files.py](../.github/ci/release_files.py) · [signed_components.py](../.github/ci/signed_components.py) · [README.md](../launcher/linux/README.md) · [GALLERY.md](../docs/GALLERY.md) · [TROUBLESHOOTING.md](../docs/TROUBLESHOOTING.md) · [index.html](../site/index.html) · [linux.rs](../launcher-linux/src-tauri/src/linux.rs) · [steam.rs](../launcher-linux/src-tauri/src/steam.rs)
