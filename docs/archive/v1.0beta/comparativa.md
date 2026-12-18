# Comparativa de motores

Fecha: 2026-12-17. Leyenda de evidencia: **C** = código leído, **M** = medido por nosotros.

No hay ninguna medida equivalente entre los cuatro motores. La tabla dice qué hace cada uno, no cuál va más rápido.

## Versiones vistas

| Motor | Versión y commit | Licencia | Repositorio |
|---|---|---|---|
| VIctory Suspect (este) | 1.0.0 (v1.0) | GPL-3.0-or-later | este |
| VIctory Bogdy (nuestra base) | V2.5.0, `c3721ec` (2026-12-16) | GPL-3.0-or-later | público |
| VODKA | v0.7.7, `6a4f304` (2026-12-17) | GPL-3.0 | skuza-oss/vodka |
| LARP More Better | v0.6.3, rama principal `af6892c` (2026-12-16) | GPL-3.0 | larpcity/larp |

Las licencias son compatibles. Cada port lleva su crédito en `engine/NOTICE.md`. El
paquete no lleva archivos del juego. Los shaders de sustitución son los de VIctory Bogdy, sin cambios; cada archivo dice
cómo se hizo, y parte está escrita a partir de traducciones de los del juego.

## Técnicas

| Técnica | De dónde | Evidencia | Límites | En Suspect v1.0 | Cómo se comprueba |
|---|---|---|---|---|---|
| Quitar los dos frenos de energía de Windows en una sola llamada | VODKA | C, M: las llamadas anteriores dejaban la máscara en 4 (perdían el de velocidad de CPU); la nueva, en 5 | Windows 11 | Siempre | `cargo test -p bogdy-hle throttling` |
| Turno para todas las texturas sin niveles | VODKA | C | Solo importa con muchas texturas pendientes | Siempre | `lacking_tests` |
| Contar las copias antes de ampliar un montón de memoria | VODKA | C | Cerca del presupuesto | Siempre | pruebas de `cardmem` |
| El informe de pérdida de la GPU no espera a ningún bloqueo | VODKA | C | Solo al fallar | Siempre | pruebas de `shadow` y `descriptor` |
| Devolver antes la memoria sin uso al acercarse al presupuesto | VODKA | C, pruebas en RTX 3070 | Puede repetir trabajo si se vuelve a pedir | Con «Gestión de VRAM por zonas» | pruebas de `sparse`, `texheap` |
| Un bloqueo por tipo de memoria | VODKA | C, M: 401-422 ns por trozo con el común, 46-60 ns con los propios, 4 hilos a la vez sin juego | Es el peor caso, no una partida | `BOGDY_HEAP_KIND_LOCKS=1`, apagado | `measure_the_wait_between_kinds` |
| Liberar Super Resolution mientras actúa Ray Reconstruction | VODKA | C | Un tirón si hay que rehacerlo; se queda si pasa dos veces | `BOGDY_DLSS_KEEP_SR=auto`, apagado | `should_free_sr_only_after...` |
| Fotogramas sostenidos refrescos enteros con VSync | LARP More Better | C, simulación de 20 minutos a 60 Hz y 30 FPS sin saltos | Solo VSync, sin generador, límite que divide la frecuencia; puede añadir latencia | `BOGDY_VSYNC_HOLD=1`, apagado | pruebas de `vblanks` |
| Reflex 2 Frame Warp | VODKA y el parche de blessedmoha | C, su cálculo pasa en la RTX 3070 | Falta `nvngx_latewarp.dll`, que es de NVIDIA | Apagado | sin probar en juego |
| Cola de presentación propia para Frame Generation | LARP More Better | C | RTX 40 y 50 | No se ha traído | haría falta una RTX 40 o 50 |
| Compactar las estructuras de trazado de rayos | VODKA | C | Cambia cuándo se copian; riesgo de fallo de GPU | No se ha traído | pendiente de medir con RT completo |
| Límite de espera por shader (4 o 10 s) | VODKA | C | Omite dibujos: cambia la imagen | No se ha traído | |
| Espera en las ventanas iluminadas lejanas (Bogdy, PR 72, mynzjerko) | Bogdy | C | Visto en AMD; sin medir en NVIDIA | `BOGDY_NV_WINDOW_WAIT=1`, apagado | en partida, de noche |
| Cambiar los controles no rehace los shaders (PR 116, OddPenguin) | Bogdy | C | | Siempre | pruebas de `manifest` |
| Más margen para leer del disco según la RAM | VODKA | C | Desde 14 GB de RAM | Siempre (`BOGDY_DSTORAGE_ADAPTIVE=0` lo quita) | pruebas de `dstorage` |
| Más memoria de texturas y mapa con 8 GB | LARP More Better (idea) | C | Deja menos margen para lo demás | Siempre: dos quintas partes | pruebas de `pager` |
| Copia acotada de constantes en la tarjeta | VODKA, LARP More Better | C | El juego no pasa por ahí en ninguno de los registros vistos | Está, apagada y sin efecto | línea `list constants on the card` del registro |

Ya estaban en la base y siguen: hasta 5 fotogramas generados con DLSS, guarda de VRAM, prioridades de memoria, preparación
de shaders al arrancar y la corrección del fallo 88 de Bogdy.
