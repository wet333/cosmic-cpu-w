# CPU-W

**English** · [Español](docs/README.es.md)

See what is inside your computer and how it is doing: processor, memory modules, motherboard, graphics card
and sensors. Made for the **COSMIC** desktop, in one window.

![Summary](docs/screenshots/summary.png)

| CPU | Memory |
|---|---|
| ![CPU](docs/screenshots/cpu.png) | ![Memory](docs/screenshots/memory.png) |
| **Graphics card** | **Sensors** |
| ![Graphics card](docs/screenshots/graphics.png) | ![Sensors](docs/screenshots/sensors.png) |

- **Summary**: a temperature map, which is an exploded view of the computer with each part in the color of its
  temperature; the usage of each part; and a list of things worth checking, such as memory that runs below its rated
  speed.
- **CPU**: a drawing of the chip with the clock and usage of every core, and its model, code name, socket, caches and
  instructions.
- **Motherboard**: what is in each place of the board, and its model, chipset, BIOS and graphics card connection.
- **Memory**: usage, which slots are taken, and what each module supports (JEDEC, XMP and EXPO).
- **Graphics card**: the temperature of each part of the card, clocks, power, PCI Express link and Resizable BAR.
- **Sensors**: value, minimum, maximum and average of everything the system can measure, and how far each temperature
  is from its limit.

It does not need administrator permission. What Linux keeps for the administrator (CPU power and voltage, memory
timings in use) is shown as such, never as a false zero. The app does not connect to the internet, and the report
has no serial numbers.

> Early version, tested on one computer: Pop!_OS 24.04 with COSMIC 1.12, a Ryzen 5 5600G and an RTX 3090. AMD and
> Intel graphics cards show basic data for now.

## Install

You need Pop!_OS 24.04 with COSMIC, [Rust](https://rustup.rs), and these packages:

```bash
sudo apt install just build-essential pkg-config libxkbcommon-dev
```

Build the package:

```bash
just deb
```

And install it:

```bash
sudo apt install --reinstall ./target/debian/cpu-w_*.deb
```

CPU-W is then in the launcher. To remove it: `sudo apt remove cpu-w`.

Without `sudo`, `just install` puts it in `~/.local`, and `just uninstall` removes it. Use one way or the other:
with both, the launcher opens the copy in `~/.local`. If the terminal does not find `cpu-w` after `just install`, log
out and back in: the system only adds `~/.local/bin` when the session starts.

## With the keyboard

| Keys | What they do |
|---|---|
| Ctrl+1 to Ctrl+6 | open each page |
| Page Down, Page Up, Home, End | move the page |
| Ctrl+C, Ctrl+S | copy or save the report |
| Ctrl+P | pauses or resumes measuring |
| Ctrl+R | resets the minimums and maximums |
| Ctrl+, and F1 | open the preferences and “About” |

Clicking a value copies it.

## In the terminal

| Command | What it does |
|---|---|
| `cpu-w` | opens the window |
| `cpu-w --page sensors` | opens it on a page: `summary`, `cpu`, `board`, `memory`, `graphics` or `sensors` |
| `cpu-w --report` | prints everything as text |

## Working on it

| Command | What it does |
|---|---|
| `just run` | opens the app without installing it |
| `just demo` | opens it with the data of the example machine |
| `just test` | runs the tests |
| `just lint` | checks format, clippy and the package files |

These documents are in Spanish: [how it is built](docs/ARCHITECTURE.md), and
[what it has and what is missing](docs/FUNCIONES.md).

## License

[GPL-3.0-only](LICENSE).
