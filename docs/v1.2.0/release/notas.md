# VIctory Suspect v1.2.0 · NVIDIA Edition

**¿Vienes de la 1.1.0?** Cierra el launcher anterior y abre **VIctory-Suspect-Launcher.exe** de esta versión. Conserva el motor que ya tienes instalado. Entra en **Biblioteca → Versiones** para instalar la 1.2.0.

### Mejoras del motor frente a la 1.1.0

- **Sombras y reflejos.** Se corrige un fallo que podía dibujar cuadrados de sombra en suelo iluminado. Otro arreglo de las sombras solares que antes era opcional viene activado. Se desactiva de serie una optimización asociada a estelas en los reflejos.
- **Iluminación y detalle.** El motor corrige perfiles de luces lejanas en superficies, en la niebla y bajo el agua. Conserva más detalle de los objetos a distancias de dibujado muy bajas y comprueba los impactos de rayos antes de consultar los datos de los triángulos.
- **Dibujo de cada fotograma.** El procesador reutiliza datos gráficos que siguen siendo válidos. Puede repartir las órdenes entre varios hilos y enviar a la tarjeta gráfica las que ya están listas mientras prepara el resto. Se mantienen tu resolución y tu perfil gráfico.
- **Memoria de vídeo y arranque.** El motor ajusta su límite de memoria al que comunica Windows y lo recupera gradualmente cuando vuelve a haber memoria disponible. Comprueba la gráfica, el controlador y los ajustes antes de reutilizar la caché. En el primer arranque, deja que termine de preparar los shaders y las instrucciones de renderizado.
- **Imagen.** El juego consulta el monitor de destino para elegir entre SDR y HDR y evitar los blancos quemados en pantallas SDR. Para probar el filtro de nitidez NIS con DLSS o FSR, selecciona **F10 → Picture → DLSS sharpener → NIS** en la interfaz en inglés y sube **Upscaler sharpening** por encima de cero. DLSS mantiene RCAS de serie.
- **Controles y rendimiento.** El título de la ventana muestra los FPS reales antes de la generación de fotogramas. F9 y F10 conservan el diseño de la 1.1.0. F10 libera el ratón al abrirse y se ha ajustado la lectura del centro y los extremos de las palancas de los mandos PlayStation.
- **Carga de datos y sonido.** Se priorizan las lecturas urgentes en procesadores compatibles, se pueden reintentar lecturas dañadas en caché y se optimiza la decodificación de sonido XMA y Opus en equipos compatibles.

[Todos los cambios del motor, el launcher y la compatibilidad desde la 1.1.0](https://github.com/DKSus17/Suspect/blob/v1.2.0/docs/CAMBIOS-1.2.0.md)

### Launcher y descargas

El nuevo launcher incorpora la animación verde de VS al arrancar, controles compactos y enlaces a X, TikTok y Patreon. En **Biblioteca → Versiones** puedes actualizar el launcher y el motor por separado. El launcher comprueba la firma de la lista de actualizaciones, verifica las descargas y se reinicia al aplicar los cambios.

Una instalación limpia desde el launcher descarga **50,01 MB de motor frente a los 81,75 MB anteriores, un 38,8 % menos**. Si las cinco bibliotecas compartidas de la instalación anterior pasan la verificación, solo descarga **23,64 MB**. Para instalarlo a mano, selecciona **VIctory-Suspect-v1.2.0.zip** (101,40 MB) sin extraerlo. Los tamaños se expresan en MB decimales y excluyen el launcher, el juego y las descargas de NVIDIA.

### Opciones en partida

- **Arreglo de la lluvia.** Se conserva la opción de la 1.1.0 en **Ajustes → Juego → Arreglo de la lluvia** y en **F10 → Picture → Rain Fix** en inglés. Recupera la lluvia en el mundo abierto y respeta las misiones y cinemáticas.
- **SUSPECT Menu** sigue incluido. Pulsa **F2** en el modo historia. En versiones compatibles del juego, el menú cargado puede mostrar en Discord el personaje (Jason, Lucia o Mandy), cómo te desplazas (a pie, conduciendo o de pasajero), la zona aproximada y las estrellas de búsqueda. Las coordenadas y etiquetas personales se quedan en el menú. Si la ubicación es incierta, se omite.
- **Mostrar en Discord** está en **Ajustes → Juego** y en F10. Puedes desactivarlo antes de jugar. La actividad sigue el idioma de Windows en 12 idiomas compatibles. Requiere Discord de escritorio y PowerShell 7 disponible como `pwsh.exe`. El juego funciona sin ellos.
- **FSR oficial** sigue seleccionado de serie. **FSR4xyz 4.1.1b INT8** es una modificación opcional de la comunidad, sin firma del autor y con rendimiento sin verificar. Reinicia el juego tras cambiar **Gráficos → Proveedor de FSR**. En RTX, elige también FSR en F10 para probarlo. Si estás usando DLSS, cambiar de proveedor lo deja seleccionado. Si aparecen defectos de imagen, vuelve a FSR oficial y reinicia.

Consulta **LEEME.txt** para la instalación. El paquete excluye los archivos del juego y las bibliotecas DLSS de NVIDIA. El código fuente, los avisos de terceros y las sumas SHA-256 están disponibles por separado.
