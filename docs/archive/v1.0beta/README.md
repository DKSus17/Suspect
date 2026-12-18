# Notas de las betas de VIctory Suspect

La guía de la v1.0 está en [docs/v1.0](../../v1.0/LEEME.txt). Lo que sigue es de cuando se hicieron las betas.

- Nombre visible: **v1.0** (F9, F10, informe). Versión interna: `1.0.0`. Antes hubo dos betas: `1.0.0-beta.1` y
  `1.0.0-beta.2`. Esta carpeta conserva el nombre de entonces.
- Ojo: el primer motor NVIDIA también se llamaba `1.0.0`. En el launcher no se pisan: cada versión va en su carpeta y la
  nueva lleva un código detrás (`v1.0.0-local-...`).
- Más detalle: [comparativa de motores](comparativa.md), [todas las opciones](opciones.md),
  [perfiles y fórmulas](referencia.md), [resultados de pruebas](../../../TEST_RESULTS.md), [cambios](../../../CHANGELOG.md),
  [variables](../../../engine/docs/environment-variables.md), [capturas](capturas/LEEME.md).

## Estado

**Probado en hardware** quiere decir en la RTX 3070 (8 GB, driver 621.47), sin abrir el juego. Las betas se han jugado en
esa tarjeta y en una RTX 5070 Ti ([resultados](../../../TEST_RESULTS.md)); la v1.0, en la RTX 3070.

| Función | Implementado | Probado en hardware | Pendiente de validar |
|---|---|---|---|
| Una sola fuente de datos para F9, F10, benchmark e informe | Sí | No | En partida |
| Monitor F9: compacto, avanzado, desarrollador, oculto | Sí | Su coste de CPU | Verlo en partida; su coste en la GPU |
| Menú F10: categorías, cambios preparados, aplicar, descartar, restablecer, última estable | Sí | No | Manejo en partida con teclado, ratón y mando |
| Confirmación de 15 s en cambios de pantalla reversibles | Sí | No | En partida |
| Optimizar mi PC: categorías por memoria y cinco perfiles | Sí | Detecta la RTX 3070 | Los valores son puntos de partida, no medidas |
| Memoria por zonas (apagada salvo que se elija) | Sí | Devolver memoria sin uso | Su efecto en partida |
| Benchmark de 60 s, comparación y exportación | Sí | Diez pasadas en la RTX 5070 Ti | Tres pasadas iguales seguidas |
| Sensores: temperatura, consumo, reloj, Resizable BAR | Sí | Sí | Otras tarjetas |
| Últimos ajustes estables, en F10 y en el launcher | Sí | No | Un fallo real |
| Informe de fallo con el motivo y los 30 segundos anteriores | Sí | No | Un fallo real |
| Cuatro correcciones de VODKA 0.7.7 | Sí | Solo los frenos de energía de Windows | En partida |
| Cuatro opciones nuevas, apagadas | Sí | Bloqueos por tipo de memoria y memoria sin uso | En partida, una por una |
| DLSS | Ya estaba | En partida, en las dos tarjetas | |
| DLAA, Reflex | Ya estaban | Sí, sin juego | En partida |
| DLSS Frame Generation 2x | Ya estaba | En partida, RTX 5070 Ti con la beta 1 | Más tiempo y otras tarjetas |
| DLSS Multi Frame Generation (3x a 6x) | Ya estaba | No | Una RTX 50 |
| Reflex 2 Frame Warp | Ya estaba, apagado | Su cálculo | **Bloqueado**: falta `nvngx_latewarp.dll` de NVIDIA |

Sin datos: latencia de entrada (no se mide) y fotogramas mostrados con la generación de XeSS (no los cuenta).

## Instalar y volver atrás

1. En el launcher: **Versiones > Añadir ZIP local** y elige `VIctory-Suspect-v1.0.0.zip`.
2. Comprueba que queda elegida y juega. La primera vez prepara los shaders otra vez; las versiones siguientes, solo lo
   que cambie.
3. Para volver: **Versiones** y elige la anterior. Las partidas son las mismas.

Para recuperar unos ajustes con los que el juego no arranca: **Diagnóstico > Volver a los estables** en el launcher, o
arrancar con `BOGDY_SETTINGS_FROM=stable`. Los ajustes anteriores quedan en `settings.before.ini`.

## Prueba para un tester (unos 30 minutos)

1. Instala la v1.0 y abre el juego. Anota si arranca y si hay objetos que parpadean en negro.
2. Pulsa F9 cuatro veces: compacto, avanzado, desarrollador, oculto. Pulsa F10 y recórrelo con teclado, ratón y mando.
3. Deja el monitor oculto y la generación de fotogramas apagada.
4. Ve a una escena fácil de repetir (la misma calle conduciendo, a la misma hora). En F10 > Benchmark ponle nombre y
   lánzalo **tres veces**.
5. Cambia **una sola cosa** y repite las tres pasadas. F10 compara dos resultados y avisa si algo más era distinto.
6. Con una RTX 40 o 50, repite con Frame Generation.
7. Juega 20 minutos seguidos para ver si la memoria sube o los tirones crecen.
8. En el launcher: **Diagnóstico > Crear ZIP**. No lleva tu nombre, el del equipo ni tus carpetas, y no se envía solo.

Objetivo: 60 FPS reales estables (16,67 ms). Deciden P99 y el porcentaje de fotogramas por encima de 16,67 ms.

Para medir una opción apagada, actívala sola en **Rendimiento** del launcher. «Fotogramas regulares con VSync» solo sirve
con VSync y un límite que divide la frecuencia de la pantalla.
