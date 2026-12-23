## v2.1.0 · Ajuste automático, códigos de ajustes y copias de partidas

Casi todo lo nuevo lo hemos comprobado con pruebas automáticas. En una RTX 3070 hemos probado además dentro del juego, con un guion, el arranque, el monitor, F9, F10, el ajuste automático, los códigos, la comparación y la búsqueda de la opción que estropea la imagen. El resto está sin probar jugando. Al final está lo que nadie ha confirmado todavía.

### Nuevo

- **Ajuste automático** — F10 → **Optimizar mi PC**. Elige los FPS que quieres, quédate quieto en un sitio tranquilo y pulsa **Empezar**. En uno a tres minutos el juego mide tus ajustes y prueba otros modos de escalado y otras distancias de dibujado. La imagen se para un momento varias veces. Cuenta solo los fotogramas del juego, nunca los generados. Al terminar vuelven tus ajustes, y no se guarda nada hasta que pulses **Aplicar**. Si esos FPS no se alcanzan, lo dice. El resultado vale para ese sitio: una calle con mucha gente puede ir más lenta.
- **Ajustes con un código corto** — Copia los tuyos, o usa los de otra persona, en F10 → **Pantalla** o en el launcher, en **Ajustes → Presets y copias**. Ves los cambios antes de aplicarlos y puedes deshacerlos. El código no lleva resolución, límite de FPS, VSync, HDR, límite de memoria, DLSS 5, idioma ni controles.
- **Antes y después en una imagen** — Prepara un cambio en F10, quédate quieto y pulsa **Comparar** en **Benchmark**. En unos 12 segundos tienes una imagen con media escena antes y media después, el mismo sitio ampliado y los FPS de cada una. Se guarda con tus capturas. Después, F3 cambia entre las dos mientras juegas; puedes elegir otra tecla, o ninguna, en **Monitorización**. La generación de fotogramas y lo que pide reiniciar no se pueden comparar.
- **Buscar qué opción estropea la imagen** — F10 → **Imagen**. Ve donde algo se ve mal y empieza. El juego cambia unas pocas opciones cada vez y te pregunta si se ve mejor. Solo señala una opción cuando se ha visto mejor dos veces. Solo encuentra lo que viene de una o dos de las opciones que puede probar sin reiniciar. No se guarda nada hasta que tú elijas.
- **Copias de tus partidas** — El launcher hace una al terminar cada sesión con algo nuevo, también si el juego se cerró solo. Están en **Biblioteca → Partidas**, por días. Al volver a una vuelven también los ajustes del juego de ese momento, y antes se guarda una copia de lo que tienes ahora. Las copias están en el mismo disco: guarda otra en otro sitio si quieres protegerte de un disco roto.
- **Preparar los shaders sin ti** — En Jugar, pulsa el nombre de tu tarjeta gráfica y luego **Preparar shaders ahora**. Al acabar puede avisarte o apagar el PC, tras 60 segundos que puedes cancelar. Solo lo apaga si todo se ha guardado. Crea los shaders que hacen falta hasta el menú del juego; el resto se crea al jugar.
- **Sonido 5.1 y 7.1** — Con altavoces 5.1 o 7.1, el juego casi siempre usa solo los dos delanteros. Ahora el motor puede pedirle también el central, el subwoofer y los envolventes. Primero elige tus altavoces en Windows: Windows+R, `mmsys.cpl`, **Reproducción → Configurar**. Después elige **Salida de sonido → Envolvente (5.1 / 7.1)** en F10 → **Juego** o en los ajustes del launcher, y vuelve a abrir el juego. Si no lo eliges, el sonido es el de la 2.0.1. Hace falta un altavoz central de verdad: si faltan las voces, vuelve a **El del juego**. F10 y F9 en Desarrollador enseñan lo que suena de verdad.
- **Kerosene 0.14.0** — Otro menú de mods, de ACDevkit, como descarga opcional en **Mods** (10 MB, desde el GitHub de su autor). Solo para el modo historia. Necesita SUSPECT Menu en el motor y se instala desactivado. La generación de fotogramas puede no funcionar con él. Aún no lo hemos probado en el juego.

### Cambios

- **Teclas** — **Restaurar teclas** vuelve a la distribución Estándar y **Tus teclas de 1.x** recupera aquellas, también si ya habías actualizado. Elegir una distribución en el launcher ahora sustituye las teclas guardadas en F10. Los dos menús dicen para qué ajuste de controles del juego es cada distribución. R recarga en la distribución Clásica.
- **Alt en los minijuegos** — Mientras mantienes Alt, el stick derecho se queda donde lo dejas con el ratón. Dos toques lo dejan así sin mantener la tecla; otros dos devuelven la cámara.
- **DLSS 5 Neural Rendering (experimental)** — El modelo recibe ahora una imagen normal de pantalla en lugar de la luz HDR del juego sin convertir. Sigue necesitando un archivo de NVIDIA que no viene incluido. Un motor nuevo coge los archivos del modelo que pusiste en uno anterior. DLSS 5 no es el escalador DLSS: puedes apagar solo DLSS 5 y DLSS sigue funcionando.
- **DLSS 5, una segunda forma (experimental)** — F10 → **NVIDIA y escalado** → **Dónde trabaja Neural Rendering**. **La luz del juego**, la que viene por defecto, trabaja antes de la exposición y los colores del juego. **La imagen terminada** trabaja sobre la imagen tal como la ves: pruébala si con la primera se ven mal los colores o las luces. También puede cambiar la interfaz del juego. Pide reiniciar. Aún no hemos visto ninguna de las dos en una RTX 50: dinos cuál se ve mejor.
- **Modos de imagen** — Cada uno dice qué hace con tu resolución antes de elegirlo. Tres de ellos ponen 2560×1440, y te lo avisan; los demás mantienen la que elegiste.
- **Monitor** — El juego ahora se abre en el monitor elegido en el launcher. Antes solía salir en el principal. Pasar a ventana con Alt+Intro también se mantiene en el siguiente arranque.
- **HDR** — **Blanco de papel HDR** cambia al momento también el HUD y los menús. **Brillo máximo HDR** puede volver al valor de tu pantalla sin reiniciar.
- **Opciones** — F10 y el launcher ya no ofrecen lo que no hace nada en este motor, y dicen cuándo una opción necesita otra o una tarjeta NVIDIA. **Shaders sustituidos** ya no está: con él activado, el juego podía no arrancar.
- **Botón de la caché de NVIDIA** — Ya no borra los shaders del juego.
- **Memoria** — El launcher te avisa cuando quedan libres menos de unos 18 GB entre la memoria y el archivo de paginación. Puedes jugar igualmente. Si Windows rechaza leer un archivo por falta de memoria, el motor espera y lo intenta otra vez.
- **Carga en tarjetas con poca memoria** — Mientras carga, el juego puede usar toda la memoria reservada para sus texturas. A cambio puede dar tirones.
- **Primera partida** — El juego espera ahora a los shaders del suelo y de tres detalles de los personajes que se dibujan una sola vez. Antes esas partes podían quedarse sin dibujar.
- **Ray Reconstruction** — Conserva los datos de la vista principal cuando hay un espejo o el cristal de una puerta en pantalla.
- **Beer RR** — En tarjetas de 8 y 10 GB no llegaba a funcionar, aunque F10 lo diera por activado. F10 dice ahora si funciona de verdad y, si no, por qué. En esas tarjetas sigue apagado y ves los reflejos normales. Hay una forma de probarlo: está en **Sin confirmar**.
- **Iconos con la generación de fotogramas** — Los iconos que flotan sobre los sitios del mundo iban medio paso por delante de la imagen y parecía que saltaban. Ahora se mueven con ella. Lo hemos visto en el juego, en una RTX 3070, con FSR y MVFG a 2x. Con la de NVIDIA por Streamline y con XeSS no cambia nada: ahí la interfaz la colocan ellos.
- **Beer RR con la generación de fotogramas** — Con los dos encendidos a la vez, Ray Reconstruction podía apagarse a los pocos fotogramas y la imagen dejaba de ser estable. Pasaba con todos los generadores menos el de NVIDIA por Streamline y XeSS. Corregido y repasado con pruebas automáticas; aún no lo hemos visto jugando.
- **HUD en pantallas ultrapanorámicas** — **Posición del HUD**, en F10 → **Juego**, muestra dónde está de verdad, y puedes elegir **Centrado** directamente.
- **Linux (experimental)** — El launcher arranca los motores 2.x con sus propios ajustes y su propia caché de shaders. Antes de JUGAR dice qué falta, con el comando de tu distribución. `victory-suspect-launcher --doctor` muestra lo que necesita un informe, sin carpetas ni tu nombre de usuario. El trazado de rayos en tarjetas NVIDIA tiene cambios en pruebas.

### Sin confirmar

- **DLSS 5** no se ha visto en una RTX 50 con estos cambios. No sabemos si quitan las luces quemadas y los colores raros.
- **Sombras con la generación de fotogramas**: la sombra de algo que se mueve sale borrosa o doble en los fotogramas generados, y puede parecer que salta. Si te molesta, apaga la generación de fotogramas en F10. Los iconos pueden saltar todavía con la de NVIDIA por Streamline y con XeSS.
- **Los cuadros rosas y el parpadeo de noche** pueden seguir ahí. Ha cambiado el orden en que se dibujan las ventanas lejanas y los reflejos de noche; aún no sabemos si eso cambia el parpadeo.
- **Generación de fotogramas de NVIDIA en RTX 40 y 50**: los fotogramas salen ahora por una cola propia, para que haya menos tirones. No la hemos probado en ninguna RTX 40 ni 50: dinos si va mejor o peor. Para volver a la de antes, añade en el launcher, en **Ajustes → Todas las opciones → Variables para pruebas**, la variable `SUSPECT_SL_PRESENT_QUEUE` con el valor `0` y reinicia el juego.
- **Cambiar el escalado o la resolución jugando, en tarjetas de 8 GB**: alguna vez los FPS pueden caer a 2 o 3 y quedarse ahí. También puede pasar al buscar la opción que estropea la imagen. Si te pasa, cierra el juego y ábrelo otra vez. Hemos cambiado cómo se suelta la memoria y no ha vuelto a salir en nuestra última prueba, pero no lo damos por arreglado.
- **Los minijuegos** siguen necesitando Alt. No sabemos si todos se pueden terminar con teclado y ratón.
- **Tarjetas de 6 a 8 GB**: nos falta saber si la carga termina sin que el juego se cierre.
- **Beer RR en tarjetas de 8 y 10 GB**: solo lo hemos visto funcionar en una RTX 3070 de 8 GB, sin movernos, a 1080p con DLSS en Calidad. No lo hemos visto con lluvia, junto al mar, conduciendo ni en una tarjeta de 10 GB. Para probarlo, añade en el launcher, en **Ajustes → Todas las opciones → Variables para pruebas**, la variable `SUSPECT_RR_RAW_SHARED_POOL` con el valor `1`, enciende Beer RR y reinicia el juego. Dinos qué pone F10 en **Funcionando ahora** y cómo se ven el agua, los cristales y el suelo mojado, mejor con una captura. Para volver a los reflejos normales, quita la variable y reinicia.
- **Sonido 5.1 y 7.1**: no lo hemos oído en altavoces de verdad. Dinos qué pone F9 y por qué altavoces suena.
- **Linux**: nadie ha probado todavía la 2.1.0 allí.
- **El primer arranque** con la caché vacía sigue siendo largo: media hora o más.

### Instalar

Haz una copia en **Biblioteca → Partidas**. Actualiza primero el launcher y después usa **Biblioteca → Versiones** para instalar el motor **v2.1.0**. Comprueba que pone **En uso**. Conserva la carpeta AppData: ahí están tus partidas, tus ajustes y tus shaders. Para instalarlo a mano, pon `VIctory-Suspect-Engine-2.1.0.zip` junto al launcher nuevo, sin descomprimirlo. Para volver, pulsa **Usar** en la v2.0.1. Los pasos están en `LEEME.txt`.

[Discord](https://discord.gg/fN5pAaDZgJ) · [Fluxer](https://fluxer.gg/JFDI8D1K) · [Patreon](https://www.patreon.com/suspectproject)

GPL-3.0-or-later · larp-more-better v0.8.1, con arreglos posteriores suyos y de VODKA v0.9.0 · VISE 0.9.5, de letilav0 (MIT) · NOTICE.md
