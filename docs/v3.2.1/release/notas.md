## v3.2.1 · Toda la pantalla iluminada en Intel Arc, y arreglos para Radeon y la generación de fotogramas

Una versión de arreglos para el launcher, Suspect Native y Suspect Classic. En Suspect Classic solo cambia una cosa: MVFG.

### Qué cambia en Suspect Native

- **MVFG debajo de tu coche** — Si conducías con la cámara mirando atrás, debajo de tu coche parpadeaba una franja clara de asfalto. Arreglado.
- **Generación de fotogramas con pocos FPS** — F1 te avisa cuando parte de menos de 20 FPS reales, que es cuando las imágenes generadas salen rotas. Es solo un aviso: lo que elegiste se queda.
- **El pelo de antes** — **F1 > Imagen > Pelo más fino con DLSS** es un interruptor nuevo. Si lo apagas, el pelo se ve como antes de la 3.2.0. Viene encendido.
- **Intel Arc, en Windows: las lámparas** — Iluminan toda la pantalla y no solo la parte izquierda. Lo ha confirmado un probador con una Arc B580.
- **Intel Arc, en Windows: el cierre al cargar el mundo** — Hay varios arreglos para la serie B. Ese mismo probador ya entra y juega.
- **Intel Arc, en Windows: el agua** — Con el trazado de rayos apagado, los reflejos salían a bloques. Esta versión lleva un arreglo que nadie ha visto todavía en una Arc.
- **Radeon RX 7000, en Windows** — El juego podía quedarse congelado a los pocos minutos. Esta versión lleva un arreglo, sin confirmar. Con él, los cables de la luz lejanos pueden verse más finos o con huecos.
- **Radeon, en Windows: luces de los coches y lluvia** — Un arreglo, sin confirmar, para los destellos en las luces de los coches y, en RX 6000, para las rayas de colores en la lluvia.
- **Radeon, en Linux** — En RX 7000 y posteriores, los cristales y los carteles ya no deberían parpadear en verde y rojo.
- **Ray Reconstruction en NVIDIA** — Con un espejo a la vista, la memoria de la tarjeta se iba llenando. Arreglado.
- **Caché de texturas RAM→VRAM** — Su cola crecía sin parar mientras jugabas. Arreglado.
- **Con el trazado de rayos apagado** — De noche ya no debería haber destellos oscuros, fotogramas en los que la luz desaparecía.
- **Mods del mando** — Un mod que cambia el código del mando del juego podía impedir que el juego arrancara. Ya no.
- **Shaders creados otra vez en cada arranque** — Si otro programa, un antivirus por ejemplo, tenía abierto el archivo de los shaders ya compilados, Suspect Native los creaba todos de nuevo, con tirones. Ahora lo lee igualmente; solo se quedan sin guardar los nuevos de esa partida.

### Qué cambia en Suspect Classic

- **MVFG debajo de tu coche** — El mismo arreglo que en Suspect Native. No cambia nada más.

### Qué cambia en el launcher

- **Partidas, en los dos sentidos** — En **Biblioteca → Partidas** puedes traer las del otro motor al que usas, o llevar las tuyas al otro. Si se fueran a sustituir unas más nuevas, te avisa, y antes se guarda una copia de ellas.
- **MFG Unlocker en un PC con dos tarjetas gráficas** — Ahora se decide por la tarjeta con la que corre el juego.
- **Restablecer todo, en las opciones de Suspect Native** — Si algo falla a medias, las copias que usa **Deshacer** ya no se quedan mezcladas.
- **Benchmarks** — Usa VIrage 1.0.1, con los perfiles de PortWatch: Series X (4K, sombras con trazado de rayos en ultra) y Series S (1080p, en bajo). Cada prueba de PortWatch dura unos 24 minutos. Deja el juego delante, porque VIrage le hace capturas. Los resultados de Series X hechos con la 1.0.0 no se pueden comparar con los nuevos. Si ya tenías VIrage, hay que descargarlo otra vez (3,7 MB).

### Cómo actualizar

1. Actualiza primero el launcher. Él mismo te ofrece la actualización, como antes.
2. En **Biblioteca → Versiones**, actualiza a la 3.2.1 el motor que uses. Suspect Classic es una descarga de unos 380 MB.
3. Deja abierto el primer arranque de Suspect Native. Lo que tarda depende de tu tarjeta:
   - Intel, en Windows: se preparan todos los shaders otra vez, y tarda.
   - Radeon: se rehace una parte. En Linux, las RX 7000 y 9000 los preparan todos una vez más.
   - NVIDIA: si vienes de la 3.2.0, los shaders no se crean otra vez.
4. En ese arranque, Suspect Native escribe en tu PC su propio programa, `suspect-native.exe`. Es nuestro, pero no está firmado: tu antivirus puede avisar.

Con Suspect Classic, si vienes de la 3.1.0, no esperas otra vez por los shaders.

### Probado

En un PC con Windows 11, un Ryzen 5 5600X y una RTX 3070 de 8 GB:

- En una instalación de la 3.2.0 con sus shaders ya creados, ninguno de los dos motores los volvió a crear.
- La prueba rápida de VIrage 1.0.1, en Series S y desde el launcher, quedó completada y validada con Suspect Classic y con Suspect Native. Los dos se vieron bien y se cerraron sin errores.
- Una prueba de PortWatch entera con Suspect Native, en Series S: completada y validada.
- Suspect Native va igual de rápido que en la 3.2.0: 31,7 FPS ahora y 31,6 antes, a 1080p con DLSS Calidad. Una pasada de cada una, sin el ajuste de VIrage que lo frena (mira Fallos conocidos).

Y en el PC de un probador con una Arc B580, en Windows, con una versión de prueba de la 3.2.1: toda la pantalla estaba iluminada, y el juego funcionó 14 minutos y se cerró sin problemas.

### Sin confirmar

Estos cambios están en la 3.2.1, pero nadie los ha confirmado todavía en el juego. Cuéntanos cómo van:

- MVFG debajo de tu coche: nuestras pruebas dan bien ese caso, pero en el juego no hemos conducido mirando atrás para verlo.
- Intel Arc: el agua con el trazado de rayos apagado. La serie A no la ha probado nadie.
- Radeon, en Windows: el congelado en RX 7000, las luces de los coches y la lluvia en RX 6000.
- Radeon, en Linux: los cristales y los carteles. El arreglo viene de un probador.
- Ray Reconstruction con un espejo a la vista: no lo ha probado ningún probador.
- Con el trazado de rayos apagado, los destellos oscuros de noche.
- El archivo de los shaders ya compilados abierto en otro programa: funciona en nuestras pruebas, pero no lo hemos visto en el PC que nos lo avisó.
- La caché de texturas RAM→VRAM y los mods del mando: solo han pasado nuestras pruebas automáticas.
- En el launcher, el MFG Unlocker con dos tarjetas y un restablecer que falla a medias: solo han pasado nuestras pruebas automáticas.
- VIrage 1.0.1: no hemos hecho una prueba de PortWatch entera con Suspect Classic ni en Series X.
- Lo que ya estaba sin confirmar en la [3.2.0](https://github.com/DKSus17/Suspect/releases/tag/v3.2.0).

No prometemos ninguna mejora de rendimiento.

### Fallos conocidos

- Con MVFG, en los dos motores, todavía puede verse una franja clara debajo de **otros** coches mientras se mueven, y las señales muy cercanas pueden salir rotas.
- En Intel Arc, con Suspect Native: pocos FPS (una B580 se queda en unos 25 a 1080p, en la única medida que tenemos), luz mal con el trazado de rayos encendido y zonas demasiado claras al atardecer.
- En Linux con una Radeon, Suspect Native va a unos 5 FPS. Lleva un arreglo dentro, pero apagado, porque puede congelar la imagen a los minutos.
- En Linux con NVIDIA, Suspect Native puede parar la tarjeta y da tirones. No hay arreglo.
- En una RX 9070 XT, un probador vio parpadeos de luz en los cristales de algunos coches y sombras debajo de los coches que a veces desaparecen. No sabemos si la 3.2.1 lo cambia.
- En una RTX 50, el parabrisas de un coche puede verse raro. Viene del efecto que dejamos fuera para que el juego no se cierre.
- En Suspect Native, hasta que estén creados todos los shaders, el juego puede pararse unos segundos la primera vez que muestra algo.
- En Suspect Native a 3840x2160, el HUD puede parpadear o verse doble si activas la generación de fotogramas mientras juegas. Reinicia el juego una vez.
- En Suspect Native, la generación de fotogramas con FSR a 4K en una tarjeta de 8 GB baja mucho los FPS. A 1080p va bien.
- En Suspect Native con una imagen de 21:9 o 32:9, la franja oscura detrás de las pestañas del mapa no llega a los lados.
- Tras un arranque desde Steam en el que se abrió el launcher, Steam muestra el juego en marcha hasta que cierras el launcher.
- En Suspect Classic hay tirones al conducir muy rápido.
- En Suspect Native, VIrage con sus ajustes de serie puede dar cifras bastante más bajas de lo que ves al jugar. Con Suspect Classic no arranca si la carpeta de datos de Suspect está dentro de una carpeta llamada mods, plugins o mfg.
- Series X gasta mucha memoria: con 16 GB, cierra otros programas. No queda validada sin una pantalla 4K.

### Créditos

Suspect Native 3.2.1 sigue siendo una versión modificada de [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), de TrustNo1 y sus colaboradores. Lo nuevo de esta versión:

- **Intel Arc** — Las lámparas, el agua y casi todo lo que evita que el juego se cierre, de OreoFR para Mandy. Una parte viene de MaxiMaster3557 (cnf-larp-arc-b580) y de Zum0DePapaya. Seguir con los shaders después de que la tarjeta se pare, de underlight3d para Mandy, a partir de una idea de Coroq.
- **Radeon** — Lo nuevo en Windows, de Xiaohu Launcher, de larpxiaohu, que cita entre sus fuentes a ButterCream y a Clancy, de ka1qux. Los cristales en Linux, de uno de los probadores de Suspect, que está nombrado en `NOTICE.md`.
- **De Darner, posterior a la versión de la que sale la nuestra** — El espejo con Ray Reconstruction, de Zenka. La caché de texturas, la luz con el trazado de rayos apagado y los mods del mando, de sus colaboradores.
- **Launcher** — El MFG Unlocker con dos tarjetas, de rohKane. El restablecer, de sikrohytv125.

Todos estos proyectos llevan licencia GPL-3.0. La lista completa es el `NOTICE.md` que acompaña a Suspect Native.

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `e87ea2e0e9ba3707d9dcca0cd4dea7570890abc12e9df18663de0d87b8e3ae0b` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.2.1.exe` | `6b4cf2c76922b0bed9bd8e60c0f54fb98de20d38a0388364f74d4e219c13a1a6` |

Los demás están en `SHA256SUMS.txt`.

Todo lo demás es como en las notas de la [3.2.0](https://github.com/DKSus17/Suspect/releases/tag/v3.2.0), la [3.1.1](https://github.com/DKSus17/Suspect/releases/tag/v3.1.1), la [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) y la [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), con sus créditos.
