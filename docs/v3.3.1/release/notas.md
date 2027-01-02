## v3.3.1 · Volver al Suspect Native anterior, saber por qué se cerró y preparar más shaders antes de jugar

Una actualización pequeña para Suspect Native y el launcher. Suspect Classic no cambia: sigue en la 3.2.1.

### Lo más importante

- **Volver a la versión anterior** — Si una actualización de Suspect Native te va peor, cierra el juego y pulsa **Volver a** en **Biblioteca → Versiones**. No descarga nada, y tus partidas y ajustes se quedan donde están. Solo se guarda una versión, y solo si actualizas Suspect Native desde el launcher 3.3.1.
- **Por qué se cerró** — Si la última partida con Suspect Native acabó mal, el launcher te dice en la primera página la causa, si el registro la da, y qué hacer. Si no se sabe, también lo dice, y te deja crear el informe para mandárnoslo.
- **Más shaders antes de jugar** — El juego podía pararse la primera vez que mostraba algunos objetos transparentes: hasta 3,9 segundos en el registro de una Arc. Suspect Native prepara ahora más, para evitar esos parones: 329 en nuestro PC, con sus variantes. Si nunca has jugado, se preparan después de tu primera partida. En nuestro PC no salieron en 14 recorridos, que son pocos para asegurarlo; en otras tarjetas falta comprobarlo. No quita los demás tirones.
- **Recomendado para tu PC** — Un botón nuevo en las opciones de Suspect Native. Propone ajustes según tu tarjeta, tu memoria, tu procesador y tu pantalla. Ves cada cambio antes de aplicarlo y puedes deshacerlo. Es un punto de partida, no una prueba de tu PC.

### Qué cambia en Suspect Native

- **Generación de fotogramas a más de 2x** — Si pides más de lo que hace el tipo elegido, F1 te dice que MVFG viene incluido y llega a 6x en cualquier tarjeta. Sigue siendo experimental.
- **Más imágenes de las que caben en la pantalla** — Si la generación de fotogramas hace más de las que tu pantalla puede mostrar, F1 te avisa.
- **Contador con la generación de NVIDIA** — En algunas tarjetas, NVIDIA no dice cuántas imágenes ha mostrado. Ahora el juego se lo pregunta a Windows y, si llegan menos de las que pediste, deberías verlo en F1 y F3.
- **Zoom con la rueda** — Con los controles TrueKeys, que son los de serie, y prismáticos o mira, la rueda del ratón debería acercar y alejar también sin mantener pulsado el botón de apuntar.
- **Resizable BAR** — Si está encendido pero Windows o el controlador no dejan usarlo, el registro ya no te manda a la BIOS. No cambia los FPS.
- **Registro de los cierres** — Si la tarjeta deja de responder, guarda más datos para que podamos buscar la causa. No evita el cierre.

### Qué cambia en el launcher

Todo esto es para Windows, y también lo de arriba sobre volver a la versión anterior, por qué se cerró y lo recomendado para tu PC. En el launcher de Linux solo cambia el número de versión.

- **Partidas de otros launchers** — **Partidas** enseña las que encuentra en tu PC y te deja traer una copia. Las originales no se tocan.
- **Importar carpeta** — Si eliges la carpeta de datos de otro launcher, entran las partidas en uso y no una copia de seguridad antigua.
- **Compartir tus ajustes** — En **Gráficos**, guarda tus opciones gráficas de Suspect Native en un archivo para otro jugador, o abre uno suyo. Ves los cambios antes de aplicarlos, y el archivo no lleva nada de tu PC: ni la resolución, ni los límites de memoria, ni las teclas.
- **Abrir carpeta** — En **Partidas** puedes abrir la de tus partidas, y en **Ajustes → Carpetas** también la de los ajustes del juego. Son las del motor que uses.
- **Actualizar los dos con un botón** — Actualiza primero el launcher y después Suspect Native. Lo trae el launcher 3.3.1, así que servirá a partir de la próxima versión.
- **Idiomas** — Los textos nuevos están en todos los idiomas del launcher. Las traducciones no las ha revisado nadie que hable esos idiomas de nacimiento: si algo suena raro, dínoslo.

### Cómo actualizar

Esta vez, los dos por separado y en este orden:

1. Actualiza primero el launcher. Él mismo te ofrece la actualización, como antes.
2. En **Biblioteca → Versiones**, actualiza Suspect Native a la 3.3.1. Hazlo con el launcher 3.3.1 ya abierto: el 3.3.0 te pedirá que lo actualices antes, porque no guarda la versión que tienes y sin ella no hay botón para volver. Suspect Classic no hay que descargarlo otra vez.
3. La ventana de preparar shaders saldrá una vez más. Solo crea lo que falta. En nuestro Ryzen 5 5600X tardó 1 minuto; en una Intel Arc calculamos de 3 a 8, según el procesador, sin medir. Si no quieres esperar, pulsa **Jugar ya**: el resto se crea más tarde, y la ventana puede volver a salir hasta que termine.
4. En Linux, vuelve a pasar el instalador, como dice la [guía de Linux](https://github.com/DKSus17/Suspect/blob/main/launcher/linux/README.md).

### Probado

En nuestro PC (Windows 11, Ryzen 5 5600X, RTX 3070 de 8 GB, sin Resizable BAR):

- **Pruebas automáticas** — Las del launcher y las de Suspect Native pasan todas.
- **Instalar, actualizar desde la 3.3.0 y volver a ella** — Bien, con las órdenes del launcher y datos de prueba: las partidas y los ajustes quedan intactos, y el launcher guarda el Suspect Native anterior. También hemos pulsado el botón para volver y el de regresar a la 3.3.1.
- **Botones nuevos, pulsados en la ventana del launcher** — Bien: **Recomendado para tu PC**, con su deshacer, y traer una copia de las partidas de otro launcher, con una partida inventada.
- **En el juego** — 14 recorridos con VIrage 1.1.2, el 1 de enero de 2027: por la ciudad, por el agua y de noche con niebla, con Series S a 1080p y DLSS en Calidad. Sin cierres ni errores.
- **Parones por crear shaders** — Ninguno en esos 14. Con la 3.3.0 hubo 3 en 24 recorridos, de 0,7 a 1 segundo. Son pocos recorridos para asegurar que no vuelvan, pero uno de los shaders que pararon la 3.3.0 está entre los que la 3.3.1 ya prepara antes de jugar.
- **Actualizar una 3.3.0 con sus shaders ya creados** — Creó 658 de 115.063 en 1 minuto. El arranque siguiente no creó ninguno.
- **FPS contra la 3.3.0** — Iguales: 34,8 de media con las dos. En el 1 % más lento, 25,8 frente a 24,5, que cabe en lo que varían dos pasadas iguales. Cuatro pasadas de cada una por la ciudad, alternadas, sin generación de fotogramas.

### Sin confirmar

Cuéntanos cómo van:

- Que los shaders nuevos quiten esos parones en otras tarjetas, y lo que tarda la preparación en otros PC.
- El zoom con la rueda. Hemos encontrado una causa leyendo el código, pero nadie lo ha probado en el juego.
- El contador con la generación de NVIDIA, en las tarjetas donde NVIDIA no da la cifra.
- Lo recomendado para tu PC en Radeon, en Intel Arc y en la mayoría de las NVIDIA. Solo tenemos medidas de una RTX 3070.
- Que las partidas de otros launchers carguen en Suspect. Las carpetas coinciden, pero no hemos cargado ninguna.
- Que una partida guardada con la 3.3.1 se abra al volver a una versión anterior.
- Lo que ya estaba sin confirmar en la [3.3.0](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0).

No prometemos ninguna mejora de rendimiento: en nuestro PC va igual que la 3.3.0.

### Fallos conocidos

Siguen los de la [3.3.0](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0). Esta versión tampoco arregla estos, porque aún no hemos encontrado la causa o un arreglo que funcione:

- Cierres al entrar en el mundo del juego, en Radeon e Intel Arc. Si te pasa, mándanos el informe.
- Puntos o manchas raras en los reflejos del agua.
- Una estela en los coches, o un coche que se ve doble, con FSR.
- Pantalla negra al abrir el juego desde Steam.
- Texturas que tardan en llegar, por ejemplo cuando el disco no da abasto.

### Créditos

Suspect Native 3.3.1 sigue siendo una versión modificada de [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), de TrustNo1 y sus colaboradores. Los créditos siguen igual que en la 3.3.0. La lista completa es el `NOTICE.md` que acompaña a Suspect Native.

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `7fbbc8034f2ae7594c3e30021152c5b96496a4ae6d08093f532a4d04f5e727f7` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.3.1.exe` | `74959b38b20b4047c3021da58a0a2caf16e8dfda3fa2d0e95d50488b768daa87` |

Los demás están en `SHA256SUMS.txt`. Todo lo demás es como en las notas de la [3.3.0](https://github.com/DKSus17/Suspect/releases/tag/v3.3.0), con sus créditos.
