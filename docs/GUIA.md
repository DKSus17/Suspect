## Windows v2.1.0

Elige primero el perfil de imagen. Después ajusta la resolución a la del monitor, selecciona **Ultrapanorámico → Auto** y reinicia el juego. Para reducir la carga, elige una resolución 16:9 inferior y activa el modo ultrapanorámico. Si usas varias pantallas, Windows debe mostrarlas como una sola. Series S puede reducir la resolución. El motor adapta las salidas muy anchas al límite de 16.384 píxeles por textura. La VRAM disponible también influye.

[Instalación](v2.1.0/release/LEEME.txt) · [Novedades](v2.1.0/release/notas.md)

**Tus teclas de la 1.x.** Con la 2.1.0, abre **Controles** en el launcher con el juego cerrado. **Tus teclas de 1.x** las recupera. Si ves dos botones, elige el que coincida con el ajuste de controles del menú del propio juego, porque la 1.x movía correr, saltar, agacharse y recargar según ese ajuste. **Deshacer** lo revierte. **Restaurar teclas** vuelve a la distribución Estándar, hecha para el ajuste **Clásico** del juego. Las otras dos distribuciones están hechas para el ajuste **Predeterminado**. Los nombres de las teclas en pantalla cambian en el siguiente arranque. Para volver a las teclas que hiciste en el juego, elige **La tuya** en **Distribución de las teclas**.

**Ratón en minijuegos.** Con la cámara directa, mantén Alt y mueve el ratón para controlar la palanca derecha al pescar o abrir cerraduras. Desde la 2.1.0 la palanca se queda donde la dejas, y con dos pulsaciones de Alt sigue activa sin mantener la tecla. Otras dos devuelven el ratón a la cámara. Para probar la emulación de palanca en todo el juego, cierra el juego y el launcher, guarda una copia de suspect.toml y añade `SUSPECT_MOUSE_CAMERA = "stick"` dentro de `[overrides]`. Crea la sección solo si falta. Reinicia y prueba. Para recuperar la cámara directa, elimina esa línea y reinicia.

**Caché.** Conserva la carpeta de caché al actualizar desde la 2.0.0 o la 2.0.1. Si se repite toda la preparación dos veces seguidas sin cambiar los ajustes ni el controlador, adjunta los dos informes en [#12](https://github.com/DKSus17/Suspect/issues/12).

**¿Vienes de la 1.2.0?** Actualiza primero el launcher. Tras el reinicio, abre **Biblioteca → Versiones**, instala el motor y comprueba que la **v2.1.0** aparece **En uso**. Para instalarlo manualmente, deja el ZIP del motor sin extraer junto al launcher nuevo y pulsa **Añadir ZIP local**. Conserva el motor anterior si quieres volver a usarlo.

**La primera carga puede tardar media hora o más.** Deja que termine la preparación de shaders. Revisa las teclas personalizadas en F10. Haz una copia de tu partida antes de probar mods en el modo historia.

El nuevo menú de mods VISE se abre con **Insert** o con **RB + cruceta izquierda**. F9 alterna entre tres vistas y oculto. En F10 puedes probar **Optimizar mi PC**. Si ves saltos en sombras o iconos del mapa, desactiva la generación de fotogramas para comparar.

---

# VIctory Suspect v1.2.0 para Windows

[Inicio](../LEEME.md) · [Preguntas frecuentes](#preguntas-frecuentes) · [English](INSTALLATION.md) · [Galería](GALLERY.md) · [Descargas de GitHub](https://github.com/DKSus17/Suspect/releases/tag/v1.2.0)

## Descarga

Necesitas Windows x64, una gráfica NVIDIA y tu propia copia del juego 1.0.2.1. El paquete del motor no incluye los archivos del juego ni las bibliotecas DLSS de NVIDIA.

| Archivo | Para qué sirve |
| --- | --- |
| [VIctory-Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe) | Abre y configura el launcher. Si ya tenías una versión, ciérrala antes de sustituir el archivo. |
| [VIctory-Suspect-v1.2.0.zip](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-v1.2.0.zip) | Instala el motor sin descomprimir el ZIP. |
| [SHA256SUMS.txt](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/SHA256SUMS.txt) | Permite comprobar que el archivo coincide con el de la versión publicada. |

Antes de abrir los archivos, ejecuta en PowerShell desde la carpeta de descarga los comandos correspondientes y compara los 64 caracteres de cada resultado con la línea del mismo archivo. Si hay diferencias, detente y revisa la descarga.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\VIctory-Suspect-Launcher.exe
Get-FileHash -Algorithm SHA256 -LiteralPath .\VIctory-Suspect-v1.2.0.zip
```

## Instalación

1. Abre el launcher y pulsa el engranaje. En **Ajustes → Carpeta del juego**, elige la carpeta que contiene `game_scarlett_master.exe`.
2. En **Biblioteca → Versiones**, pulsa **Comprobar en GitHub**. Cuando aparezca la versión 1.2.0, pulsa **Descargar motor**. Si ya tienes el ZIP, usa **Añadir ZIP local** y selecciónalo directamente.
3. En los motores instalados, busca **En uso** junto a la versión 1.2.0. Para cambiar de versión pulsa **Usar** en la que quieras probar. El launcher se actualiza por separado.
4. Si tienes una GeForce RTX compatible y quieres DLSS, sigue los pasos de [Gráficos](#gráficos). Comprueba también tus [ajustes de privacidad](#privacidad-en-discord).
5. Pulsa **JUGAR**. El primer inicio prepara los shaders y las instrucciones de dibujo. Puede tardar varios minutos. Si el contador avanza, espera a que el juego arranque automáticamente.

[Ver la pantalla de versiones](media/v1.2.0/versions-es.png) · [Ver la carpeta del juego](media/v1.2.0/settings-es.png)

## Actualizar desde la 1.1.0

1. Cierra el launcher anterior y abre el [nuevo ejecutable de Windows](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe). Conserva la instalación del motor anterior.
2. En **Biblioteca → Versiones**, busca la versión de GitHub y descarga el motor 1.2.0. El launcher valida las cinco bibliotecas compartidas antes de reutilizarlas. Si no las encuentra o no coinciden, descarga también el paquete de bibliotecas.
3. Tras el reinicio, comprueba la versión activa. Al iniciar el juego verás **v1.2.0** y **Real FPS** en el título de la ventana. Si prefieres volver a la anterior, selecciónala entre los motores instalados.

El ZIP manual ya contiene todo el motor y el menú F2. Para la instalación local, usa **Añadir ZIP local** con el ZIP completo sin extraerlo. Los archivos Engine y Runtime individuales son para el actualizador.

## Gráficos

**DLSS.** Instala primero el motor. En **Herramientas → Ajustes NVIDIA → Archivos de NVIDIA**, usa la página de descarga de NVIDIA para obtener el [SDK Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16). Pulsa **Elegir ZIP** y revisa si queda algún archivo pendiente. Ya en partida, comprueba el reescalado activo con **F10**.

**FSR.** El proveedor predeterminado en **Gráficos → Proveedor de FSR** es **FSR oficial**. El modo opcional **FSR 4 INT8** de fsr4xyz es una modificación de la comunidad sin firma ni certificación. Su inclusión no acredita compatibilidad oficial con NVIDIA ni una mejora de rendimiento. El cambio de proveedor se aplica al reiniciar el juego y deja DLSS como estaba. Para volver al original, elige **FSR oficial** y reinicia el juego.

En una RTX, si quieres probar INT8, elige también **FSR** como reescalador en **F10** después de reiniciar. El selector de proveedor por sí solo conserva el reescalador actual. La generación de fotogramas se configura aparte.

**Pantallas.** Si la imagen aparece demasiado blanca, comprueba qué monitor usa el juego y si el HDR de Windows coincide con ese monitor. En una pantalla sin HDR utiliza SDR antes de ajustar el brillo.

## Nitidez

El filtro opcional NIS se aplica después del reescalado. DLSS mantiene RCAS de serie. Para probar NIS con DLSS o FSR, busca **F10 → Picture → DLSS sharpener** en la interfaz en inglés, elige **NIS** y sube **Upscaler sharpening** por encima de cero. En la 1.2.0 el menú puede indicar «solo DLSS» aunque tengas FSR activo. Puedes seleccionar NIS igualmente. Puedes empezar por 0,1 y comparar los bordes al mover la cámara. Con el valor a cero se desactiva la nitidez adicional.

## Menús y controles

**Lluvia.** Se mantiene el arreglo de la 1.1.0 para el mundo abierto de la versión 1.0.2.1 del juego. Entra en **Ajustes → Juego → Arreglo de la lluvia**. En partida puedes cambiarlo al instante desde **F10 → Picture → Rain Fix** en la interfaz inglesa. El valor predeterminado recupera lo elegido en el launcher. Las misiones y cinemáticas mantienen su propia lluvia.

| Tecla | Uso |
| --- | --- |
| **F2** | Abre SUSPECT Menu en el modo historia. Actívalo o desactívalo en **Mods → Menú de mods en el juego** antes de iniciar la partida. Guarda una copia de tu partida antes de hacer cambios. |
| **F9** | Cambia la vista del monitor de rendimiento. **Real FPS** también aparece en la barra de la ventana y cuenta los fotogramas que dibuja el motor antes de generar otros adicionales. |
| **F10** | Permite revisar los gráficos y los controles durante la partida. Con mando pulsa **Vista + Menú** a la vez. |

## Privacidad en Discord

Para desactivar la integración, selecciona **Ajustes → Juego → Mostrar en Discord → Desactivado** antes de jugar. [Ver el ajuste en español](media/v1.2.0/discord-es.png).

Si quieres compartir actividad, abre Discord en el PC y permite compartirla en sus ajustes. Para esta función necesitas PowerShell 7 y que Windows encuentre `pwsh.exe` en `PATH`. El juego funciona sin esta integración.

La actividad puede incluir el personaje, el modo de desplazamiento, la zona aproximada del mapa y las estrellas de búsqueda si el menú F2 está cargado y dispone de los datos. El texto sigue el idioma de Windows cuando hay una traducción disponible. El ajuste del launcher controla la integración de SUSPECT. Revisa también los ajustes de actividad de Discord si el cliente detecta el juego por su cuenta.

## Preguntas frecuentes

[Actualizar](#actualizar-desde-la-110) · [Cámara](#cómo-vuelvo-a-tercera-persona) · [Enviar registros](#cómo-envío-un-informe-de-la-partida) · [Primera carga](#por-qué-tarda-la-primera-carga) · [Procesador](#conviene-usar-solo-los-p-cores) · [FPS](#por-qué-veo-dos-cifras-de-fps) · [Discord](#privacidad-en-discord) · [English FAQ](FAQ.md)

[Motor activo](#qué-motor-estoy-usando) · [Segunda carga](#por-qué-se-preparan-los-shaders-otra-vez) · [Resolución](#por-qué-aparecen-dos-resoluciones-en-f10) · [Sombras](#qué-puedo-probar-si-las-sombras-parpadean-en-4k) · [Cámara en el coche](#cómo-compruebo-si-la-mano-tiembla-en-primera-persona) · [Estelas con DLSS](#cómo-compruebo-las-estelas-en-movimiento-con-dlss) · [Actualizar en Linux](#cómo-actualizo-el-launcher-de-linux-desde-la-110)

### ¿Cómo uso el clonador de llaves sin arrastrar tanto el ratón?

En la v2.0.1, deja el ratón quieto y prueba a mantener **K** para tirar hacia abajo. Cuando la palanca derecha está en reposo, **I / J / K / L** simulan arriba, izquierda, abajo y derecha. Es una alternativa mientras se investiga el [problema del ratón en los minijuegos](https://github.com/DKSus17/Suspect/issues/24). Si desactivaste el teclado y el ratón con **Fin**, vuelve a pulsarla antes de probar.

### ¿Por qué falta shader-replace o falla el comando prepare?

Si al usar la v2.0.1 aparece `Missing beside the engine: shader-replace` o el registro dice `unrecognized subcommand 'prepare'`, comprueba también la versión del launcher. Ambos avisos pueden aparecer si se utiliza el método de arranque antiguo. El motor 2.0.1 incluye los shaders y se ocupa de prepararlos.

Actualiza primero el launcher. En **Biblioteca → Versiones**, comprueba qué motor figura **En uso**. Si añadiste una carpeta a mano, prueba **Añadir ZIP local** con el [ZIP original del motor v2.0.1](https://github.com/DKSus17/Suspect/releases/tag/v2.0.1). Conserva la caché y las partidas. Si el error continúa, indica ambas versiones y cómo instalaste el motor.

### ¿Por qué sigue centrado el radar en mi ultrapanorámico?

En la v2.0.1, el radar se coloca por defecto en el borde con la resolución ultrapanorámica nativa. Si guardaste **Centrado**, se respeta esa elección. Prueba **F10 → Juego → Posición del HUD → Bordes de la pantalla** y reinicia. Si [el problema continúa](https://github.com/DKSus17/Suspect/issues/23), indica qué elementos siguen desplazados y la resolución de salida que muestra F9.

### ¿Por qué se ven luces quemadas o de varios colores con DLSS 5?

En la v2.0.1 desactiva solo **F10 → NVIDIA y escalado → DLSS 5 Neural Rendering (exp.)**. Reinicia y compara las mismas luces desde el mismo lugar. Deja Beer RR y HDR como estaban. [Un usuario con una RTX 5070](https://github.com/DKSus17/Suspect/issues/25) recuperó los colores normales con Beer RR activo. La causa sigue en investigación.

En la **v2.1.0**, si quieres probar la opción experimental con una RTX 50, activa Neural Rendering y compara **Dónde trabaja Neural Rendering → La luz del juego** con **La imagen terminada**. Reinicia después de cada cambio. La segunda opción se aplica después de ajustar la exposición y el mapeo de tonos. También puede afectar a la interfaz. Aún no se ha confirmado si corrige los colores.

### ¿Ayuda desactivar la generación de fotogramas si hay parpadeos?

En una prueba con la v2.0.0, desactivarla redujo el [parpadeo del suelo al caminar](https://github.com/DKSus17/Suspect/issues/21). El mismo jugador vio una gran mejora al desactivar Ray Reconstruction y usar DLSS Super Resolution, incluso con generación de fotogramas 2×. Repite el recorrido y comprueba en F9 que la resolución de renderizado sea la misma.

Los [semáforos lejanos](https://github.com/DKSus17/Suspect/issues/20) seguían parpadeando al conducir sin generación de fotogramas y se estabilizaban al parar. En el caso de las [hojas de los árboles](https://github.com/DKSus17/Suspect/issues/22), comprueba si cambia el brillo incluso con la cámara quieta.

### ¿Cómo informo de cambios en el detalle de la carretera al conducir?

Si ves [cambios en la carretera en la v2.1.0](https://github.com/DKSus17/Suspect/issues/29), detén el coche y deja la cámara quieta unos segundos. Después inclina la cámara sin mover el coche. Indica si el asfalto gana nitidez mientras esperas o si la zona de transición se mueve con la cámara. Incluye tu tarjeta gráfica y el código de ajustes de **F10 → Pantalla**. El código omite los límites de memoria. Si cambiaste el presupuesto de carga de texturas, indícalo aparte.

### ¿Qué motor estoy usando?

Abre **Biblioteca → Versiones → Motores instalados**. La fila marcada **En uso** indica qué motor arrancará. El launcher tiene su propia versión. Si te falta una opción después de actualizarlo, comprueba primero esa fila. Pulsa **Usar** junto al motor que quieras o **Añadir ZIP local** si tienes el archivo. Si la descarga incluye otro ZIP junto al launcher, selecciona ese ZIP interior sin descomprimirlo.

### ¿Cómo paso de la 1.1.0 o de la beta a la versión estable?

Cierra el juego y el launcher anterior. Conserva el motor instalado. Abre el [launcher de la 1.2.0](https://github.com/DKSus17/Suspect/releases/download/v1.2.0/VIctory-Suspect-Launcher.exe) y ve a **Biblioteca → Versiones → Comprobar en GitHub**. Pulsa **Descargar motor** para la 1.2.0. Comprueba que **En uso** aparece junto a la versión estable. Si ya tienes el ZIP del motor, elige **Añadir ZIP local** sin descomprimirlo.

### ¿Cómo vuelvo a tercera persona?

Cierra los menús y pulsa **F7** una vez durante la partida. SUSPECT tiene su propio control de primera persona aunque el menú F2 indique que está desactivada. Para alternar entre las cámaras normales, mantén pulsada la **flecha abajo** y toca **Espacio**. Son las teclas predeterminadas.

### ¿Cómo envío un informe de la partida?

1. Cierra el juego después de la partida. El launcher guarda los registros automáticamente.
2. Ve a **Herramientas → Diagnóstico → Informe para compartir** y pulsa **Crear ZIP**. Deja fuera el volcado de memoria.
3. Se abrirá la carpeta de informes. Revisa el ZIP antes de enviarlo por privado a soporte. Indica el minuto aproximado, qué estabas haciendo y si se repite.

El ZIP puede incluir varias sesiones recientes. El launcher filtra nombres y rutas personales. Evita publicar registros originales, partidas, archivos del juego o volcados de memoria. El archivo `crash.txt` también puede contener cierres normales.

### ¿Por qué tarda la primera carga?

El motor prepara los shaders y las instrucciones de dibujo. Si el contador avanza, deja que termine. Para comparar rendimiento, repite el recorrido con la misma partida después de esa primera carga. Si se detiene, indica en el informe el último paso visible y cuánto tiempo estuvo parado.

### ¿Por qué se preparan los shaders otra vez?

Conserva la caché. Cambiar de motor, carpeta del juego, resolución o ciertos ajustes gráficos puede provocar otra preparación. Si se repite, carga dos veces la misma partida con los mismos ajustes y cierra el juego normalmente entre pruebas. Anota cuánto tarda cada arranque, si el contador vuelve a cero y si aparece en el launcher o en el juego. Incluye la gráfica y la versión del controlador en el [informe privado](#cómo-envío-un-informe-de-la-partida).

### ¿Por qué aparecen dos resoluciones en F10?

Con el reescalado activo, la cabecera de **F10** muestra la resolución interna, el reescalador en uso y la resolución de salida. Con DLSS en Calidad a 4K, el juego puede dibujar a **2560 × 1440** y mostrar **3840 × 2160**. Si la última cifra difiere de lo que elegiste, indica ambas resoluciones y el modo de ventana al informar del problema.

### ¿Qué puedo probar si las sombras parpadean en 4K?

En la [incidencia #14](https://github.com/DKSus17/Suspect/issues/14), un jugador observó parpadeos en Calidad tanto con DLSS como con FSR. Prueba el modo equilibrado en la misma escena con el mismo reescalador y vuelve a Calidad. Anota las resoluciones que muestra **F10** en cada modo y si reaparece el parpadeo. La causa sigue en investigación.

### ¿Cómo compruebo las estelas en movimiento con DLSS?

Desactiva **Generación de fotogramas** en **F10** y gira la cámara frente a un objeto fino, como una antena. Comprueba si la estela desaparece al parar la cámara. Desactiva **Desenfoque de movimiento**, aplica el cambio y repite el giro.

Si aún ves estelas con DLSS en **Calidad**, cambia solo **Modo del escalador** a **Ultra calidad** y aplica el cambio. Compara las resoluciones internas de la cabecera de F10. Indica en la [incidencia #16](https://github.com/DKSus17/Suspect/issues/16) qué cambió al girar y si las sombras parpadeaban con la cámara quieta. Al terminar, restaura tus ajustes. Estas pruebas ayudan a aislar la causa.

### ¿Cómo compruebo si la mano tiembla en primera persona?

Aparca y deja la cámara quieta. Observa la mano del volante con el teléfono abierto y después con el teléfono guardado. Repite la prueba con la generación de fotogramas desactivada en **F10** sin cambiar nada más. Indica en una [incidencia nueva](https://github.com/DKSus17/Suspect/issues) en qué caso tiembla la mano o el teléfono.

Indica si activaste la primera persona con **F7**, con la opción independiente **First Person In Vehicles** del menú de mods o con otro mod de cámara.

### ¿Conviene usar solo los P-cores?

Empieza con la afinidad predeterminada y deja activado Hyper-Threading o SMT si está disponible. Si detecta núcleos de ambos tipos y hay suficientes disponibles, SUSPECT puede usar los P-cores para el juego y el renderizado y los E-cores para tareas de fondo como la descompresión. Limitar todo el proceso a los P-cores impide ese reparto. Para comparar, cambia un solo ajuste y repite el mismo recorrido.

### ¿Por qué veo dos cifras de FPS?

**Real FPS** en el título de la ventana cuenta los fotogramas antes de la generación de fotogramas. El contador de pantalla puede incluir los generados. Si notas tirones, indica ambas cifras si las tienes, la resolución, el modo de DLSS o FSR, la generación de fotogramas y la zona donde ocurrió.

### ¿Cómo actualizo el launcher de Linux desde la 1.1.0?

Actualiza el repositorio con `git pull`, vuelve a ejecutar el [script de instalación](../launcher/linux/install.sh) y reinicia el launcher. **Ajustes → Acerca de** muestra su versión. Después pulsa **Versiones → Descargar motor** y comprueba qué motor figura **En uso**.

Conserva el prefijo de Proton y tus partidas: los dos launchers usan la misma carpeta. El motor 2.x guarda sus ajustes en un archivo propio, así que ponlos una vez con **F10**. Los motores que ya tenías siguen instalados y puedes volver a uno con **Usar**. El soporte de Linux es experimental: nadie había jugado a la 2.1.0 en Linux cuando se publicó.

## Si tienes problemas

- **Falla la descarga.** Comprueba que has elegido el ZIP del motor. Los paquetes de código fuente o licencias se distribuyen por separado.
- **No aparece F2.** Comprueba el interruptor de Mods, reinicia y prueba en el modo historia. Si el fallo empezó al activar un mod, desactívalo y repite los mismos pasos.
- **Quiero comparar los FPS.** Deja terminar la primera carga. Repite el mismo recorrido y conserva la resolución, la generación de fotogramas, el tráfico, la distancia de dibujo y los programas abiertos. Anota por separado los FPS reales y los mostrados.
- **Necesito ayuda.** [Describe el fallo](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) con la versión, el equipo y los pasos para reproducirlo. Oculta nombres de usuario, identificadores y rutas personales. Evita adjuntar partidas, archivos del juego o volcados de memoria.

[Créditos](../LEEME.md#créditos) · [Pruebas realizadas](../TEST_RESULTS.md#v120) · [Guías en inglés](README.md)
