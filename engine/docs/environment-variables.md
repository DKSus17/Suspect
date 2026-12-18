# Variables de entorno de VIctory Suspect v1.0beta (NVIDIA Edition)

El motor lee variables con prefijo `BOGDY_` (heredado de VIctory Bogdy V2.5.0, su base) y unas pocas `VICTORY_*`.
La lista completa de las `BOGDY_*` que lee está en `scripts\engine-switches.txt`; `scripts\CHECK_SWITCHES.ps1` avisa si
se queda atrás y `-Update` la escribe otra vez. Para jugar no hace falta ninguna: el launcher pone las suyas y F10 cambia
los ajustes. Una variable puesta gana al fichero de ajustes.

Toda `BOGDY_*` fuera de `RUNTIME_ONLY` (`crates/bogdy-gpu/src/pipeline/manifest.rs`) entra en la identidad de la caché de
pipelines: cambiarla los prepara otra vez.

## Lo que pone el launcher

| Opción del launcher | Variable del motor | Notas |
|---|---|---|
| Modo de imagen | `VICTORY_PICTURE_MODE` | gana sobre `settings.ini`; solo si se elige un modo |
| Memoria de la tarjeta | `BOGDY_NV_VRAM_GUARD`, `BOGDY_VRAM_TARGET_PCT`, `BOGDY_KEPT_MIPS_MB` | según la VRAM de la tarjeta |
| Presupuestos de streaming | `--stream-budget` / `--card-budget` (MB) | argumentos del motor |
| Caché de descompresión | `BOGDY_INFLATE_CACHE_MB` | 0 o 128-2048 |
| Pruebas de rendimiento | `BOGDY_NV_*`, `BOGDY_FRAME_TIMES` | apagadas mientras no se activen |


## Interfaz F10 / F9 / carga

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_PRELOAD_HOLD | off | `1` = el jugador no tiene control hasta que todos los pipelines listados están hechos (tarjeta de carga centrada) |
| BOGDY_PRELOAD_HOLD_MAX_S | 900 | segundos máximos de espera; después se devuelve el control |
| BOGDY_MENU_EXPERT | sin definir | 1 = F10 muestra también la página "Avanzado" |
| BOGDY_MENU_KEY, BOGDY_MONITOR_KEY | F10, F9 | teclas del menú y del monitor: F1-F4, F9-F11, Insert o Home, y no la misma; filas F10 "Tecla del menú" y "Tecla del monitor" |
| BOGDY_MONITOR_CORNER | top left | esquina del monitor: top left, top right, bottom left, bottom right |
| BOGDY_MONITOR_OPACITY | 85% | opacidad del fondo del monitor, 50%-100% |
| BOGDY_MONITOR_GPU, _CPU, _MEMORY, _SENSORS, _GRAPH, _MODES | on | `off` = ese grupo de datos del monitor no se muestra (y los sensores no se leen) |
| BOGDY_SETTINGS_FROM | sin definir | `stable` = este arranque parte de los últimos ajustes estables (`settings.stable.ini`); los anteriores quedan en `settings.before.ini` |
| BOGDY_LANGUAGE | auto (idioma de Windows) | idioma de F10/F9/tarjeta: en, es (también fila F10 "Idioma") |
| BOGDY_RT_PRESET | full | off / lite / full: valores de las opciones rt_* del juego (fila F10 "Trazado de rayos"); off y lite además reajustan (refit) las estructuras BLAS en movimiento cada 2 frames en el host |
| BOGDY_RT | hardware | hardware / off: off = los rayos trazan un TLAS vacío (fila F10 "Trazado de rayos (motor)", página Trazado de rayos; al arrancar). La variable gana a la fila |
| BOGDY_FRAME_RATE | la del juego | 20/30/40/60/120/unlimited (= 240): límite de FPS del juego (fila F10 "Límite de FPS", en vivo) |
| BOGDY_VSYNC | off | on = Present(1) (sin tearing, limita a la frecuencia de la pantalla); fila F10 "V-Sync" (al arrancar) |
| BOGDY_RT_REFIT_EVERY | 1 (2 con off/lite) | 1-8: frames entre dos refits de un BLAS; gana sobre el preset (1 = desactiva la mitad host del lite) |
| BOGDY_ANISOTROPY | 0 = la del juego | 2/4/8/16: anisotropia minima de los samplers lineales del juego (fila F10 Texturas) |
| BOGDY_DLSS_PRESET | K | J/K/L/M (fila F10) |
| BOGDY_EXPOSURE | 0.0 | -2.0..+2.0 EV sobre la imagen final, en vivo (fila F10 "Exposure"); con 0 la imagen se copia como antes |
| BOGDY_FPS_MODE | off | off / on / max: 60% (max ~40%) de peatones y coches, sombras locales, reflejos y espejos bajos, objetos diminutos fuera (solo donde el fichero deja la opción en defecto); al inicio |
| BOGDY_CVV | off | 1 = memoria de tarjeta visible por CPU via NVAPI (BAR1 > 256 MiB) donde no hay heaps GPU_UPLOAD; al inicio |
| VICTORY_PAD_A ... VICTORY_PAD_RIGHT | el propio botón | reasignación de botones del mando (A, B, X, Y, LB, RB, LS, RS, View, Menú, Up, Down, Left, Right; página F10 Mando), en vivo; `VICTORY_PAD_REMAP=0` las apaga todas |
| BOGDY_FG_PACE_MADE | 0 | 1 = los pasos entre imagenes de FG (FSR/DLSS propio) empiezan cuando la GPU ha hecho la primera generada (como mucho un paso tarde); off por defecto: medido fuera, bajaba el juego de 60 a ~43 fps con FSR FG 2x |
| BOGDY_FG_TAKE_DUE | 0 | 1 = el pacer que llega tarde muestra solo la imagen generada más nueva que toca (nunca salta la del juego) |
| BOGDY_FG_SHOWN_METER | on | 0 = sin la línea "frame generation shown" cada 5 s en el log (ritmo real de imagenes) |
| BOGDY_DS_TRIGGER_STRENGTH_L | strong (o `BOGDY_DS_TRIGGER_STRENGTH`) | fuerza de los efectos del gatillo izquierdo del DualSense: strong, medium, weak, off (fila F10 Mando "Fuerza del gatillo izquierdo"), en vivo |
| BOGDY_DS_TRIGGER_STRENGTH_R | medium (o `BOGDY_DS_TRIGGER_STRENGTH`) | igual para el gatillo derecho; por defecto medium porque strong era demasiado al disparar (fila F10 "Fuerza del gatillo derecho"), en vivo |
| BOGDY_DS_LEFT_AIM | on | con un efecto de arma o resistencia del juego en R2 y nada en L2 (el juego de PC solo manda efectos a R2), L2 recibe una resistencia ligera de apuntar (zona 3+, fuerza 3); `0` = como antes |
| BOGDY_VIGNETTE | on | `0`/off = sin viñeta en las esquinas de la imagen final (fila F10 Imagen "Viñeta"); al inicio |
| BOGDY_AIM_VIGNETTE | on | `0`/off = sin viñeta oscura al apuntar o ir rápido (fila F10 Imagen, solo build 1.0.2.1); al inicio |
| BOGDY_WEATHER_FIX | off | `1`/`on` = arreglos del tiempo dinámico (el tiempo vuelve a cambiar con las horas y estaciones; fila F10 Imagen "Corrección del tiempo dinámico"); parchea el juego al inicio |
| VICTORY_DISCORD_PRESENCE | on | Discord Rich Presence del motor (proceso auxiliar de PowerShell 7 por la pipe local). Esta edición aún no tiene aplicación propia en Discord, así que no se muestra nada todavía; `0`/off la quita (fila F10 Imagen "Discord Rich Presence", en vivo). Un solo dueño: el motor mientras el juego corre; el launcher no pone presence propia, solo pasa `VICTORY_DISCORD_PRESENCE=0` si el jugador la apaga |
| VICTORY_SKIP_INTRO | off | `1`/on = salta los vídeos de arranque (fila F10 Imagen "Saltar vídeos de introducción"); al inicio |
| VICTORY_SKIP_INTRO_LIST | `#3840x2160x450` | vídeos a saltar con `VICTORY_SKIP_INTRO`: nombres (`*` al final = prefijo) o forma `#ANCHOxALTOxFRAMES`; el juego abre los vídeos sin nombre legible, por eso el defecto es la forma del vídeo de arranque |
| VICTORY_PICTURE_MODE | (settings.ini `picture_mode`) | modo Xbox Series S/X: consola, salida (`BOGDY_RESOLUTION`) y opciones (motor: gana sobre settings.ini). El launcher lo envia solo si se elige un modo en su lista |

F10 solo ofrece filas para tarjetas NVIDIA: DLSS, DLAA, modo y preset de DLSS, Ray Reconstruction, generación de
fotogramas (DLSS en RTX 40/50; FSR o XeSS en las demás), Reflex, Frame Warp y nitidez. El contador F9 de shaders hechos
en juego debe quedar en 0 después de prepararlos.

Otras: `BOGDY_D3D12_DRED=1` tras un cuelgue de GPU (una vez), `BOGDY_MIP_BIAS=-0.5`, `BOGDY_ARENA_KEEP=256`,
`BOGDY_DENORMALS=flush`, `BOGDY_ADAPTER=<nombre>` para elegir una tarjeta concreta del equipo.

## Opciones de prueba (todas apagadas por defecto)

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_TEX_KEEP_RECENT | sin definir = off (`1`/`on` = 10 s, o segundos 1-600) | los recortes de texturas guardadas y el techo del guard paran en una textura guardada hace menos de N s; salvo uso >= 95% del presupuesto |
| BOGDY_TEX_KEEP_FLOOR_MB | 512 (solo con TEX_KEEP_RECENT) | suelo de texturas guardadas que los recortes no bajan |
| BOGDY_KEEP_QUAD | sin definir | `all` = `BOGDY_KEEP_GRAPHICS_PIPELINES=all` si esta no está definida: mantiene hechos los pipelines gráficos y sus variantes quad (suelo 4 GiB de RAM) |
| BOGDY_DSTORAGE_PRIORITY | sin definir = normal | prioridad de los hilos dstorage: `normal`, `above`, `below`, `lowest` |
| BOGDY_THIN_BOOST | sin definir | `highest` = el traductor de listas al que espera un submit sube a +2 (en vez de +1) solo mientras se espera. Solo cambia prioridades, no imagen. Runtime-only |
| BOGDY_THIN_REWRITE_BOOST | 0 | `1` = el hilo del título que reescribe una tabla global sube a HIGHEST mientras tiene los cerrojos y recupera su prioridad al soltarlos. Runtime-only |
| BOGDY_THIN_SLOW_MS | 0 | umbral en ms de la línea de diagnostico `deferred lists: slow submission` (quien termino ultimo, tiempos y cerrojos). `0` = apagado. Runtime-only |
| BOGDY_COPY_ON_GRAPHICS | 0 | copias de subida en la cola grafica (sin probar en juego) |
| BOGDY_WHOLE_GEOMETRY | 0 | geometria streamed entera en VRAM, solo con >= 14 GiB dedicados |
| BOGDY_FSR_FG_PROXY | 0 | `1` = la generación de fotogramas FSR usa la swap chain de FidelityFX en vez del ritmo propio. `BOGDY_FSR_FG_PACING_TUNING=1` opcional |
| BOGDY_FSR_HUDLESS | 0 | `1` = la generación de fotogramas FSR recibe la imagen sin HUD, contra su estela |
| BOGDY_CMP_SAMPLER_FIX | 0 en NVIDIA | traductor: un sampler estatico de comparacion pierde su reduccion (min/max); entra en la clave de shaders |
| BOGDY_NO_LIVE_QUADS | 0 | `1` = los pixeles descartados salen en el descarte en vez de seguir con su quad; entra en la clave de shaders |
| BOGDY_COHERENT_VIEWS | 0 | `1` = vistas UAV coherentes en los programas compute con barreras de grupo; entra en la clave de shaders |
| BOGDY_D16_BIAS | 1 | el sesgo de profundidad de 16 bits de la consola se multiplica por 256 en la profundidad de 24 bits del PC; `0` = sin corregir |

Informe de fallo (solo de ejecución):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_CRASH_MINIDUMP | 1 | tras una excepción que nadie maneja (p. ej. 0xc0000005), `crashes.log` lleva además una línea `host GPU; card ...; driver ...; card memory ...; settings: ...; N flights in the line, pipelines ...` (tarjeta, driver, VRAM, ajustes y pipelines en vuelo; con `BOGDY_D3D12_DRED=1` el informe de un device removed ya incluye DRED) y se escribe `crash.dmp` junto a él: minidump pequeño (hilos y módulos; pilas recortadas a sus punteros de marco, rutas de módulos recortadas al nombre, sin heap ni memoria del juego ni entorno), uno solo (el siguiente lo reemplaza) y se borra si pasa de 24 MiB. `0`/`off` = sin minidump (la línea del informe se mantiene) |

Lecturas fuera de rango (solo de ejecución: no entra en la identidad del manifest; no cambia lo que dibuja un juego valido):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_ZERO_UNSET_VIEWS | 0 (opt-in) | un constant buffer view de raiz que el título no puso o cuya dirección no tiene copia en el host, y las tablas de strides/desplazamientos de un shader que elige buffers por slot cuando no hay heap de vistas, se enlazan a un buffer de ceros (antes quedaban sin enlazar: lectura indefinida en el host). `1`/`on` lo enciende; apagado = como antes |
| BOGDY_CUT_INPUT_VIEWS | 0 (opt-in) | una vista de vertex/index buffer más larga que su copia en el host se recorta a los bytes que la copia tiene desde la dirección de la vista (una vista más larga que su buffer no es válida en el host); un índice sin ningún byte detrás descarta ese draw y un slot de vértices sin bytes queda sin enlazar. Una vista válida no cambia. `1`/`on` lo enciende; apagado = como antes |

La línea periodica `N fps, ... draws/frame; dropped per frame: ...` termina, solo si hubo algo que contar, con `; list work cut per frame: A host lists
not sent (held nothing), empty draws B seen C skipped, empty dispatches D seen E skipped, empty mesh dispatches F seen G skipped (modo)`. "seen" se cuenta
también con el interruptor apagado (lo que cortaría); "skipped" solo con el encendido. "host lists not sent" ya estaba encendido de siempre
(una lista del título sin trabajo de GPU no se envia).

Tirones en explosiones o efectos con los shaders ya preparados: probar `BOGDY_PRELOAD_NO_DEPTH=all` (mantiene cargados los
pipelines sin profundidad que no son sombras; suelo de 4 GiB de RAM).

Mouse y teclado: `BOGDY_MNK=0` lo apaga; `BOGDY_MNK_BINDINGS=<ruta>` elige otro `bindings.ini`. La reasignación de teclas
ya existe: se edita `bindings.ini` (se crea solo en la primera partida, se relee en caliente).
`BOGDY_MNK_RADIO_KEYS` (defecto on; `0` = como antes): con la rueda de radio / vehículo abierta (mantener Q), las teclas de
mover (W/A/S/D) apuntan el stick derecho y eligen emisora sin ratón; mientras se pulsan, el coche no gira ni acelera.

## Rendimiento (CPU, tirones, preparación)

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_HEAP_DIRECT | 0 | el heap de descriptores alimentado se escribe directamente en memoria de tarjeta mapeada (sin copia por la copy queue ni espera); `1` lo enciende |
| BOGDY_JOIN_WAKE | 0 | `1` = cuando el hilo principal espera un task-graph sin terminar, despierta los workers dormidos si hay trabajo en cola (pools 0 y 1); `all` despierta todos; `report` solo cuenta cada 5 s. Solo la build conocida |
| BOGDY_WAIT_SPIN_US | 0 | microsegundos (0-200) de sondeo antes de bloquear en `WaitForSingleObject(Ex)` no alertables del título; p. ej. `50` |
| (sin variable) esperas en juego | - | la línea "pipeline: stall on draw/dispatch" dice `made_from` (from_blob / compiled / unknown) y la de episodios de espera suma las esperas en juego por tipo y sus ms en la llamada del driver |
| BOGDY_PIPELINE_STUCK_S | 180 | si en la espera de pipelines del arranque no se hace ninguno en estos segundos (con algunos esperando), el juego deja de esperarlos y lo dice en el log (antes podía quedarse para siempre en la pantalla de carga); `0` = sin límite, mínimo 30 |
| BOGDY_DSTORAGE_WORKERS | según la CPU y la RAM | Hilos que leen y descomprimen los datos del juego (1-64), todos con prioridad normal. Sin ella: hasta 8, y con 12 hilos de CPU o menos 2, más 2 de apoyo con poca prioridad |
| BOGDY_DSTORAGE_ADAPTIVE | 1 (desde la v1.0; `0` = lo que pida el título) | DirectStorage con un mínimo de staging según la RAM (128 MiB con 20+ GiB, 64 con 14+, si no los 32 del título) y como mucho 8 workers por defecto (en CPUs de 12 hilos o menos ya son 2) |
| BOGDY_DSTORAGE_STAGING_MB | (sin poner) | tamaño de staging de DirectStorage en MiB (16-1024), pida lo que pida el título |
| BOGDY_STAGING_IDLE_MS | 5000 | ms que se guarda una arena de subida sin usar antes de liberarla (`60000` evita re-crearlas en pausas y menus, a costa de algo de RAM) |
| BOGDY_COMPARE_COALESCE | 1 | la comparacion de copias en memoria de tarjeta hace un solo dispatch por tramo de piezas seguidas de un buffer (antes uno por rango declarado; 4096 rangos = 1 dispatch); `0` = como antes |
| BOGDY_PREPARE_WARMUP | 1 | solo PREPARE: al final crea una vez desde su blob cada pipeline de la lista (los que PREPARE solo compiló o salto por tener blob), para que la primera partida tras PREPARE vaya como la segunda; `0` lo salta (PREPARE más corto) |
| BOGDY_PREPARE_MODE | sin valor | solo PREPARE: sin valor prueba en la tarjeta los shaders que ninguna preparación anterior probó con este driver (los apunta en `tried-shaders.bin`, junto a la caché); `full` los prueba todos otra vez; `balanced` y `fast` prueban menos o ninguno |
| BOGDY_PREPARE_TRUST | 0 | solo PREPARE: `1` da por probados todos los shaders de esta preparación y los apunta; para un PC que una versión anterior, sin ese registro, ya preparó entero con este mismo driver |

## Tarjetas NVIDIA: memoria y estabilidad (apagado por defecto)

Solo de ejecución: no entran en la identidad de la cache. Ninguno baja la calidad de imagen. Compilan y pasan sus pruebas
unitarias; su efecto en el juego esta por medir (`TEST_RESULTS.md`).

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_NV_ALIAS_SHARE_BY_NEED | 0 | `1` = las copias del alias pool comparten memoria también en una NVIDIA discreta de 10 a 16 GB (en Windows nativo, sin `BOGDY_ALIAS_SHARE`) cuando, con memoria propia cada una, ocuparían más de un cuarto del presupuesto (a 4K nativo, hasta la mitad en 12 GB). Se decide una vez por colocación. Solo menos VRAM; no cambia la imagen |
| BOGDY_NV_HOLD_FREED_VIEWS | 0 | `1` = un slot de vista que el título libera conserva su descriptor del host hasta que el pool lo recupera, para que las listas en vuelo que aun lo lean no encuentren un descriptor anulado antes de tiempo. Estabilidad (device removed por lecturas de un descriptor nulo) |
| BOGDY_NV_DLSSG_RELEASE_WHEN_OFF | 0 | `1` = al apagar la generación de fotogramas DLSS, sus recursos se liberan si el presupuesto de la tarjeta es menor de 10 GiB (tarjetas de 8 GB). Por defecto se conservan siempre (volver a encender no da tirón). Cuesta un tirón al volver a activarla; devuelve su VRAM mientras está apagada |
| BOGDY_NV_RESIDENCY_PRIORITY | 0 | `1` = los render targets, la profundidad y las texturas que escriben shaders reciben mayor prioridad de residencia que las texturas en streaming, para que bajo presión de VRAM el sistema mueva primero las de streaming a la RAM. Solo cambia el orden en que el sistema cede memoria |
| BOGDY_NV_PRELOAD_L3 | 0 | SOLO por entorno (placement::start corre antes de cargar settings.ini y ningún BOGDY_NV_* se lee del fichero de ajustes). `1` = en el calentamiento de arranque, las compilaciones de pipelines usan un procesador por núcleo físico, primero los del L3 mayor, en CPU con dos L3 de distinto tamaño (X3D de dos chiplets); cada compilación devuelve la máscara al acabar. No hace nada en otras CPU, ni con Wine, ni con máscara o CPU sets del proceso reducidos |
| BOGDY_NV_WINDOW_WAIT | 0 | `1` = una barrera después del cómputo que decide qué ventanas iluminadas lejanas se ven, para que lo que escribe esté terminado antes de leerse (PR 72 de VIctory Bogdy, de mynzjerko; allí, parpadeo de ventanas de noche en AMD). Sin medir en NVIDIA |

## Reflex 2 Frame Warp (apagado por defecto)

Necesita `nvngx_latewarp.dll` de NVIDIA en `dlss\` o `streamline\`; no se incluye. Se enciende en F10 (`frame_warp`).
Sin probar en el juego (`TEST_RESULTS.md`).

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_FRAME_WARP_WITH_FG | (sin poner) | con DLSS Frame Generation solo actúa si el driver ya tenía el ajuste del heap de shaders al arrancar; `1` = actúa siempre, `0` = nunca |
| BOGDY_FRAME_WARP_FG_FIELD | 1 | `0` = no le da a DLSS Frame Generation el campo de distorsión |
| BOGDY_FRAME_WARP_MAX_DEG | 1.9 | grados que puede girar un fotograma (0.5-15) |
| BOGDY_FRAME_WARP_EDGE_PAD | 96 | píxeles de borde reflejado por lado (0-256, en múltiplos de 8); `0` lo quita |
| BOGDY_FRAME_WARP_INPUT_DELAY_MS | 0 | ms que se resta a la entrada del ratón (0-50) |
| BOGDY_FRAME_WARP_ORBIT | 0 | parte (0-1) del giro de la cámara alrededor del personaje que se predice |
| BOGDY_FRAME_WARP_PITCH | 0 | parte (0-1) del giro vertical del stick que se predice |
| BOGDY_FRAME_WARP_TRACE | 0 | `1` = traza de cada fotograma en el log |

## Diagnostico de CPU (solo para medir)

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_PROFILE | 0 (apagado, coste cero) | `1` = perfilador de muestreo: cada ~1 ms un hilo propio (prioridad alta, duerme casi siempre) para los hilos más ocupados del proceso y el hilo principal del título unas decenas de microsegundos (`SuspendThread`/`GetThreadContext`/`ResumeThread`), mira donde están (módulo, función, si esperan en una llamada al sistema y desde que código) y cada 30 s escribe en el log un bloque `profile:` (reparto por clase de hilo y módulo, top 25 de sitios, top esperas con sus llamadores, hilos más ocupados) y al final el total; todo el recuento va a `<log>.profile.tsv` (o `%TEMP%\bogdy-profile-<pid>.tsv` sin `BOGDY_LOG_FILE`). Solo en tiempo de ejecución (no entra en la identidad del manifest). Sin ETW, sin admin. Lee los resultados con `scripts\PROFILE_REPORT.ps1` (nombres de función Rust con el PDB que `scripts\build-engine.ps1` deja como `victory-suspect.pdb`; el código del título, sin símbolos, por páginas de 4 KiB). |
| BOGDY_PROFILE_US | 1000 | microsegundos entre muestras (200-20000) |
| BOGDY_PROFILE_THREADS | 8 | cuántos de los hilos más ocupados se muestrean en cada pasada (1-32); el hilo principal del título siempre |
| BOGDY_ZEROED_HEAPS | 0 | `1` = los buffers de 64-512 KiB que empiezan a cero van a heaps GPU_UPLOAD (ReBAR) en vez de recursos committed |
| BOGDY_HEAP_SPARE_SECS | 0 | segundos que un heap de buffers de la capa puede estar vacío antes de soltarse; `0` lo conserva |
| BOGDY_RESIDENCY_PRIORITY | 0 | `1` = prioridad de residencia alta a texturas, heap alimentado, tablas y generación de fotogramas |
| BOGDY_ZERO_RETRY | 0 | `1` = los buffers de ceros que no se pudieron crear bajo presión de VRAM se reintentan después |

## Pipelines e hilos (pruebas A/B, todo apagado por defecto)

Son rendimiento sin medir: ninguno cambia lo que hace el juego salvo que se pida con `1` (`0` o sin definir = como antes).
Ninguno entra en la identidad de la cache (están en `RUNTIME_ONLY`): los pipelines ya preparados siguen valiendo.

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_PIPELINE_FAMILY | 0 | `1` = cuando un dibujo pide por primera vez un pipeline que no está hecho, se piden también (en segundo plano, a los hilos que atienden lo pedido) los demás pipelines que comparten su vertex o mesh shader, hasta 64 por shader; los hechos se quedan hechos. Evita que un sitio nuevo haga esos pipelines uno tras otro en el hilo del juego con el fotograma parado. Riesgo: algo más de memoria del driver y de CPU al entrar en una zona nueva. |
| BOGDY_KEEP_COMPUTE | 0 | `1` (o `dispatched`) = los pipelines compute que ningún dispatch de arranques anteriores pidió (lista `dispatched-pipelines.txt`, que el motor solo escribe si `BOGDY_KEEP_COMPUTE` o `BOGDY_PIPELINE_HOLD=drawn` están puestos; el primer arranque con el interruptor mantiene todos y deja la lista para el siguiente) se sueltan después de hacerse y devuelven la memoria del driver; se rehacen desde su blob cuando un dispatch los pide, con el dispatch esperando. Sin lista (primer arranque) se mantienen todos. Riesgo: un tirón puntual (hasta unos segundos) la primera vez que se usa uno soltado; además, al rehacerse un pipeline la espera del dispatch está acotada por el presupuesto del fotograma y, si no llega, ese dispatch se omite ese fotograma (posible parpadeo o efecto que falta un instante). NO se recomienda a jugadores: es una prueba para quien mide. `all` o `0` = como antes. |
| BOGDY_PIPELINE_HOLD | all | `drawn` = el juego solo espera en el menú a los pipelines dibujados en arranques anteriores (`drawn-pipelines.txt`, con al menos 200 entradas; si no, espera a todos como siempre); el resto se hace cuando un dibujo lo pide, desde su blob (mismo modo que `BOGDY_LAZY_PIPELINES`). Primer arranque con cache más corto; riesgo: más pipelines hechos en el hilo del juego durante la partida (combínalo con `BOGDY_PIPELINE_FAMILY=1`). |
| BOGDY_THREAD_CAP | 0 | `1` = los pools que el motor dimensiona solo (DirectStorage, workers de pipelines, traductores de listas, hilos de grabación subrender) se limitan a los núcleos físicos (mínimo 2); un número de 2 a 64 los limita a ese número. Un pool con su propia variable (`BOGDY_DSTORAGE_WORKERS`, `BOGDY_PIPELINE_WORKERS`, `BOGDY_THIN_THREADS`, `BOGDY_SUBRENDER_WORKERS`) conserva lo pedido. Hipótesis de tirones por sobresuscripción de hilos: sin medir. Con o sin él, el log dice al arrancar cuántos hilos tiene cada pool (`threads: a pool of the engine started`) y el total. |

## VIctory Suspect: rendimiento en NVIDIA (todo lo experimental apagado por defecto)

Cada interruptor es independiente, no cambia la imagen. Ninguno tiene todavía una
medida propia: ver `TEST_RESULTS.md`. Salvo `BOGDY_PROMOTE_*`, son solo de
ejecución (no entran en la identidad de la cache: los pipelines preparados siguen valiendo).

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_CARD_CONST_POOL | on | las copias de constantes en la tarjeta de cada lista de comandos van a bloques de 256 KiB / 1 MiB de un pool compartido que se devuelven al reiniciar o soltar la lista (como mucho 32 MiB de bloques libres), en vez de un buffer de 1 MiB por lista para siempre. Menos memoria fija. Mismas copias y barreras. `0` = como antes. Log: `list constants on the card: slabs from a shared pool` |
| BOGDY_FRAME_TIMES | sin definir (apagado) | ruta absoluta de un fichero: cada tiempo entre presents (microsegundos, uno por línea), escrito cada 5 s; la primera línea es `# settings` con los `BOGDY_*`/`VICTORY_*` de la partida (sin rutas) y cada bloque empieza por `# <segundos> startup=<0/1> made_in_play=<pipelines> unix_ms=<hora>`. Para percentiles y lows |
| BOGDY_CARD_COPY_BARRIERS | 0 | `1` = las copias de constantes de lista a la tarjeta se ordenan con barreras de buffer mejoradas y acotadas a quien escribe los buffers, en lugar de transiciones antiguas y una barrera UAV global. Log: `copies of list constants on the card: ... on=` |
| BOGDY_NV_UPLOAD_PREFILL | 0 | `1` = el pool de subida pide al hilo de fondo otro heap tras cualquier trozo cuando le queda sitio para menos de dos trozos de 32 MB, para que un hilo traductor no tenga que crear el heap el mismo (`CreateHeap` sincrono). Log: `upload heaps: background refill after a piece of any size ... on=` |
| BOGDY_VRAM_ZONES | off | `standard` / `early` / `late` (o cuatro números: 75,85,90,95) = la memoria sobrante se devuelve por pasos según el uso del presupuesto de Windows, sin tocar lo que se ve; fila F10 "Gestión de VRAM por zonas". Desde la zona de reciclaje la memoria sin uso vuelve a los 0,5 s en vez de 2 s |
| BOGDY_TEXTURE_THINNING | on | `off` = el motor no pide texturas lejanas más pequeñas cuando falta memoria (más riesgo de tirones o cierre); fila F10 "Reducción automática de texturas" |
| BOGDY_VSYNC_HOLD | 0 | `1` = con VSync y un límite que divide la frecuencia de la pantalla (30 en 60 Hz, 60 en 120 Hz) cada fotograma se mantiene 2, 3 o 4 refrescos exactos. No actúa con un generador, Frame Warp o sin VSync. Puede sumar hasta un refresco de latencia. Log: `presents: each frame held` |
| BOGDY_HEAP_KIND_LOCKS | 0 | `1` = un bloqueo por cada tipo de montón de memoria en lugar de uno común |
| BOGDY_DLSS_KEEP_SR | on | `0` = Super Resolution se libera al usar Ray Reconstruction; `auto` = solo si la tarjeta no tiene sitio (menos de 10 GiB de presupuesto o de 1 GiB libre), y se queda si vuelve a hacer falta pronto |
| BOGDY_NV_VRAM_GUARD | 0 | `1` = la guarda de VRAM en NVIDIA: el objetivo de memoria baja antes de pasar del presupuesto de Windows. `auto` = solo con menos de 10 GiB de presupuesto de Windows. Puede repetir cargas de texturas si el presupuesto es muy corto |
| BOGDY_NV_FEED_QUEUES | 0 | `1` = la cola del heap alimentado por escritor se elige por su hilo, con menos bloqueo entre escritores |
| BOGDY_NV_DSTORAGE_PRIORITY | sin definir | prioridad de los hilos que descomprimen (DirectStorage) en NVIDIA |
| BOGDY_NV_DSTORAGE_YIELD_MS | sin definir | pausa de esos hilos entre trozos, en milisegundos |
| BOGDY_NV_CORE_THREADS | sin definir | `main` = el hilo principal del juego en un núcleo propio; `busiest` = los hilos más ocupados |
| BOGDY_NV_SKIP_EMPTY_DRAWS | 0 | `1` = los dibujos y dispatches vacios no se traducen |
