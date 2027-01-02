## v3.3.0 · Preparar los shaders sin abrir el juego, cambiar las teclas desde el launcher y muchos cambios para Radeon e Intel

Una actualización grande para Suspect Native y el launcher. Suspect Classic no cambia: sigue en la 3.2.1.

### Lo más importante

- **Preparar shaders ahora** — En Windows, con Suspect Native, este botón del launcher crea los shaders sin abrir el juego. Enseña cuánto lleva, se puede cancelar sin perder lo hecho y puede apagar el PC al terminar. Si nunca has entrado en el mundo del juego, solo puede preparar una parte.
- **Las teclas, en el launcher** — En Windows, **Ajustes → Controles** tiene 69 acciones de Suspect Native: a pie, al volante, con la cámara y en los menús. Pulsa una y aprieta la tecla nueva. Si ya se usa, te lo dice y te deja intercambiarlas.
- **Suspect Native en el launcher de Linux** — Ya puede instalarlo y abrirlo con Proton, también con Radeon e Intel Arc. Es la primera versión y aún no la hemos abierto en Linux: si la pruebas, cuéntanos.
- **Si un shader cierra el juego** — Si el controlador cierra el juego mientras crea un shader, el siguiente arranque prueba ese a solas, para apartar solo el que falla.

### Qué cambia en Suspect Native

**En todas las tarjetas**

- **Shaders con 16 GB de RAM** — El juego guarda más shaders mientras quede memoria libre. Antes tiraba algunos que iba a necesitar enseguida y los volvía a crear.
- **Tarjeta llena** — Con 16 GB de RAM, las texturas que ya no se usan ahora también pueden salir de la tarjeta cuando se llena.
- **Cierres con fotogramas muy lentos** — Si tres fotogramas seguidos tardaban mucho, el juego podía cerrarse a propósito. Suspect Native ya se salta esa parada.
- **Agua de noche** — Podía coger luz de otra hora del día. Hemos corregido una causa; si aún la ves, dínoslo.
- **Reflejos sin Ray Reconstruction** — Hemos cambiado el filtro que los limpia, para que hormigueen menos. Falta compararlo en el juego.
- **Cuadros negros** — Detrás de persianas y en piezas estrechas podía faltar la luz. Hemos cambiado cómo se iluminan esos sitios; falta verlo en el juego.
- **Cables de la luz** — Desde la 3.2.0 se veían demasiado gruesos. Vuelven a ser finos, y los más lejanos casi no se ven.
- **Piel junto a la ropa** — Con DLSS o FSR salían ahí bloques pequeños según el tamaño de la imagen. El juego ya evita casi todos esos tamaños; falta verlo en el juego.
- **Texturas creadas mientras juegas** — El suelo, los tatuajes y la ropa esperan a estar terminados antes de dibujarse.
- **Ratón** — Si otro programa se lo queda, por ejemplo una superposición, el juego lo recupera solo.
- **Motos con teclado** — Mayús izquierda inclina hacia delante y Control izquierda hacia atrás.
- **DualSense** — Al cambiar un gatillo o la luz, Suspect ya no manda parar la vibración fina.
- **F1 y F2 explican más** — Con la generación de fotogramas de NVIDIA y VSync, te dicen cuántos fotogramas reales deja la pantalla y qué cambiar. Antes culpaban al procesador.
- **Panel de FPS con generación de fotogramas** — En grande, lo que llega a la pantalla. Debajo, lo que dibuja el juego, por ejemplo «32 FPS Native · FG x2». La RAM del juego y la del PC salen por separado.
- **Calmar los reflejos con DLSS** — Una opción nueva de F1 que baja los puntos que destellan en cristales y suelos. Viene apagada y no hace nada con Ray Reconstruction. Está en el modo experto y en el buscador.
- **Después de que se pare la tarjeta** — La sesión siguiente va algo más lenta, porque apunta lo que pasa. Ahora el juego te lo dice.
- **DLSS 5** — Si la tarjeta se para por otra cosa y el informe lo demuestra, ya no se apaga en el siguiente arranque.
- **El menú, en tu idioma** — En alemán, checo, chino tradicional, francés, italiano, polaco, ruso y turco, buena parte del menú de F1 salía en inglés. Ahora sale en el tuyo, y también lo que faltaba en portugués de Brasil y en chino simplificado. No lo ha revisado nadie que hable esos idiomas de nacimiento: si algo suena raro, dínoslo.

**NVIDIA**

- **Sin Resizable BAR, en Windows** — Menos tirones en la ciudad con procesadores de 12 hilos o más. En nuestro PC, los fotogramas de más de 50 ms bajaron de 19 a 3 en tres recorridos por la ciudad con cada versión. La media de FPS casi no cambia. Solo lo hemos medido en una RTX 3070.
- **Sombras de las lámparas en Alto y Ultra, en Windows** — Junto a un foco, el borde de la sombra salía en escalones grises y negros. Ya no. Lo hemos visto en una RTX 3070.
- **RTX 40** — DLSS en Calidad y Equilibrado usa el modelo K, más ligero que el M. No lo hemos probado en una RTX 40. En movimiento, la imagen puede quedar algo más blanda. Con **Modelo de DLSS > M** en F1, en el modo experto, vuelve a ser el de antes, y si ya elegiste uno, se queda.

**Radeon, en Windows**

- **RX 7000: cuadros de colores en el suelo** — Dos cambios contra ellos, sin confirmar todavía en una RX 7000. Uno apaga la caché de texturas RAM→VRAM en Automático. Si eliges un tamaño, se respeta.
- **Cierres y cuelgues** — Varios cambios en el trazado de rayos y en cómo se crean los shaders para evitarlos. Falta confirmarlos en una Radeon.

**Radeon, en Linux**

- **Muy pocos FPS** — Suspect Native se quedaba en unos 5 FPS. El arreglo, que midió un probador, venía apagado. Ahora nuestro launcher lo enciende solo, aunque eso aún no lo hemos probado en Linux. Si usas otro, pon `radv_wait_for_vm_map_updates=true` delante de lo que arranca Proton.

**Intel**

- **Gráficas de los Core Ultra 300** — Llevan el mismo cambio contra cierres que las Arc de la serie B. Falta que alguien lo confirme.

### Qué cambia en el launcher

- **Sombras del sol con trazado de rayos** — En las opciones de Suspect Native ya puedes subirlas por encima de Bajo.
- **Apoya el proyecto** — El botón abre ahora nuestra página de Buy Me a Coffee. La de Ko-fi ya no existe.
- **Generación de fotogramas y VSync** — En las opciones de Suspect Native, el aviso de cuántos fotogramas reales deja la pantalla sale también a 2x y en las RTX 40.
- **GTX 16** — Antes de descargar Suspect Classic, el launcher te recomienda Suspect Native: en Suspect Classic los interiores salen mal de luz.
- **Resizable BAR** — Solo te manda a la BIOS si de verdad está apagado.
- **Avisos en tu idioma** — Los de las partidas, las copias y la actualización salen enteros en el tuyo.
- **Actualizar el launcher y Suspect Native a la vez** — El botón del launcher ya no desaparece al actualizar el motor.
- **Descargas** — Siguen desde donde iban si se corta la conexión, y se cancelan al momento.
- **Informes** — Dicen dónde se paró Suspect Native, y los consejos ya no te mandan a opciones que solo tiene Suspect Classic.
- **Dos tarjetas gráficas** — Con una Radeon o una Arc como principal y una NVIDIA de segunda, las opciones deben ser las de la tarjeta que dibuja. No tenemos un PC así para probarlo.
- **Linux** — **Partidas** ya puede traer las de un motor al otro, y los informes dejan fuera lo que escriben otros jugadores en línea. Aún no lo hemos abierto en Linux.
- **Perfil PS5 Pro** — Sale con cualquier tarjeta en la que Suspect Native use trazado de rayos, también en las Radeon y las Arc. En las que no tienen DLSS, respeta la calidad de FSR y la generación de fotogramas que hayas elegido.
- **Si ya jugabas con Suspect Classic** — Suspect Native aprovecha la lista de shaders que reunió, y así prepara más antes de que entres.
- **Benchmarks** — Usa VIrage 1.1.2, y PortWatch Series X pide ahora las sombras con trazado de rayos en Bajo. Los resultados anteriores no se pueden comparar con los nuevos. Si ya tenías VIrage, se descarga otra vez.

### Cómo actualizar

1. Actualiza primero el launcher. Él mismo te ofrece la actualización, como antes.
2. En **Biblioteca → Versiones**, actualiza Suspect Native a la 3.3.0. Suspect Classic no hay que descargarlo otra vez.
3. En Windows, pulsa **Preparar shaders ahora** y déjalo terminar. Lo que tarda depende de tu tarjeta. Si vienes de la 3.2.2:
   - Intel, en Windows: se crean todos otra vez, y la primera preparación es larga. Hazla cuando no vayas a jugar.
   - NVIDIA y Radeon: solo se rehacen unos pocos.
4. En Linux, vuelve a pasar el instalador, como dice la [guía de Linux](https://github.com/DKSus17/Suspect/blob/main/launcher/linux/README.md).

### Probado

En nuestro PC (Windows 11, Ryzen 5 5600X, RTX 3070 de 8 GB, sin Resizable BAR), el 31 de diciembre de 2026:

- **Actualizar desde la 3.2.2** — Con los shaders ya creados, solo se rehicieron 401 de 114.401. La preparación tardó 4 minutos.
- **Preparar shaders sin abrir el juego** — Termina bien y el juego no se abre. Lo hemos probado con la misma orden que usa el launcher, no pulsando el botón.
- **VIrage 1.1.2** — La prueba rápida de Series S, con el código del launcher, termina y sale válida.
- **Las teclas** — Pasan sus pruebas automáticas. No hemos cambiado ninguna desde la ventana y jugado con ella.

**Contra la 3.2.2**, en el recorrido de la ciudad de VIrage 1.1.2: Series S a 1080p con DLSS Calidad, sin generación de fotogramas, tres pasadas de cada una, alternadas.

| | 3.2.2 | 3.3.0 |
| --- | --- | --- |
| FPS de media | 34,0 | 34,5 |
| 1 % bajo | 19,8 | 23,2 |
| Fotogramas de más de 50 ms, en las tres pasadas | 19 | 3 |

El 1 % bajo cambia mucho de una pasada a otra, y tres no bastan para asegurarlo. Una pasada más de la 3.3.0 no cuenta: creó un shader a mitad de la prueba.

### Sin confirmar

Estos cambios están en la 3.3.0, pero nadie los ha confirmado todavía en el juego. Cuéntanos cómo van:

- Todo lo de Radeon y de Intel. Aquí no tenemos ninguna.
- El launcher de Linux con Suspect Native. No lo hemos abierto en Linux: solo hemos revisado el código. El arreglo de los 5 FPS lo hizo y lo midió un probador, no nosotros.
- RTX 40: el modelo K y el aviso de VSync.
- Agua de noche, reflejos sin Ray Reconstruction, cuadros negros, piel junto a la ropa, texturas creadas mientras juegas, memoria con 16 GB de RAM, ratón con una superposición abierta, motos con teclado, vibración del DualSense, calmar los reflejos y DLSS 5 después de que se pare la tarjeta. Tienen pruebas automáticas, pero no los hemos visto en el juego.
- Lo que ya estaba sin confirmar en la [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1) y la [3.2.2](https://github.com/DKSus17/Suspect/releases/tag/v3.2.2).

Lo de los tirones lo hemos medido en una sola tarjeta, la nuestra. En las demás no prometemos ninguna mejora de rendimiento.

### Fallos conocidos

Siguen estos:

- Con DLSS o FSR, los cables de la luz lejanos pueden verse deshilachados o con huecos.
- Con las sombras de las lámparas por trazado de rayos en Alto o Ultra, una pared iluminada puede verse con puntos blancos y negros. En Radeon e Intel, también con el borde de la sombra en escalones. La 3.2.2 hace lo mismo.
- Con MVFG, en los dos motores, todavía puede verse una franja clara debajo de **otros** coches mientras se mueven, y las señales muy cercanas pueden salir rotas.
- En Intel Arc, con Suspect Native: pocos FPS (una B580 se queda en unos 25 a 1080p, en la única medida que tenemos, de la 3.2.1), luz mal con el trazado de rayos encendido y zonas demasiado claras al atardecer.
- En Linux con NVIDIA, Suspect Native puede parar la tarjeta y da tirones. No hay arreglo.
- En una RX 9070 XT, un probador vio parpadeos de luz en los cristales de algunos coches y sombras debajo de los coches que a veces desaparecen. No sabemos si la 3.3.0 lo cambia.
- En una RTX 50, el parabrisas de un coche puede verse raro. Viene del efecto que dejamos fuera para que el juego no se cierre.
- En Suspect Native, hasta que estén creados todos los shaders, el juego puede pararse unos segundos la primera vez que muestra algo.
- En Suspect Native a 3840x2160, el HUD puede parpadear o verse doble si activas la generación de fotogramas mientras juegas. Reinicia el juego una vez.
- En Suspect Native, la generación de fotogramas con FSR a 4K en una tarjeta de 8 GB baja mucho los FPS. A 1080p va bien.
- Con dos pantallas y la generación de fotogramas de NVIDIA, si haces clic en la otra pantalla los fotogramas generados se paran hasta que vuelves al juego. F3 te lo dice.
- En Suspect Native con una imagen de 21:9 o 32:9, la franja oscura detrás de las pestañas del mapa no llega a los lados.
- Tras un arranque desde Steam en el que se abrió el launcher, Steam muestra el juego en marcha hasta que cierras el launcher.
- En Suspect Classic hay tirones al conducir muy rápido.
- En Suspect Native, VIrage con sus ajustes de serie puede dar cifras bastante más bajas de lo que ves al jugar. Con Suspect Classic no arranca si la carpeta de datos de Suspect está dentro de una carpeta llamada mods, plugins o mfg.
- Series X gasta mucha memoria: con 16 GB, cierra otros programas. No queda validada sin una pantalla 4K.

### Créditos

Suspect Native 3.3.0 sigue siendo una versión modificada de [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), de TrustNo1 y sus colaboradores. De otros, en esta versión se enciende:

- **Radeon, en Linux** — El arreglo de los FPS, de uno de los probadores de Suspect, que está nombrado en `NOTICE.md`.
- **Tirones en la ciudad con NVIDIA** — Una parte es de Jesper y Scully, de Darner.

Los créditos de lo que ya llevaba siguen igual. La lista completa es el `NOTICE.md` que acompaña a Suspect Native.

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `241cfddbddbfd9baab6332fb947fea5511e3b99e7491ab00d5fe87965cbe218d` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.3.0.exe` | `905bcffc4dbf102394355ea9926307c739a17a6edca9906655968bff7f45b5d1` |

Los demás están en `SHA256SUMS.txt`. Todo lo demás es como en las notas de la [3.2.2](https://github.com/DKSus17/Suspect/releases/tag/v3.2.2) y la [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1), con sus créditos.
