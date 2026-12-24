# CPU-W

[English](../README.md) · **Español**

Mira qué hay dentro de tu equipo y cómo está trabajando: procesador, módulos de memoria, placa madre, placa de
video y sensores. Hecha para el escritorio **COSMIC**, en una sola ventana.

![Resumen](screenshots/summary.png)

- **Resumen**: uso y temperatura de un vistazo, y una lista de cosas para revisar, como una memoria que funciona
  por debajo de su velocidad.
- **CPU**: modelo, nombre en clave, zócalo, cachés, instrucciones, y la frecuencia y el uso de cada núcleo.
- **Placa madre**: modelo, chipset, BIOS y la conexión de la placa de video.
- **Memoria**: uso, canales, y lo que admite cada módulo (JEDEC, XMP y EXPO).
- **Placa de video**: qué es, conexión PCI Express, Resizable BAR, frecuencias, temperaturas y consumo.
- **Sensores**: valor, mínimo, máximo y promedio de todo lo que el sistema puede medir.

No necesita permiso de administrador. Lo que Linux reserva para el administrador (consumo y voltaje de la CPU,
tiempos de memoria en uso) se muestra como tal, nunca como un cero falso. La app no se conecta a internet, y el
informe no lleva números de serie.

> Primera versión, probada en un solo equipo: Pop!_OS 24.04 con COSMIC 1.12, un Ryzen 5 5600G y una RTX 3090. Las
> placas de video AMD e Intel muestran por ahora datos básicos.

## Instalar

Hace falta Pop!_OS 24.04 con COSMIC, [Rust](https://rustup.rs) y estos paquetes:

```bash
sudo apt install just build-essential pkg-config libxkbcommon-dev
```

Arma el paquete:

```bash
just deb
```

E instálalo:

```bash
sudo apt install --reinstall ./target/debian/cpu-w_*.deb
```

CPU-W queda en el lanzador. Para quitarlo: `sudo apt remove cpu-w`.

Sin `sudo`, `just install` lo pone en `~/.local` y `just uninstall` lo quita. Usa una forma o la otra: con las dos,
el lanzador abre la copia de `~/.local`. Si después de `just install` la terminal no encuentra `cpu-w`, cierra la
sesión y vuelve a entrar: el sistema solo agrega `~/.local/bin` cuando la sesión empieza.

El idioma es el del sistema. Se cambia en Archivo → Preferencias.

## En la terminal

| Comando | Qué hace |
|---|---|
| `cpu-w` | abre la ventana |
| `cpu-w --page sensors` | la abre en una página: `summary`, `cpu`, `board`, `memory`, `graphics` o `sensors` |
| `cpu-w --report` | escribe todo como texto |

## Para trabajar en el código

| Comando | Qué hace |
|---|---|
| `just run` | abre la app sin instalarla |
| `just demo` | la abre con los datos de la máquina de ejemplo |
| `just test` | corre los tests |
| `just lint` | revisa el formato, clippy y los archivos del paquete |

Por dónde empezar a leer: [cómo está hecho](ARCHITECTURE.md). Qué sigue:
[qué tiene CPU-W y qué le falta](FUNCIONES.md).

## Licencia

[GPL-3.0-only](../LICENSE).
