<p align="center"><img src="docs/icon/icon.png" width="96" alt="SEGA Rally Revo Stutter Fix"></p>

<h1 align="center">SEGA Rally Revo PC — Arreglo de microtirones</h1>

<h2 align="center"><a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/download/v1.4.0/SegaRallyRevo-StutterFix-v1.4.0.exe">⬇ Descargar el parche v1.4.0 (Windows)</a></h2>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b><br><br>
  <a href="https://cafecito.app/matcarfer">☕ Cafecito</a> · <a href="https://link.mercadopago.com.ar/matcarfer">💙 Mercado Pago</a> · <a href="https://ko-fi.com/matcarfer">☕ Ko-fi</a> · <a href="https://www.patreon.com/matcarfer">❤ Patreon</a> · <a href="https://github.com/sponsors/matcarfer">💖 GitHub Sponsors</a><br><br>
<b>Elimina los microtirones constantes de SEGA Rally Revo en PC.</b> El auto y el paisaje vuelven a moverse fluidos a 60 fps.<br>
Un .exe chico, sin instalación y de código abierto (GPL-3.0). Opcional: saltear los videos de inicio y elegir el idioma del juego.
</p>

![Captura en carrera](docs/images/race.jpg)

<p align="center"><a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/download/v1.4.0/SegaRallyRevo-StutterFix-v1.4.0-linux">Versión para Linux</a> · <a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases/latest">Última versión</a> · <a href="https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/releases">Todas las versiones</a>
</p>

---

## Cómo se usa

1. Copiá **`SegaRallyRevo-StutterFix-v1.4.0.exe`** en la carpeta del juego, al lado de `SEGA Rally.exe`.
2. Hacé doble clic y elegí una opción (el menú está en inglés):
   ```
   1) Install the stutter fix + skip the intro videos   (arreglo + saltear los videos; recomendada)
   2) Install the stutter fix, keep the intro videos    (arreglo, con los videos)
   3) Change the game language (default: English)       (cambiar el idioma del juego)
   4) Restore the original files                        (restaurar los archivos originales)
   5) Keyboard controls (original, or arrow keys)       (controles del teclado)
   ```
   Las opciones 1 y 2 modifican `SEGA Rally.exe` y `SEGA Rally_SSE1.exe` y guardan una copia de cada uno
   como `.orig`. También configuran las claves del registro del juego, las mismas del archivo
   `SEGA Rally.reg`: carpeta, región (`Europe`) e idioma (**inglés** por defecto, o el que ya estaba).
   Por eso no hace falta ningún `.reg`. La primera vez que se escribe el registro, Windows pide
   permiso de administrador.
3. Jugá como siempre, con **VSync activado** y **60 Hz** (o 120 Hz) de refresco.

### Controles del teclado (opcional)

El juego no permite cambiar las teclas. La opción 5 (o `--keys arrows` / `--keys default` por línea de
comandos) alterna entre dos configuraciones. Funciona con o sin el arreglo y se puede deshacer.

| Acción | Original | Flechas |
|---|---|---|
| Acelerar / frenar y marcha atrás | A / Z | ↑ / ↓ |
| Doblar a la izquierda / derecha | , / . | ← / → |
| Freno de mano | Espacio | Espacio |
| Subir / bajar marcha (caja manual) | S / X | A / Z |
| Cambiar la cámara | Ctrl izquierdo | C |

Los menús no cambian. Con las flechas, el hash del `.exe` no coincide con ninguno de la tabla de abajo.

**Para deshacer o cambiar la elección:** ejecutá el parche otra vez. La opción 4 restaura los originales.
Si usaste una versión 1.0.x, ejecutá otra vez la opción 1 o 2 para actualizar.

> En Linux (Wine / Proton / Lutris), ejecutá el `.exe` con el mismo prefijo de Wine o usá la versión
> para Linux: `./SegaRallyRevo-StutterFix-v1.4.0-linux "/ruta/al/juego/SEGA Rally.exe"`.
> Hay una configuración de Wine lista en [docs/linux.md](docs/linux.md) (en inglés).

## ¿Qué versión del juego hace falta?

**SEGA Rally Revo PC v4.060**, la última actualización oficial.

> **Importante:** los ejecutables usados para desarrollar y probar el arreglo son **v4.060 no-CD de
> terceros (crackeados), no los originales de venta.** El original todavía no se probó y su hash no está
> en la lista. Si lo tenés, ejecutá el parche (por defecto no modifica un .exe desconocido) e
> [informá el hash](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/issues) que muestra.

El parche revisa cada archivo antes de tocarlo:

- **Archivo conocido** (su SHA-256 está en la lista): aplica el arreglo y comprueba que el resultado sea
  idéntico, bit por bit, a la versión probada.
- **Archivo desconocido:** lo analiza igual. Si es compatible, lo avisa y **no** lo modifica, salvo que
  uses `--experimental`. [Abrí un issue](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/issues)
  con el hash (lo muestra `SegaRallyRevo-StutterFix-v1.4.0.exe --hash`) para probarlo y agregarlo.
- **Cualquier otra cosa:** se niega y no cambia nada.

| Archivo (no-CD v4.060, **no original**) | SHA-256 antes del parche | con la opción 1 (arreglo + sin videos) | con la opción 2 (solo arreglo) |
|---|---|---|---|
| `SEGA Rally.exe` (SSE2) | `ad84ecea6ac5e86e1f1a420f07595866429bba63e7c489b40661a8032ba391d7` | `56c6f379fb21940c8bef881adb7a1b3c58b55d4c63aa641be49c783bcd5351fd` | `5cfcfaf74a8e9c81d1094805d19d86899b450165874f546c3c6c735125cd8225` |
| `SEGA Rally_SSE1.exe` | `22655a54bad6932239ade58325703bd4b5a2020376737748026443fa5aadf76e` | `5cee4bf52286bf6ddf7a1fc0003f31a6d9e28164dff5f609a81c8d1b4ee70eab` | `24849dffcb18fc117536464dbf12dc08ddfe61edbb50f112e6f84ec8d591107a` |

Acá no se distribuye ningún archivo del juego, solo el parche. El proyecto no ofrece, enlaza ni avala
ejecutables crackeados: los hashes solo identifican qué archivos se probaron.

## Qué arregla

El juego actualiza su mundo **62,5 veces por segundo**, pero la pantalla muestra **60 cuadros por
segundo**, y el juego nunca los combina. Unas 7 veces por segundo, un cuadro muestra un paso doble o
ningún movimiento. Eso se ve como un tirón constante, aunque el contador marque 60 fps perfectos.

El parche hace que el juego ejecute **exactamente una actualización por cuadro**. Desde la 1.3, el propio
motor de video pide esa actualización y la espera antes de dibujar, así que funciona igual con el Direct3D 9
del juego, con DXVK y con Wine/Proton.

![Pasos por cuadro, antes y después](docs/images/steps_per_frame.png)

![Tirones según la configuración](docs/images/hitches.png)

### Qué ganás

- **Sin microtirones:** cada cuadro muestra una sola actualización. Medido en Windows con el Direct3D 9
  del juego: 100 % de los cuadros (sin parche, cerca del 88 %; con el parche 1.2, 91 %). Confirmado a ojo en carrera.
- **Sin DXVK ni otras herramientas** en Windows (desde la 1.3). También funciona con DXVK y en Linux con Wine/Proton.
- **Saltos más chicos después de un tirón:** si un cuadro llega tarde, el juego recupera como máximo una
  actualización cada 30 ms en lugar de una cada 16 ms.
- **Sin videos de inicio (opcional):** el juego va directo a la pantalla de título.
- **Idioma (opcional)** y claves del registro ya configuradas (opciones 1 a 3).
- **Seguro y reversible:** los originales quedan como `.orig`, la opción 4 los restaura y el parche
  rechaza cualquier .exe que no reconozca.

### Lo que tenés que saber

- **El juego va un 4 % más lento** (60 actualizaciones por segundo en lugar de 62,5), igual que el viejo
  truco "0.96 speed hack" de la comunidad. La física no cambia: cada actualización sigue siendo de 16 ms
  del juego, así que los tiempos de vuelta deberían seguir siendo comparables.
- **La velocidad del juego sigue a los fps.** Tiene que mantener 60:
  - **Por debajo de 60 fps se enlentece** (45 fps = 75 % de velocidad) en lugar de saltear cuadros. Si tu
    PC llega justo, bajá los gráficos o la resolución.
  - **Por encima de 60 fps se acelera** (120 fps = el doble). Dejá **VSync activado** y **60 Hz** (vienen
    así; en pantalla completa el juego usa el `RefreshRate` de `config.ini`). En ventana, o con
    G-Sync/FreeSync, limitalo a 60 fps en el driver de video.
- **Cada cuadro usa un poco más de CPU**, porque actualizar y dibujar ya no se superponen. Solo importa en una CPU muy vieja.
- **Pantallas de carga:** si un cuadro tarda más de 30 ms, el juego avanza cada 30 ms en lugar de cada 16,
  así que las animaciones de carga pueden ir más lentas. En carrera, un cuadro largo puede mostrar dos actualizaciones juntas.
- **Antivirus:** el parche no está firmado y modifica un .exe, así que alguno puede marcarlo. GitHub Actions
  lo compila desde este código, y cada versión incluye `SHA256SUMS`.

### Sin probar todavía

- **Multijugador (LAN/online):** dos PC a distinta velocidad podrían desincronizarse. Aplicá el parche en todas y mantenelas a 60 fps.
- **Otros ejecutables:** solo los v4.060 de la tabla. Cualquier otro se rechaza, nunca se rompe.
- **Otras configuraciones con la 1.3:** se midió en Windows 11 + NVIDIA (D3D9 nativo) y en Linux/Wine con
  Intel Haswell (DXVK-Sarek, 99,7 %). Windows + DXVK, AMD y G-Sync/FreeSync deberían andar igual, pero no
  se midieron. Se agradecen los [reportes de prueba](CONTRIBUTING.md).

## Preguntas frecuentes

**¿Es seguro?** El parche es de código abierto (GPL-3.0) y lo compila
[GitHub Actions](.github/workflows/release.yml) desde este repo. Solo escribe `SEGA Rally.exe`,
`SEGA Rally_SSE1.exe`, sus copias `.orig` y la clave del registro del juego
(`HKLM\SOFTWARE\Sega\SEGA Rally`).

**¿Cambia algo más?** No. Cambia 13 bytes de código (dos saltos), agrega 257 bytes al final del programa y
agranda un campo de tamaño del encabezado (más 2 bytes si salteás los videos). Gráficos, física y todo lo
demás quedan igual.

**¿Y si reinicio una carrera?** Funciona igual antes y después. El parche actúa en todos los estados del
juego; reiniciar solo suma como mucho 30 ms, que quedan ocultos por la carga.

**El juego original solo andaba fluido después de "Restart race". ¿Sigue haciendo falta?** Un informe viejo
encontró pausas de CPU (10 a 45 ms) solo en la primera carrera. Es otro problema. En las pruebas de la 1.3
en Windows no apareció: después del primer medio segundo, hubo un solo cuadro de 21 ms en 84 segundos. Si lo ves,
abrí un issue (ver [TECHNICAL.md](TECHNICAL.md#open-questions)).

## ¿Querés los detalles?

[**TECHNICAL.md**](TECHNICAL.md) explica toda la investigación. [CONTRIBUTING.md](CONTRIBUTING.md) cuenta cómo
ayudar y [HANDOFF.md](HANDOFF.md) resume el estado del trabajo. Están en inglés.

## Apoyá el proyecto

Es gratis y está hecho en tiempo libre. Si te arregló el juego, un café ayuda a seguir:

<p align="center">
  <a href="https://cafecito.app/matcarfer">☕ Cafecito</a> · <a href="https://link.mercadopago.com.ar/matcarfer">💙 Mercado Pago</a> · <a href="https://ko-fi.com/matcarfer">☕ Ko-fi</a> · <a href="https://www.patreon.com/matcarfer">❤ Patreon</a> · <a href="https://github.com/sponsors/matcarfer">💖 GitHub Sponsors</a>
</p>

También ayudan los reportes de errores y de pruebas: [abrí un issue](https://github.com/matcarfer/sega-rally-revo-pc-stutter-fix/issues).

## Créditos y licencia

Hecho por **Matías Ferrero ([matcarfer](https://github.com/matcarfer))**, con ingeniería inversa asistida por IA.
Licencia [GNU GPL v3.0](LICENSE.en) ([resumen en español](LICENSE)), también para el ícono (dibujo original, hecho
con [`docs/icon/make_icon.py`](docs/icon/make_icon.py)). SEGA Rally es una marca de SEGA. Este proyecto no está
afiliado a SEGA.
