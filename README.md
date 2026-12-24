# CPU-W

**English** · [Español](docs/README.es.md)

See what is inside your computer and how it is doing: processor, memory modules, motherboard, graphics card
and sensors. Made for the **COSMIC** desktop, in one window.

![Summary](docs/screenshots/summary.png)

| Memory | Graphics card | Sensors |
|---|---|---|
| ![Memory](docs/screenshots/memory.png) | ![Graphics card](docs/screenshots/graphics.png) | ![Sensors](docs/screenshots/sensors.png) |

- **Summary**: usage and temperature at a glance, and a list of things worth checking, such as memory that runs
  below its rated speed.
- **CPU**: model, code name, socket, caches, instructions, and the clock and usage of every core.
- **Motherboard**: model, chipset, BIOS and the graphics card connection.
- **Memory**: usage, channels, and what each module supports (JEDEC, XMP and EXPO).
- **Graphics card**: identity, PCI Express link, Resizable BAR, clocks, temperatures and power.
- **Sensors**: value, minimum, maximum and average of everything the system can measure.

It does not need administrator permission. What Linux keeps for the administrator (CPU power and voltage, memory
timings in use) is shown as such, never as a false zero. The app does not connect to the internet, and the report
has no serial numbers.

> First version, tested on one computer: Pop!_OS 24.04 with COSMIC 1.12, a Ryzen 5 5600G and an RTX 3090. AMD and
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
