# Resultados de pruebas: VIctory Suspect, NVIDIA Edition

Estado a 2026-12-17: Motor v1.0, Motor v1.0beta2 y Motor v1.0beta, jugados. PC de pruebas: RTX 3070 (8 GB,
driver 621.47), Ryzen 5 5600X, 16 GB, Windows 11. El motor NVIDIA anterior también se llamaba 1.0.0: aquí es «1.0.0».

La primera partida fue con el primer motor 1.0.0 (2026-12-17, 13:31): arranca y se juega el prólogo. Media de
30,7 FPS reales y entre 14 y 17 conduciendo, con objetos que parpadean en negro. Es una sola sesión, sin nada con que
compararla: sirve de punto de partida, no de medida de mejora.

## Motor v1.0 (`1.0.0`, commit `df5c3e93`)

Corrige las rayas negras y la preparación repetida de shaders, y cambia el reparto de memoria y las lecturas del disco.
Jugado cuatro veces (2026-12-17: 21:08, 21:22, 21:28 y 21:42, RTX 3070), todas con cierre limpio y ventana de 1920x1080,
sin el recorte de las rayas negras. La tabla es de la primera: 6,6 minutos, DLSS Calidad, texturas completas, modo FPS.
El menú de mods va en el launcher, no en el motor. Se probó en partida por primera vez el 2026-12-18 (20:14, motor
v1.0.1 candidata a beta, launcher de la beta): ViceHook cargó, el menú se abrió con F2 y se usó en el modo historia,
y la partida cerró limpia.

| Misma tarjeta, distinta ruta | v1.0beta2 (20:06) | v1.0 (21:08) |
|---|---|---|
| FPS reales en el mundo | 26,8 | 27,5 |
| Tiempo por fotograma, mediana / P95 / P99 | 35,4 / 52,8 / 65,7 ms | 34,2 / 50,4 / 65,6 ms |
| Parones de más de 500 ms | 2 | 1, al entrar en el mundo |
| Parones de más de 100 ms | 20 en 12,7 min | 16 en 6,3 min |

**No demuestra una mejora**: ni la ruta ni las texturas (un nivel menos en la beta 2) eran las mismas. Lo que sí se ve:

- **Las texturas llegan tarde porque las lecturas esperan turno.** De 512 215 lecturas en 3,5 minutos, 135 334 (26 %)
  acabaron más de 250 ms después de pedirse; la peor, 1,6 s. Casi todo ese tiempo es cola, con unas 2000 esperando. El
  motor usa 2 hilos, más 2 de apoyo con poca prioridad, en CPU de 12 hilos o menos.
- **Casi no queda RAM**: entre 0,9 y 1,5 GB libres de 16. Por eso el motor deja sin cargar 11 185 pipelines al arrancar,
  y en partida la mayoría de los parones de más de 100 ms esperan a una.
- La tarjeta está ocupada el 93 % y el juego usa de media 10 de los 12 hilos del procesador.

**2 o 4 hilos de lectura** (misma partida y ajustes, una pasada de cada, medido desde que la tarjeta se carga):

| | 2 hilos (21:22) | 4 hilos (21:28) |
|---|---|---|
| Lecturas más de 250 ms tarde | 21,3 % de 280 958 | 18,9 % de 229 404 |
| La peor | 1,28 s | 1,88 s |
| FPS por ventanas de 5 s, media | 28,7 | 26,7 |
| Parones de más de 100 ms | 6, 5 de ellos esperando a un shader | 3, ninguno esperando a un shader |
| Pipelines sin cargar al arrancar por falta de RAM | 11 131 | 0 |

- **Más hilos no arregla las texturas tarde**: la diferencia es pequeña y cabe en la de la ruta. Se queda como ajuste
  experimental y no pasa a ser el valor por defecto.
- En la partida en la que se cargaron todos los pipelines no hubo parones esperando a un shader. Tampoco en la de las 21:42,
  con 8937 sin cargar y solo 2 parones de más de 100 ms: que falte RAM al arrancar no los explica por sí solo.

**Qué frena las lecturas** (21:42, 5,5 minutos con el medidor `BOGDY_PROFILE=1` y 4 hilos; con el medidor puesto los FPS no
se comparan): **el disco**. Los 4 hilos usaron 176 segundos de procesador entre todos, el 13 % de su tiempo: unos 0,25 ms por
lectura, casi todo en descomprimir zlib. Mientras están entre los más activos, el 42 % es espera al disco, el 31 % trabajo y
el 25 % espera de nuevas lecturas. La descompresión BCPack no llega al 0,1 %.

Lecturas al azar en el SSD SATA del juego, en sitios no leídos antes (sumando todos los hilos):

| Tamaño | 2 hilos | 4 hilos | 8 hilos | 16 hilos |
|---|---|---|---|---|
| 34 KB (la media del juego) | 3262/s | 4003/s | 4310/s | 4276/s, 142 MB/s |
| 128 KB | 1662/s | 1674/s | 1625/s | 1642/s, 205 MB/s |
| 512 KB | 923/s | 957/s | 898/s | 913/s, 457 MB/s |
| 2 MB | 257/s | 262/s | 259/s | 262/s, 524 MB/s |

Con o sin la caché de Windows da lo mismo. El disco se llena por **número** de lecturas pequeñas: una de 512 KB cuesta como
unas cinco de 34 KB. El juego pide de media entre 2400 y 2750 por segundo en las ventanas con retraso, en oleadas de casi 2000.

| Qué | Resultado |
|---|---|
| Pruebas del motor | 1112 de gráficos, 496 de sistema y menús, 94 de juego, 30 de núcleo y 74 de la aplicación pasan; 1 falla |
| La que falla | `prof::tests::the_sampler_sees_a_thread_that_waits...` (muestreo de hilos); también falla en el motor original. La corrección es posterior y no está en este código |
| Pruebas del launcher | 91 pasan, 0 fallan, 2 no se ejecutan solas |
| Instalar sobre la beta 2, con la primera 1.0.0 también instalada | Conviven, los archivos de NVIDIA se copian solos (en una carpeta temporal y en el PC de pruebas) |
| Preparar los shaders en el PC de pruebas (RTX 3070, Ryzen 5 5600X) | 33 min con la beta; 12 min la primera vez con la v1.0, dando por probados los de la beta 2 (`BOGDY_PREPARE_TRUST=1`); 3 min 47 s repetida sin cambios |

## Motor v1.0beta2 (`1.0.0-beta.2`, commit `9e458133`)

Corrige dos fallos vistos en la primera partida con la beta 1. Jugado una vez (2026-12-17, 20:06, unos 13 minutos, RTX 3070,
1920x1080, DLSS Equilibrado y luego Calidad, modo FPS): **DLSS funciona**, cierre limpio. Sus tiempos en el mundo están en
la tabla de la v1.0. Vistos: rayas negras (1920x1049), carretera borrosa y parones al
conducir rápido.

| Qué | Resultado |
|---|---|
| Pruebas del motor | 1106 de gráficos, 495 de sistema y menús, 94 de juego y 30 de núcleo pasan; 0 fallan |
| Pruebas del launcher | 84 pasan, 0 fallan, 2 no se ejecutan solas |
| Aviso de F9 cuando el escalador elegido no está | Revisado en imagen, con datos simulados |
| Instalar la beta 2 sobre una versión que ya tiene DLSS | Los archivos de NVIDIA quedan copiados al instalar, en una carpeta temporal y en el PC de pruebas |
| ZIP del tester (`VIctory-Suspect-v1.0beta2-tester.zip`) | Sumas correctas, sin archivos de NVIDIA ni datos personales |

## Motor v1.0beta en otro PC: RTX 5070 Ti

Seis sesiones y diez benchmarks de 60 segundos de un tester, 2026-12-17. RTX 5070 Ti (16 GB, driver 617.14), Ryzen 7
9800X3D, 32 GB. 2560x1440, DLSS Calidad (1712x960), Ray Reconstruction encendido, texturas completas, sin generación de
fotogramas. FPS reales de media; entre paréntesis, el 1 % más lento. El tester traía ajustes de otro programa, varios por encima de
los de la consola (iluminación, reflejos, partículas, sombras): no son los FPS de los ajustes por defecto.

| Escena | Trazado desactivado | Ligero | Completo |
|---|---|---|---|
| Conduciendo por la ciudad | 38,7 (21,9) | 37,6 (20,9) | 38,3 (20,6) |
| A pie por el centro | 42,7 (33,0) y 43,8 (22,2) | 45,5 (24,9) | 44,7 (25,2) |
| Tiroteo | 42,4 (20,6) | 39,7 (22,8) | 37,9 (22,5) |

- Una sola pasada de casi todo y sin ruta fija: la diferencia entre los tres niveles no se distingue del azar.
- La tarjeta está ocupada el 97-98 % y el procesador prepara cada fotograma en 3-4 ms: **limita la tarjeta**. Consume unos
  170 W. «Desactivado» es el nivel más bajo, no quita el trazado: sus estructuras llegan a 370-690 MB según la sesión.
- DLSS Frame Generation 2x funcionó: 69,3 FPS presentados con 37,3 reales de media en esa sesión.
- Las seis sesiones cerraron bien. Siempre hay un parón de 500-600 ms al entrar en el mundo. Además, entre ninguno y tres
  de más de 100 ms por sesión. VRAM máxima, 11,1 de 15,2 GB.
- Mismas rayas negras que en la RTX 3070 (2560x1410). Corregidas en la v1.0; comprobado solo en 1920x1080.

Seis benchmarks más del mismo PC y la misma beta (20:38 a 20:55), con trazado completo y Ray Reconstruction apagado. Siguen
los ajustes por encima de los de la consola:

| Escena | Escalado | FPS | P99 | Memoria de la tarjeta |
|---|---|---|---|---|
| Tiroteo; distancia, gente y tráfico al 150 %, sombras en ultra | Nativo (DLAA) | 28,5 (20,3) | 43,2 ms | 12,1 GB |
| Conduciendo | Nativo | 30,2 (21,9) | 41,0 ms | 11,7 GB |
| A pie por el centro | Nativo | 32,8 (25,3) | 37,6 ms | 11,8 GB |
| Tiroteo | Nativo | 31,7 (22,1) | 38,8 ms | 11,8 GB |
| A pie por el centro | DLSS Ultra Calidad (1968x1104) | 40,8 (27,3) | 32,6 ms | 10,1 GB |
| Conduciendo | DLSS Ultra Calidad (1968x1104) | 33,6 (19,6) | 41,0 ms | 11,0 GB |

Una pasada de cada, sin ruta fija. La tarjeta está ocupada entre el 95 y el 98 %: limita ella. Cierres limpios. La v1.0 no se
ha probado todavía en ese PC.

## Motor v1.0beta (`1.0.0-beta.1`, commit `04d25f66`)

Jugado una vez (2026-12-17, 19:02, unos 7 minutos, RTX 3070, 1920x1080). Arranca y se juega, pero **sin DLSS** por el
fallo corregido en la beta 2: la imagen salía de 1280x720 con el escalado del juego, y se veía borrosa.

| Conduciendo por la ciudad, 2,5 min | 1.0.0 | v1.0beta |
|---|---|---|
| FPS, media | 20,9 | 29,9 |
| FPS, peores 5 segundos | 14,3 | 24,6 |
| Tirones | 276 | 3 |
| Tiempo de la GPU por fotograma | 38,9 ms | 32,2 ms |

**No demuestra una mejora del motor**: cambiaron a la vez la ruta, la partida y los ajustes (trazado de rayos, texturas,
distancia y modo FPS más bajos en la beta). Hace falta la misma ruta con los mismos ajustes, tres veces cada uno.

| Qué | Resultado |
|---|---|
| Pruebas del motor | 1105 de gráficos, 494 de sistema y menús, 94 de juego y 30 de núcleo pasan; 0 fallan |
| Pruebas del launcher | 84 pasan, 0 fallan, 2 no se ejecutan solas |
| Pruebas de memoria en la RTX 3070 | Las 3 pasan, con `BOGDY_HEAP_KIND_LOCKS` apagado y encendido |
| Programa empaquetado | Arranca `nvprofile --check` y responde bien. Sin rutas ni nombres de este PC |
| Instalar 1.0.0 y la beta desde el launcher | Correcto en una carpeta temporal: conviven, sin archivos que falten |
| Informe del launcher | Creado y revisado: sin usuario ni nombre del equipo |
| F9 y F10 en imagen | Español e inglés, con datos simulados; revisados a 720p, 1080p, 1440p, 3440x1440 y 4:3 |

Medido en este PC (Ryzen 5 5600X, RTX 3070), sin el juego:

| Qué | Antes | Ahora |
|---|---|---|
| Frenos de energía de Windows que quedan quitados | solo el del temporizador (4) | los dos (5) |
| Coger y devolver un trozo de memoria, 4 hilos a la vez, cada uno de un tipo | 401-422 ns con el cerrojo común | 46-60 ns con `BOGDY_HEAP_KIND_LOCKS=1` (apagado por defecto) |
| Coste por fotograma con F9 oculto y visible | | 0,4-0,6 ns y 5,7-8,0 ns |
| Dibujar F9, en su propio hilo, 4 veces por segundo | | compacto 1,9 ms (0,76 % de un hilo), avanzado 1,4 ms (0,57 %), desarrollador 1,8 ms (0,73 %) |

El cerrojo se ha medido en el peor caso; en partida los hilos rara vez coinciden tanto.

Sin medir: el coste de F9 y F10 en la GPU, tirones, P99, memoria en partida larga y latencia.

## Después del primer 1.0.0 (también en la v1.0beta)

| Qué | Resultado |
|---|---|
| Reflex 2 Frame Warp nuevo (VODKA v0.7.6) | Compila y pasa sus pruebas. Su cálculo de giro en la tarjeta también pasa en la RTX 3070 |
| Frame Warp dentro del juego | **Sin probar**: falta `nvngx_latewarp.dll`, que es de NVIDIA |
| Frame Warp con DLSS Frame Generation | **Sin probar**. Solo actúa si el driver ya tiene su ajuste puesto |
| `nvprofile --check` | Probado en este PC: «puesto» para `victory-suspect.exe` y «falta» para un programa sin perfil. No escribe nada |
| Aviso del launcher cuando falta el perfil del driver | Pasa sus pruebas y está revisado en pantalla, en inglés y español. Con el Motor 1.0.0, que no sabe responder, no dice nada |
| Pruebas del motor | Pasan todas menos la misma de siempre (ver abajo) |
| Pruebas del launcher | 79 pasan, 0 fallan, 2 no se ejecutan solas |

## Probado con el primer motor 1.0.0 (interno, sin publicar)

| Qué | Resultado |
|---|---|
| Pruebas del motor | Pasan todas menos una: `prof::tests::the_sampler_sees_a_thread_that_waits_and_one_that_runs`, que también falla en el motor original |
| Pruebas del launcher | 77 pasan, 0 fallan, 2 no se ejecutan solas (necesitan este PC o un registro real) |
| DLSS Calidad, DLSS Rendimiento y DLAA | Se crean y dibujan la imagen correcta en la RTX 3070, sin juego |
| Ray Reconstruction | NVIDIA la ofrece en esta tarjeta; no se ha dibujado nada con ella |
| Reflex (encendido, con impulso, apagado) | El driver acepta los tres modos |
| Streamline | Sus bibliotecas se cargan y su firma se comprueba. En RTX 30 responde que no admite Frame Generation y el motor sigue con el Reflex del driver |
| FSR en tarjeta NVIDIA | La prueba de imagen pasa en la RTX 3070 |
| Pruebas de hardware del motor | Pasan las de copias, memoria, texturas, barreras y colas. Tres no valen aquí: ver abajo |
| Menú F10, panel F9 y preparación de shaders | Dibujados y revisados en imagen, en inglés y español |
| Ventana del launcher compilado | Abierta con la carpeta vacía y con el motor instalado: detecta tarjeta, juego y motor |
| Instalación del ZIP desde el launcher | Correcta, sin archivos que falten; el programa coincide con su SHA-256 |
| Archivos del paquete | Sin archivos del juego ni bibliotecas de NVIDIA; los dos programas no contienen rutas de este PC |

Pruebas de hardware que no valen en este PC:
- `packaged_shadow_variant_for_blackwell_616_92`: espera otra compilación de un shader; el nuestro es idéntico byte a byte
  al que reparte VIctory Bogdy 2.5.0.
- `failed_publication_survives_preparation_and_live_shader_use` y
  `warp_preparation_keeps_drawn_history_without_opening_hardware`: necesitan un shader de muestra que no está en el
  código, así que no se han podido comprobar.

## Pendiente de validar

- Objetos que parpadean en negro: causa sin encontrar.
- Menú de mods en partida.
- Sonido, mando y sesiones largas.
- DLAA, Reflex y la generación de fotogramas con FSR dentro del juego.
- DLSS Frame Generation más de unos minutos, y 3x o más.
- La v1.0 en la RTX 5070 Ti; cualquier versión en RTX 20, RTX 40, GTX 16, portátiles con dos tarjetas y pantallas HDR.
- Gestión de VRAM por zonas y las demás opciones NVIDIA experimentales: apagadas hasta medirlas.
- Una comparación con la misma ruta y los mismos ajustes, tres veces cada motor.
- Avisos de versiones nuevas: no hay. El launcher solo descarga el motor con el que sale.
