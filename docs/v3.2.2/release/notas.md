## v3.2.2 · Un arreglo para el cierre de Suspect Native al arrancar en Radeon

Un solo arreglo, para Suspect Native. El launcher pasa con él a la 3.2.2. Suspect Classic no cambia: sigue en la 3.2.1.

### Qué cambia

- **Radeon, en Windows** — Suspect Native 3.2.1 podía cerrarse al arrancar, con el aviso de AMD de que el controlador no responde. Se ha deshecho el cambio que creemos que lo causa: en esa parte, las Radeon vuelven a ir como en la 3.2.0.

En las NVIDIA y las Intel, Suspect Native va como en la 3.2.1. Si ahí te funciona, no hay prisa por actualizar.

### Cómo actualizar

1. Actualiza primero el launcher. Él mismo te ofrece la actualización, como antes.
2. En **Biblioteca → Versiones**, actualiza Suspect Native a la 3.2.2. Suspect Classic no hay que descargarlo otra vez.
3. Si vienes de la 3.2.1, los shaders no se crean otra vez. Si vienes de la 3.2.0 o de una anterior, mira cómo actualizar en las notas de la [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1).

### Probado

En un PC con Windows 11, un Ryzen 5 5600X y una RTX 3070 de 8 GB: nuestras pruebas automáticas, instalarla desde cero, actualizar desde la 3.2.1 y volver a ella. No hemos repetido las pruebas en el juego: el código que cambia es solo para las Radeon.

### Sin confirmar

- Que Suspect Native vuelve a arrancar en las Radeon donde la 3.2.1 se cerraba. Aquí no tenemos ninguna. Si tienes una, cuéntanos cómo va, y mándanos un informe de sesión si se sigue cerrando.
- Lo que ya estaba sin confirmar en la [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1).

No prometemos ninguna mejora de rendimiento.

### Fallos conocidos

Los de la [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1), menos el que arregla esta versión.

### Créditos

Suspect Native 3.2.2 sigue siendo una versión modificada de [Darner](https://git.gtahub.st/TrustNo1/Darner) Native v2026.12.28.01 (GPL-3.0-or-later), de TrustNo1 y sus colaboradores. Ver cómo lo hacen otros proyectos en Radeon nos ayudó a encontrar la causa: Victory Bogdy, de ByBogdy, Hustler-AMD y Xiaohu Launcher, de larpxiaohu. La lista completa es el `NOTICE.md` que viene con Suspect Native.

### Archivos

| | SHA-256 |
| --- | --- |
| `Suspect-Launcher.exe` | `e112465d9a5d6a06371360249ed0e2a414f1350f5d95db572a50976ea9437af5` |
| `Suspect-Classic-3.2.1.zip` | `4c086e18b1c79493988a29424cbe18f4b1da693ece7e1f534b6a1fe1f88f74d5` |
| `Suspect-Native-3.2.2.exe` | `75f47a304e5ec7cf0302123789b9bef865f8e744dd6d8ba663135f59a4b5f056` |

Los demás están en `SHA256SUMS.txt`. Todo lo demás es como en las notas de la [3.2.1](https://github.com/DKSus17/Suspect/releases/tag/v3.2.1), con sus créditos.
