# CPU-W

**English** · [Español](docs/README.es.md)

See what is inside your computer and how it is doing, in one window made for the **COSMIC** desktop.

![Summary: an exploded view of the computer, with each part in the color of its temperature](docs/screenshots/summary.png)

| CPU | Graphics card |
|---|---|
| ![CPU](docs/screenshots/cpu.png) | ![Graphics card](docs/screenshots/graphics.png) |
| **Memory** | **Sensors** |
| ![Memory](docs/screenshots/memory.png) | ![Sensors](docs/screenshots/sensors.png) |

## What it shows

- **Summary**: a temperature map of the computer, the usage of each part, and a list of things worth checking, such as
  memory that runs below its rated speed.
- **CPU**: clock and usage of every core, model, code name, socket, caches and instructions.
- **Motherboard**: model, chipset, BIOS and graphics card connection.
- **Memory**: usage, which slots are taken, and what each module supports (JEDEC, XMP and EXPO).
- **Graphics card**: temperatures, clocks, power, PCI Express link and Resizable BAR.
- **Sensors**: value, minimum, maximum and average of everything the system can measure, and how far each temperature is
  from its limit, if the manufacturer publishes one.

It does not need administrator permission and does not connect to the internet. What Linux keeps for the administrator,
such as CPU power, is shown as such, never as a false zero.

> Early version, tested on one computer: Pop!_OS 24.04 with COSMIC 1.12, a Ryzen 5 5600G and an RTX 3090. AMD and Intel
> graphics cards show basic data for now.
>
> Each start reads the chip of every memory module. On that computer, dozens of starts in a row left the bus of those
> chips stuck, and their data could not be read again. The memory itself kept working. To try the app many times, use
> `just demo`.

## Install

You need Pop!_OS 24.04 with COSMIC and [Rust](https://rustup.rs). The first build takes a few minutes.

```bash
sudo apt install git just build-essential pkg-config libxkbcommon-dev
git clone https://github.com/wet333/cosmic-cpu-w
cd cosmic-cpu-w
just deb
sudo apt install --reinstall ./target/debian/cpu-w_*.deb
```

CPU-W is then in the launcher. To remove it: `sudo apt remove cpu-w`.

To install it only for your user, without `sudo`, use `just install` instead of the last two commands (`just uninstall`
removes it). Use one way or the other: with both, the launcher opens the copy of your user.

## Use

- **Keyboard**: Ctrl+1 to Ctrl+6 open each page, Ctrl+P pauses, Ctrl+R resets the minimums and maximums, and Ctrl+C or
  Ctrl+S copy or save a report, which has no serial numbers. Clicking a value copies it.
- **Terminal**: `cpu-w --report` prints everything as text, and `cpu-w --page sensors` opens the window on a page.
- **Language**: English or Spanish, like the system. It can be changed in File → Preferences.

## Development

`just run` opens the app without installing it, `just demo` opens it with the data of an example computer, and
`just test` and `just lint` check the code. Two documents in Spanish: [how it is built](docs/ARCHITECTURE.md) and
[what it has and what is missing](docs/FUNCIONES.md).

## License

[GPL-3.0-only](LICENSE).
