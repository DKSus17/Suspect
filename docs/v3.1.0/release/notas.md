## v3.1.0 · Más ajustes para Suspect Native, VIrage y Suspect Boost

El launcher, Suspect Classic y Suspect Native, los tres en la 3.1.0.

### Launcher

- **Las opciones de Suspect Native, en el launcher** — Con Suspect Native elegido, las páginas Gráficos, Pantalla, NVIDIA y Rendimiento muestran y cambian sus opciones, en los trece idiomas del launcher. Nada cambia solo.
- **Perfil PS5 Pro para Suspect Native** — Un solo botón: DLSS Equilibrado (FSR sin DLSS), generación de fotogramas 2x, trazado de rayos, sombras y reflejos altos, y la imagen de Series X. No lleva RT Ultra ni sombras del pelo. Pregunta antes y guarda una copia de tus opciones. Con 8 GB y salida 4K, apaga después la generación de fotogramas (mira Fallos conocidos).
- **VIrage en Benchmarks** — [VIrage](https://github.com/VIrage-bench/VIrage), un benchmark abierto hecho por otro proyecto (GPL-3.0-or-later), el mismo para los dos motores.
- **Suspect Boost** — Apagado de serie. Antes del juego cierra los programas que marques, para liberar RAM y memoria gráfica, y puede abrirlos otra vez al terminar. **Inteligente** solo actúa si falta memoria; **Personalizado** cierra siempre lo que marques. Cierra como su botón X: un programa que pregunta si guardar se queda abierto, pero uno que no pregunta pierde lo que no hubieras guardado. Nunca cierra Windows, el antivirus ni otros programas protegidos.
- **Portada** — Dice Suspect, no el nombre del juego.

### Suspect Native

- **Más ajustes** — En F1: una tecla tuya para abrir el menú, un límite de fotogramas mientras otra ventana está delante y el monitor en el que se abre el juego. Filtro de niebla y humo y Filtro de reflejos del agua, apagados hasta que los actives.
- **Modelo de DLSS en RTX 20 y 30** — El modelo K en Calidad y Equilibrado, si no has elegido otro.
- **Texturas** — Con DLSS o FSR se leen con el detalle que pide el juego: hojas, edificios y suelo salen más definidos que en la 3.0.1. Las rejas y las telas pueden brillar un poco al moverse. En tarjetas de 8 GB a 3840x2160 las superficies se leen un nivel menos finas, para ahorrar memoria. Si quieres el detalle completo, elige Auto (DLSS) en F1 > Imagen > Sesgo LOD de texturas y reinicia el juego.
- **Memoria de la tarjeta** — Las texturas que ya no se ven tienen un límite y no llenan la tarjeta.
- **Parones** — Menos parones al volver a zonas por las que ya has pasado; en zonas nuevas puede haberlos. Los árboles y otras cosas que empiezan a desvanecerse ya no desaparecen unos fotogramas. En automático, el ritmo de fotogramas llega en segundos a la cadencia de tu PC.
- **Sombras y luz** — Con las sombras del sol por trazado de rayos por encima de bajo, los árboles dan la sombra de sus hojas y no de cuadrados enteros. Arreglos en las sombras por rayos de las farolas, cuadros oscuros al sol, hojas de noche e imágenes de más de 4096 píxeles de ancho.
- **Generación de fotogramas** — F1 dice cómo está y por qué no hay. Con FSR, la sombra del coche ya no se dibuja dos veces en la calzada. Comprobada con FSR 2x a 1080p en una RTX 3070.
- **Cierres** — Corregidos: poco después de un teletransporte, con algunas opciones de sombras subidas y varios que Suspect Classic ya evitaba (coches añadidos, escenas muy llenas, interiores, menús y otros). El ratón vuelve a funcionar al regresar al juego y la pregunta de las teclas especiales de Windows ya no se abre encima.

### Suspect Classic

- **Generación de fotogramas** — Con Auto (VRR) ya no se queda en 1x. Una generación rechazada ya no deja los fotogramas a la mitad. MVFG ya no para el juego unos dos segundos al encenderla por primera vez. El menú dice cuándo no se muestra ningún fotograma generado, cuándo la tarjeta da menos de lo pedido y por qué no se cargó tu MFG Unlocker. Solo MVFG y FSR comprobados en Classic en una RTX 3070.
- **Clima** — Arreglo para cuando se tomaba por parado el reloj del juego (avisado por un jugador; aún sin verlo funcionar en el juego).

### VIrage en Benchmarks

- **Dos pruebas** — Una rápida, de una ruta de 60 segundos (cerca de 1 min 30 s), y la de referencia, con las siete pasadas de VIrage, cada una tras un vuelo de calentamiento (unos 24 min). La opción de PortWatch son esas mismas siete pasadas sin calentamiento (unos 12 min).
- **Se descarga al pedirlo** — No va dentro del launcher. Son 3,5 MB.
- **La primera prueba es larga** — Se copia para VIrage la caché que ya tiene tu motor (unos 5 GB por motor, o lo que ocupe la tuya). Si no has jugado antes con ese motor, el motor tiene que prepararse antes y tarda mucho más. **Almacenamiento** permite borrar esas copias.
- **Series X solo se valida en una pantalla 4K** — En una pantalla menor la prueba termina, pero no queda validada.
- **Los resultados no se suben solos** — **Exportar a PortWatch** copia los archivos a una carpeta; los envías tú, y PortWatch decide si los acepta.
- Necesita DLSS o FSR. La prueba no usa generación de fotogramas ni desenfoque de movimiento, y no cambia tus ajustes, mods ni partidas.

### Cómo actualizar

1. Actualiza el launcher. Te ofrece la actualización él solo, como antes.
2. En **Biblioteca → Versiones**, instala Suspect Classic 3.1.0 y actualiza Suspect Native a la 3.1.0, los que uses. VIrage necesita el motor en la 3.1.0.
3. La primera vez que abras Suspect Native 3.1.0, prepara otra vez parte de sus programas. Puede tardar varios minutos: déjalo abierto.

### Probado

En un PC con Windows 11 y una RTX 3070 de 8 GB:

- La prueba rápida Series S desde la ventana, con los dos motores: completada y validada.
- La primera prueba de Classic sin caché de VIrage: copió la del jugador, terminó y quedó validada.
- Las siete pasadas (PortWatch) desde la ventana, Series S, con los dos motores: completadas y validadas. Series X: terminan, sin validar en una pantalla 1080p.
- Prueba de Referencia (siete pasadas), Series S, con Suspect Classic: completada y con el perfil validado. El sello de VIrage sale NON-COMPLIANT solo porque no pudo comprobar la generación de fotogramas. Con Suspect Native no se ha probado la Referencia.
- Las opciones puestas desde el launcher: los 46 ajustes del perfil PS5 Pro y otros tres sueltos llegan a Suspect Native al arrancar.
- Instalar de cero, actualizar desde la 3.0.1 y volver atrás, con datos de prueba: las partidas, los ajustes, los mods y las capturas siguen igual. La descarga desde GitHub solo se puede comprobar después de publicar.

### Fallos conocidos

- En Suspect Classic hay tirones conduciendo muy rápido. Pasa igual en la 3.0.0.
- En Suspect Native, con algunas Radeon RX 9000 pueden salir puntos azules en rejilla sobre el cielo, la niebla y las zonas oscuras. Pasa en la 3.0.1 y no está arreglado. A un jugador se le quitan un rato al reiniciar el juego.
- Series X gasta mucha memoria. En nuestro PC de 16 GB, la prueba de siete pasadas con Classic dejó Windows casi sin memoria libre: cierra otros programas.
- Series X no queda validada sin una pantalla 4K.
- En Suspect Native, con el MFG Unlocker incluido y Streamline, una RTX 40 se queda en 2x; F1 dice qué elegir para más.
- VIrage con Suspect Classic no arranca si la carpeta de datos de Suspect está dentro de una carpeta llamada mods, plugins o mfg.
- En Suspect Native, la generación de fotogramas con FSR a 4K en una tarjeta de 8 GB baja mucho los FPS, y el juego tarda en recuperarse al apagarla. A 1080p va bien.
- En Suspect Native, VIrage con sus ajustes de serie puede dar cifras bastante más bajas de lo que ves al jugar. Viene de cómo mide el benchmark; no pasa jugando. En Classic no lo hemos notado.

### Sin confirmar

- Generación de fotogramas de DLSS (RTX 40 y 50), con los dos motores.
- Tarjetas Radeon (e Intel).
- Suspect Boost en una partida real y con programas corrientes. Con programas de prueba cerró y volvió a abrir solo lo marcado; si uno no se cierra, el juego espera unos segundos (8 como mucho) y arranca igual. No sabemos cuánto ayuda al jugar.
- VIrage en tarjetas AMD, Intel, RTX 40 y RTX 50. Series X en una pantalla 4K.
- Los filtros nuevos en movimiento, con humo o lluvia.
- Nada se ha probado en Linux.
- No prometemos ninguna mejora de rendimiento.

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `0a2e3d3b6ce81a790b719a1317ad1b19ab6b88e144b3e3aa94adc921c7050ce3` |
| `Suspect-Classic-3.1.0.zip` | `d73799c38733a78cdb1904029cbab50679db32313f56635da717a8e3b1265e13` |
| `Suspect-Native-3.1.0.exe` | `2b36eb771b47fa498ed99799674bdde06953fbe156755de94eacb00a67f106b0` |

Los demás están en `SHA256SUMS.txt`.

Todo lo demás es como en las [notas de la 3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), con sus créditos.
