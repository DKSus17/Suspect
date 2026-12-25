## v2.2.1 · Calidad máxima, reflejos y arreglos al guardar

La 2.2.0 no llegó a salir en GitHub y esta versión la sustituye. Aquí está todo lo que cambia desde la 2.1.0. Si ya tenías la 2.2.0, ve a **Si ya tenías la 2.2.0**.

Lo que lleva ✔ lo hemos visto en el juego, en una RTX 3070 de 8 GB. Lo demás está hecho, pero falta verlo jugando: si algo va raro, cuéntanoslo. Al final está lo que nadie ha confirmado todavía.

### Partidas guardadas

- **Guardar mientras otro programa mira la partida** — Windows no deja terminar un guardado si otro programa, como un antivirus o una copia de seguridad, tiene abierto uno de sus archivos. Ese guardado se perdía. Ahora el motor lo vuelve a intentar durante un segundo. Si el otro programa tarda más, el guardado falla como antes y te queda el anterior.
- **La página Partidas con el juego abierto** — El launcher miraba también dentro de la partida que el juego estaba guardando, y ese guardado se podía perder. Ya no la toca.
- Un guardado que ya se perdió no vuelve. En **Biblioteca → Partidas** tienes las copias que hace el launcher al terminar cada sesión.

### Imagen

- **Calidad máxima** ✔ — Un preset nuevo, en F10 → **Pantalla** → **Preset gráfico** y en el launcher, en **Ajustes → Presets y copias**. Pone la mejor imagen que cabe en la memoria de tu tarjeta. Baja los FPS: en nuestra RTX 3070 a 1080p, de 25-30 a unos 20. Solo lo tiene quien lo elige, y se aplica al volver a abrir el juego.
  - **Hasta 8 GB**: casi todo en alto, sombras de farolas, DLSS en Calidad y árboles enteros desde más lejos. Apaga la generación de fotogramas, porque gasta memoria.
  - **De 10 a 12 GB**: casi todo en ultra, texturas más finas a lo lejos, más distancia de dibujado y generación de fotogramas a 2x. Con más de 10 GB, también Beer RR.
  - **16 GB o más**: además, la luz indirecta en ultra y todavía más distancia.
  - Mira la memoria de la tarjeta, no su potencia. En una tarjeta de 12 GB poco potente puede ir lento.
- **Luz al girar la cámara** — El motor calcula de otra forma la luz de lo que acaba de aparecer en pantalla. Es para quitar el rastro oscuro con puntos brillantes que dejan las personas, los coches y los marcos de las puertas.
- **Agua, suelo mojado y coches con Ray Reconstruction** — Ray Reconstruction recibe ahora la superficie del agua, la capa mojada del suelo y el barniz de los coches. También sabe cómo se mueve lo que se refleja. Los reflejos deberían verse más nítidos y estables cuando te mueves. El suelo mojado con relieve puede verse algo más suave, para que no chispee.
- **Beer RR** — Los brillos muy fuertes se quedan brillantes en los reflejos, en vez de pasar a negro. El borde entre lo que refleja y lo que no es más suave. Solo cambia si usas Beer RR.
- **Reflejos de vallas y hojas** — Cada punto del reflejo usa su propia textura y no la del punto de al lado. Es para que no parpadeen cuadros en los cristales.
- **Árboles lejanos y flores** — Dos cambios para que no desaparezcan durante un instante, los árboles a lo lejos y las flores cerca de ti.
- **Sombra del sol con trazado de rayos** — Lo que está quieto ya no se trata como si se moviera. Es para quitar los puntos de la sombra de vallas y muros cuando mueves la cámara.
- **Sombras de farolas y lámparas** ✔ — De noche, los setos y las plantas proyectan su sombra con la luz de las farolas. **Calidad máxima** las enciende. También puedes elegirlas sueltas en el launcher, en **Ajustes → Todas las opciones → Sombras locales con trazado**: ponlas en Media o más y reinicia el juego. En la 2.1.0 el motor no las dejaba subir. En nuestras pruebas bajan los FPS hasta un 20 % más o menos, según el sitio. Si ya las tenías en Media o más, ahora funcionan de verdad y puedes notar ese coste. El modo de imagen **PS5 Pro** las pone en Alta: si lo usas, o lo usaste antes, pueden encenderse solas al actualizar, y gastan hasta unos 370 MB más de la memoria de la tarjeta. Para quitarlas, pon esa opción en Baja y reinicia el juego.
- **Pelo** — Con pocos FPS, unos 30, el pelo podía verse gris o de otro color durante un instante. El motor coge ahora sus colores en el momento justo para evitarlo.
- **Texturas con DLSS, FSR o XeSS** — En tarjetas de 12 GB o más, el juego carga las texturas para el tamaño de tu pantalla, y no para la imagen más pequeña que se escala después. Los carteles, las fachadas y el suelo deberían verse más nítidos a media distancia. Con menos memoria no cambia.
- **Preset PC de gama alta** — Ocultaba más objetos pequeños que el propio juego y ponía las texturas más borrosas. Ahora deja esos dos valores como los tiene el juego. Si ya lo usabas, tienes que elegirlo otra vez: mira **Al actualizar**.
- **Iluminación global RT ultra** — Calcula la luz indirecta con más detalle y gasta más. Hay que poner también **Iluminación global** en Ultra. Si ya la tenías así, puedes perder FPS.
- **4K nativo o más** — La luz indirecta se calcula para toda la pantalla. Antes podían quedar zonas sin ella.
- **Teléfono** — El juego reiniciaba el brillo de la escena al sacar o guardar el móvil. El motor lo mantiene.
- **HDR** — El motor busca también en HDR10 la imagen sin la interfaz, como ya hacía sin HDR. Frame Warp la necesita: en la 2.1.0 no hacía nada en HDR10. También es para que la generación de fotogramas no deforme la interfaz.
- **DLSS 5** — Tiene una opción nueva, **Estilo de Neural Rendering**, en F10 y en el launcher: Estándar, Natural o Cinematográfico. En la 2.1.0 siempre era Cinematográfico, que apaga los colores, y sigue siendo el que viene puesto. Si lo ves demasiado fuerte, prueba **Estándar**. El estilo y la fuerza cambian mientras juegas, sin reiniciar. En una RTX 20, 30 o 40, espera más tiempo cuando a la tarjeta le falta memoria, en vez de encenderse y apagarse. En una RTX 50, espera mientras a Windows le quedan menos de 4 GB de memoria por dar, y F10 lo dice: un archivo de paginación más grande hace sitio. Ahí la imagen también puede cambiar al actualizar, porque el estilo se aplica ahora desde el principio. El modelo de NVIDIA para las RTX 50 viene ya con el motor. No tenemos ninguna RTX 50: si tienes una, confírmanos cómo se ve, por favor. Una RTX 20, 30 o 40 necesita la compilación openNR de ese archivo, `nvngx_dlssnr.dll`, que no es de NVIDIA y no viene incluida. DLSS 5 está apagado hasta que lo enciendes.

### Generación de fotogramas

- **Sombra doble y arrastre al conducir** — Un cambio para que la sombra de lo que se mueve no salga doble y la imagen no deje un arrastre al conducir. Actúa solo con la generación de fotogramas FSR de AMD. La sombra de las piernas, junto al pie, puede seguir saliendo doble. Cuesta entre 0,4 y 1 ms por fotograma en una RTX 3070.
- **Iconos que saltan** — Un cambio para que los iconos no den saltos en los fotogramas generados.

### Velocidad y memoria

- **Caída a 2 FPS** ✔ — Arreglada. En tarjetas de 8 GB, al cambiar el escalado o la resolución jugando, los FPS podían caer a 2 y quedarse ahí. Lo hemos visto en el juego, en una RTX 3070 de 8 GB: el motor movió su memoria ocho veces y los FPS volvieron a unos 30 todas ellas.
- **Tarjetas de 8 GB** — El motor pide a Windows que le guarde parte de la memoria de la tarjeta. También protege la que usa para dibujar y conserva un poco más las texturas que acaba de soltar. Es para que haya menos tirones.
- **Texturas y edificios al conducir** — El motor lee los archivos en el orden en que los pide el juego, y ya no cede el paso a otros programas en el disco. Deberían aparecer antes cuando vas rápido.

### Al jugar

- **Minijuegos sin Alt** — Al abrir cerraduras y coches, hacer un puente, abrir cajas fuertes y pescar, el ratón mueve por sí solo el stick derecho. Al terminar vuelve a la cámara. Con el taladro, los botones del ratón aprietan poco a poco; en el gimnasio cuenta cada clic. Alt sigue funcionando. Si la cámara deja de seguir al ratón fuera de un minijuego, dinos dónde.
- **Cierres del juego** — El motor atrapa ahora cuatro fallos conocidos que cerraban el juego: dos al cargar o dibujar objetos y dos en las misiones. Si pasa en una misión, el juego sigue, pero la misión puede quedarse atascada. En ese caso vuelve a una partida anterior.
- **Ruedas de armas y de radio al conducir con teclado** — Con la rueda abierta, los botones del ratón hacen lo que indica la pantalla.
- **Marcas en el mapa** — La marca se pone donde está el cursor.
- **Fotos del móvil** — En algunas resoluciones salían torcidas. El motor las lee ahora como las guarda la tarjeta gráfica.
- **Frame Warp con mando** — Sigue también el stick derecho de los mandos de PlayStation y de otros que no son de Xbox.

### Launcher

- **Cuando el antivirus quita el menú de mods** — El launcher lo dice en **Jugar** y en **Mods**, con el nombre del archivo. Antes seguía diciendo que el menú estaba encendido. El juego arranca sin el menú. El launcher no lo vuelve a poner en cada arranque, para que el antivirus no salte cada vez. Lo intenta solo de vez en cuando; para intentarlo ya, pulsa **Ponerlo ahora** en **Mods**. No desactives el antivirus: dínoslo. Lo hemos probado quitando el archivo a propósito, no con un antivirus de verdad.
- **Cuando el antivirus quita el launcher nuevo** — Si pasa al actualizar, vuelve el launcher que tenías. Vale para las actualizaciones que hagas desde la 2.2.1.
- **Buscar DLSS 5 en este PC** — Un botón nuevo en **Gráficos → Ajustes NVIDIA**, que sale mientras falta el archivo de DLSS 5. Una RTX 50 no debería necesitarlo, porque el archivo de NVIDIA viene con el motor. Es para las RTX 20, 30 y 40, que necesitan la compilación openNR. Si ya tienes ese `nvngx_dlssnr.dll` en el PC, el launcher lo busca en Descargas, Escritorio, Documentos, tus juegos de Steam y Epic, las carpetas de NVIDIA y del driver, y tus otras versiones del motor. Comprueba que es justo el que necesita tu tarjeta, lo copia a su sitio y te dice qué opción elegir. El archivo de NVIDIA y la compilación openNR se llaman igual, pero el launcher no acepta uno por otro. Tu copia se queda donde estaba, no se descarga nada y nada sale de tu PC. Si no lo encuentra, te ofrece abrir el canal de DLSS 5 de la comunidad, en Fluxer. El launcher lo busca solo al abrirse, y también puedes soltar el archivo, su ZIP o su carpeta en la ventana.
- **DLSS y Reflex, incluidos** — DLSS, Ray Reconstruction, la generación de fotogramas de NVIDIA y Reflex vienen con el motor: no hay que descargar ni importar nada. Con el modelo de DLSS 5 son 13 archivos, contando las licencias de NVIDIA. Van sin modificar y con la licencia de NVIDIA. El ZIP del motor pesa unos 371 MB (389 millones de bytes).

### Pantalla y otras cosas

- **Escala de Windows por encima del 100 %** — El juego usa los píxeles reales de tu pantalla. Debería verse más nítido, y G-SYNC y VRR deberían poder activarse. En ventana, el juego se ve más pequeño que antes.
- **Resolución del monitor** — Si eliges la de tu monitor y el juego no puede dibujarla, como 1366×768, 1600×900 o 2880×1800, usa la mayor que quepa. El launcher dice cuál.
- **3840×1080** — Puedes elegirla en F10 y en el launcher.
- **Pantallas ultrapanorámicas** — Las imágenes de carga se ven enteras, con los lados en negro, en vez de cortadas.
- **Pantallas que rechazan HDR10** — El juego pasa a SDR en vez de verse gris, y F10 dice por qué.
- **Códigos de ajustes** — Los que ya tenías siguen valiendo. Uno hecho en la 2.2.1 puede no abrirse en la 2.1.0.
- **Comunidad** — Estamos solo en [Fluxer](https://fluxer.gg/yH120KAu). El launcher y la página llevan allí. La opción que muestra en tu perfil de Discord que estás jugando sigue igual.

### Al actualizar

- **Conservas tus shaders** — Se vuelven a crear muy pocos: menos de cien en nuestra prueba con la 2.2.0. No hay que repetir la preparación larga.
- **Si usabas el preset PC de gama alta, elígelo otra vez** — Basta con una vez. Tus ajustes guardan los dos valores de antes, y por eso el preset aparece como **Personalizado** hasta que lo eliges de nuevo. Si ya lo hiciste en la 2.2.0, no hace falta.

### Si ya tenías la 2.2.0

- **Actualiza el launcher y el motor** — Los arreglos de las partidas están repartidos entre los dos.
- Lo nuevo está en **Partidas guardadas**, **Generación de fotogramas** y **Launcher**.
- **Siluetas oscuras detrás de la gente** — Un jugador las vio al mover la cámara, con **Iluminación global RT ultra** encendida y la **Iluminación global** del juego en Alta. En la 2.2.0, encender esa opción cambiaba también cómo se calculaba la luz en Alta o menos. Ya no la cambia: las zonas en sombra se ven más claras que en la 2.2.0, como las hace el juego. En Ultra todo sigue como en la 2.2.0. En nuestra prueba no salieron siluetas ni con la 2.2.0, así que no podemos decir que estén arregladas. No sabemos todavía por qué salen esas siluetas.
- Tu motor 2.2.0 sigue en **Biblioteca → Versiones**. Para volver a él, pulsa **Usar** ahí.

### Sin confirmar

- **DLSS 5 en RTX 50**: no tenemos ninguna, así que no lo hemos visto funcionar ahí.
- **Calidad máxima** ✔ solo la podemos probar en una RTX 3070 de 8 GB. Si tienes 10 GB o más, dinos tu tarjeta, tus FPS y cómo se ve.
- **Luz detrás de lo que se mueve**: con la iluminación global trazada, lo que una persona o un coche acaba de dejar al descubierto puede salir oscuro un instante. Si lo ves, dinos en qué nivel tienes **Iluminación global** y si está encendida **Iluminación global RT ultra**.
- **Sombras e iconos con la generación de fotogramas**: la sombra de algo que se mueve sale borrosa o doble en los fotogramas generados, y puede parecer que salta. Al conducir, la imagen puede dejar un arrastre. Si te molesta, apaga la generación de fotogramas en F10. Los iconos pueden saltar todavía con la de NVIDIA por Streamline y con XeSS.
- **Los cuadros rosas y el parpadeo de noche** pueden seguir ahí.
- **Generación de fotogramas de NVIDIA en RTX 40 y 50**: desde la 2.1.0 los fotogramas salen por una cola propia, para que haya menos tirones. No la hemos probado en ninguna RTX 40 ni 50: dinos si va mejor o peor. Para volver a la de antes, añade en el launcher, en **Ajustes → Todas las opciones → Variables para pruebas**, la variable `SUSPECT_SL_PRESENT_QUEUE` con el valor `0` y reinicia el juego.
- **HDR10 con generación de fotogramas o Frame Warp**: nadie lo ha probado todavía en el juego, y gasta más memoria de la tarjeta. Si la interfaz o el brillo se ven mal, añade en el mismo sitio la variable `SUSPECT_FG_HUDLESS_HDR` con el valor `0`, reinicia el juego y cuéntanoslo.
- **Los minijuegos**: no sabemos si todos se pueden terminar con teclado y ratón. Si uno no va, mantén Alt.
- **Tarjetas de 6 a 8 GB**: nos falta saber si la carga termina sin que el juego se cierre.
- **Beer RR en tarjetas de 8 y 10 GB**: sigue apagado, y ves los reflejos normales. Para probarlo, añade en el mismo sitio la variable `SUSPECT_RR_RAW_SHARED_POOL` con el valor `1`, enciende Beer RR y reinicia el juego. Dinos qué pone F10 en **Funcionando ahora** y cómo se ven el agua, los cristales y el suelo mojado. Para volver, quita la variable y reinicia.
- **Sonido 5.1 y 7.1**: un jugador nos ha dicho que el 5.1 le funciona. Del 7.1 no sabemos nada todavía.
- **Linux**: nadie ha probado todavía la 2.2.1 allí.
- **El primer arranque** con la caché vacía sigue siendo largo: media hora o más.

### Instalar

Haz una copia en **Biblioteca → Partidas**. Actualiza primero el launcher y después usa **Biblioteca → Versiones** para instalar el motor **v2.2.1**. Comprueba que pone **En uso**. Conserva la carpeta AppData: ahí están tus partidas, tus ajustes y tus shaders. Para instalarlo a mano, pon `VIctory-Suspect-Engine-2.2.1.zip` junto al launcher nuevo, sin descomprimirlo. Para volver, pulsa **Usar** en la versión que tenías. Los pasos están en `LEEME.txt`.

[Fluxer](https://fluxer.gg/yH120KAu)

### Créditos

Esta versión lleva trabajo e ideas de otros proyectos libres. Gracias a todos los que participan en ellos:

- **[larp-more-better v0.8.1](https://github.com/larp-more-better/larp-more-better)** y sus colaboradores (GPL-3.0-or-later) — El motor en el que se basa el nuestro, con arreglos suyos posteriores. Se basa en larp-frontier, de CuddlyBlanket.
- **VODKA**, de skuzadev y sus colaboradores (GPL-3.0-or-later) — Arreglos de cierres, memoria y carga, los colores del pelo, los datos del agua para Ray Reconstruction y parte de DLSS 5.
- **[Kelvaroq-Resurrectum](https://git.gtahub.st/Resurrectum/Kelvaroq-Resurrectum)**, de los colaboradores de Kelvaroq (GPL-3.0-or-later) — La espera de memoria de DLSS 5 en RTX 50 y, con VODKA, sus estilos; parte de los datos de agua y barniz para Ray Reconstruction; parte de la iluminación global ultra; ajustes gráficos ocultos del juego; la idea del preset Calidad máxima; y la protección contra uno de los cierres.
- **[Fidelity 1.7.2](https://git.gtahub.st/808squigg/Fidelity)**, de 808squigg (GPL-3.0-or-later) — Los datos de suelo mojado y barniz para Ray Reconstruction, la luz indirecta y correcciones de la imagen del juego, algunas de PengVIn.
- **LarpCity, el larp de Amelo32, Darner, Jaxe, Tequila y larp-huang** (GPL-3.0) — El movimiento de las sombras en la generación de fotogramas y otros arreglos.
- **[VISE 0.9.5](https://github.com/letilav0/VISE)**, de letilav0 (MIT) — El menú de mods, con nuestro nombre y colores.
- **RenoDX y openNR, de clshortfuse, y VI-Ultrawide, de outcome** (MIT) — El método de HDR, la compilación de DLSS 5 para RTX 20, 30 y 40 (no viene incluida) y las imágenes de carga en pantallas anchas.

GPL-3.0-or-later · VISE 0.9.5, de letilav0 (MIT) · Todos los créditos están en [NOTICE.md](https://github.com/DKSus17/Suspect/blob/v2.2.1/engine/NOTICE.md)
