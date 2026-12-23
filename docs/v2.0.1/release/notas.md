## v2.0.1 · Streamline, HDR y ultrapanorámico

- **Arranque** — Corregido un bloqueo que podía dejar el launcher en *Preparando* cuando Streamline buscaba los archivos de renderizado neuronal de DLSS 5 al iniciar la gráfica.
- **HDR** — El motor consulta el HDR y el brillo del monitor elegido. Si no puede identificarlo de forma fiable, utiliza SDR.
- **Atajo para mando** — Con el juego en primer plano y los menús cerrados, pulsa **FIN** para desactivar el teclado y el ratón durante la partida. Pulsa **FIN** otra vez para recuperarlos. Solo afecta a la sesión actual. F6 sigue controlando la captura del cursor.
- **Ultrapanorámico** — El ajuste de resolución del monitor admite tamaños panorámicos fuera de la lista fija. En los modos compatibles de Series X, la interfaz ocupa el ancho de la pantalla por defecto. Puedes volver a centrarla en F10. El launcher reconoce pantallas 32:10, 48:9 y 64:9.
- **Linux / Proton** — [Perfil opcional de NVIDIA](https://github.com/DKSus17/Suspect/blob/v2.0.1/launcher/linux/PROTON.md) con importación verificada del SDK, ajustes de memoria de shaders, compilador nativo y opciones de HDR y vegetación. Experimental.

**Reutilización de caché** — En nuestro PC, la caché completa de la v2.0.0 pasó las 83.532 comprobaciones de pipelines sin traducir shaders nuevos. Conserva tu caché. Si cambias de controlador o faltan entradas, puede haber preparación adicional.

**¿Streamline 2× se queda en Preparando?** Conserva la caché. Prueba un arranque con la generación de fotogramas desactivada. Si funciona, indica la gráfica, el controlador, si tenías DLSS 5 activo y el último mensaje de progreso. Adjunta el informe de sesión por privado.

Actualiza el launcher y entra en **Biblioteca → Versiones** para instalar y seleccionar el motor oficial **v2.0.1**. Si probaste una solución local, comprueba qué motor figura **En uso**. Conserva la carpeta AppData y tus partidas.

Elige primero el perfil de imagen. Después ajusta la resolución a la del monitor, selecciona **Ultrapanorámico → Auto** y reinicia el juego. Para reducir la carga, elige una resolución 16:9 inferior y activa el modo ultrapanorámico. Si usas varias pantallas, Windows debe mostrarlas como una sola. Series S puede reducir la resolución. El motor adapta las salidas muy anchas al límite de 16.384 píxeles por textura. La VRAM disponible también influye.

Las pruebas por software cubren los cálculos de resolución e interfaz hasta 64:9. Falta confirmar el resultado en monitores físicos extremos y en una RTX 5080 con HDR. Si los blancos aparecen quemados, indica el monitor, el estado del HDR en Windows y los ajustes de F10, y adjunta un informe de sesión. El primer arranque con la caché vacía puede tardar 30 minutos o más.

[Discord](https://discord.gg/fN5pAaDZgJ) · [Fluxer](https://fluxer.gg/JFDI8D1K) · [Patreon](https://www.patreon.com/suspectproject)

GPL-3.0-or-later · larp-more-better v0.8.1 · VISE 0.9.5 by letilav0 (MIT) · NOTICE.md
