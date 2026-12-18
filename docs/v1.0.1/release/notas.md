# VIctory Suspect v1.0.1

VIctory Bogdy solo para tarjetas NVIDIA, con su propio launcher. Más fluido que la v1.0, con generación de fotogramas en
todas las RTX y el menú de mods encendido para todos.

**Más fluido**
- Las texturas ya no llegan tarde cuando el procesador va justo: menos carretera borrosa al conducir rápido y muchos
  menos tirones en las escenas cargadas.
- Trazado de rayos «Ligero» y «Desactivado»: los personajes ya no parpadean.

**NVIDIA**
- Generación de fotogramas en todas las RTX: DLSS 2x en las RTX 40 y 50, hasta 6x en las RTX 50, y FSR 2x en las RTX 20
  y 30.
- DLSS 5 se pide en todas las RTX. Hoy el driver de NVIDIA solo lo da en las RTX 50; si NVIDIA lo abre a más tarjetas,
  funcionará sin actualizar nada.
- MFG Unlocker opcional (no oficial, no va incluido): eliges tu propio archivo, y el launcher enseña su ruta, su SHA-256
  y si está firmado. Solo funciona un generador de fotogramas a la vez.
- Ray Reconstruction y DLSS 5 tienen sus propios controles en el launcher y en F10.
- La generación de fotogramas empieza de cero tras un tirón de más de 100 ms, un cambio de tamaño o un fotograma
  saltado, y DLSS tras un menú, una carga o Alt+Tab: menos fotogramas emborronados.

**Launcher**
- Menú de mods (Bogdy Menu 1.0.0, de ByBogdy) encendido para todos: en el juego, pulsa F2. Se puede apagar en Mods.
- Arrancar sin el launcher: Ajustes > «Arrancar sin el launcher» crea un acceso directo en el escritorio, y Steam
  (también Big Picture) puede arrancar el juego con `--play` en sus opciones de lanzamiento. Si un motor nuevo tiene que
  preparar antes los shaders, se abre el launcher para mostrarlo y el juego arranca al terminar.
- 13 idiomas: inglés, español, francés, portugués de Brasil, ruso, alemán, rumano, árabe, italiano, turco, polaco, chino
  simplificado y japonés.
- Cuatro perfiles de rendimiento, benchmarks fijados a la compilación exacta con la que se hicieron, el monitor F9 arriba
  en el centro, ayuda con los archivos de NVIDIA y ultrawide (21:9 y 32:9).

**F9 y F10**
- F9 enseña por separado los FPS reales y los generados, los FPS en pantalla y el multiplicador medido. Nada es una
  estimación: lo que no se puede contar sale como «—».
- F10 dice por qué una fila no hace nada, y una línea «Funcionando ahora» enseña lo que funciona de verdad.

**Lo que hemos medido** (una partida por PC, FPS reales, sin contar los generados)
- RTX 3070 con un Ryzen 5 5600X, 1080p, DLSS Calidad: de 26 a 30 según lo cargada que esté la escena. 20 tirones por
  minuto, frente a 47 con la primera beta de esta versión, que iba como la v1.0.
- RTX 5080 con un Ryzen 7 9850X3D, 4K, DLSS Equilibrado y generación de fotogramas 2x, limitado a 40: 38, y un solo
  tirón de más de 100 ms en 12 minutos.
- El primer arranque de una versión nueva prepara los shaders: 3 minutos en esa RTX 5080, 8 en la RTX 3070.

**Lo que todavía falla**
- En los PC cuyo límite es el procesador, la carretera aún puede verse borrosa un momento, menos que antes.
- Hay un congelón de alrededor de un segundo al cargar el mundo.
- La generación de fotogramas múltiple (3x o más) no la hemos probado.
- Los 11 idiomas nuevos son traducciones automáticas, revisadas una vez: si hablas alguno, dinos qué suena mal.
- Los programas no están firmados: Windows puede avisarte al abrirlos.

**Instalación**: descarga `VIctory-Suspect-Launcher.exe`, ábrelo y pulsa «Descargar motor» en Versiones. Si vienes de la
v1.0, basta con cambiar el launcher: tus ajustes, tus partidas y los archivos de NVIDIA se quedan. El resto de pasos está
en `LEEME.txt`.

**Problemas y apoyo**: https://www.patreon.com/suspectproject

Licencia: GPL-3.0 o posterior. El código fuente está en este repositorio. Basado en VIctory Bogdy V2.5.0; todos los
créditos están en `NOTICE.md`. No tiene relación con Rockstar Games, Take-Two, Microsoft ni NVIDIA.
