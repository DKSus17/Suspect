# Medir esta noche

El PC arranca el juego solo, vuela siempre la misma ruta por la ciudad con cada versión del motor y con cada
interruptor, y por la mañana dice qué va mejor, qué va peor y qué da igual. Tú solo haces una prueba corta, lo dejas
en marcha y lees el resultado.

Todo pasa en copias, dentro de `build\measure\<nombre>`: tus partidas y tus ajustes solo se leen.

## 1. Antes de empezar

1. Termina de jugar las escenas del entrenamiento y haz las versiones que se van a comparar:

   ```
   scripts\build-engine.ps1                                             la normal (será "base")
   scripts\build-engine-pgo.ps1 -Mode Merge -Label <etiqueta>
   scripts\build-engine-pgo.ps1 -Mode Use -Label <etiqueta>             con entrenamiento ("pgo")
   scripts\build-engine-pgo.ps1 -Mode Use -Label <etiqueta> -Layout     y además ordenada ("pgo-orden")
   ```

   Cada una escribe al final `BUILT=` y su carpeta: apúntalas. La versión de entrenar no se mide (va lenta a propósito, y
   el programa la rechaza).
2. Deja una partida guardada en la calle, fuera de misiones. Es la que carga el juego en cada vuelta.
3. Cierra el juego, el navegador, Discord y todo lo que use la tarjeta. Mira que Windows no tenga un reinicio pendiente.
4. Deja el PC enchufado y la pantalla encendida. El programa ya evita que se duerma mientras mide.

## 2. La prueba (quédate mirando)

Desde la carpeta del repositorio, en una sola línea:

```
python scripts\measure-engine.py --plan check --name prueba1 --program base=<carpeta de la normal> --runtime <versión instalada> --cache-from build\pgo\<etiqueta>\play\cache
```

`<versión instalada>` es una carpeta de `%LOCALAPPDATA%\VIctorySuspect\versions`: de ahí salen las DLL. Con `--cache-from`
se aprovechan los sombreadores del entrenamiento; sin eso, la primera vez los hace todos y tarda mucho más.

Verás cargar el juego, pasar el menú solo y volar la cámara: playa de día, vuelo rápido y Little Cuba de noche. Fíjate en:

- **que entre solo en la ciudad.** Es lo que no se ha podido probar antes de esta noche;
- **que la cámara no se meta en edificios** más que un momento. Los sitios son del mapa del menú de mods, pero las
  alturas están puestas a ojo. Si se mete, sube el número de la altura (el cuarto de cada línea `point`) en
  `scripts\medir\routes` y repite la prueba con otro nombre.

Al acabar dice `TODO FUNCIONA` y los FPS de cada zona. Si no, dice qué ha fallado (mira el punto 5).

## 3. La noche

En una sola línea:

```
python scripts\measure-engine.py --plan night --name noche1 --program base=<normal> --program pgo=<entrenada> --program pgo-orden=<ordenada> --runtime <versión instalada> --cache-from build\measure\prueba1\cache
```

Y vete. No toques el PC: el juego tiene que estar delante. Hace, por este orden:

| Parte | Vueltas | Para qué |
|---|---|---|
| calentar | 1 por versión | Se tiran. |
| ruido | 4 | La misma versión cuatro veces: cuánto cambia sola. Nada menor que eso se cree. |
| versiones | 4 por versión | En orden de ida y vuelta (A B B A), para que el calor de la noche pese igual en todas. |
| interruptores | 12 | Los 10 de la lista de abajo, mezclados: en 12 vueltas se sabe lo que hace cada uno. |
| ganadores | 4 | Los que ganan en la media o en los tirones, todos juntos, contra ninguno. Solo si hay alguno. |

Con tres versiones son 35 vueltas, y con dos, 30. Solo el vuelo y los descansos son unas 4 horas (3 y media con dos),
y a eso se suma lo que tarde en cargar cada vuelta, que la prueba te lo dice. Si se corta, lo ya hecho vale: va de lo
más importante a lo menos.

- **Cómo va y a qué hora acaba:** `build\measure\noche1\progreso.txt`.
- **Pararlo:** Ctrl+C en su ventana (cierra el juego bien), o `python scripts\measure-engine.py --stop noche1` para que
  acabe la vuelta de ahora.
- **Seguir donde se quedó:** `python scripts\measure-engine.py --resume noche1`.

Si el juego se cierra solo o se cuelga, lo apunta, lo intenta otra vez y sigue. Si en una vuelta se hicieron
sombreadores a mitad de la medida, o el juego no estaba delante, también la repite una vez; si vuelve a pasar, la cuenta
y lo avisa. Si hay otro juego abierto, espera una hora y se para. Si es otro programa el que ocupa la tarjeta, espera
diez minutos, sigue y lo avisa.

## 4. Por la mañana

Abre `build\measure\noche1\resultado.txt`. De cada comparación dice:

- **media**: los FPS. **1 % bajo** y **0,1 % bajo**: los FPS en los peores momentos, que son los tirones. **Largos**:
  cuántos fotogramas tardan más del doble de lo normal.
- **entre X e Y**: donde está la diferencia de verdad, 95 veces de cada 100.
- **mejor / peor / no se ve diferencia**. Lo tercero no quiere decir que sean iguales: es que, si hay algo, es menor que
  lo que el PC cambia solo.

Qué hacer:

| Sale | Se hace |
|---|---|
| `pgo` o `pgo-orden` mejor que `base` | Se publica la mejor de las dos. Si se parecen, la que no va ordenada: es más simple. |
| Una versión no se ve distinta | Se queda la normal. Si su margen va casi entero por encima de cero, puede que falten vueltas: otra noche, solo las versiones y con el doble (`--plan variants --repeats 8`). |
| Los ganadores juntos salen "mejor" | Juega una hora con ellos puestos. Si no hay fallos ni nada raro en la imagen, se proponen para todos. |
| Mejor en la media y peor en el 1 % bajo | No se pone: se notan más los tirones. |
| `FALLA: no usar`, o "el juego falla con esto puesto" | El juego se rompió con ese interruptor varias veces. Quítalo de `switches-tonight.json` antes de repetir. |

Para volver a sacar la tabla: `python scripts\pgo-compare.py noche1`.

## 5. Si algo va mal

| Dice | Qué hacer |
|---|---|
| no llegó a la ciudad | Mira en qué menú se quedó. La segunda vez prueba de otra manera (el botón A cada 5 s). Si ninguna vale, hay que escribirle los pasos: `--menu-script`, con el formato de `engine\crates\suspect-hle\src\modules\gameinput\script.rs`. |
| no escribió los tiempos (SUSPECT_FRAME_TIMES) | Esa versión del motor aún no tiene esa parte. No se puede medir con ella. |
| no vio estos interruptores | En `suspect.toml`, bajo `[overrides]`, hay algo que los quita. |
| le faltan sus DLL | Falta `--runtime`, o no es la carpeta de una versión instalada. |
| hacen falta N GB libres | Borra mediciones viejas de `build\measure`. |
| la primera vuelta falla siempre | Se para a propósito. El registro del motor está en `build\measure\<nombre>\runs\...\engine.log`. |

Las falladas se repiten con `--resume noche1 --retry-failed`.

## 6. Los interruptores de esta noche

Vienen apagados en el motor. Según sus propias notas no cambian la imagen, pero nadie los ha medido en este PC. Aquí se
miden con la versión `base`. Dónde está cada uno en el código, por qué se eligió y por qué se dejaron fuera otros doce:
`scripts\medir\switches-tonight.json`.

| Interruptor | Qué hace |
|---|---|
| `SUSPECT_OPT_FENCE_WAIT` | El juego espera a la tarjeta durmiendo, en vez de gastar un hilo dando vueltas. |
| `SUSPECT_HOST_OFFLOCK_PREP` | Prepara los envíos a la tarjeta sin hacer esperar a los demás hilos. |
| `SUSPECT_SUBMIT_POST_OFFLOAD` | Recoge lo que sobra de cada envío en un hilo aparte. |
| `SUSPECT_ASYNC_METER` | El informe de cada 5 segundos no para la imagen. |
| `SUSPECT_SHADOW_FAST_LOOKUP` | Lee la memoria del juego sin limpiarla antes para nada. |
| `SUSPECT_COPY_MEMO` | Recuerda lo que acaba de buscar mientras dibuja. |
| `SUSPECT_PLACED_BUFFER_FAST` | Menos contadores compartidos entre los hilos que dibujan. |
| `SUSPECT_BARRIERS_SORTED_RT` | Trazado de rayos: menos comparaciones en sitios llenos. |
| `SUSPECT_ASYNC_RESIDENT` | Las texturas nuevas entran en la tarjeta sin parar al juego. Para tarjetas de 8 GB. |
| `SUSPECT_RESIDENCY_PRIORITY` | Le dice a Windows qué no debe sacar de la tarjeta cuando se llena. Para tarjetas de 8 GB. |

## 7. La lista de pipelines para jugadores nuevos

El motor lleva una lista de lo que más se dibuja, para prepararlo antes en la primera partida. Con lo que has jugado se
puede ampliar:

```
scripts\merge-pipeline-seeds.ps1 -DryRun      dice cuántos añadiría
scripts\merge-pipeline-seeds.ps1              los añade
```

Junta tus listas (la del motor de ahora y la de los anteriores) y las del entrenamiento. Solo pasan claves (números que
no dicen nada del juego); si encuentra otra cosa, se para. Hazlo antes de la compilación que vaya a publicarse, y después
pasa las pruebas de `suspect-game`. Cada pipeline de más ocupa memoria en el PC de todos los jugadores.

## 8. Hasta dónde llega

- Se mide con la imagen pequeña (720p y DLSS al máximo) para que mande el procesador, que es donde estos cambios se
  notan. Con tus ajustes de verdad, donde suele mandar la tarjeta, la ganancia será menor. Para verla: `--picture player`
  (los toma de `suspect.toml`; mientras no exista, avisa y mide con los de fábrica).
- La ruta es la misma, pero el tráfico y la gente no: por eso se repite. Qué ganancia se llega a ver depende de lo que el
  juego cambie solo de una vuelta a otra (la parte RUIDO lo dice): con cuatro vueltas por lado, una de menos del 2 o 3 %
  puede quedarse en "no se ve diferencia".
- El vuelo no conduce, no dispara ni entra en casas.
- Lo que gana en este PC puede no ganar en otro. Un interruptor se enciende para todos solo después de que lo prueben
  otras personas.

Para quien toque los programas: `python -m unittest discover -s scripts\medir\tests -t scripts\medir\tests`. No abren el
juego; usan un motor de mentira y datos inventados.
