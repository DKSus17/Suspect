## v3.2.0 · Más formas de generar fotogramas en Suspect Native, y una página de mods más cómoda

Una actualización del launcher y de Suspect Native. **Suspect Classic no cambia**: sigue en la 3.1.0 y no tienes que volver a descargarlo.

### Generación de fotogramas en Suspect Native

- **MVFG, incluido** — Genera de 2x a 6x en cualquier tarjeta y sin archivos aparte. Es experimental: los bordes y las cosas finas pueden verse borrosos o parpadear, y cuanto más alto es el número, más tiempo de la tarjeta gasta. A 4K pueden bajar tus FPS reales. Lo eliges en **F1 > Imagen > Tipo de frame gen**; nunca se activa por su cuenta. Necesita DLSS o FSR como escalador.
- **Si ya tenías MVFG elegido** — Hasta ahora Suspect Native no hacía caso de esa elección. Ahora sí lo usa. Para volver a lo de antes, elige DLSS o FSR en **F1 > Imagen > Tipo de frame gen**.
- **FSR en lugar de DLSS** — Si eliges la generación de fotogramas de DLSS en una tarjeta que no la tiene, ahora la hace FSR, a 2x, y Frame Warp queda en pausa. Si faltan los archivos de AMD, F1 te ofrece descargarlos.
- **Intel XeSS** — Generación de fotogramas a 2x en cualquier tarjeta, y hasta 4x en las de Intel, donde no la hemos probado. Necesita los archivos de Intel, que solo se descargan cuando los pides, en el launcher o en F1. XeSS como escalador no está en Native.
- **RTX 20 y 30** — Tienes FSR y XeSS a 2x, MVFG hasta 6x, o DLSS con tu propio MFG Unlocker, que eliges en el launcher. Ese archivo no viene en Suspect, y Suspect no lo descarga. Esta última vía necesita los archivos de NVIDIA, la programación de GPU activada en Windows y Frame Warp apagado.
- **RTX 40** — Si al arrancar el juego está elegido 3x o más, debería activarse solo el desbloqueo incluido en Suspect Native, que viene de Darner. No es la vía oficial de NVIDIA. No lo hace con VSync activado ni si ya tienes otro desbloqueador como mod.
- **F1 te cuenta más** — Qué generador funciona y qué archivo falta. Con la generación de fotogramas de DLSS y VSync activado, también si el número que elegiste deja menos de 30 fotogramas reales por segundo en tu pantalla.
- **Encender la generación de fotogramas de DLSS mientras juegas** — En una RTX 40 o 50, Suspect Native no encontraba el archivo de NVIDIA y podía rechazar todos los fotogramas generados hasta reiniciar el juego. Ahora lo busca donde lo guarda el launcher.

### También nuevo en Suspect Native

- **Puntos azules en las Radeon RX 9000** — Los puntos azules de la niebla, sobre todo en árboles y casas lejanos, ahora se quitan antes de que se extiendan. En la RX 9070 XT de un probador ya no salen. Si tú los sigues viendo, dinos qué tarjeta tienes.
- **Cristales rotos en las RTX 50** — Un choque o una ventana rota podía parar la tarjeta y cerrar el juego. Suspect Native ahora deja fuera el efecto que lo causa. Dos probadores con una RTX 5080 jugaron unos 20 minutos cada uno sin que se cerrara. El parabrisas de un coche puede verse distinto.
- **60 fotogramas por segundo de serie** — Si nunca elegiste un límite, el juego ahora llega a 60 en vez de a 30. Si elegiste uno, se queda. Para volver a lo de antes, pon **Límite de fotogramas** en 30, en F1 o en el launcher.
- **VSync, más claro** — **Tearing (sin VSync)** ahora se llama **Permitir tearing (VSync apagado)**. Funciona igual que antes: apágalo si quieres VSync.
- **VSync con generación de fotogramas** — Con MVFG, FSR o XeSS generando fotogramas, la imagen podía partirse aunque tuvieras VSync puesto (**Intervalo de sincronía** en 1 o más). Ya no debería. No lo hemos visto en una pantalla con G-SYNC o FreeSync.
- **Qué FSR tienes** — La línea de datos (F4) dice qué versión hace la imagen, por ejemplo FSR 4.1.2.
- **Sonido** — **Silenciar en segundo plano** deja el juego sin sonido mientras hay otra ventana delante. Apagado de serie.
- **Apuntar con giroscopio** — Mientras mantienes el gatillo izquierdo, la cámara gira con el mando. En un DualSense o un DualShock 4 viene apagado. En un Steam Controller de 2026 viene encendido, igual que su vibración fina. Ese mando necesita su receptor inalámbrico, Steam cerrado y el archivo `SDL3.dll`, que no viene en Suspect, junto a `suspect-native.exe`.
- **Gatillos** — Un **Limitador de velocidad adaptativo** para el DualSense y **Vibración de disparos** para los mandos de Xbox. Los dos vienen apagados.
- **Teclado** — **Acelerador gradual con teclado**: el coche acelera poco a poco en vez de todo de golpe. Apagado de serie.
- **El maletero, en la U** — Con teclado y ratón, el menú del maletero se abre con la U y ya no con la R, que además le daba una patada al coche. Si tienes tu propio archivo de teclas, también se cambia en él, salvo que ya uses la U para otra cosa.
- **Cámaras** — Un campo de visión para cada una: primera y tercera persona, a pie y en vehículos.
- **Fotos del teléfono** — F1 guarda en tu PC, como imágenes JPG, las que hiciste en el juego.
- **Caché de texturas RAM→VRAM** — Las texturas que no caben en la tarjeta se guardan en la memoria del PC, y así vuelven sin leer el disco. Viene encendida y puede usar hasta un cuarto de tu memoria. Se cambia o se apaga en **F1 > Memoria**.
- **Luz indirecta estable** — Para los sitios oscuros que parpadean, en tarjetas NVIDIA. Baja los FPS y viene apagada.
- **Simulación rápida (experimental)** — Actualiza menos a menudo lo que está lejos, para cuando el límite es el procesador. Viene apagada y pide reiniciar el juego. No la hemos medido.
- **Mods con cargador** — Un `xinput1_4.dll` puesto junto a `suspect-native.exe` ahora debería cargarse. **Jugar una vez sin mods** lo deja fuera.
- **JF PC Native Controls** — Suspect Native ahora debería funcionar con este mod. Te lo descargas de su autor: Suspect no lo trae.
- **Restablecer todo, con vuelta atrás** — **Restablecer todo a los valores de juego**, en F1, guarda antes una copia de tus ajustes, y lo deshaces en las opciones del launcher. De los controles no hay copia. Además, ahora deja el escalador en su valor de serie, DLSS o FSR; hasta ahora lo apagaba.
- **Detección automática** — **Detección automática: ejecutar de nuevo** va por la pantalla en la que está el juego y por su forma. En las Radeon de 9 GB o más ahora elige Series X, hasta 2560x1440.
- **Avisos al arrancar** — Si faltan archivos del juego o tienen otro nombre, dice cuáles y te pregunta si quieres seguir.
- **Y más en F1** — Hasta dónde conservan el detalle los coches, la imagen en 3:2 con Series X, los botones de Nintendo en pantalla y, en un Ryzen 9 de 12 o 16 núcleos, dejar el juego en una sola mitad del procesador. Si ves algo mal en la imagen, **Ctrl+F12** guarda un ZIP con esa imagen y el registro, que puedes enviarnos.

### Qué cambia en el launcher

- **Letra más pequeña en el launcher** — Los textos y los botones se veían demasiado grandes. Ahora son más pequeños, y una ventana más grande enseña más ajustes en vez de ampliarlo todo.
- **Varios mods a la vez** — Suéltalos juntos: entran uno tras otro, y al final ves cuáles han entrado, cuáles no y por qué.
- **ZIP, 7z y rar** — No hace falta descomprimirlos. Los 7z y los rar los abre el propio Windows. Si uno está dañado o tiene contraseña, descomprímelo tú y suelta la carpeta.
- **Teclas para tus mods** — Con Suspect Native, en **Mods** puedes dejar F1 a F4 para tus mods, y entonces el menú se abre con F10. O hacer que F10 no lo abra, y usar F1. También puedes dejar el teclado y el ratón a otro programa. Se aplica a partir del próximo arranque.
- **Por qué no cargó un mod** — Te dice qué archivo le falta, que no encaja con esta versión o que Windows lo ha bloqueado.
- **Shaders antes de abrir el juego** — Si arrancas Suspect Native desde Steam o desde un acceso directo y hay shaders que crear, se abre el launcher y enseña el progreso. Después el juego se abre solo. También dice por qué se crean: por una actualización o porque has cambiado de tarjeta o de controlador.
- **Generación de fotogramas** — **Gráficos → Avanzado** tiene Intel XeSS y MVFG para Suspect Native, sea cual sea tu tarjeta, y dice cuántos fotogramas da de verdad en ella el número que elijas.
- **Las opciones de Suspect Native** — **Restablecer todo**, con **Deshacer**, y Series S o Series X con una sola pulsación.
- **Dónde se guardan los shaders** — La carpeta que eliges en Almacenamiento ahora vale también para Suspect Native. Si ya tienes shaders creados, siguen donde están hasta que vuelvas a elegir la carpeta. Almacenamiento también los mide, los borra y los mueve.
- **Los archivos de FSR de AMD** — En tarjetas AMD e Intel, el launcher te avisa si Suspect Native no los tiene, y los descarga cuando se lo pides.
- **Apoya el proyecto** — Un botón arriba en la ventana abre nuestra página de Ko-fi. Sustituye a Patreon.
- **Cuando un antivirus bloquea Suspect Native** — El launcher te lo dice ahora con palabras claras, y qué mirar, en vez de enseñar un error de Windows.

Tus partidas, ajustes y mods siguen donde están.

### Cómo actualizar

1. Actualiza el launcher. Él mismo te ofrece la actualización, como antes.
2. En **Biblioteca → Versiones**, actualiza Suspect Native a la 3.2.0. Con Suspect Classic no tienes que hacer nada.
3. El primer arranque de Suspect Native 3.2.0 tarda más: prepara otra vez lo que ha cambiado. Déjalo abierto. Mientras tanto escribe en tu PC su propio programa, `suspect-native.exe` (`suspect-native.new` hasta que está terminado). Es nuestro, pero no está firmado: tu antivirus puede avisar.

### Probado

En un PC con Windows 11, un Ryzen 5 5600X y una RTX 3070 de 8 GB, con Suspect Native 3.2.0:

- Actualizar desde la 3.1.1, con sus shaders ya creados: el juego se abrió en unos dos minutos, hizo entera la prueba de VIrage y se cerró sin errores. Aparte, el launcher dejó como estaban unas partidas, ajustes y mods de prueba.
- Generación de fotogramas en el juego a 1080p: FSR y XeSS a 2x, y MVFG a 2x, 3x y 4x. Con DLSS elegido, FSR ocupó su lugar. Encenderla, apagarla y cambiarla mientras se juega no dio errores. Fueron pruebas cortas.
- FPS a 4K con DLSS Calidad en VIrage: 20,5 FPS con la 3.2.0 y 19,8 con la 3.1.1, una pasada de cada una. En tirones no mejora: 1,4 por minuto frente a 0,5.

### Sin confirmar

Estos cambios están en la 3.2.0, pero todavía no los hemos visto en el juego. Cuéntanos cómo se ven:

- El HUD a 3840x2160 con la generación de fotogramas: debería quedarse quieto. Actívala y reinicia el juego una vez.
- La sombra de un coche en marcha con la generación de fotogramas de FSR: ya no debería romperse a trozos. Con el sol bajo, una sombra muy ancha todavía puede mostrar algunos bloques.
- Los reflejos a 3840x2160 con Ray Reconstruction: ya no deberían cortarse a lo largo de una línea.
- Con el trazado de rayos apagado: en tarjetas AMD e Intel las habitaciones ya no deberían verse oscuras junto a ventanas blancas, y las sombras del sol deberían llegar más lejos. En cualquier tarjeta también puede cambiar la luz de los sitios oscuros: es **Estimación de luz por sondas**, en F1, y puedes apagarla.
- El pelo: debería verse más fino con DLSS.
- FSR como escalador: ahora recibe dos máscaras del propio juego, que le dicen qué es transparente o se mueve por su cuenta. En tarjetas AMD e Intel también deberían verse menos puntos y bloques.
- Las sombras del sol dentro de las habitaciones: sus bordes suaves ya no deberían mostrar una trama o un grano con DLSS.
- El suelo mojado o gastado: ya no debería tener un grano que se queda quieto en la pantalla.
- Las sombras del sol a lo lejos, si apagas las sombras lejanas por trazado de rayos: deberían llegar más lejos.
- Con el trazado de rayos en bajo, los coches y la gente ya no deberían faltar en los reflejos y las sombras de una calle llena.
- Los árboles con su calidad en los dos niveles más altos: ya no deberían desaparecer a cierta distancia.
- La luz después de cambiar una opción gráfica mientras juegas: ya no debería quedarse con colores equivocados.
- Los saltos de brillo, las texturas que enseñaban la imagen de otra y el parpadeo en las sombras de las lámparas, la niebla, la piel y el agua: debería haber menos.
- Los cuadraditos brillantes en los reflejos de suelos rugosos, y los cables de la luz que se deshilachaban con un escalador.
- Los espejos con la iluminación global en ultra, los cristales estrechos, el agua que saltaba entre calma y espuma, y el destello del sol con la nitidez activada.
- Los campos de visión en tercera persona y en primera persona dentro de un vehículo, las fotos del teléfono, la tecla nueva del maletero, `xinput1_4.dll`, el mod JF PC Native Controls y Ctrl+F12.
- En el launcher, varios mods a la vez y un arranque desde Steam con shaders que crear: solo han pasado nuestras pruebas automáticas.

Y lo que no podemos probar, porque no tenemos la tarjeta o la pantalla:

- 3x o más en una RTX 40, y la generación de fotogramas de DLSS en RTX 40 y 50 en general.
- AMD Radeon: las armas con dibujo que salían grises, las filas de luces azules y moradas con lluvia, y lo que elige la detección automática.
- XeSS en tarjetas AMD e Intel. El 4x de las de Intel sale de la documentación de Intel, no de una prueba.
- Un MFG Unlocker tuyo en RTX 20 y 30. DLSS como escalador puede fallar junto a él.
- Las opciones nuevas para mandos.
- Todo lo que ya estaba sin confirmar en la [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1): una pantalla ultrapanorámica de verdad y Linux, entre otras cosas.

No prometemos ninguna mejora de rendimiento.

### Fallos conocidos

- En Suspect Native, hasta que estén creados todos los shaders, el juego puede pararse unos segundos la primera vez que muestra algo. Con un mod nuevo, puede que falte alguno de sus efectos hasta el siguiente arranque.
- Tras un arranque desde Steam en el que se abrió el launcher, Steam muestra el juego en marcha hasta que cierras el launcher.
- En Suspect Native con una imagen de 21:9 o 32:9, la franja oscura detrás de las pestañas del mapa no llega a los lados. Es solo estético.
- En una RTX 50, el parabrisas de un coche puede verse raro. Viene del efecto que dejamos fuera para que el juego no se cierre.
- En una RX 9070 XT, un probador vio parpadeos de luz en los cristales de algunos coches y sombras debajo de los coches que a veces desaparecen. Lo estamos mirando.
- En tarjetas Intel Arc, Suspect Native puede cerrarse al cargar el mundo. La 3.2.0 no lo arregla: estamos probando otro arreglo.
- En Suspect Native a 3840x2160, el HUD puede parpadear o verse doble si activas la generación de fotogramas mientras juegas. Reinicia el juego una vez.
- En Suspect Native, la generación de fotogramas con FSR a 4K en una tarjeta de 8 GB baja mucho los FPS, y el juego tarda en recuperarse al apagarla. A 1080p va bien.
- En Suspect Native, VIrage con sus ajustes de serie puede dar cifras bastante más bajas de lo que ves al jugar. Viene de cómo mide el benchmark; no pasa jugando. En Classic no lo hemos notado.
- En Suspect Classic hay tirones al conducir muy rápido. Pasa igual en la 3.0.0.
- VIrage con Suspect Classic no arranca si la carpeta de datos de Suspect está dentro de una carpeta llamada mods, plugins o mfg.
- Series X gasta mucha memoria. En nuestro PC de 16 GB, la prueba de siete pasadas con Classic dejó Windows casi sin memoria libre: cierra otros programas.
- Series X no queda validada sin una pantalla 4K.

### Créditos

Suspect Native 3.2.0 es una versión modificada de [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), de TrustNo1 y sus colaboradores, y mucho de lo nuevo viene de ahí. En él, y en lo que hemos añadido:

- **Generación de fotogramas** — MVFG, de [ps5-mvfg](https://github.com/Swordpdf/ps5-fgng), de Swordpdf, traído al PC por Yve (Omnicrash). XeSS, de Vodka y de jaxe, de MrEikka. Las sombras en movimiento con FSR, de LarpCity y del larp de Amelo32. El HUD a 4K, a partir del trabajo de lixonik para Vodka.
- **Imagen** — El pelo, de LarpSandwich Native, de MochaMishu. La luz indirecta estable, de Beer. Los espejos, a partir de larp-more-better y Tequila. Los cristales estrechos, de YourDevil54 y ClemEsBot1. El agua, de los colaboradores de PengVIn. Los árboles, que encontró Mandy, y la caché de la luz, de PengVIn, los dos por medio de WingVIn. El brillo, las texturas y los programas que se esperan entre sí, de OreoFR para Mandy. El trazado en bajo, de ka1qux (clancy-larp) y recompdev (Tequila). Las sombras del sol en las habitaciones, a partir de Kosko4578, y los reflejos en suelos rugosos, de Kosko4578 (yotikz). Los cables, de underlight3d para Mandy, a partir de WingVIn. Las texturas vacías, de ClemEsBot1. El suelo mojado o gastado, de Bionov (larp-more-better). Lo que FSR recibe del juego, a partir de los colaboradores de PengVIn y de Coroq. Las sombras de las lámparas y dos marcas de calcomanías y rayos, a partir de los colaboradores de Coroq. En las Radeon, las armas con dibujo, de badswine para Victory Bogdy (ByBogdy), y las luces con lluvia, de ka1qux (clancy-larp), que también encontró dónde están los puntos azules de las RX 9000 y lo que hacen los cristales rotos en las RTX 50.
- **Jugar** — La simulación rápida, de los colaboradores de PengVIn. El Steam Controller, de SMT. El limitador de velocidad, de StuartVoid y Chris346logo. Los disparos en los gatillos, de gravel-owl y SkullboyNL. Las fotos del teléfono, a partir de los colaboradores de Coroq. Restablecer todo y la detección automática según la forma del monitor, de sikrohytv125. La carpeta de los shaders, de rohKane.

Todos llevan licencia GPL-3.0. La lista completa es el `NOTICE.md` que acompaña a Suspect Native.

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `b224e7e71df8a49353fb61bb58d09c5a5b259cc2093f217a1035560f4c0b6755` |
| `Suspect-Classic-3.1.0.zip` (el mismo de la 3.1.0) | `d73799c38733a78cdb1904029cbab50679db32313f56635da717a8e3b1265e13` |
| `Suspect-Native-3.2.0.exe` | `3b566c05e225ca0a5ada2d522c352c2d040990ef96137e946d10685195f7faf6` |

Los demás están en `SHA256SUMS.txt`.

Todo lo demás es como en las notas de la [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1), la [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) y la [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), con sus créditos.
