# Cambios

## VIctory Suspect v1.0 (motor `1.0.0`), 2026-12-17

**Corregido**
- Rayas negras arriba y abajo en pantalla completa sin bordes: el motor ajustaba la ventana a la medida que tenía con el
  marco puesto. En 1920x1080 el juego se quedaba en 1920x1049.
- Cada versión nueva repetía entera la preparación de shaders. Ahora el motor apunta los que ya ha probado con tu tarjeta
  y tu driver, y solo prepara lo nuevo. La primera vez con la v1.0 todavía hay que crear esa lista.
- Cambiar los controles de teclado y ratón ya no obliga a rehacer los shaders preparados (PR 116 de Bogdy, OddPenguin).

**Cambiado** (sin medir todavía si mejora)
- Tarjetas de 8 GB: las texturas y el mapa pueden usar más memoria (dos quintas partes en vez de un tercio).
- PC con 14 GB de RAM o más: más margen para las lecturas del disco (como VODKA 0.7.7).
- El registro dice cuándo una lectura del juego tarda más de 250 ms: sirve para encontrar parones al conducir.

**Launcher**
- Página Mods: Bogdy Menu 1.0.0, de ByBogdy, dentro del launcher y apagado hasta que lo actives (F2 en el juego). También
  abre una carpeta para tus propios mods.
- Botón de Patreon en la barra de título.
- Descarga el motor con un botón, desde la página del proyecto, y comprueba que es el correcto.
- Textos más claros en la primera instalación, y «Crear ZIP» también sin haber jugado.
- Antes de jugar, ofrece una vez el perfil del driver de NVIDIA si falta.
- Opción experimental nueva, apagada: espera en las ventanas iluminadas (PR 72 de Bogdy, mynzjerko).
- No deja jugar si a la carpeta del juego le faltan archivos que necesita para arrancar, y dice cuáles.
- Opción experimental nueva, apagada: más hilos para leer texturas, para CPU de 12 hilos o menos.

## Motor v1.0beta2 (`1.0.0-beta.2`), 2026-12-17, sin publicar

**Corregido**
- Una versión recién instalada jugaba su primera partida sin DLSS: el launcher copiaba los archivos de NVIDIA después de
  preparar el arranque. El juego usaba su propio escalado y la imagen se veía borrosa.
- F9 y F10 decían el escalador elegido aunque no funcionara. Ahora dicen el que se usa de verdad, y F9 avisa si el elegido
  no está y qué hacer. Los benchmarks también guardan el que se usa.

## Motor v1.0beta (`1.0.0-beta.1`), 2026-12-17, sin publicar

Jugada en dos PC: ver [TEST_RESULTS.md](TEST_RESULTS.md) y [docs/v1.0beta](docs/v1.0beta/README.md).

**Nuevo**
- Monitor F9 rehecho: compacto, avanzado, desarrollador y oculto. Recuerda el último; esquina, tamaño, opacidad y datos se
  eligen en F10.
- Menú F10 rehecho: los cambios se preparan y se aplican juntos, se pueden descartar, y los de pantalla piden confirmación
  en 15 segundos. Dice qué está en uso, qué falta por aplicar, qué se recomienda y quién lo eligió.
- «Optimizar mi PC»: propone valores según la memoria, la velocidad de la tarjeta y tu resolución, y guarda tres perfiles
  propios.
- Benchmark de 60 segundos con comparación de resultados.
- Últimos ajustes estables, para volver atrás desde F10 o desde el launcher.
- Sensores de NVIDIA: temperatura, consumo, reloj y Resizable BAR.
- El informe de fallo dice el motivo y los 30 segundos anteriores.

**Corregido**, con arreglos tomados de VODKA 0.7.7
- Windows podía frenar la velocidad de la CPU: la segunda petición borraba la primera.
- Las texturas sin niveles esperaban turno sin avanzar cuando había muchas.
- Las copias pendientes no contaban al decidir si cabía más memoria en la tarjeta.
- El informe de pérdida de la GPU podía quedarse esperando.

**Opciones nuevas, apagadas**
- Gestión de VRAM por zonas (F10).
- Fotogramas regulares con VSync, un cerrojo por tipo de memoria y liberar Super Resolution con Ray Reconstruction
  (launcher, Rendimiento).

**Launcher 1.0**
- Si cambias en F10 algo que puso el launcher, tu cambio manda y el launcher lo recoge.
- Su recomendación es la misma que la de F10, y el informe incluye los últimos benchmarks.

## Primer motor 1.0.0 (interno, sin publicar) y Launcher 1.0, 2026-12-17

Base: VIctory Bogdy V2.5.0.
