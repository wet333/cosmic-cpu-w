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
| `cpu` | El procesador: qué es, sus frecuencias y su uso | `/proc/cpuinfo`, `/proc/stat`, `/sys/devices/system/cpu`, `/sys/class/powercap` |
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
parts.rs    ──► la lista de partes del equipo, cada una con su temperatura o con el motivo por el que falta,
                y si están bien (parts/verdict.rs)
pages/*.rs  ──► arma las fichas («nombre · valor») y las dibuja con ui/
report.rs   ──► escribe esas mismas fichas como texto
```

La ventana y el informe usan **las mismas fichas** (`sheet.rs`), así que dicen lo mismo. Hay dos excepciones, en las
que cada uno muestra los mismos valores a su manera: «Sensores», que es una tabla, y el uso y las velocidades de
«Memoria», que en la ventana son barras (`pages/memory/view.rs`).

Al abrir, primero se lee el hardware (una fracción de segundo). Con eso empieza a medir, una vez por segundo, y las
páginas se dibujan con la primera medición. Mientras tanto, en segundo plano, se lee el chip de cada módulo de RAM, que tarda uno o
dos segundos.

## Una página por dentro

Cada página es un archivo y una carpeta con el mismo nombre:

- `pages/cpu.rs` dice **qué** se cuenta: su función `sections` arma las fichas. No sabe de ventanas, y por eso se
  puede probar y sirve también para el informe.
- `pages/cpu/view.rs` dice **cómo** se ve: elige las piezas de `ui/` y las acomoda según el ancho.

«Sensores» es la excepción: es una tabla sin fichas, y entra en un solo archivo.

Las piezas de `ui/` no saben nada del hardware: reciben textos, números y temperaturas. El color de cada temperatura
lo da `heat.rs`, y por eso en toda la app un color quiere decir los mismos grados.

## El estilo: un plano

Cada página es la hoja de un plano de ingeniería, con los colores del tema: el papel es el fondo de la ventana y la
tinta es el color del texto (`ui/paint.rs`). Las reglas son pocas:

- **Una hoja, no tarjetas.** `ui::sheet` pone el marco y el rótulo, y divide la página en campos con líneas finas
  (`ui/fields.rs`). No hay huecos, sombras ni esquinas redondas.
- **Más ancho, más columnas.** Una columna mide 1200 píxeles como mucho. Si en la ventana entran más, la hoja se
  divide: a la izquierda lo que se mide y a la derecha los datos. Cada página solo dice qué va en cada grupo
  (`Context::sheet`); cuántas columnas hay y cómo se reparten lo decide `pages/layout.rs`.
- **La tinta dibuja y el color rellena.** Lo único que lleva color es una temperatura.
- **Línea entera: se mide. Línea cortada: no se mide.** Vale para las partes de un dibujo y para los globos.
- **Un globo es una parte.** Su número es su lugar en la lista de al lado, y es el mismo en el dibujo, en la lista y en
  la escala (`ui/balloon.rs`). En la escala se repite si la parte tiene varias temperaturas.
- **Un límite es una pared rayada**, y una flecha dice cuánto falta para llegar (`ui/ruler.rs`, `ui/chart.rs`).

Las líneas se dibujan con tinta transparente (`Paint::trace`) y no con un gris: en una ventana de vidrio el fondo no es
el papel, y un gris podría perderse. Las de un píxel se llevan a píxeles enteros (`paint::frame` y `paint::crisp`): si
no, se reparten entre dos y se ven borrosas.

## Los dibujos

El mapa de temperaturas, el chip, la placa madre, los módulos y la placa de video son archivos SVG de
`crates/app/res/drawings`. Se pueden abrir y cambiar con cualquier editor, con una sola regla: tienen tres colores,
y la app los reemplaza al mostrarlos (`ui/drawing/tint.rs`).

| En el archivo | En la app |
|---|---|
| negro `#000000` | el fondo del tema |
| blanco `#ffffff` | el color del texto del tema |
| rojo `#ff0000` | el color de la temperatura, o gris si la parte no se mide |

Las mezclas de esos tres también valen: un gris queda entre el fondo y el texto. Un test avisa si un archivo usa otro
color. Con esto un dibujo sirve para el tema claro, el oscuro y cualquier otro.

El contorno de lo que se puede medir lleva `stroke-dasharray="5 3"`, escrito así. La app lo saca cuando la parte tiene
una temperatura, y la línea queda entera. Las demás líneas cortadas, como los ejes, no cambian.

Los textos, los globos y las temperaturas no están en los SVG: los agrega `Drawing` (`ui/drawing.rs`), que también hace
que cada parte reaccione al puntero. Su lugar está en el código de cada dibujo: el del mapa, en `pages/summary/map.rs` y
en las tablas de `map/places.rs`; los otros, en el `view.rs` de su página.

El mapa tiene lugar para una parte de cada tipo. Si hay dos SSD, muestra el más caliente, o el que se señala en la
lista de al lado.

## Dónde toco para…

| Quiero… | Archivo |
|---|---|
| Agregar una fila a una página | `crates/app/src/pages/<página>.rs`, en su función `sections` |
| Cambiar cómo se ve una página | `crates/app/src/pages/<página>/view.rs` |
| Agregar una parte al mapa de temperaturas | `crates/app/src/parts.rs` (qué mide) y `pages/summary/map/places.rs` (dónde va y con qué dibujo) |
| Cambiar un dibujo | `crates/app/res/drawings/` |
| Cambiar el estilo de toda la app: papel, tinta, líneas, márgenes | `crates/app/src/ui/paint.rs` y `ui/fields.rs` |
| Cambiar los colores de las temperaturas, o desde cuándo se avisa | `crates/app/src/heat.rs` |
| Agregar un sensor | `crates/app/src/live.rs`: una línea. El mínimo, el máximo y el informe salen solos |
| Agregar un aviso a «Para revisar» | la regla en `findings.rs` del crate, el texto en `crates/app/src/advice.rs` |
| Cambiar cuánto mide una columna, o desde qué ancho hay más de una | `crates/app/src/pages/layout.rs` |
| Agregar una página | un archivo en `pages/`, su carpeta con `view.rs`, y su variante en `Page` y en `Page::ALL` (`pages/mod.rs`): el compilador pide lo demás. Su pestaña sale sola; hay que revisar los anchos del principio de `tabs.rs` |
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

## Publicar una versión

```bash
tools/version.sh minor        # o patch, major, o el número: 0.3.0
git commit -am "Release 0.3.0"
tools/version.sh --publicar
```

El primer comando cambia el número en todos lados y escribe las notas en `packaging/debian/changelog`, con los
títulos de los commits. Antes del commit conviene leerlas y dejarlas como se quieren mostrar. El último corre las
revisiones, pregunta y manda el tag; con eso `.github/workflows/release.yml` arma el `.deb`, prueba que se instale en
un sistema limpio y lo sube a Releases.

Si la versión actual todavía no se publicó, alcanza con el último comando.

Para probar ese armado sin publicar nada: en GitHub, Actions > Release > Run workflow. Si falla el de un tag por algo
pasajero, se repite desde esa misma página. Si hay que corregir algo, se hace el commit, se borra el tag con
`git push origin --delete v0.3.0` y se publica de nuevo.

## Decisiones, y por qué

- **Sin permisos de administrador.** Una ventana no debería correr como root. Por eso faltan tres datos: el
  consumo de la CPU, su voltaje y los tiempos de memoria en uso. La app dice que falta el permiso en vez de
  esconderlos.
- **El color quiere decir temperatura.** El uso, los GB, los W y los MHz van con la tinta. El color de acento del tema
  queda para los botones de la ventana: en un texto sobre vidrio puede no leerse, y por eso las pestañas y el menú
  también van con tinta.
- **Sobre vidrio, primero se tiene que leer.** Si el tema hace transparentes las ventanas, `glass.rs` le agrega a esta
  una capa de su propio color. Es la menos opaca con la que el texto se lee (contraste de 4,5 a 1, el que piden las
  pautas WCAG) sobre el peor fondo de pantalla posible. Se calcula con los colores del tema: no hay un número elegido a
  ojo. No descuenta lo que ya tapa el tema, así que con uno poco transparente el vidrio casi no se nota.
- **La app opina solo si hay un límite publicado.** «Cerca de su límite» sale cuando faltan 5 °C o menos para el que
  da el fabricante. Si no hay ninguno, muestra la temperatura y no dice si está bien o mal. De los que publica el
  kernel vale solo el crítico (`temp*_crit`): los demás los puede haber puesto cualquiera, hasta el propio driver.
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
