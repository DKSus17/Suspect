## v2.3.0 · Generación de fotogramas, luces rotas y ajustes de otros launchers

Aquí está todo lo que cambia desde la 2.2.1. Los cambios pasan sus pruebas automáticas. Lo que lleva ✔ también lo hemos visto en el juego, en una RTX 3070 de 8 GB. Lo demás está hecho, pero falta verlo jugando: si algo va raro, cuéntanoslo.

### Imagen

- **Luces rotas en procesadores de 8 núcleos o más** ✔ — En estos PC el motor prepara la iluminación en varias partes a la vez, y unas podían pisar los datos de otras. Un jugador nos mandó una imagen con cuadros y la luz mal. Ahora cada parte tiene sus propios datos y espera a la que necesita. Hemos hecho que nuestro PC trabaje como uno de 8 núcleos, y la imagen sale bien de día y de noche. Fue en un solo sitio del mapa: si todavía ves luces raras, usa la variable `SUSPECT_LIGHTING_SPLIT` con el valor `0` y dínoslo.
- **Sin bordes en pantallas ultrapanorámicas** — Una imagen 16:9 en una pantalla 21:9 o 32:9 perdía hasta la mitad de sus columnas y se veía borrosa. Ahora la ventana toma la forma de la imagen, con negro alrededor. Si G-SYNC, VRR o la latencia van peor, vuelve a lo de antes con la variable `SUSPECT_BORDERLESS_FIT` y el valor `0`. Con `1` lo hace también en pantallas 16:10 y 3:2.
- **Texturas que chispean con DLSS, FSR o XeSS** — El juego realza sus texturas para la Series S, y el escalador las vuelve a realzar. Con un escalador puesto, el motor quita el realce del juego. Si habías elegido un valor en **Ajuste del nivel de textura**, se queda el tuyo.
- **DLSS 5** — Las lámparas, los carteles y las balizas mantienen su brillo de noche. Antes, el renderizado neuronal podía dejarlos grises.

### Generación de fotogramas

- **RTX 40 y 50** — La generación de fotogramas de NVIDIA recibía el movimiento de la imagen en una unidad equivocada, y era como si nada se moviera. Lo que va rápido, como los coches y lo que está cerca de la cámara, dejaba un rastro en los fotogramas generados. Está corregido en la vía que estas tarjetas usan de serie. No tenemos ninguna RTX 40 ni 50: cuéntanos cómo se ve. Para comparar con la 2.2.1, usa la variable `SUSPECT_FG_MVEC_NORMALIZE` con el valor `1`.
- **3x y 4x en RTX 20 y 30** — Siguen necesitando un MFG Unlocker externo, que no va incluido. Si el driver rechaza un multiplicador, el motor baja ahora de uno en uno, y lo vuelve a intentar cuando lo pides. Quedarse corto de memoria en la tarjeta ya no deja un fotograma sin generar.
- **Bandas negras y exposición** — Cuando la imagen lleva bandas negras o un ajuste de exposición, la generación de fotogramas recibe una imagen sin la interfaz que coincide con el fotograma. Es para la de NVIDIA a través de Streamline.
- **Ritmo de fotogramas automático (VRR)** — Ahora funciona. Mantiene los fotogramas justo por debajo del refresco de tu pantalla. Con generación de fotogramas, baja el multiplicador antes que dejar el juego por debajo de 30 FPS propios, así que en una pantalla de 60 Hz la apaga.

### Cierres y carga

- **Pantalla de título** — Arreglado un cierre que tenían algunos PC en la pantalla de título, cuando el juego buscaba algo que no está en sus tablas.
- **Misión del paracaídas** — La protección contra el cierre en la parte del paracaídas de una misión viene ahora encendida.
- **Un arranque que se queda parado** — Si no se mueve nada durante 240 segundos mientras se crean los shaders, el juego sigue sin los que están atascados. A un PC lento que los sigue creando no se le corta.
- **Barra de progreso de los shaders** — Va por el trabajo que queda y no por el número de shaders. Los largos se hacen primero, y por eso la barra casi no avanzaba y el tiempo que quedaba salía demasiado alto al principio.
- **Memoria** — El motor devuelve la memoria que ya no usa, y vuelve a pedirla cuando Windows se la ha negado.
- **Datos que llegan tarde** — Si la pantalla pide un fotograma antes de que el juego haya enviado sus datos, el motor los envía primero. Antes, ese fotograma se dibujaba con datos de dos o tres fotogramas atrás.

### Jugar

- **Mayúsculas cinco veces** — Windows ya no abre su pregunta de las teclas especiales encima del juego. Tus ajustes de Windows no cambian.
- **Botón Vista** — Una pulsación corta de Vista en el mando se nota también con pocos FPS.
- **Beer RR** — Sigue encendido cuando cambias la calidad mientras juegas, si cabe en la memoria de la tarjeta.

### Launcher

- **Importar de otro launcher** — En **Ajustes**. Trae tus opciones y teclas de VODKA, Tequila, larp-more-better, VIctory Bogdy, Coroq y Kelvaroq. Los busca en tu PC, o eliges tú una carpeta o un archivo. Ves cada cambio antes de hacerlo, puedes dejar fuera los gráficos o los controles, y puedes deshacerlo. Los archivos del otro launcher solo se leen. Lo que aquí no tiene igual se enseña y no se trae.
- **Procesadores Intel de 13.ª y 14.ª generación** — El launcher te avisa si el tuyo no tiene el microcódigo que corrige su inestabilidad. Sin él los juegos pueden cerrarse solos, sobre todo al crear los shaders.
- **Instalar con un antivirus** — Si un antivirus retiene un archivo, la instalación o la actualización espera y sigue, y no empieza otra vez desde cero.

### Al actualizar

- **Conservas tus shaders y tus partidas.** ✔ Se vuelven a crear muy pocos shaders: 27 de más de 83.000 en nuestra prueba.
- Actualiza el launcher y el motor. La barra de progreso necesita los dos.

### Sin confirmar

- **Importar**: lo hemos probado con archivos hechos por nosotros. No lo hemos probado con carpetas de verdad de VODKA, VIctory Bogdy, Coroq ni Kelvaroq. Si algo llega mal, dinos qué launcher y qué versión.
- **Idiomas del launcher**: los textos nuevos en idiomas distintos del inglés y el español son traducciones automáticas.
- **3x en una RTX 30**: otros motores quitan la espera de Reflex del driver cuando hay un MFG Unlocker, para que los fotogramas salgan más regulares. A cambio, los controles responden más tarde. Aquí se queda puesta. Para probarlo, abre **Ajustes → Todas las opciones → Variables para pruebas** en el launcher, añade `SUSPECT_SL_REFLEX_SLEEP` con el valor `auto`, quita VSync y los límites de FPS y reinicia el juego. Cuéntanos cuál va mejor.
- **DLSS 5 en RTX 50** y **Linux**: no hemos visto la 2.3.0 ahí.
- Lo que en la [2.2.1](https://github.com/DKSus17/Suspect/releases/tag/v2.2.1) estaba sin confirmar y no se nombra aquí, sigue igual.

### Instalar

Haz una copia en **Biblioteca → Partidas**. Actualiza primero el launcher y luego, en **Biblioteca → Versiones**, instala el motor **v2.3.0** y comprueba que pone **En uso**. Conserva tu carpeta de AppData: tiene tus partidas, tus ajustes y tus shaders. Para instalarlo a mano, pon `VIctory-Suspect-Engine-2.3.0.zip` junto al launcher nuevo, sin descomprimirlo. Para volver atrás, pulsa **Usar** en la versión que tenías. Los pasos están en `LEEME.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Créditos

Esta versión lleva trabajo e ideas de otros proyectos libres. Gracias a toda su gente:

- **[Tequila](https://github.com/recompdev/tequila)**, de recompdev (GPL-3.0-or-later) — El reparto de la iluminación, el arranque que se queda parado, el realce de las texturas, la protección del paracaídas y parte de la generación de fotogramas por encima de 2x.
- **[Coroq 1.5.1](https://git.gtahub.st/InternalEXE/coroq)**, de los colaboradores de Coroq, derivado de Kelvaroq, de los colaboradores de Kelvaroq (GPL-3.0-or-later) — El movimiento para la generación de fotogramas en RTX 40 y 50, las luces con DLSS 5, los datos que llegan tarde, las teclas especiales, la memoria que se vuelve a pedir y tres arreglos del launcher.
- **[Polka](https://github.com/tomk134/polka)**, de tomk134 (GPL-3.0-or-later) — La protección contra el cierre en la pantalla de título y la barra de progreso que va por el trabajo.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — El motor en el que se basa el nuestro. De sus pull requests: voiceovarian1-max y mattebad (779), brunofgmag (766 y 769), duykamke (822), davemathews12 (791, 792 y 796) y Amelo32, que encontró la causa del fallo del ritmo de fotogramas.
- **VODKA**, de skuzadev y sus colaboradores (GPL-3.0-or-later) — El reparto de la iluminación, con el trabajo de @uttogg y recompdev, y la regla de la espera de Reflex.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, de letilav0 (MIT) — El menú de mods, con nuestro nombre y colores.

El trabajo de las versiones anteriores mantiene sus créditos: Kelvaroq-Resurrectum, Fidelity de 808squigg, PengVIn, larp-frontier de CuddlyBlanket, LarpCity, Darner, Jaxe, larp-huang, RenoDX y openNR de clshortfuse, y VI-Ultrawide de outcome.

GPL-3.0-or-later · VISE 0.9.5 de letilav0 (MIT) · Todos los créditos están en [NOTICE.md](https://github.com/DKSus17/Suspect/blob/v2.3.0/engine/NOTICE.md)
