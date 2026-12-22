<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · NVIDIA Edition"></p>

# VIctory Suspect v2.0.0 · NVIDIA Edition

[English](README.md) · [Website](https://dksus17.github.io/Suspect/) · [GitHub Releases](https://github.com/DKSus17/Suspect/releases/tag/v2.0.0) · [Instalación](docs/v2.0.0/release/LEEME.txt)

**[Launcher para Windows](https://github.com/DKSus17/Suspect/releases/download/v2.0.0/VIctory-Suspect-Launcher.exe) · [ZIP del motor](https://github.com/DKSus17/Suspect/releases/download/v2.0.0/VIctory-Suspect-Engine-2.0.0.zip) · [SHA-256](https://github.com/DKSus17/Suspect/releases/download/v2.0.0/SHA256SUMS.txt)**

[Discord](https://discord.gg/fN5pAaDZgJ) · [Fluxer](https://fluxer.gg/JFDI8D1K) · [Patreon](https://www.patreon.com/suspectproject) · [X](https://x.com/DKSuspect) · [TikTok](https://www.tiktok.com/@dksuspect)

**¿Vienes de la 1.2.0?** Actualiza primero el launcher. Tras el reinicio, abre **Biblioteca → Versiones**, instala el motor y comprueba que la **v2.0.0** aparece **En uso**. Para instalarlo manualmente, deja el ZIP del motor sin extraer junto al launcher nuevo y pulsa **Añadir ZIP local**. Conserva el motor anterior si quieres volver a usarlo.

**La primera carga puede tardar media hora o más.** Deja que termine la preparación de shaders. Revisa las teclas personalizadas en F10. Haz una copia de tu partida antes de probar mods en el modo historia.

[![Launcher 2.0.0](docs/media/v2.0.0/play-es.png)](docs/GALLERY.md)

[Ver las capturas](docs/GALLERY.md) · Vista previa con datos de ejemplo. Los FPS de la imagen son ilustrativos.

## Motor
- Motor nuevo, optimizado para NVIDIA.
- Compilado con PGO a partir de partidas reales. En una compilación anterior de la 2.0.0 medimos **27,1 FPS con PGO y 26,1 FPS sin PGO**. Una prueba por variante en un Ryzen 5 5600X y una RTX 3070 a 1080p con DLSS y sin generación de fotogramas. Los resultados varían.
- Modo de memoria para PC con 16 GB de RAM o menos.
- Pantalla de carga nueva mientras se preparan los shaders.

## Gráficos
- **Beer RR (Raw Reflections)**, opcional en tarjetas RTX desde **F10 → NVIDIA y escalado**.
- DLSS, Ray Reconstruction, Reflex y generación de fotogramas (la de NVIDIA en RTX 40 y 50, FSR en el resto).
- Modos de imagen: Series S, Series X, PS5 Pro, 1080p y 1440p. Presets para consolas, tarjetas de 8 GB y PC de gama alta.
- Trazado de rayos desactivado, ligero o completo. HDR con brillo máximo, blanco de papel y mapeo de tonos ajustables.
- Opciones separadas para sombras, reflejos, agua, texturas, distancia de dibujado, tráfico, peatones y ultrapanorámico.

## Dentro del juego
- Menú F10 nuevo, con todas las opciones explicadas y «Optimizar mi PC».
- F9 alterna entre las vistas compacta, avanzada, de desarrollador y oculta.
- El DualSense admite vibración háptica, gatillos adaptativos, altavoz y barra de luz.
- Teclas propias, conducción con teclado, y mando y teclado a la vez.
- Logros guardados en tu PC.
- Menú de mods VISE 0.9.5 con el estilo de Suspect, en Insert. El antiguo de F2 ya no está.

## Launcher
- Diseño y logo nuevos, en 13 idiomas. Los nombres de las opciones del motor están en inglés y español.
- Todas las opciones del motor, con buscador, presets y copias.
- Actualizaciones del launcher y del motor desde esta página de GitHub.
- Copias de partidas, espacio en disco, varias versiones del motor, diagnóstico y benchmarks.
- Tu propia música, con botones de volumen y minuto de inicio. Enlaces a Discord y Fluxer.

## Arreglado
- Corregimos una causa de bloqueo de la gráfica en tiroteos con explosiones.
- Corregimos una posible causa del parpadeo con el trazado de rayos en «Ligero».
- Cierre del juego al volver a sacar un coche añadido hecho con Vehicle Workshop.

## Antes de jugar
- Tus partidas y ajustes se conservan. Revisa tus teclas en F10 si las habías cambiado.
- La primera carga recompila los shaders y puede tardar media hora o más.
- Con la generación de fotogramas, las sombras y los iconos del mapa pueden dar pequeños saltos.
- Necesitas Windows de 64 bits, una NVIDIA GTX 16, RTX 20 o posterior, unos 10 GB libres y tu propia copia del juego. No se incluye ningún archivo del juego.

GPL-3.0-or-later · Motor basado en larp-more-better v0.8.1 · VISE 0.9.5 de letilav0 (MIT). [Créditos y licencias](https://github.com/DKSus17/Suspect/releases/download/v2.0.0/VIctory-Suspect-v2.0.0-licenses.zip) · [Código fuente](https://github.com/DKSus17/Suspect/releases/download/v2.0.0/VIctory-Suspect-v2.0.0-source.zip)

---

<details>
<summary>Versión anterior · Guías, pruebas y créditos de la v1.2.0</summary>


<p align="center"><strong>VIctory Suspect v1.2.0 · NVIDIA Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Juego 1.0.2.1 &nbsp; · &nbsp; Gráfica NVIDIA</p>

<p align="center"><a href="README.md">English</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect/">Web oficial</a> &nbsp; · &nbsp; <a href="docs/GUIA.md">Guía en español</a> &nbsp; · &nbsp; <a href="docs/GUIA.md#preguntas-frecuentes">Preguntas frecuentes</a> &nbsp; · &nbsp; <a href="docs/GALLERY.md">Galería</a> &nbsp; · &nbsp; <a href="TEST_RESULTS.md#v120">Pruebas</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe">Launcher para Windows</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0.zip">Motor v1.2.0 (ZIP)</a></strong><br>
<a href="https://github.com/DKSus17/Suspect/releases/tag/v1.2.0">Notas, archivos de comprobación y código fuente</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0-source.zip">Código fuente completo (ZIP)</a></p>

[![Pantalla principal de VIctory Suspect v1.2.0](docs/media/v1.2.0/play-es.png)](docs/media/v1.2.0/play-es.png)

*Vista previa con datos de ejemplo. [Ver la galería en español e inglés](docs/GALLERY.md).*

## Novedades de la v1.2.0

**Qué ha cambiado en el motor desde la 1.1.0**

- **Sombras, iluminación y reflejos.** Se corrige un fallo que podía dibujar cuadrados de sombra en suelo iluminado. Se ajustan los perfiles de las luces lejanas y se desactiva de serie una optimización asociada a estelas en los reflejos.
- **Dibujo de cada fotograma.** El procesador reutiliza datos gráficos que siguen siendo válidos. Puede repartir la preparación de las órdenes entre varios hilos y enviar a la tarjeta gráfica las que ya están listas mientras prepara el resto.
- **Memoria de vídeo y arranque.** El motor respeta el límite que indica Windows y amplía su presupuesto poco a poco cuando vuelve a haber memoria disponible. Antes de reutilizar la caché, comprueba la gráfica, el controlador y los ajustes.
- **Imagen.** El juego consulta la pantalla de destino para elegir entre SDR y HDR. También puedes usar el [filtro de nitidez NIS](docs/GUIA.md#nitidez) con DLSS o FSR. DLSS mantiene RCAS de serie.

Estos cambios conservan tu resolución y tu perfil gráfico. [Todos los cambios frente a la 1.1.0](docs/CAMBIOS-1.2.0.md) · [Historial](CHANGELOG.md#v120)

**¿Vienes de la 1.1.0?** Con el nuevo launcher, una instalación limpia descarga **un 38,8 % menos de datos del motor**. Si ya tienes las cinco bibliotecas compatibles y pasan la verificación, solo descarga **23,64 MB**. [Cómo actualizar](docs/GUIA.md#actualizar-desde-la-110)

| Función | v1.1.0 | v1.2.0 |
| --- | --- | --- |
| Descarga del motor desde el launcher | 81,75 MB en un solo ZIP | **50,01 MB** desde cero o **23,64 MB** con las bibliotecas verificadas |
| FPS reales | Se consultaban en F9 | Se ven en el título de la ventana antes de la generación de fotogramas. F9 conserva el desglose. |
| Pantallas SDR y HDR en el mismo PC | El motor podía tomar como referencia otro monitor | El motor consulta la pantalla de destino para evitar los blancos quemados en SDR. |
| Actividad en Discord | Sin integración activa de SUSPECT | Puedes mostrar personaje, desplazamiento, zona aproximada del juego y estrellas de búsqueda, o desactivarlo en F10. |
| Reescalado FSR | Proveedor oficial | El oficial sigue seleccionado por defecto. Hay una [opción INT8 experimental](docs/GUIA.md#gráficos). Cambiar de proveedor conserva DLSS si lo usas. |

**Se mantienen los controles de la 1.1.0.** F2 abre el menú integrado del modo historia. F9 y F10 conservan su diseño. Busca el icono verde de VS y entra en **Biblioteca → Versiones** para actualizar el launcher y el motor por separado. El launcher comprueba el índice firmado y se reinicia al aplicar cada actualización.

**Arreglo de la lluvia de la 1.1.0.** Para recuperar la lluvia en el mundo abierto usa **Ajustes → Juego → Arreglo de la lluvia** o **F10 → Picture → Rain Fix** en inglés. Las misiones y cinemáticas conservan su propia lluvia.

*Los tamaños se expresan en MB decimales y excluyen el launcher, el juego y las descargas de NVIDIA. El ZIP manual completo de la 1.2.0 pesa 101,40 MB.*

| [![Selección del motor](docs/media/v1.2.0/versions-es.png)](docs/media/v1.2.0/versions-es.png) | [![Activación del menú de historia](docs/media/v1.2.0/mods-es.png)](docs/media/v1.2.0/mods-es.png) |
| :---: | :---: |
| **Biblioteca → Versiones** | **Mods → Menú de mods en el juego** |
| [![Archivos de NVIDIA](docs/media/v1.2.0/nvidia-es.png)](docs/media/v1.2.0/nvidia-es.png) | [![Control de privacidad de Discord](docs/media/v1.2.0/discord-es.png)](docs/media/v1.2.0/discord-es.png) |
| **Herramientas → Ajustes NVIDIA** | **Ajustes → Juego → Mostrar en Discord** |

## FPS reales y regularidad

**SUSPECT v1.2.0 consiguió la mayor media de FPS reales con 25,98 FPS**, un 2,43 % más que VODKA y un 15,49 % más que LMB. LMB registró los saltos más pequeños entre fotogramas.

| Motor | FPS reales ↑ | Saltos grandes entre fotogramas ↓ | Fotogramas de más de 65 ms ↓ |
| --- | ---: | ---: | ---: |
| **SUSPECT v1.2.0** | **25,98** | 24,70 ms | **4** |
| VODKA 0.8.1 | 25,36 | 32,60 ms | 12 |
| LMB 0.7.0 Experimental | 22,49 | **8,30 ms** | Sin datos |

*Una prueba por motor en nueve tramos comunes, a 1920 × 1080 y sin generación de fotogramas. Usamos el mismo PC, con un AMD Ryzen 5 5600X, una NVIDIA GeForce RTX 3070 de 8 GB y 16 GB DDR4-3200 (2 × 8 GB).* [Método y límites de la prueba](TEST_RESULTS.md#nine-interval-comparison)

Para medir los saltos grandes calculamos cuánto cambia la duración de un fotograma al siguiente, en valor absoluto. En cada tramo tomamos el percentil 95 y en la tabla mostramos la mediana de esos nueve valores. Cuanto menor sea el salto, más regular es la imagen. SUSPECT registró **un 66,7 % menos de fotogramas de más de 65 ms** que VODKA en esos tramos.

## Instalación y actualización

Necesitas tu propia copia del juego. El ZIP del motor no incluye el juego ni las bibliotecas DLSS de NVIDIA. [Consulta cómo comprobar la descarga](docs/GUIA.md#descarga).

1. Abre `VIctory-Suspect-Launcher.exe`. En **Ajustes → Carpeta del juego**, elige la carpeta que contiene `game_scarlett_master.exe`.
2. En **Biblioteca → Versiones**, pulsa **Comprobar en GitHub** y después **Descargar motor** cuando aparezca la versión 1.2.0. Si ya tienes el ZIP, pulsa **Añadir ZIP local** y selecciónalo sin descomprimirlo. Confirma que figura **En uso**.
3. Si quieres DLSS y tienes una RTX compatible, descarga el [ZIP de NVIDIA Streamline SDK 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16). Entra en **Herramientas → Ajustes NVIDIA → Archivos de NVIDIA → Elegir ZIP**.
4. Revisa los gráficos y la privacidad. Para desactivar la integración, elige **Ajustes → Juego → Mostrar en Discord → Desactivado** antes de jugar.
5. Pulsa **JUGAR**. La primera vez se preparan los gráficos. Mientras avance el contador, deja que termine. La partida se abrirá automáticamente.

### Durante la partida

| Tecla | Función |
| :---: | --- |
| <kbd>F2</kbd> | Abre SUSPECT Menu en el modo historia cuando está activado en **Mods**. Haz una copia de la partida antes de modificarla. |
| <kbd>F9</kbd> | Cambia la vista del monitor de rendimiento. Compara los FPS reales con los que llegan a pantalla. |
| <kbd>F10</kbd> | Abre los ajustes de gráficos, HDR y controles. Con mando, pulsa **Vista + Menú**. |

Solo la integración con Discord requiere PowerShell 7. [Guía de instalación, gráficos y privacidad](docs/GUIA.md) · [Historial de versiones](CHANGELOG.md) · [Discord](https://discord.gg/fN5pAaDZgJ) · [Patreon](https://www.patreon.com/suspectproject)

### Créditos

VIctory Suspect se basa en VIctory Bogdy. El menú adapta Bogdy Menu de ByBogdy, basado en Kerosene de ACDevkit, y usa ViceHook de Ethan Aldrich. [Licencia](LICENSE) · [Avisos del motor](legacy/1.x/engine/NOTICE.md) · [Avisos del launcher](legacy/1.x/launcher/NOTICE.md) · [Colaboraciones](README.md#contribute)

[Anuncio anterior de la v1.1.0](https://github.com/DKSus17/Suspect/blob/v1.1.0/LEEME.md) · [Todas las versiones](https://github.com/DKSus17/Suspect/releases)

</details>
