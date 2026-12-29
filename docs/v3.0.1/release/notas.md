## v3.0.1 · Tus contenidos adicionales en Suspect Native, y tus partidas en cualquiera de los dos motores

Una actualización pequeña del launcher y de Suspect Native. **Suspect Classic no cambia**: sigue en la 3.0.0 y no tienes que volver a descargarlo.

### Qué fallaba

En la versión anterior, tus contenidos adicionales aparecían en **Ajustes**, pero el launcher solo enviaba esa información a Suspect Classic. Ahora también los reconoce Suspect Native. Tus partidas solo iban en un sentido, el mando de Xbox vibraba sin parar en los coches y Discord no mostraba el juego.

### Qué cambia

- **Tus contenidos adicionales llegan a Suspect Native** — El que tenga su propio paquete en la carpeta del juego se activa solo, como en Classic. Si habías activado alguno para Classic, también lo está para Native.
- **Un interruptor para cada uno con Native** — Ahora están en **Ajustes → Contenido adicional** con Suspect Native en uso, también en un PC sin Classic. Activa uno solo si lo tienes: el juego funciona sin Microsoft Store, así que aquí nada puede comprobar una licencia.
- **Lo que activaste en el menú F1 de Native se mantiene** — El launcher se suma a eso y no lo sustituye.
- **Tus partidas, en cualquiera de los dos motores** — **Biblioteca → Partidas** las trae de Classic a Native y de Native a Classic, cuando quieras. Antes se guarda una copia de las que sustituye, así que puedes volver atrás. Hasta ahora solo iba de Classic a Native, y una sola vez.
- **Copias de las partidas de Native** — El launcher hace una cada vez que terminas de jugar, como ya hacía con Classic. Puedes volver a cualquiera, hacer las tuyas o importar una.
- **Vibración del mando de Xbox en Suspect Native** — En coche, el motor ya no hace vibrar el mando a tope todo el tiempo, y los gatillos descansan con el mapa abierto.
- **Discord muestra Suspect Native** — Tu perfil dice que juegas a Suspect, como con Classic, y sin necesitar PowerShell. Puedes apagarlo en **Ajustes → Mostrar en Discord**. Si lo habías apagado para Classic, aquí también lo está.
- **Las casillas de números de los ajustes** — La unidad ya no tapa la cifra, como pasaba en los FPS en segundo plano.

Tus partidas, ajustes y mods siguen donde están, y el primer arranque tras actualizar no vuelve a ser largo: se conserva lo que Native ya había preparado del juego.

### Cómo actualizar

1. Actualiza el launcher. Te ofrece la actualización él solo, como antes.
2. En **Biblioteca → Versiones**, actualiza Suspect Native a la 3.0.1. Van juntos: este launcher no arranca Suspect Native 3.0.0, y Native 3.0.1 necesita este launcher.
3. Mira **Ajustes → Contenido adicional** y arranca el juego.

### Probado

Dentro del juego, en un PC con Windows 11 y una RTX 3070 de 8 GB:

- Actualizar Suspect Native desde la 3.0.0 en el launcher. Se conservó todo: lo que ya tenía preparado del juego, sus texturas y lo que el jugador había elegido.
- Una partida bien avanzada, llevada de Classic a Native y de Native a Classic: cada motor la cargó en el mismo punto. En esa partida no se dibuja la piel del personaje, en ninguno de los dos motores. Con la 3.0.0 pasaba igual, antes de copiar nada, y la 3.0.1 no lo cambia.
- Con el interruptor de Ultimate Edition activado, el juego preguntó por ella y recibió que es tuya.
- La copia de las partidas de Native al terminar de jugar, un mod añadido desde un ZIP y lo que muestra Discord.

### Sin confirmar

- Si el contenido de cada uno aparece en el juego: no lo hemos comprobado dentro del juego con la 3.0.1. Ninguno de los dos motores carga todavía paquetes de contenido adicional, así que lo que venga solo en un paquete puede no aparecer.
- La vibración con un mando de Xbox en la mano: no tenemos ninguno. El arreglo se ha comprobado contra el propio programa del juego.
- Suspect Native en tarjetas AMD, Intel, RTX 40 y RTX 50, y todo en Linux: igual que en la [3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0).

Todo lo demás es como en las [notas de la 3.0.0](https://github.com/DKSus17/Suspect/releases/tag/v3.0.0), con sus créditos.
