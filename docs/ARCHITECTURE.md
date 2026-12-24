# Cómo está hecho CPU-W

Este documento es el mapa: qué hay en cada carpeta, cómo viaja un dato hasta la pantalla y qué archivo hay
que tocar para agregar algo. Los detalles de cada tema están en el comentario que abre cada archivo.

## La idea

- Cada **crate de hardware** sabe de una sola cosa. Se pueden leer, probar y cambiar por separado. Solo tres
  usan a otro: `board` y `gpu` usan `pci`, y `memory` usa `spd`.
- Solo **`app`** los conoce a todos. Es también la única que sabe de COSMIC, de idiomas y de cómo se
  escribe un número.
- Un dato que no se puede leer es **`None`**. Nunca un cero, ni un error que corte lo demás.

## El mapa

```text
sysfs ◄─┬─ cpu ◄──────────────┐
        ├─ hwmon ◄────────────┤
        ├─ memory ◄───────────┤
        │    └─► spd          ├─ app ─► libcosmic
        └─ pci ◄─┬─ board ◄───┤
                 └─ gpu ◄─────┤
sensors ◄─────────────────────┘
```

La flecha apunta a lo que se usa. `sysfs` son funciones para leer archivos chicos: lo usan todos, también `board`,
`gpu` y `app`, menos `spd` y `sensors`.

| Crate | De qué se ocupa | De dónde lo lee |
|---|---|---|
| `sysfs` | Leer un archivo chico y convertirlo a texto o número | — |
| `pci` | Qué dispositivos PCI hay, su conexión y su nombre | `/sys/bus/pci`, `pci.ids` |
| `cpu` | El procesador: qué es, sus frecuencias y su uso | `/proc/cpuinfo`, `/proc/stat`, `/sys/devices/system/cpu` |
| `spd` | Entender los bytes del chip de un módulo de RAM | nada: recibe bytes |
| `memory` | Las ranuras, los módulos, los canales y el uso | base de datos de udev, `/sys/bus/i2c`, `/proc/meminfo` |
| `board` | La placa madre, el chipset y la BIOS | `/sys/class/dmi/id`, y `pci` |
| `gpu` | Las placas de video | `pci`, y NVML si es NVIDIA |
| `hwmon` | Los sensores que publica el kernel, y qué drivers faltan | `/sys/class/hwmon`; para saber qué falta, también `/sys/bus/acpi`, `/sys/block` y los módulos del kernel |
| `sensors` | Recordar el mínimo, el máximo, el promedio y las últimas 60 lecturas | nada: recibe valores |
| `app` | La ventana y el informe | los demás crates |

## El viaje de un dato

```text
hardware.rs ──► una vez, al abrir: qué piezas hay
sampler.rs  ──► cada segundo, en un hilo aparte: cuánto trabajan y qué temperatura tienen
live.rs     ──► convierte esa medición en una lista de sensores con nombre
machine.rs  ──► junta las tres cosas. Es lo que miran las páginas
pages/*.rs  ──► arma las fichas («nombre · valor») y las dibuja con ui/
report.rs   ──► escribe esas mismas fichas como texto
```

La ventana y el informe usan **las mismas fichas** (`sheet.rs`), así que siempre dicen lo mismo. La excepción es
«Sensores», que es una tabla: cada uno la escribe a su manera, con los mismos valores.

Al abrir, primero se lee el hardware (una fracción de segundo). Con eso ya se dibuja la ventana y empieza a llegar
una medición por segundo. Mientras tanto, en segundo plano, se lee el chip de cada módulo de RAM, que tarda uno o
dos segundos.

## Dónde toco para…

| Quiero… | Archivo |
|---|---|
| Agregar una fila a una página | `crates/app/src/pages/<página>.rs`, en su función `sections` |
| Agregar un sensor | `crates/app/src/live.rs`: una línea. El mínimo, el máximo y el informe salen solos |
| Agregar un aviso a «Para revisar» | la regla en `findings.rs` del crate, el texto en `crates/app/src/advice.rs` |
| Agregar una página | un archivo en `pages/`, y su variante en `Page` y en `Page::ALL` (`pages/mod.rs`): el compilador pide lo demás |
| Agregar una preferencia | `config.rs` (el campo), `panels.rs` (el control) y `app.rs` (el mensaje) |
| Cambiar o traducir un texto | `crates/app/i18n/<idioma>/cpuw.ftl` |
| Agregar un procesador nuevo | `crates/cpu/src/models.rs` y `limits.rs`: son tablas |
| Agregar un chipset | `crates/board/src/chipset.rs`: es una tabla |
| Dar soporte completo a AMD o Intel en video | un archivo al lado de `crates/gpu/src/nvidia.rs` que llene `Details` y `Sample`, y su línea en `read_one` y en `Monitor::sample` |

Una clave de texto que falta en inglés no compila, y un test avisa si falta en español.

## Probar sin tener el equipo

Todas las funciones que leen reciben la carpeta raíz: `/` en la vida real, o una copia de los archivos de otra
máquina. Las copias están en `fixtures/`, y sirven para dos cosas:

- los tests de cada crate leen de ahí, así que dan lo mismo en cualquier computadora;
- `just demo` abre la app con esos datos.

Para sumar otra máquina se copia la misma estructura de carpetas a `fixtures/<nombre>/`. **Antes de guardarla
hay que cambiar los números de serie, los UUID, las direcciones MAC y el nombre del equipo.** Los del chip de
la RAM también: están adentro de los archivos `eeprom`.

Lo que no sale de un archivo (NVML y lo que se le pregunta al procesador) solo se usa cuando la raíz es `/`.

## Decisiones, y por qué

- **Sin permisos de administrador.** Una ventana no debería correr como root. Por eso faltan tres datos: el
  consumo de la CPU, su voltaje y los tiempos de memoria en uso. La app dice que falta el permiso en vez de
  esconderlos.
- **La app no carga drivers.** En «Sensores» muestra el comando y lo copia; lo corre quien usa el equipo.
- **No hay un crate de «tipos compartidos».** Cada crate define los suyos. Uno común obligaría a todos a
  cambiar juntos.
- **El chip de la RAM se lee dos veces.** En la placa donde se probó fallan muchas lecturas, y alguna sale
  «bien» con un byte cambiado. Ver `crates/memory/src/eeprom.rs`.
- **Los números de serie no se muestran.** Se usan en memoria para saber qué chip es de qué ranura, y se
  borran.
- **`nvapi.rs` es el único archivo con `unsafe`.** Da el punto más caliente, la temperatura de la memoria y el
  voltaje, con llamadas que NVIDIA no documenta. Solo lee, se apaga desde las preferencias, y si se borra
  solo faltan esas tres filas.
- **Las placas de video secundarias se miden solo mientras se ven.** Así una notebook puede dormir la suya.
- **libcosmic está fijado a un commit**, el mismo de cosmic-settings 1.12. Al subirlo hay que revisar
  `context_drawer` en `app.rs`: en las versiones nuevas cambió.

## Reglas del código

- Comentarios en español, identificadores en inglés, y nombres de tests que se leen como una frase.
- Un archivo, un tema. Si pasa de unas 200 líneas, probablemente son dos.
- Nada de `unwrap` fuera de los tests.
- `just lint` y `just test` tienen que pasar sin advertencias.
