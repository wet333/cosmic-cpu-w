# CPU-W

[English](../README.md) · **Español**

Mira qué hay dentro de tu equipo y cómo está trabajando, en una sola ventana hecha para el escritorio **COSMIC**.

![Resumen: el equipo despiezado, con cada parte del color de su temperatura](screenshots/summary.png)

| CPU | Placa de video |
|---|---|
| ![CPU](screenshots/cpu.png) | ![Placa de video](screenshots/graphics.png) |
| **Memoria** | **Sensores** |
| ![Memoria](screenshots/memory.png) | ![Sensores](screenshots/sensors.png) |

## Qué muestra

- **Resumen**: un mapa de temperaturas del equipo, el uso de cada parte y una lista de cosas para revisar, como una
  memoria que funciona por debajo de su velocidad.
- **CPU**: frecuencia y uso de cada núcleo, modelo, nombre en clave, zócalo, cachés e instrucciones.
- **Placa madre**: modelo, chipset, BIOS y conexión de la placa de video.
- **Memoria**: uso, qué ranuras están ocupadas y lo que admite cada módulo (JEDEC, XMP y EXPO).
- **Placa de video**: temperaturas, frecuencias, consumo, conexión PCI Express y Resizable BAR.
- **Sensores**: valor, mínimo, máximo y promedio de todo lo que el sistema puede medir, y cuánto le falta a cada
  temperatura para llegar a su límite, si el fabricante lo publica.

No necesita permiso de administrador y no se conecta a internet. Lo que Linux reserva para el administrador, como el
consumo de la CPU, se muestra como tal, nunca como un cero falso.

> Versión inicial, probada en un solo equipo: Pop!_OS 24.04 con COSMIC 1.12, un Ryzen 5 5600G y una RTX 3090. Las
> placas de video AMD e Intel muestran por ahora datos básicos.
>
> Cada vez que se abre, lee el chip de cada módulo de memoria. En ese equipo, abrirla decenas de veces seguidas dejó
> trabado el bus de esos chips, y sus datos no se pudieron volver a leer. La memoria siguió funcionando igual. Para
> probar la app muchas veces, usa `just demo`.

## Instalar

Hace falta Pop!_OS 24.04 con COSMIC y [Rust](https://rustup.rs). La primera compilación tarda unos minutos.

```bash
sudo apt install git just build-essential pkg-config libxkbcommon-dev
git clone https://github.com/wet333/cosmic-cpu-w
cd cosmic-cpu-w
just deb
sudo apt install --reinstall ./target/debian/cpu-w_*.deb
```

CPU-W queda en el lanzador. Para quitarlo: `sudo apt remove cpu-w`.

Para instalarlo solo en tu usuario, sin `sudo`, usa `just install` en lugar de los dos últimos comandos
(`just uninstall` lo quita). Usa una forma o la otra: con las dos, el lanzador abre la copia de tu usuario.

## Usar

- **Teclado**: Ctrl+1 a Ctrl+6 abren cada página, Ctrl+P pausa, Ctrl+R reinicia los mínimos y los máximos, y Ctrl+C o
  Ctrl+S copian o guardan un informe, que no lleva números de serie. Tocar un dato lo copia.
- **Terminal**: `cpu-w --report` escribe todo como texto, y `cpu-w --page sensors` abre la ventana en una página.
- **Idioma**: español o inglés, como el sistema. Se cambia en Archivo → Preferencias.

## Para trabajar en el código

`just run` abre la app sin instalarla, `just demo` la abre con los datos de un equipo de ejemplo, y `just test` y
`just lint` revisan el código. Por dónde empezar a leer: [cómo está hecho](ARCHITECTURE.md). Qué sigue:
[qué tiene CPU-W y qué le falta](FUNCIONES.md).

## Licencia

[GPL-3.0-only](../LICENSE).
