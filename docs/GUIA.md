![VIctory Suspect · Player guide](media/play.svg)

[Inicio](../LEEME.md)  ·  [Guías en inglés](README.md)  ·  [Descargas](https://github.com/DKSus17/Suspect/releases)

# Guía de VIctory Suspect 2.4.0

[Descarga](#descarga) · [Instalación](#instalación) · [Actualizar](#actualizar) · [Gráficos](#gráficos) · [Controles](#menús-y-controles) · [Discord](#privacidad-en-discord) · [Preguntas](#preguntas-frecuentes) · [Problemas](#si-tienes-problemas) · [English](INSTALLATION.md)

## Descarga

Necesitas Windows 10 u 11 de 64 bits, una NVIDIA GTX 16, RTX 20 o posterior, unos 10 GB libres para la caché y tu propia copia del juego, versión 1.0.2.1. No se incluye ningún archivo del juego.

| Archivo de la [v2.4.0](https://github.com/DKSus17/Suspect/releases/tag/v2.4.0) | Para qué sirve |
| --- | --- |
| [VIctory-Suspect-Launcher.exe](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Launcher.exe) | Empieza por aquí. El launcher descarga el motor por ti. |
| [VIctory-Suspect-Engine-2.4.0.zip](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Engine-2.4.0.zip) | Solo si quieres instalar el motor a mano. Pesa unos 371 MB (389 millones de bytes). No lo extraigas. |
| [SHA256SUMS.txt](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/SHA256SUMS.txt) | Para comprobar que una descarga es el archivo publicado. |

> [!IMPORTANT]
> Los ejecutables no están firmados, así que Windows puede mostrar un aviso. Para comprobar una descarga, ejecuta esto en PowerShell desde su carpeta y compara el resultado entero con la línea del mismo archivo en la lista. Si no coinciden, no lo abras.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\VIctory-Suspect-Launcher.exe
```

## Instalación

1. Abre `VIctory-Suspect-Launcher.exe`. En **Ajustes → Carpeta del juego**, elige la carpeta que contiene `game_scarlett_master.exe`.
2. En **Biblioteca → Versiones**, pulsa **Descargar motor**. Para instalarlo a mano, pulsa **Añadir ZIP local** y elige `VIctory-Suspect-Engine-2.4.0.zip` sin extraerlo. Comprueba que la 2.4.0 pone **En uso**.
3. En **Gráficos → Ajustes avanzados**, aplica el **Punto de partida** de tu tarjeta.
4. Recomendado: en **Herramientas → Windows y PC → Perfil del driver**, pulsa **Configurar el perfil**. Sin él, el juego puede cerrarse solo. Cambia un único valor del driver, solo para `victory-suspect.exe`, y Windows pide permiso de administrador.
5. Pulsa **Jugar**. El primer arranque prepara los shaders y puede tardar 30 minutos o más. No lo cierres: el juego se abre solo cuando están listos.

En el juego, pulsa **F10** para ver qué ajustes están funcionando de verdad.

## Actualizar

Antes de nada, haz una copia en **Biblioteca → Partidas → Hacer una copia**.

**Desde la 1.2.0 o una posterior.** Actualiza primero el launcher. Tras el reinicio, abre **Biblioteca → Versiones**, instala el motor y comprueba que la **v2.4.0** pone **En uso**. Actualiza los dos.

**Desde una anterior.** Cierra el launcher, sustituye `VIctory-Suspect-Launcher.exe` por el [nuevo](https://github.com/DKSus17/Suspect/releases/download/v2.4.0/VIctory-Suspect-Launcher.exe) e instala el motor en **Biblioteca → Versiones**.

- Conserva tu carpeta de AppData. Tiene tus partidas, tus ajustes y tus shaders.
- Si vienes de la 1.x, revisa tus teclas en F10. El launcher puede [recuperar las que tenías](#cómo-recupero-mis-teclas-de-la-1x).
- Si usabas el preset **PC de gama alta**, elígelo otra vez. Basta con una vez.

**Para volver atrás**, pulsa **Usar** junto a la versión que tenías, en **Motores instalados**.

## Gráficos

| Tarjeta | Escalado | Ray Reconstruction | Generación de fotogramas | DLSS 5 (experimental) |
| --- | --- | --- | --- | --- |
| **RTX 50** | DLSS | Sí | NVIDIA | El modelo de NVIDIA viene con el motor |
| **RTX 40** | DLSS | Sí | NVIDIA | Necesita la compilación openNR, no incluida |
| **RTX 20 y 30** | DLSS | Sí | El propio del motor (MVFG) | Necesita la compilación openNR, no incluida |
| **GTX 16** | FSR | No | Sin modo documentado | No |

Lo probamos en una RTX 3070 de 8 GB. No tenemos ninguna RTX 50, así que no hemos visto DLSS 5 funcionar ahí.

**DLSS y Reflex.** Vienen con el motor desde la 2.2.1: no hay que descargar ni importar nada. Solo si el launcher dice que faltan archivos, instala el motor otra vez, o entra en **Gráficos → Ajustes NVIDIA → Ajustes avanzados → Archivos de NVIDIA** y elige con **Elegir ZIP** el [SDK Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16).

**DLSS 5.** Está apagado hasta que enciendes **DLSS 5 Neural Rendering (exp.)** en **F10 → NVIDIA y escalado**. Gasta FPS y memoria de vídeo. En una RTX 20, 30 o 40 necesitas la compilación openNR de `nvngx_dlssnr.dll`, que no es de NVIDIA, y el driver 610.88 o posterior. Si ya la tienes en el PC, el launcher la encuentra solo al abrirse, la comprueba y la coloca. También puedes soltar el archivo, su ZIP o su carpeta en la ventana, o pulsar **Buscar DLSS 5 en este PC** en **Gráficos → Ajustes NVIDIA**. El launcher no descarga nada. Después elige **openNR** en **Modelo de Neural Rendering**.

**FSR.** El proveedor predeterminado en **Gráficos → Proveedor de FSR** es **FSR oficial**. **FSR 4 INT8**, de fsr4xyz, es una modificación opcional sin firma ni certificación. Venía con el motor 1.2.0 y no viene con los motores 2.x. Con ellos, el launcher dice que falta el archivo opcional y usa el FSR oficial. El proveedor de FSR no toca DLSS.

**Nitidez.** RCAS es el filtro de serie. Para probar NIS con DLSS o FSR, elígelo en **F10** y sube la nitidez por encima de cero. Empieza por 0,1 y compara los bordes al mover la cámara.

**HDR.** El motor lee el HDR y el brillo del monitor donde está el juego. Si la imagen sale demasiado blanca, comprueba el HDR de Windows en ese monitor. En una pantalla sin HDR, usa SDR.

## Menús y controles

| Tecla | Uso |
| :---: | --- |
| <kbd>Insert</kbd> | Abre el menú de mods VISE en el modo historia. Con mando, RB + cruceta izquierda. El antiguo de F2 ya no está. |
| <kbd>F9</kbd> | Alterna entre el monitor compacto, avanzado, de desarrollador y oculto. |
| <kbd>F10</kbd> | Abre los ajustes y **Optimizar mi PC**. Con mando, Vista + Menú a la vez. |
| <kbd>Fin</kbd> | Apaga el teclado y el ratón durante la partida, para jugar con mando. Púlsala otra vez para recuperarlos. |

## Privacidad en Discord

Si lo permites, Discord puede mostrar que estás jugando, tu personaje, cómo te mueves, la zona aproximada y tus estrellas de búsqueda. Para apagarlo, usa la opción de Discord en **Ajustes → General**. Discord tiene además su propia detección de actividad, con su propio ajuste.

Necesita Discord abierto en el PC, con la actividad compartida, y PowerShell 7 como `pwsh.exe` en `PATH`. El juego funciona sin ello.

## Preguntas frecuentes

- [¿Qué motor estoy usando?](#qué-motor-estoy-usando)
- [¿Pierdo mis partidas al actualizar?](#pierdo-mis-partidas-al-actualizar)
- [¿Puedo traer mis ajustes de otro launcher?](#puedo-traer-mis-ajustes-de-otro-launcher)
- [¿Puedo arrancar desde Steam o desde el escritorio?](#puedo-arrancar-desde-steam-o-desde-el-escritorio)
- [¿Por qué tarda la primera carga?](#por-qué-tarda-la-primera-carga)
- [¿Por qué se preparan los shaders otra vez?](#por-qué-se-preparan-los-shaders-otra-vez)
- [¿Por qué falta shader-replace o falla el comando prepare?](#por-qué-falta-shader-replace-o-falla-el-comando-prepare)
- [¿Cómo recupero mis teclas de la 1.x?](#cómo-recupero-mis-teclas-de-la-1x)
- [¿Hace falta Alt en los minijuegos?](#hace-falta-alt-en-los-minijuegos)
- [¿Cómo vuelvo a tercera persona?](#cómo-vuelvo-a-tercera-persona)
- [¿Por qué se ven luces quemadas o de varios colores con DLSS 5?](#por-qué-se-ven-luces-quemadas-o-de-varios-colores-con-dlss-5)
- [¿Ayuda desactivar la generación de fotogramas si hay parpadeos?](#ayuda-desactivar-la-generación-de-fotogramas-si-hay-parpadeos)
- [¿Por qué aparecen dos resoluciones en F10?](#por-qué-aparecen-dos-resoluciones-en-f10)
- [¿Por qué el HUD está centrado en mi ultrapanorámico?](#por-qué-el-hud-está-centrado-en-mi-ultrapanorámico)
- [¿Qué puedo probar si las sombras parpadean en 4K?](#qué-puedo-probar-si-las-sombras-parpadean-en-4k)
- [¿Cómo compruebo las estelas en movimiento con DLSS?](#cómo-compruebo-las-estelas-en-movimiento-con-dlss)
- [¿Cómo compruebo si la mano tiembla en primera persona?](#cómo-compruebo-si-la-mano-tiembla-en-primera-persona)
- [¿Cómo informo de cambios en el detalle de la carretera?](#cómo-informo-de-cambios-en-el-detalle-de-la-carretera)
- [¿Conviene usar solo los P-cores?](#conviene-usar-solo-los-p-cores)
- [¿Por qué veo dos cifras de FPS?](#por-qué-veo-dos-cifras-de-fps)
- [¿Cómo envío un informe de la partida?](#cómo-envío-un-informe-de-la-partida)
- [¿Cómo actualizo el launcher de Linux desde la 1.1.0?](#cómo-actualizo-el-launcher-de-linux-desde-la-110)

### ¿Qué motor estoy usando?

Abre **Biblioteca → Versiones → Motores instalados**. La fila que pone **En uso** es el motor que arrancará. El launcher tiene su propia versión. Si te falta una opción después de actualizar el launcher, mira primero esa fila.

### ¿Pierdo mis partidas al actualizar?

No, si conservas tu carpeta de datos. Además, el launcher guarda una copia de las partidas nuevas o cambiadas al terminar cada sesión. Para volver a una anterior, abre **Biblioteca → Partidas** y elige **Usar esta copia**. Antes de probar mods, pulsa ahí **Hacer una copia**.

### ¿Puedo traer mis ajustes de otro launcher?

Sí, desde la 2.3.0. Con un motor posterior al 2.0.0-beta en uso y el juego cerrado, abre **Ajustes → Importar de otro launcher**. Ahí salen los que encuentra en este PC. Si el tuyo es portable o tienes un archivo de otro PC, usa **Elegir carpeta** o **Elegir archivo**.

| Launcher | Qué lee |
| --- | --- |
| **Tequila** 0.6 | Opciones de arranque, opciones de F10, teclas y el archivo que exportas con **Compartir ajustes** |
| **VODKA** | Opciones de arranque, opciones de F10 y teclas |
| **larp-more-better** 0.7 y 0.8 | `lmb.toml`, con todo lo que lleva |
| **larp-more-better** 0.6 y anteriores | Sus archivos `.ini`. Elige la carpeta del launcher |
| **VIctory Bogdy** 2.5 | Opciones de arranque, opciones de F10 y teclas |
| **Coroq** 1.5 | `graphics.json`, `overlay.toml` y la carpeta del juego. Si varios juegos tienen sus propias opciones, las del último que jugaste |
| **Kelvaroq** | Los mismos archivos que Coroq. Aún no se ha probado con uno real: si algo llega mal, dínoslo |

Ves cada cambio antes de hacerlo: lo que se trae, lo que se queda como está porque tu tarjeta no puede usarlo y lo que no tiene sitio en este motor. Puedes dejar fuera **Gráficos y pantalla** o **Controles y teclas**. La carpeta del juego solo se toma si no tienes ninguna o si la activas.

- Si te pregunta por el ajuste de controles del juego, míralo en los ajustes del propio juego. Esas teclas dependían de él.
- No se traen las opciones que el otro launcher tenía por defecto. Si alguna pudo escribirla él solo, la lista te lo dice.
- No se trae el blanco del papel en HDR de Tequila, Coroq y Kelvaroq: allí solo cambia la interfaz y aquí, toda la imagen.
- La tecla de una acción nativa (cambiar de hombro, bucear, lanzamiento rápido) se queda como la tienes aquí si la que usabas ya tiene otro uso en este motor. Elige otra en **Controles**.
- De Coroq y Kelvaroq, las teclas que cambiaste a pie vienen con el resto de esa distribución. Las de vehículos, aeronaves y menús no, y tampoco un límite de FPS usado con generación de frames: allí cuenta los frames que se ven y aquí, los que hace el juego.
- Tampoco se traen variables de entorno, cuentas, partidas, complementos que allí se activan solos, mods ni shaders.
- Los archivos del otro launcher solo se leen. Antes se guarda una copia de tus ajustes, y **Deshacer** revierte la importación. La carpeta del juego va aparte: cámbiala en **Ajustes → Carpeta del juego**.

### ¿Puedo arrancar desde Steam o desde el escritorio?

Sí, cuando ya hayas jugado una vez desde el launcher. Para el escritorio, usa **Ajustes → Arrancar sin el launcher → Crear acceso directo**. Para Steam, añade `VIctory-Suspect-Launcher.exe` como juego que no es de Steam y pon `--play` en **Propiedades → Parámetros de lanzamiento**. Si hay que preparar shaders, se abre el launcher, enseña el progreso y después arranca el juego.

### ¿Por qué tarda la primera carga?

El motor prepara los shaders, y puede tardar 30 minutos o más. Mientras el contador avance, déjalo terminar. Si se para, dinos el último paso que ves y cuánto tiempo estuvo parado.

### ¿Por qué se preparan los shaders otra vez?

Un motor, una tarjeta o un driver nuevos, otra resolución u otros ajustes gráficos pueden necesitar más trabajo. Conserva la carpeta de caché y no borres AppData. Si se prepara todo otra vez en dos arranques seguidos con los mismos ajustes, mándanos los informes de las dos sesiones en la [#12](https://github.com/DKSus17/Suspect/issues/12).

### ¿Por qué falta shader-replace o falla el comando prepare?

Los dos avisos salen al usar un launcher antiguo con un motor 2.x. Actualiza el launcher. Si añadiste el motor como carpeta, instálalo otra vez con **Añadir ZIP local** y el ZIP original.

### ¿Cómo recupero mis teclas de la 1.x?

Abre **Controles** en el launcher con el juego cerrado. **Tus teclas de 1.x** las recupera. Si ves dos botones, elige el que coincida con el ajuste de controles del menú del propio juego, porque la 1.x movía correr, saltar, agacharse y recargar según ese ajuste. **Deshacer** lo revierte.

**Restaurar teclas** vuelve a la distribución Estándar, hecha para el ajuste **Clásico** del juego. Las otras dos están hechas para el ajuste **Predeterminado**. Los nombres de las teclas en pantalla cambian en el siguiente arranque. Para volver a las teclas que hiciste en el juego, elige **La tuya** en **Distribución de las teclas**.

### ¿Hace falta Alt en los minijuegos?

No, desde la 2.2.1. En los minijuegos que el motor conoce, como abrir cerraduras y coches, hacer un puente, abrir cajas fuertes y pescar, el ratón mueve por sí solo el stick derecho. Al terminar vuelve a la cámara.

Alt sigue funcionando: si un minijuego no va, mantén Alt y mueve el ratón. El stick se queda donde lo dejas, y con dos pulsaciones de Alt sigue activo sin mantener la tecla. Otras dos devuelven el ratón a la cámara. Con el stick en reposo también puedes usar **I / J / K / L** como arriba, izquierda, abajo y derecha.

Si el ratón deja de mover la cámara donde no hay ningún minijuego, añade `SUSPECT_MINIGAME_MOUSE = "0"` dentro de `[overrides]` en suspect.toml y dinos dónde te pasó. Para probar la emulación del stick en todo el juego, cierra el juego y el launcher, guarda una copia de suspect.toml y añade `SUSPECT_MOUSE_CAMERA = "stick"` en esa misma sección. Créala solo si falta. Para volver, quita la línea y reinicia.

### ¿Cómo vuelvo a tercera persona?

Cierra los menús y pulsa **F7** una vez. SUSPECT tiene su propia primera persona, aparte de la del menú de mods. Para alternar entre las cámaras normales del juego, mantén pulsada la **flecha abajo** y toca **Espacio**. Son las teclas predeterminadas.

### ¿Por qué se ven luces quemadas o de varios colores con DLSS 5?

Prueba primero **Estándar** en la opción nueva **Estilo de Neural Rendering**. Si no basta, desactiva solo **F10 → NVIDIA y escalado → DLSS 5 Neural Rendering (exp.)**, reinicia y mira las mismas luces. En la 2.0.1, [un jugador con una RTX 5070](https://github.com/DKSus17/Suspect/issues/25) recuperó así los colores normales, con Beer RR activo. No sabemos si la 2.4.0 lo arregla: cuéntanoslo, por favor.

### ¿Ayuda desactivar la generación de fotogramas si hay parpadeos?

Puede ayudar. Con ella, las sombras pueden salir dobles y los iconos pueden saltar, así que prueba en el mismo sitio con ella apagada en F10. A [un jugador](https://github.com/DKSus17/Suspect/issues/21) también le ayudó apagar Ray Reconstruction. Con los [semáforos lejanos](https://github.com/DKSus17/Suspect/issues/20) o las [hojas](https://github.com/DKSus17/Suspect/issues/22), dinos si el brillo cambia con la cámara quieta.

### ¿Por qué aparecen dos resoluciones en F10?

Con el escalado activo, la cabecera de **F10** muestra la resolución interna, el escalador en uso y la resolución de salida. Con DLSS en Calidad a 4K, el juego puede dibujar a **2560 × 1440** y mostrar **3840 × 2160**. Si la última cifra no es la que elegiste, dinos las dos y el modo de ventana.

### ¿Por qué el HUD está centrado en mi ultrapanorámico?

Elige primero el perfil de imagen. Después ajusta la resolución a la del monitor, selecciona **Ultrapanorámico → Auto** y reinicia el juego. El radar va por defecto al borde. Si guardaste **Centrado**, se respeta: prueba **F10 → Juego → Posición del HUD → Bordes de la pantalla** y reinicia. Para reducir la carga, elige una resolución 16:9 inferior y activa el modo ultrapanorámico. Si usas varias pantallas, Windows debe mostrarlas como una sola. Si [sigue centrado](https://github.com/DKSus17/Suspect/issues/23), dinos qué elementos y la resolución de salida que muestra F9.

### ¿Qué puedo probar si las sombras parpadean en 4K?

En la [incidencia #14](https://github.com/DKSus17/Suspect/issues/14), un jugador vio parpadeos en Calidad tanto con DLSS como con FSR. Prueba el modo equilibrado en la misma escena y vuelve a Calidad. Anota las resoluciones que muestra **F10** en cada modo y si vuelve el parpadeo. Seguimos buscando la causa.

### ¿Cómo compruebo las estelas en movimiento con DLSS?

Desactiva **Generación de fotogramas** en **F10** y gira la cámara frente a un objeto fino, como una antena. Mira si la estela desaparece al parar. Desactiva **Desenfoque de movimiento** y repite el giro. Si aún ves estelas en **Calidad**, cambia solo **Modo del escalador** a **Ultra calidad**. Cuéntanos en la [incidencia #16](https://github.com/DKSus17/Suspect/issues/16) qué cambió.

### ¿Cómo compruebo si la mano tiembla en primera persona?

Aparca y deja la cámara quieta. Mira la mano del volante con el teléfono abierto y con el teléfono guardado. Repite con la generación de fotogramas desactivada en **F10**. Cuéntanos en una [incidencia nueva](https://github.com/DKSus17/Suspect/issues) en qué caso tiembla y si usaste **F7**, la opción **First Person In Vehicles** del menú de mods u otro mod de cámara.

### ¿Cómo informo de cambios en el detalle de la carretera?

Detén el coche y deja la cámara quieta unos segundos. Después inclina la cámara sin mover el coche. Dinos en la [incidencia #29](https://github.com/DKSus17/Suspect/issues/29) si el asfalto gana nitidez mientras esperas o si la zona de transición se mueve con la cámara. Incluye tu tarjeta y el código de ajustes de **F10 → Pantalla**. El código no lleva los límites de memoria: si los cambiaste, dilo aparte.

### ¿Conviene usar solo los P-cores?

Empieza con la afinidad predeterminada y con Hyper-Threading o SMT activado. Si tu procesador tiene núcleos de los dos tipos, SUSPECT puede usar los P-cores para el juego y los E-cores para tareas de fondo, como la descompresión. Limitar todo a los P-cores lo impide. Para comparar, cambia un solo ajuste y repite el mismo recorrido.

### ¿Por qué veo dos cifras de FPS?

**Real FPS**, en el título de la ventana, cuenta los fotogramas antes de la generación de fotogramas. El contador de pantalla puede incluir los generados. Si notas tirones, dinos las dos cifras, la resolución, el modo de DLSS o FSR y dónde ocurrió.

### ¿Cómo envío un informe de la partida?

1. Cierra el juego después de la partida. El launcher guarda los registros solo.
2. Ve a **Herramientas → Diagnóstico → Informe para compartir** y pulsa **Crear ZIP**. Deja fuera el volcado de memoria.
3. Se abre la carpeta de informes. Revisa el ZIP antes de enviarlo en privado. Di el minuto aproximado, qué estabas haciendo y si se repite.

El launcher quita nombres y rutas personales. No publiques registros originales, partidas, archivos del juego ni volcados de memoria.

### ¿Cómo actualizo el launcher de Linux desde la 1.1.0?

Actualiza el repositorio con `git pull`, vuelve a ejecutar el [script de instalación](../launcher/linux/install.sh) y reinicia el launcher. **Ajustes → Acerca de** muestra su versión. Después pulsa **Versiones → Descargar motor** y comprueba qué motor pone **En uso**. Tus partidas se conservan. El motor 2.x guarda sus ajustes en un archivo propio, así que ponlos una vez con **F10**.

## Si tienes problemas

- **El launcher no se abre.** Si Windows dice que falta `vcruntime140.dll` o `msvcp140.dll`, instala [Microsoft Visual C++ x64](https://aka.ms/vs/17/release/vc_redist.x64.exe). Si en Windows 10 no aparece la ventana, revisa [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).
- **Falla la descarga.** Descarga el ZIP del motor a mano y añádelo con **Añadir ZIP local**. Los paquetes de código fuente o licencias no se pueden instalar como motor.
- **El juego se cierra solo.** Comprueba el **Perfil del driver** en **Herramientas → Windows y PC**. Si empezó al cambiar un ajuste, usa **Recuperar ajustes estables** en **Diagnóstico**.
- **Falta un escalador.** Los archivos de NVIDIA vienen con el motor. Cierra el juego e instala el motor otra vez.
- **No se abre el menú de mods.** Comprueba su interruptor en **Mods**, reinicia y pulsa **Insert** en el modo historia. Si el antivirus lo ha quitado, el launcher te lo dice y el juego arranca sin él.
- **Falla desde que activé un mod.** Desactívalo, reinicia y repite los mismos pasos.
- **Quiero comparar los FPS.** Deja terminar la primera carga. Repite el mismo recorrido con la misma partida y los mismos ajustes, sin generación de fotogramas.
- **Necesito ayuda.** [Cuéntanos el fallo](https://github.com/DKSus17/Suspect/issues/new?template=01-bug-report.yml) con la versión, tu equipo y los pasos para repetirlo, o pregunta en [Fluxer](https://fluxer.gg/yH120KAu). Quita nombres de usuario y rutas personales. No adjuntes partidas, archivos del juego ni volcados de memoria.

La guía de Linux y la solución de sus problemas están [en inglés](TROUBLESHOOTING.md#the-game-will-not-start-on-linux).

---

[Créditos](../LEEME.md#créditos) · [Pruebas realizadas](../TEST_RESULTS.md) · [Guía de la 1.2.0](https://github.com/DKSus17/Suspect/blob/v1.2.0/docs/GUIA.md)
