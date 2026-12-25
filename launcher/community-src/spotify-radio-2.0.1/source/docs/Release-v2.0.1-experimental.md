# Spotify Radio v2.0.1 experimental

## Comparación de código

La comparación usó el tag publicado v2.0.0 (`b0f8053158fdc3ba7aeddc230a6ad1713d0e4c19`), la rama del PR #5 (`1aa4ffecb12957679c8c3b3a5a07ce90784a476f`) y el tag más reciente del fork de SardineCat, `v1.2.0-alpha.18` (`c94d4b6fcbe603bfa12edc2f04ced49cbbb7c095`). El instalador de esta edición se basa en el repositorio oficial e incluye también el mantenimiento local previo del runtime de Node.js y del diario de recuperación.

| Área | Diferencia observada | Cambio de esta compilación |
| --- | --- | --- |
| YTMDesktop | La versión publicada consultaba cada 2 s si no llegaba un evento, descartaba varias sesiones de metadatos y dependía de GSMTC si este seguía dando un título obsoleto. Alpha.18 consulta más rápido al sintonizar y ordena las sesiones por estado y actividad. | Consultas acotadas y reintentos tras eventos, selección de sesión para lectura y reconciliación del título de ventana si GSMTC se queda atrás. Los comandos siguen requiriendo una sesión única. Se conservan LayoutRefresh, NativeQuery y la publicación de metadatos locales. |
| Energía del receptor | Alpha.18 comunica el apagado del vehículo al trabajador multimedia. v2.0.0 comunicaba principalmente las transiciones de dispositivos personales. | Una señal común para vehículo, auriculares y radio portátil. Un breve margen absorbe transferencias y la reanudación requiere una pausa confirmada del mod. La opción existente de inicio automático de YTMDesktop se aplica a la primera sintonización si se activó. |
| Radio portátil | Alpha.18 reconoce el valor aunque haya un prefijo delante de «Volume». v2.0.0 exigía que la etiqueta comenzara con el nombre del ajuste y podía ignorar texto temporal consumido por la interfaz. | Se leen las etiquetas validadas antes y después de la llamada original. Low, Medium y Loud aplican 30 %, 60 % y 100 % de la ganancia portátil existente, con el alcance exterior de 35 m. |
| Instalador | El instalador independiente recuerda la carpeta de LARP. El publicado detectaba runners pero no guardaba la selección entre ejecuciones. | Persiste el último runner y la carpeta del juego en `%LOCALAPPDATA%\SpotifyRadio\installer-paths.json`. Valida las rutas al volver a abrir el instalador y conserva la selección explícita de cargador. |
| Desinstalación | Alpha.18 retira sus ejecutables y restaura su arte gestionado. El desinstalador oficial ya reconoce instalaciones compartidas y verificaba los hashes, aunque una migración podía dejar logs en la ruta anterior. | Se retiran los logs propios del cargador anterior mediante la misma transacción. La desinstalación mantiene preferencias personalizadas, respaldos de INI y recursos que otro runner usa. La restauración depende de los hashes y de la titularidad verificable. |
| Logo y nombre de estación | Alpha.18 instala la textura WKTT mediante un parche de archivo. El nombre de la rueda participa en la identificación de la estación y el parche histórico de `data.rpf` corresponde a una tabla de español concreta. | El selector existente muestra el nombre de la fuente con cualquier etiqueta original verificada de WKTT. El instalador aplica el logo de la fuente con el runner cerrado y verifica el respaldo antes de generar la textura. Los runners que comparten un juego conservan un logo común y muestran el nombre que corresponde a su propia fuente. |

La referencia es [SardineCat v1.2.0-alpha.18](https://github.com/SardineCat/LARP-SpotifyRadio/tree/v1.2.0-alpha.18/ytmdesktop). Su README declara GPL-3.0-or-later. Se adaptó el comportamiento a los componentes del proyecto y se mantienen los créditos y avisos. SardineCat es el autor del [diseño original de YT Music Radio](https://github.com/SardineCat/LARP-SpotifyRadio/blob/c94d4b6fcbe603bfa12edc2f04ced49cbbb7c095/ytmdesktop/installer/art/station.svg). Esta compilación usa la adaptación cuadrada que proporcionó Alex Guale Muñoz y conserva los otros dos logos. El instalador independiente y los binarios del fork quedan fuera del paquete.

## Nombre de estación y cobertura de idiomas

La fuente se lee de `[Source] Mode` en el INI junto al adaptador al iniciar el runner. El actualizador de texto ya existente usa «Spotify Radio», «YT Music Radio» o «Local Music Radio» con el mismo nombre en todos los idiomas. La estación del registro conserva la clave WKTT `0x8aa15692`. El callback de texto recibe un widget y una propiedad. La verificación del ejecutable no identificó un campo de instancia que vincule ese widget de forma segura con la clave de la emisora que la rueda está resaltando. Por eso el cambio de nombre exige una etiqueta de WKTT comprobada y un widget de nombre válido en la pantalla de radio. No se usa la estación del vehículo como sustituto de la estación resaltada.

Se comprobó el respaldo original de `data.rpf` con SHA-256 `e5af629ef458bb7be55cae3dc890c69613c8028060ac765d54a4ccd73991640c`. La inspección de solo lectura encontró las dos entradas de WKTT en cada una de estas 13 tablas de la revisión admitida. Los desplazamientos indican el comienzo de cada bloque comprimido y las posiciones de las dos cadenas dentro del bloque descomprimido.

| Tabla de texto | Etiqueta original | Bloque | Posiciones |
| --- | --- | --- | --- |
| Inglés | WKTT | `0x19be010` | 1473871, 1538935 |
| Portugués de Brasil | WKTT | `0x2458010` | 1510612, 1582255 |
| Chino simplificado | 洞若观火 | `0x2f2c010` | 1468920, 1532774 |
| Chino tradicional | 真相大揭秘 | `0x3a0e010` | 1474631, 1539242 |
| Francés | WKTT | `0x44b3010` | 1542678, 1619943 |
| Alemán | WKTT | `0x4f8f010` | 1531830, 1607148 |
| Italiano | WKTT | `0x5a1a010` | 1523046, 1596274 |
| Japonés | `~fo\|FontName=$font7~WKTT~fo~` | `0x644b010` | 1607682, 1696546 |
| Coreano | WKTT | `0x6f5a010` | 1565647, 1647021 |
| Español latinoamericano | WKTT (Sabemos la verdad) | `0x7a24010` | 1521970, 1595087 |
| Polaco | WKTT | `0x84eb010` | 1516828, 1589504 |
| Ruso | WKTT | `0x9041010` | 1771174, 1889970 |
| Español de España | NSLV | `0x9b7e010` | 1527391, 1601512 |

El comprobador ejercitó las 13 entradas por cada fuente mediante INI UTF-16LE y reproducción simulada. Verificó que el nombre escrito siga identificando la estación al actualizar la pareja título y artista, que una etiqueta ajena bloquee la escritura y que el actualizador de nombre siga activo al seleccionar `NativeQuery` en la simulación. ViceHook y VISE compilan este mismo código. Las firmas de los hooks existentes pasaron la comprobación estática del ejecutable admitido. Para esta compilación queda pendiente confirmar su aspecto en una partida real con cada cargador.

## Corrección del logo con un registro recuperado

La instalación examinada usa VISE y guarda `[Source] Mode=ytmdesktop`. El manifiesto del runner registraba `artworkMode=app`. El archivo compartido registraba a VODKA como único propietario conocido, con `version: 2` para indicar que la lista se había reconstruido y podría estar incompleta.

La textura WKTT de 32 768 bytes extraída en lectura del archivo instalado dio SHA-256 `5f2fc50f7ba7f875739b9929892a47af68638ba9110c383945c5f01e74b6483e`. Coincide con el logo de Spotify Radio empaquetado. El logo actual de YT Music Radio dio `ad5bc1b85d384829482df62116c6b4525543c52bae3a319376a48f7f0e4a6e0c`. Ambos respaldos coincidieron con sus SHA-256 originales. La decisión se tomaba antes de invocar el codificador de la textura y explica por qué el nombre y los metadatos funcionaban con la imagen anterior en disco.

El [instalador del fork de SardineCat](https://github.com/SardineCat/LARP-SpotifyRadio/blob/c94d4b6fcbe603bfa12edc2f04ced49cbbb7c095/ytmdesktop/installer/Engine.cs#L176) exige el archivo original verificado, prepara una copia temporal y registra el archivo resultante y su respaldo. Community Edition mantiene su transacción y su registro de propietarios. En esta revisión, el instalador permite actualizar el logo en un registro recuperado solo cuando el runner elegido es el único registrado y el usuario confirma el uso exclusivo de esa carpeta. Comprueba los dos respaldos y los recursos instalados antes de escribir. La versión del registro sigue indicando titularidad incompleta y mantiene el bloqueo de restauración automática. Con más de un propietario registrado, el logo compartido se conserva.

Para actualizar esta instalación, cierra VODKA, abre este instalador, conserva **VISE** y pulsa **Actualizar**. Con `ytmdesktop` ya guardado, confirma el cambio de logo solo si VODKA es el único runner que usa esa carpeta. Espera el mensaje de actualización del logo y abre el juego. El paquete conserva byte por byte los adaptadores, el auxiliar de metadatos, el auxiliar espacial y la herramienta de comprobación de audio de la versión experimental anterior.

## Corrección de auriculares y controles de pista

En la sesión de VODKA con VISE, el cargador registró que los auriculares salían de Spotify Radio al cambiar de estación. El auxiliar de escritorio registró pausas clasificadas como apagado de receptor. El código anterior podía publicar la misma orden tanto al perder la sintonía personal como al apagar el equipo. La rueda, por su parte, autorizaba los saltos mientras hubiera un layout reciente, aunque el juego ya hubiera cerrado el selector. El compositor puede seguir recorriendo el registro de widgets de un selector cerrado.

La política de transporte recibe ahora estados comunes de sintonía y apagado. Un cambio de estación silencia la salida espacial del receptor personal sin enviar Pausa a Windows ni al reproductor local. El apagado confirmado mantiene la pausa y admite reanudarla al volver a un receptor activo, con las comprobaciones de titularidad de pausa existentes. Una transferencia a un receptor activo conserva la reproducción. Se conserva el silencio de la salida espacial durante una lectura transitoria de sintonía. Si falta la consulta de encendido, una sintonía perdida por sí sola no autoriza Pausa. Los apagados explícitos ya disponibles siguen siendo válidos.

Los saltos directos se aceptan en el hilo del juego. El ejecutable admitido usa la consulta de estado de la aplicación de radio `0x2c790e9c`. Se comprobaron la firma de ese acceso y la consulta de encendido del receptor local sobre el ejecutable validado. El mod exige además nuestra estación sintonizada, su etiqueta resaltada y el foco del juego. Esos requisitos son comunes a todos los receptores. Ante una consulta de rueda ausente, los saltos directos quedan desactivados y se conservan pausa y volumen en sus contextos existentes. Los comandos se entregan por el puente de transporte existente para Spotify y YTMDesktop, o por el puente del reproductor para música local. El muestreo rápido se aplica solo a esos saltos con la rueda abierta. El ciclo de publicación espacial conserva su intervalo normal.

### Validación de esta corrección

- Las pruebas simuladas cubren cambio de estación, cancelación de un apagado dudoso, apagado confirmado, vuelta a nuestra estación, transferencia activa y selección de una portátil después de los auriculares. Las pruebas de entrada cubren cierre, cambio a otra estación, pérdida de foco y pulsaciones sostenidas al reabrir.
- Se compiló el núcleo compartido en ViceHook y VISE. Las pruebas de metadatos, transporte, WASAPI y XAudio2 se ejecutaron fuera del juego. La prueba local comprueba que volver a la estación conserva una pausa manual.
- En la próxima partida, cambia entre nuestra estación y una de juego desde los auriculares, primero con la música sonando y luego en pausa manual. Comprueba que solo un apagado real pausa la fuente y que la reproducción no se superpone al cambiar de estación. Prueba X/B y J/L con la rueda abierta, cerrada, sobre otra emisora y tras recuperar el foco. Repite con Spotify, YT Music y música local, primero en VISE y luego en ViceHook. Incluye una comprobación de entrada y salida del coche y de una radio de casa.

## Sesión breve en VODKA

1. Cierra VODKA. Usa el instalador en un runner y una carpeta del juego aislados que ya tengas preparados, o selecciona `Actualizar` en una instalación de prueba. Comprueba la ruta y el cargador elegido antes de instalar. Si el instalador ofrece recuperar una transacción, completa esa operación antes de probar.
2. Selecciona YTMDesktop y confirma su salida de audio según la guía del instalador. Con la rueda abierta, comprueba el nombre y el logo «YT Music Radio». Luego salta una canción con X/B o J/L. Deja que otra termine con la rueda aún abierta. Comprueba que el título y el artista cambian en ambos casos sin cerrar la rueda.
3. Apaga y enciende la radio del vehículo, los auriculares y la portátil con la app reproduciendo. Repite después de pausar la app manualmente. Cambia entre receptores activos y verifica que la canción sigue su curso. En la portátil verifica Low, Medium y Loud con Triángulo/Y en el mismo punto y sin saltar de pista.
4. Con el runner cerrado entre cambios, selecciona Spotify y música local. Comprueba los nombres y logos al abrir la rueda. Desplázate a una estación vecina y comprueba que conserva su texto. Cambia de ViceHook a VISE o de VISE a ViceHook con `Cambiar cargador` y repite el caso breve. Para cubrir caminos distintos, prueba japonés o chino además de español e inglés si están disponibles en tu runner.
5. Si falla un caso, registra fuente, loader, receptor y hora aproximada, y conserva `SpotifyRadioDesktop.log`, `SpotifySpatialAudio.log` y el log del cargador de esa sesión. Los logs pueden contener nombres de canciones y artistas. Para restaurar, cierra el runner y usa `Desinstalar`. Si hay otros propietarios, el instalador conserva los recursos compartidos. Conserva los respaldos si hay un aviso de integridad o titularidad.


## Resultados automatizados

- Compilación x64 y pruebas del adaptador ViceHook, del host simulado VISE y del puente de metadatos completadas. Las pruebas de layout simularon reconstrucción de widgets, aislamiento de estaciones y el orden Text/RawText.
- El reproductor de pruebas de Windows entregó PCM mediante captura WASAPI por eventos. La prueba de archivos WAV usó XAudio2, con pausa y reanudación, archivos dañados, subcarpetas y transiciones espaciales. El ensayo de ganancia dio una diferencia de 0,00 dB entre perfiles de cargador para las tres fuentes. Estas pruebas no abrieron Spotify ni YTMDesktop.
- El instalador bilingüe completó su autoprueba. Los fixtures de instalación verificaron ambos cargadores, actualizaciones, migración ida y vuelta, persistencia y validación de rutas, restauración tras interrupción, recursos compartidos, conservación del INI Unicode y rechazo de modificaciones externas y rutas no autorizadas. La prueba de junction utilizó un junction de Windows y la prueba del enlace simbólico a archivo requirió simulación en este equipo.
- El codificador procesó las tres texturas reales dentro de un archivo RDS5 sintético. La prueba comprueba que las tres variantes son distintas, que solo cambia la zona de la textura, que se conserva el respaldo exacto y que se recupera un cambio interrumpido. También verifica los rechazos ante modificaciones externas o respaldos alterados. Los recursos reales y el comportamiento dentro de VODKA quedan para la sesión manual.
- El ZIP incluye el instalador autocontenido, su SHA-256 y esta guía. El paquete embebido lleva el runtime de Node.js verificado y los dos adaptadores y sus dependencias, sin archivos originales del juego.

