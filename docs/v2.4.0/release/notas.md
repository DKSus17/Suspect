## v2.4.0 · Beer RR en tarjetas con menos memoria

Una actualización sobre la [2.3.0](https://github.com/DKSus17/Suspect/releases/tag/v2.3.0). Lleva todo lo de esa versión, y lo que sigue. Los cambios pasan sus pruebas automáticas. Lo que lleva ✔ también lo hemos visto o medido en el juego, en un Ryzen 5 5600X con una RTX 3070 de 8 GB. Lo demás está hecho, pero falta verlo jugando: si algo va raro, cuéntanoslo.

### Beer RR (reflejos sin filtro)

- **Tarjetas de 8 y 10 GB** — Beer RR se quedaba apagado en ellas, aunque lo encendieras. Para ahorrar memoria, ahí muchas texturas del juego comparten el mismo espacio, y Beer RR no puede usar una textura compartida. Ahora las que necesita tienen su propia memoria, hasta 384 MB. Las demás siguen compartiendo. ✔ En nuestra RTX 3070 de 8 GB funciona en toda la ruta de prueba, de día y de noche, con 178 MB para sus texturas. El motor gasta unos 140 MB más de la memoria de la tarjeta que la 2.3.0 (6,6 GB frente a 6,5). En nueve vistas quietas de esa ruta (el mar, suelo mojado de día y de noche, charcos con lluvia) la imagen es correcta, y los charcos reflejan mejor las ventanas encendidas.
- **Tarjetas de 12 y 16 GB** — Arrancan sin compartir, pero el motor empieza a hacerlo cuando falta memoria. Beer RR podía dejar de funcionar entonces, en mitad de la partida. Ahora conserva sus texturas también ahí.
- **Puede que lo veas sin haberlo encendido** — Los ajustes **PS5 Pro** y **PC de gama alta** traen Beer RR encendido, y **Calidad máxima** también en tarjetas de 10 GB. Con 8 o 10 GB, el motor lo dejaba apagado hasta ahora. Si no te gusta cómo se ve o el juego da tirones, apágalo en **F10 → NVIDIA y escalado** y reinicia.
- **Tarjetas de 6 GB** — Ahí sigue apagado de serie.
- **Fotogramas sin él** — Beer RR podía faltar en algún fotograma cuando el juego estaba ocupado. Debería pasar menos.

**F10 → Funcionando ahora** dice si Beer RR funciona de verdad y, si no, por qué. A resoluciones internas muy altas puede quedarse apagado: elige un modo de DLSS más bajo.

### Rendimiento

- **Procesadores de 6 núcleos y 12 hilos** ✔ — La imagen se graba ahora con seis hilos en vez de cinco. En un Ryzen 5 5600X con una RTX 3070 de 8 GB, a 1080p con DLSS Equilibrado y el trazado de rayos encendido, nuestra ruta de prueba dio 27,5 FPS con este motor y 25,5 con el de la 2.3.0, y el fotograma más lento de cada cien pasó de 68 a 53 ms. Es una pasada de cada uno. Beer RR funcionaba en este; en la 2.3.0 no podía. La generación de fotogramas estaba apagada. Los procesadores con menos de 12 hilos y los de núcleos P y E siguen como estaban. `SUSPECT_SUBRENDER_WORKERS=5` lo deja como antes.

### Generación de fotogramas

- **Automático usa el generador propio del motor** — Donde **Automático** usaba AMD FSR, como en las RTX 20 y 30, ahora usa MVFG, el propio del motor. FSR se quedaba en 2x; si tenías guardado de 3x a 6x, ahora se aplica, salvo con VSync a 60 Hz o menos. Si elegiste AMD FSR por su nombre, lo conservas. Para volver a lo de antes, elígelo como generador de fotogramas (`SUSPECT_FRAME_GENERATOR=fsr`).
- **Espera a que la imagen esté terminada** — La imagen generada podía hacerse mientras la tarjeta aún dibujaba la real o los iconos de encima, y mostrar trozos de un fotograma anterior. Ahora espera.
- **Después de un corte** — No se muestra ninguna imagen generada cuando la cámara salta a otro sitio y el fotograma anterior no sirve.
- Estos dos cambios no afectan a la generación de NVIDIA por Streamline, la habitual en RTX 40 y 50, ni a XeSS.
- **La cámara** — A FSR y a DLSS se les decía que la cámara nunca se mueve. Ahora reciben la cámara con la que se dibujó el fotograma.
- **Automático (VRR) en pantallas de 60 Hz** — Ahí apagaba la generación de fotogramas. Ahora deja tu multiplicador como está. Con la generación de fotogramas encendida, ahí no limita los FPS.
- **Memoria** — Si apagas la generación de fotogramas de NVIDIA mientras juegas, la tarjeta recupera su memoria.
- **La imagen de MVFG** — Cambios para que haya menos motas junto a las líneas pintadas, y en el suelo, la sombra y las líneas bajo un coche rápido. No está resuelto: en nuestra RTX 3070, las imágenes generadas siguen arrastrándose junto al coche al conducir rápido, más cuanto más corre. Si te molesta, elige AMD FSR como generador de fotogramas o apaga la generación de fotogramas.
- **La sombra del coche con AMD FSR** — Se queda debajo del coche.

### Cierres

Son fallos del propio código del juego que han encontrado otros proyectos. No nos hemos topado con todos jugando.

- **El arranque** — Podía acabar en "Game Init".
- **Escenas muy llenas** — El juego apunta en una lista los objetos que ve y nunca miraba si estaba llena. Ahora lo que no cabe se queda fuera de ese fotograma.
- **Al salir de una pausa larga** — Un vehículo podía apuntar su posición cientos de veces durante la pausa, y el juego se cerraba al volver.
- **Misiones** — Un script que preguntaba por un objeto que ya no está cerraba el juego. Ahora sigue. Si después la misión se queda atascada, carga una partida anterior.
- **Esperas en las misiones** — Sin límite de FPS, a los guiones del juego se les decía que va a 1.000 FPS, y uno que cuente sus esperas en fotogramas podía dejarte parado mucho rato. Ahora se les dice 60. Si pones un límite, se les dice el tuyo. `SUSPECT_SCRIPT_RATE=0` lo deja como antes.
- **Interiores, personas y menús** — Otros tres sitios en los que el juego usaba algo que no estaba.
- **La pantalla de título** — La protección contra ese cierre cubre un sitio más.
- **Muchas tareas a la vez** — El juego perdía la cuenta de las que esperaba.
- **Cerrarse tras un fallo** — El juego podía quedarse abierto sin hacer nada. Ahora se cierra en cuanto escribe su informe, en 15 segundos como mucho.
- **Del propio motor** — Se han corregido cuatro fallos de hilos y memoria que podían cerrar el juego o frenarlo.

### Imagen

- **Cuadros oscuros al sol** — Se han corregido dos shaders del juego.
- **Cristales bajo el agua** — Muestran lo que hay detrás, en vez de verse negros.
- **Reflejos** — Los objetos ya no parpadean con otro color en los reflejos por trazado de rayos.
- **Texturas cuando falta memoria** — La que no cabe se queda vacía, y el juego sigue.

### Mandos

- **Mandos de PlayStation** — Una vibración que se perdía por el camino se vuelve a mandar, y también la orden de pararla.
- **Palancas gastadas** — Una palanca que no se queda en el centro ya no hace creer al juego que estás usando el mando.

### Al actualizar

- **Conservas tus shaders y tus partidas.** ✔ Con los shaders de la 2.3.0 de nuestro PC, este motor rehízo 2 de 19.325, y 2 de 88.668 pipelines.
- Actualiza el launcher y el motor.

### Sin confirmar

- **Los arreglos de cierres**: pasan sus pruebas, pero es difícil demostrar que un cierre no va a volver. Si el juego se te cierra, mándanos el ZIP de **Diagnóstico**.
- **Las imágenes generadas**: la espera a la imagen terminada, el corte, la cámara y la sombra del coche con AMD FSR aún están por ver en el juego. MVFG de 3x a 6x no se ha probado.
- **Esperas en las misiones**: no hemos visto en el juego que fuera la causa de las esperas largas.
- **Los FPS**: es una pasada de cada motor en un solo PC. Otros procesadores de 6 núcleos y 12 hilos pueden ganar más o menos.
- **Beer RR en tarjetas de 10, 12 y 16 GB**: solo tenemos una RTX 3070 de 8 GB. Cuéntanos qué pone F10 en **Funcionando ahora**, y cómo se ven el agua, los cristales y el suelo mojado.
- **Para volver a lo de antes**: abre **Ajustes → Todas las opciones → Variables para pruebas** en el launcher, añade `SUSPECT_RR_RAW_SHARED_POOL` con el valor `0` y reinicia el juego.
- **6 GB**: un jugador nos ha dicho que Beer RR le va bien en su RTX 3060 de 6 GB. Si quieres probarlo, usa la variable `SUSPECT_ALIAS_SHARE` con el valor `0`. Entonces ninguna textura comparte memoria, así que el juego gasta mucha más y puede dar tirones. Si te pasa, quítala.
- Lo que en la [2.3.0](https://github.com/DKSus17/Suspect/blob/v2.3.0/docs/v2.3.0/release/notas.md#sin-confirmar) estaba sin confirmar sigue igual: la generación de fotogramas en RTX 40 y 50, el 3x con la generación de NVIDIA en una RTX 30, el modo sin bordes en pantallas ultrapanorámicas, importar con carpetas de verdad, y Linux.

### Instalar

Haz una copia en **Biblioteca → Partidas**. Actualiza primero el launcher y luego, en **Biblioteca → Versiones**, instala el motor **v2.4.0** y comprueba que pone **En uso**. Conserva tu carpeta de AppData: tiene tus partidas, tus ajustes y tus shaders. Para instalarlo a mano, pon `VIctory-Suspect-Engine-2.4.0.zip` junto al launcher nuevo, sin descomprimirlo. Para volver atrás, pulsa **Usar** en la versión que tenías. Los pasos están en `LEEME.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Créditos

Esta versión lleva trabajo e ideas de otros proyectos libres. Gracias a toda su gente. Todos son GPL-3.0-or-later, salvo donde se dice otra cosa.

Nuevo en la 2.4.0:

- **[Darner](https://radicle.network/nodes/oak.radicle.garden/rad:z3ULDktgDAGeQZNxJa1e6gfoNzFzt)**, de trustno1-coder — En la generación de fotogramas: la espera a la imagen terminada, que no haya imagen generada tras un corte y la memoria que se devuelve. El arranque que acababa en "Game Init" y los scripts que preguntan por algo que ya no está.
- **[PengVIn](https://seed.radicle.garden/z2K8fticzSEZb5PF9YDFk2GHY3V3b)**, de PengVIn — La pausa larga, las tareas, los interiores, las personas y los menús. Lo de los interiores le llega de **mythical-larp** y **VIne-xmem**. También la idea de comprobar que una imagen generada usa los datos de su propio fotograma.
- **[LarpCity](https://git.larpcity.xyz/larpcity/larp)**, de gamingwithhomie, con vanya890, Nicolas Ferreira y Tang000010 — Los mandos, los reflejos que parpadeaban y las texturas cuando falta memoria. A partir de trabajo e ideas de Fuad (Battlemage Unified), saurabhbhoir456, ZakME y ZerefDragnee1l.
- **VODKA**, de skuzadev y sus colaboradores — Las escenas muy llenas, de grosterr y sanleesam.
- **[Clancy](https://github.com/ka1qux/clancy-larp)**, de ka1qux — Las entradas del juego sin tipo.
- **[Mandy](https://git.leonida.now/leonida/mandy)**, de OreoFR — Tres fallos de hilos y memoria, a partir de trabajo de skuzadev, twinsticks y Tequila.
- **[DropItLikeItsHot](https://github.com/RicerBoy/DropItLikeItsHot)**, de ParkerMcI — El juego que se cierra tras un fallo.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** — Que Beer RR lea las imágenes correctas, de ntsthay, traído por LaciaMemeFrame (855), buscar menos los huecos libres, de black-reaper000 (678), y MVFG con Wine, de voiceovarian1-max (df51fb4).
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)** y **[Coroq](https://git.gtahub.st/InternalEXE/coroq)**, de sus colaboradores — Los cristales bajo el agua. De Coroq, también los FPS que se dicen a los guiones.
- **[Whiskey](https://github.com/nerofrizzy/Whiskey)**, de frizzynero, y **[NEAT](https://github.com/clemthohere/NEAT-Xbox-compatibility-layer)**, de clemthohere — Los cuadros oscuros al sol.

De la 2.3.0:

- **[Tequila](https://github.com/recompdev/tequila)**, de recompdev — El reparto de la iluminación, el arranque que se queda parado, el realce de las texturas, la protección del paracaídas y parte de la generación de fotogramas por encima de 2x.
- **Coroq 1.5.1**, derivado de Kelvaroq, de los colaboradores de Kelvaroq — El movimiento para la generación de fotogramas en RTX 40 y 50, las luces con DLSS 5, los datos que llegan tarde, las teclas especiales, la memoria que se vuelve a pedir y tres arreglos del launcher.
- **[Polka](https://github.com/tomk134/polka)**, de tomk134 — La protección contra el cierre en la pantalla de título y la barra de progreso que va por el trabajo.
- **larp-more-better** y sus colaboradores — El motor en el que se basa el nuestro. De sus pull requests: voiceovarian1-max y mattebad (779), brunofgmag (766 y 769), duykamke (822), davemathews12 (791, 792 y 796) y Amelo32, que encontró la causa del fallo del ritmo de fotogramas.
- **VODKA** — El reparto de la iluminación, con el trabajo de @uttogg y recompdev, y la regla de la espera de Reflex.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, de letilav0 (MIT) — El menú de mods, con nuestro nombre y colores.

El trabajo de las versiones anteriores mantiene sus créditos: Fidelity de 808squigg, larp-frontier de CuddlyBlanket, Jaxe, larp-huang, RenoDX y openNR de clshortfuse, y VI-Ultrawide de outcome.

GPL-3.0-or-later · VISE 0.9.5 de letilav0 (MIT) · Todos los créditos están en [NOTICE.md](https://github.com/DKSus17/Suspect/blob/v2.4.0/engine/NOTICE.md)
