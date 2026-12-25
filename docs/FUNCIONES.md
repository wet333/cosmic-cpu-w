# Qué tiene CPU-W y qué le falta

La lista de lo que muestra la app y de lo que falta. Sirve para elegir qué sigue.

- ✅ está
- 🔑 necesita permiso de administrador
- 🔜 se puede hacer, todavía no está
- ➖ no se va a hacer, con el motivo

## El equipo

| Parte | Dato | Estado |
|---|---|---|
| CPU | Nombre, especificación, nombre en clave, zócalo, fabricación, TDP | ✅ |
| CPU | Familia, modelo, stepping y sus versiones extendidas | ✅ |
| CPU | Instrucciones | ✅ |
| CPU | Frecuencia, multiplicador, bus | ✅ (el bus, solo en AMD) |
| CPU | Cachés: tamaño, vías, línea | ✅ |
| CPU | Núcleos e hilos, y cada uno por separado | ✅ |
| CPU | Voltaje del núcleo | 🔑 |
| Placa madre | Fabricante, modelo, revisión, chipset, BIOS | ✅ |
| Placa madre | Microcódigo | ✅ (en CPU) |
| Placa madre | Conexión de la placa de video | ✅ |
| Placa madre | Chip de sensores (LPCIO) | ✅ como grupo en Sensores, si su driver está cargado |
| Memoria | Tipo, tamaño, canales, frecuencia | ✅ |
| Memoria | Tiempos en uso, frecuencia del controlador | 🔑 |
| Módulos de memoria | Fabricantes, número de parte, fecha, rangos, ECC | ✅ |
| Módulos de memoria | Tabla de tiempos JEDEC, XMP y EXPO | ✅ DDR4 y DDR5 |
| Módulos de memoria | Número de serie | ➖ es un dato privado |
| Módulos de memoria | DDR3 y anteriores | 🔜 hoy solo lo que informa la BIOS |
| Placa de video | Nombre, chip, fabricante, frecuencias, memoria, bus | ✅ NVIDIA; las demás, datos básicos |
| Placa de video | Tipo de memoria, fabricación | 🔜 |
| Pruebas | Prueba de velocidad y de esfuerzo | 🔜 |
| Pruebas | Comparar los resultados en línea | ➖ la app no se conecta a internet |
| Informe | Guardar o copiar el informe | ✅ |
| Medición | Uso, temperatura y gráficos | ✅ |

## Los sensores

| Dato | Estado |
|---|---|
| Valor, mínimo y máximo de cada sensor | ✅ |
| Promedio, reinicio y tiempo midiendo | ✅ |
| Temperatura, uso y frecuencia de la CPU, por núcleo y por hilo | ✅ |
| Consumo de la CPU | 🔑 |
| Placa de video: temperaturas, consumo, voltaje, ventilador, frecuencias | ✅ NVIDIA |
| Qué limita la frecuencia de la placa de video | ✅ |
| Ventiladores y voltajes de la placa madre | ✅ si está cargado su driver; si no, la app explica cómo |
| Temperatura de discos NVMe | ✅ |
| Temperatura de discos SATA | ✅ si está cargado `drivetemp` |
| Gráfico de la temperatura y el uso | ✅ el último minuto de la CPU, la memoria y la placa de video |
| Gráfico del sensor que uno elija | 🔜 |
| Guardar las mediciones en un archivo CSV | 🔜 |
| Avisar cuando algo se calienta demasiado | 🔜 |
| Esconder o renombrar sensores | 🔜 |
| Salud de los discos (SMART) | 🔑 |
| Batería | 🔜 |

## La placa de video, en detalle

| Dato | Estado |
|---|---|
| Nombre, chip, revisión, fabricante, identificador, BIOS, driver | ✅ |
| Unidades de sombreado, memoria, bus, ancho de banda | ✅ NVIDIA; el ancho de banda, solo en las GeForce con chip GA102 o AD102 |
| Conexión PCI Express: la de la placa, la del equipo y la de ahora | ✅ |
| Resizable BAR | ✅ |
| Punto más caliente, temperatura de la memoria, voltaje | ✅ con llamadas no oficiales |
| ROPs, TMUs, tamaño del chip, fecha de lanzamiento | 🔜 ningún driver los informa: hace falta una tabla propia |
| Vulkan, OpenCL, CUDA | 🔜 |
| Guardar la BIOS de la placa | ➖ riesgoso, y de poco uso |

## Además de los datos

- **El mapa de temperaturas**: el equipo despiezado como en un plano, torre o notebook, con cada parte del color de sus
  grados. La que no se puede medir queda gris, con líneas cortadas, y la lista de al lado dice por qué.
- **Cuánto falta para el límite**: cada temperatura se compara con la máxima que publica su fabricante, y no con un
  número inventado.
- **«Para revisar»**: compara lo que hay con lo que podría haber. Un perfil XMP apagado, un módulo que la BIOS
  no cuenta, canales desparejos, Resizable BAR apagado, la placa de video en una
  ranura angosta.
- **«No disponible, y por qué»**: si falta un dato, dice el motivo.

## Lo que queda afuera a propósito

- Procesos, red y velocidad de disco: ya los muestra el Monitor del sistema de COSMIC.
- Overclock y curvas de ventiladores: hay programas dedicados (LACT, CoolerControl).

## Qué sigue

En el orden en que parecen más útiles:

1. Gráfico de los sensores elegidos, guardar en CSV y avisos por temperatura.
2. AMD e Intel completas en la página de la placa de video.
3. Página de discos.
4. El consumo de la CPU, con un programa auxiliar mínimo y opcional.
5. Un applet para el panel de COSMIC con dos o tres sensores.
