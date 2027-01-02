## v3.1.1 · Sombras sin rayas y pantallas ultrapanorámicas en Suspect Native

Una actualización pequeña del launcher y de Suspect Native. **Suspect Classic no cambia**: sigue en la 3.1.0 y no tienes que volver a descargarlo.

### Qué fallaba

En Suspect Native 3.1.0, con **Sombras del sol con trazado** por encima de bajo, salían filas de cuadros sin luz del sol en el suelo, las paredes y los árboles. Con **Sombras locales con trazado** por encima de bajo, las lámparas no hacían sombra y su luz atravesaba las paredes. Nos avisaron jugadores de las dos cosas. Además, con la 3.1.0 instalada, el launcher podía ofrecerte «actualizar» Suspect Native a la 3.0.1.

### Qué cambia en Suspect Native

- **Sombras del sol** — Corregidas: ya no salen esas filas de cuadros. F1 avisa ahora de que ese ajuste pide reiniciar el juego; antes decía que cambiaba al momento.
- **Sombras de las lámparas** — Corregidas: con **Sombras locales con trazado** por encima de bajo, lámparas y farolas vuelven a hacer sombra. Este ajuste baja los FPS y pide reiniciar el juego.
- **Pantallas ultrapanorámicas** — El HUD, los menús, el mapa y las marcas del mundo usan todo el ancho de la imagen en 21:9 y 32:9, y también toman la forma de la imagen en 16:10 y 4:3. El cursor del mapa y el puntero de los menús están donde tienes el ratón.
- **La imagen, con la forma de tu pantalla** — Si no has elegido una resolución y tu pantalla es 21:9, 32:9 o 16:10, la imagen toma esa forma sola. Con los ajustes de Series S no lo hace, y con ellos empiezan todas las tarjetas de 8 GB o menos: ahí elige tú la resolución. Si ya jugabas con la 3.1.0 o antes, puede que tengas guardada una de 16:9: míralo en **F1 > Imagen > Resolución** y elige la tuya una vez. La forma 4:3 se elige en **Relación de aspecto**, solo con Series X a 2560x1440.
- **Dos opciones en F1 > Imagen** — **Compatibilidad ultrapanorámica** permite apagarlo, y **Escala de interfaz ultrapanorámica** cambia el tamaño del HUD y los menús. Las dos piden reiniciar el juego.
- **Resoluciones nuevas** — 3840x1200 y 3840x1080 en F1 y en el launcher, y 5120x2160 en el launcher. Si aplicas uno de los **Preajustes** de F1, vuelve a elegir después tu resolución: ponen una de 16:9.
- **Puntos azules en las Radeon RX 9000** — La rejilla de puntos sobre la niebla, el cielo y las zonas oscuras se oculta sola en esas tarjetas. No sabemos la causa, y no hemos podido comprobarlo en una de ellas.
- **Texturas** — La 3.1.0 podía mover por su cuenta todas las texturas de una vez cuando Windows le quitaba memoria a la tarjeta, y eso podía causar un parón. La 3.1.1 ya no lo hace sola.
- **Error al arrancar** — Si te salía «no low addresses are to be had»: el juego reserva ahora esas direcciones antes que nada, y eso debería evitarlo. No está confirmado en un PC que lo tuviera.

### Qué cambia en el launcher

- **Actualizaciones** — Ya no ofrece una versión de Suspect Native anterior a la que tienes.
- **Informes** — El ZIP de **Diagnóstico** lleva también el registro y los ajustes de Suspect Native, y **Problemas del último registro** también lee el suyo. Antes, solo los de Classic. Lo que el modo online escribe en el registro (chat, nombres, códigos de sala y direcciones) no se incluye, tampoco en el ZIP que se hace desde F1.
- **Aviso de que la salida supera el escritorio** — Ahora va por el monitor que elegiste para el juego.
- **Trazado de rayos en la tarjeta, en Suspect Classic** — La explicación dice ahora que, si lo desactivas, los interiores pueden verse lavados.

Tus partidas, ajustes y mods siguen donde están.

### Cómo actualizar

1. Actualiza el launcher. Te ofrece la actualización él solo, como antes.
2. En **Biblioteca → Versiones**, actualiza Suspect Native a la 3.1.1. Con Suspect Classic no tienes que hacer nada.
3. La primera vez que abras Suspect Native 3.1.1, prepara otra vez unos pocos programas. Al hacerlo crea en tu PC su propio programa, `suspect-native.exe` (`suspect-native.new` mientras se escribe). Es nuestro, pero no está firmado: tu antivirus puede avisar.

### Probado

En un PC con Windows 11, un Ryzen 5 5600X y una RTX 3070 de 8 GB, con Suspect Native 3.1.1:

- Actualizar desde la 3.1.0 y desde la 3.0.1: arranca y termina sin errores, y las partidas y los ajustes siguen igual.
- Las sombras del sol y de las lámparas con trazado por encima de bajo: se ven bien.
- El menú de pausa y el mapa a 2560x1080 y 3840x1080, y el dinero del HUD a 3840x1080, en una pantalla 16:9 con franjas negras: llegan a los dos lados.
- FPS a 4K con DLSS Calidad en VIrage: no bajan respecto a la 3.1.0.

### Sin confirmar

- El modo ultrapanorámico en una pantalla de ese tipo: aquí solo tenemos una 16:9. La interfaz y el cursor del mapa vienen de Darner, donde ya se usan. Que la imagen tome sola la forma de la pantalla es nuestro, y no lo hemos visto en una. A lo ancho no hemos visto aún el minimapa ni las marcas del mundo, ni hemos movido el cursor con el ratón.
- Los puntos azules en una Radeon RX 9000, y el error al arrancar en un PC que lo tuviera.
- Todo lo que ya estaba sin confirmar en la [3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0): la generación de fotogramas de DLSS en RTX 40 y 50, las tarjetas Radeon e Intel, y Linux, entre otras cosas.
- No prometemos ninguna mejora de rendimiento.

### Fallos conocidos

- En Suspect Native con una imagen de 21:9 o 32:9, la franja oscura detrás de las pestañas del mapa no llega a los lados. Solo es estético.
- En Suspect Native, con la generación de fotogramas de FSR, la sombra de los coches puede verse a trozos en movimiento.
- En tarjetas Intel Arc, Suspect Native puede cerrarse al cargar el mundo. Todavía no tiene arreglo.
- En Suspect Native a 3840x2160, el HUD puede parpadear o verse doble con la generación de fotogramas. Para evitarlo, elige otra resolución.
- En Suspect Native, la generación de fotogramas con FSR a 4K en una tarjeta de 8 GB baja mucho los FPS, y el juego tarda en recuperarse al apagarla. A 1080p va bien.
- En Suspect Native, con el MFG Unlocker incluido y Streamline, una RTX 40 se queda en 2x; F1 dice qué elegir para más.
- En Suspect Native, VIrage con sus ajustes de serie puede dar cifras bastante más bajas de lo que ves al jugar. Viene de cómo mide el benchmark; no pasa jugando. En Classic no lo hemos notado.
- En Suspect Classic hay tirones conduciendo muy rápido. Pasa igual en la 3.0.0.
- VIrage con Suspect Classic no arranca si la carpeta de datos de Suspect está dentro de una carpeta llamada mods, plugins o mfg.
- Series X gasta mucha memoria. En nuestro PC de 16 GB, la prueba de siete pasadas con Classic dejó Windows casi sin memoria libre: cierra otros programas.
- Series X no queda validada sin una pantalla 4K.

### Créditos

La interfaz ultrapanorámica, el cursor del mapa, lo de los puntos azules y las texturas, y el arreglo del arranque vienen de [Darner](https://git.gtahub.st/TrustNo1/Darner) (GPL-3.0-or-later), de TrustNo1, con el trabajo de LooN, LazyRedCat y sher1y. La interfaz ancha y el mapa siguen a VI-Ultrawide, de outcome (MIT).

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `9c4c07d0c2cb47574168085b9b388922b6c62122b980c21102d109ed7afe662e` |
| `Suspect-Classic-3.1.0.zip` (el mismo de la 3.1.0) | `d73799c38733a78cdb1904029cbab50679db32313f56635da717a8e3b1265e13` |
| `Suspect-Native-3.1.1.exe` | `567266d51c7840f20e7dafb0093efcb6652e431d76184525f90258ef6a2e53bd` |

Los demás están en `SHA256SUMS.txt`.

Todo lo demás es como en las [notas de la 3.1.0](https://github.com/DKSus17/Suspect/releases/tag/v3.1.0) y de la [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), con sus créditos.
