# CPU-W

[English](../README.md) · **Español**

Mira qué hay dentro de tu equipo y cómo está trabajando: procesador, módulos de memoria, placa madre, placa de
video y sensores. Hecha para el escritorio **COSMIC**, en una sola ventana.

![Resumen](screenshots/summary.png)

- **Resumen**: un mapa de temperaturas, que es el equipo despiezado con cada parte del color de sus grados; el uso de
  cada parte; y una lista de cosas para revisar, como una memoria que funciona por debajo de su velocidad.
- **CPU**: un dibujo del chip con la frecuencia y el uso de cada núcleo, y su modelo, nombre en clave, zócalo, cachés
  e instrucciones.
- **Placa madre**: qué hay en cada lugar de la placa, y su modelo, chipset, BIOS y conexión de la placa de video.
- **Memoria**: uso, qué ranuras están ocupadas y lo que admite cada módulo (JEDEC, XMP y EXPO).
- **Placa de video**: la temperatura de cada parte de la placa, frecuencias, consumo, conexión PCI Express y Resizable
  BAR.
- **Sensores**: valor, mínimo, máximo y promedio de todo lo que el sistema puede medir, y cuánto le falta a cada
  temperatura para llegar a su límite.

No necesita permiso de administrador. Lo que Linux reserva para el administrador (consumo y voltaje de la CPU,
tiempos de memoria en uso) se muestra como tal, nunca como un cero falso. La app no se conecta a internet, y el
informe no lleva números de serie.

> Versión inicial, probada en un solo equipo: Pop!_OS 24.04 con COSMIC 1.12, un Ryzen 5 5600G y una RTX 3090. Las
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

## Con el teclado

| Teclas | Qué hacen |
|---|---|
| Ctrl+1 a Ctrl+6 | abren cada página |
| Av Pág, Re Pág, Inicio, Fin | mueven la página |
| Ctrl+C, Ctrl+S | copian o guardan el informe |
| Ctrl+P | pausa la medición, o la reanuda |
| Ctrl+R | reinicia los mínimos y los máximos |
| Ctrl+, y F1 | abren las preferencias y «Acerca de» |

Tocar un dato lo copia.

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
