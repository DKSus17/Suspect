# Perfiles, fórmulas y ajustes

## Perfiles

«Optimizar mi PC» mira dos cosas por separado: la memoria (texturas, trazado de rayos, cachés) y la velocidad de la
tarjeta según su lugar en la gama de NVIDIA (modo de DLSS, distancias). Por eso una RTX 3060 de 12 GB no recibe lo mismo
que una RTX 5070 Ti. Nunca cambia la resolución. No aplica nada sin que lo aceptes, y se puede deshacer.

| Categoría | Memoria | Cómoda hasta |
|---|---|---|
| Esencial | 4 GB | 900p |
| Rendimiento | 6 GB | 1080p |
| Equilibrada | 8 GB | 1080p |
| Equilibrada Plus | 10 GB | 1440p |
| Calidad | 12 GB | 1440p |
| Alta calidad | 16 GB | 1440p |
| Entusiasta | 20 GB | 2160p |
| Ultra | 24 GB, y 32 GB o más | 2160p |

Si otros programas ocupan la tarjeta y Windows deja menos presupuesto, se usa una categoría más baja y se avisa.

### Matriz de tarjetas (perfil Equilibrado)

Calculada con las reglas del motor, con el 88 % de la memoria libre. Son puntos de partida. **Solo tenemos la RTX 3070, y
ni siquiera en ella se han medido en partida.**

| Tarjeta | Memoria | Categoría | Salida | DLSS | Texturas | Rayos | Distancia | Modo FPS | Zonas de VRAM |
|---|---|---|---|---|---|---|---|---|---|
| RTX 2050 | 4 GB | Esencial | 1080p | Rendimiento | 2 niveles menos | no | 40% | sí | Estándar |
| RTX 3060 portátil | 6 GB | Rendimiento | 1080p | Rendimiento | 1 nivel menos | no | 40% | sí | Estándar |
| RTX 2060 | 6 GB | Rendimiento | 1080p | Rendimiento | 1 nivel menos | no | 50% | sí | Estándar |
| RTX 3070 | 8 GB | Equilibrada | 1080p | Equilibrado | 1 nivel menos | no | 60% | sí | Estándar |
| RTX 4060 | 8 GB | Equilibrada | 1080p | Equilibrado | 1 nivel menos | no | 60% | sí | Estándar |
| RTX 5060 Ti | 8 GB | Equilibrada | 1080p | Calidad | 1 nivel menos | no | 80% | no | Estándar |
| RTX 3080 | 10 GB | Equilibrada Plus | 1440p | Equilibrado | Completas | no | 60% | sí | Estándar |
| RTX 3060 | 12 GB | Calidad | 1080p | Rendimiento | Completas | no | 50% | sí | no |
| RTX 4070 SUPER | 12 GB | Calidad | 1440p | Calidad | Completas | no | 80% | no | no |
| RTX 5070 Ti | 16 GB | Alta calidad | 1440p | Calidad | Completas | no | 80% | no | no |
| RTX 5080 | 16 GB | Alta calidad | 2160p | Calidad | Completas | no | 80% | no | no |
| RTX 3090 | 24 GB | Ultra | 2160p | Equilibrado | Completas | no | 60% | sí | no |
| RTX 4090 | 24 GB | Ultra | 2160p | Calidad | Completas | Ligero | 100% | no | no |
| RTX 5090 | 32 GB | Ultra | 2160p | Calidad | Completas | Ligero | 100% | no | no |

Frame Generation queda a elección del jugador; se recomienda apagada hasta 6 GB y en el perfil Competitivo.

## Memoria por zonas

Uso dividido entre el presupuesto que Windows da al juego (DXGI). Apagada por defecto; la recomiendan los perfiles hasta
10 GB.

| Zona | Estándar | Temprana | Tardía | Qué hace |
|---|---|---|---|---|
| Normal | menos de 75 % | menos de 70 % | menos de 80 % | nada; lo reducido vuelve poco a poco |
| Vigilar | 75 % | 70 % | 80 % | solo lo enseña |
| Reducir | 85 % | 78 % | 88 % | la caché de texturas sobrantes, a la mitad |
| Reciclar | 90 % | 84 % | 93 % | esa caché a 256 MB; la memoria sin uso vuelve a los 0,5 s en vez de 2 s |
| Crítica | 95 % | 90 % | 97 % | sin caché sobrante ni copias opcionales en la tarjeta |

Entra en una zona cuando el uso se mantiene y sale de una en una, para no oscilar. Sin presupuesto informado usa un modo
prudente y lo dice. No cambia lo que se ve. «Reducción automática de texturas» es otra opción, y se puede apagar.

## Fórmulas

Son las mismas en F9, F10, el benchmark y el launcher. Un fotograma real es el tiempo entre dos presentaciones del juego.
Los generados se cuentan aparte y nunca se multiplica por el factor.

- FPS medios: fotogramas entre tiempo total.
- FPS mínimos: el segundo entero más lento.
- 1 % y 0,1 % más bajos: el ritmo del 1 % y del 0,1 % de fotogramas más lentos. Con menos de 100 o 1000: sin datos.
- P95 y P99: el tiempo que no superan el 95 % y el 99 % de los fotogramas.
- Por encima de 16,67 ms: con una centésima de margen, para no contar un juego clavado en 60.

El benchmark cuenta 5 segundos, graba 60 y no dibuja nada mientras graba. Se guarda en `benchmarks\`, junto a los
ajustes, en texto y en JSON, sin nombres ni carpetas.

## Ajustes: quién manda

1. Una variable de entorno gana siempre.
2. Después, lo que el launcher pasa al arrancar. El motor apunta qué era en `launcher_passed`.
3. Si luego cambias eso mismo en F10, gana tu cambio posterior, y el launcher lo adopta la próxima vez.
4. Al final, `settings.ini`.

| Archivo | Para qué |
|---|---|
| `settings.ini` | los ajustes; se escribe entero de una vez y conserva las líneas que no conoce |
| `settings.stable.ini` | los últimos con cinco minutos de juego sin cambios |
| `settings.before.ini` | los que había antes de volver a los estables |
| `profiles\personal-1.ini` a `personal-3.ini` | tus perfiles |
| `benchmarks\` | los 60 resultados más recientes |
| `launcher\config.json`, `config.before-stable.json` | los del launcher y su copia |
