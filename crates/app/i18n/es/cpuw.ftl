# Español neutro, de «tú». Tiene que tener las mismas claves que en/cpuw.ftl (lo revisa un test).

## Palabras que se repiten

unknown = Desconocido
yes = Sí
no = No
name = Nombre
maker = Fabricante
model = Modelo
version = Versión
architecture = Arquitectura
size = Tamaño
usage = Uso
clock = Frecuencia
now = Ahora mismo
temperature = Temperatura
temperatures = Temperaturas
limit = Límite
below-limit = { $difference } por debajo de su límite
at-limit = Llegó a su límite de { $limit }
range = Mín. { $min } · promedio { $average } · máx. { $max }
no-data = Sin datos
measuring-for = Midiendo desde hace
not-to-scale = Sin escala
last-seconds = Últimos { $seconds } segundos
last-minutes = { $minutes ->
    [one] Último minuto
   *[other] Últimos { $minutes } minutos
}
max-temperature = Límite de temperatura
power = Consumo
needs-root = Linux lo reserva para el administrador
amount-of = { $used } de { $total }
with-max = { $now } (límite { $max })
date = { $day }/{ $month }/{ $year }
copy = Copiar
copy-all = Copiar todo esto
copied = Copiado

## Ventana

reading = Leyendo el hardware…
page-summary = Resumen
page-cpu = CPU
page-board = Placa madre
page-memory = Memoria
page-graphics = Placa de video
page-sensors = Sensores

menu-file = Archivo
menu-copy-report = Copiar informe
menu-save-report = Guardar informe…
menu-pause = Pausar
menu-resume = Reanudar
menu-reset = Reiniciar mínimos y máximos
menu-preferences = Preferencias…
menu-about = Acerca de CPU-W

report-saved = Informe guardado
report-not-saved = No se pudo guardar el informe: { $error }
report-not-local = esa carpeta no está en este equipo
report-file-type = Texto

about = Acerca de
about-comments = Mira qué hay dentro de tu equipo y cómo está trabajando
about-repository = Código fuente

preferences = Preferencias
preferences-measuring = Medición
preferences-interval = Actualizar cada
preferences-fahrenheit = Temperaturas en Fahrenheit
preferences-unofficial = Sensores no oficiales de NVIDIA
preferences-unofficial-detail = Punto más caliente, temperatura de la memoria y voltaje. NVIDIA no los documenta: desactívalos si muestran valores raros.
preferences-look = Apariencia
preferences-language = Idioma
preferences-theme = Tema
same-as-system = Como el sistema
theme-dark = Oscuro
theme-light = Claro

## Resumen

verdict-fine = Nada está cerca de su límite
verdict-unknown-limit = No hay un límite publicado para esa temperatura.
verdict-near-limit = { $part } está cerca de su límite
verdict-at-limit = { $part } llegó a su límite
verdict-near-limit-detail = Está a { $temperature }{ $spot ->
    [hotspot] {" "}en su punto más caliente
    [memory] {" "}en su memoria
   *[main] {""}
}, y su fabricante admite hasta { $limit }.
verdict-hottest = Lo más caliente: { $part }, { $temperature }{ $spot ->
    [hotspot] {" "}en su punto más caliente
    [memory] {" "}en su memoria
   *[main] {""}
}
verdict-no-readings = Ninguna de estas partes informa su temperatura

map-title = Despiece
map-note = Sin escala. Línea cortada: no se mide.
map-parts = Partes
map-hint = Señala una parte para ver entre qué temperaturas estuvo.
map-limit = límite { $limit }

part-ssd = SSD
part-disk = Disco
part-disks = Discos
part-wifi = Placa Wi-Fi
part-memory = Memoria RAM
part-board = Placa madre y ventiladores
part-near-limit = Cerca de su límite ({ $limit })
part-hotspot = Más caliente { $temperature }
part-memory-spot = Memoria { $temperature }
part-no-sensor = No informa su temperatura
part-no-driver = Falta cargar su driver: mira cómo
part-asleep = Dormida para ahorrar energía
part-not-now = Se mide al abrir «Sensores»

this-computer = Este equipo
system = Sistema operativo
kernel = Kernel

advice-title = Para revisar
advice-profile-off = La memoria no está usando su perfil { $profile }
advice-profile-off-detail = Funciona a { $current } MT/s, pero está preparada para { $rated } MT/s. El perfil se activa en la BIOS, donde puede llamarse XMP, DOCP o EXPO.
advice-below-profile = La memoria funciona por debajo de su perfil { $profile }
advice-below-profile-detail = Funciona a { $current } MT/s, pero está preparada para { $rated } MT/s. Puede que el procesador o la placa madre no admitan más, o que la BIOS la haya bajado.
advice-unlisted-module = Puede haber un módulo de memoria que no funciona
advice-unlisted-module-detail = Un módulo de { $size } responde en la dirección { $address }, pero la BIOS no lo cuenta. Puede estar mal puesto o defectuoso: apaga el equipo y revísalo.
advice-channels = La memoria no usa todos sus canales por igual
advice-channels-detail = { $channels }. Con módulos iguales en las ranuras que recomienda el manual de la placa madre sería más rápida.
advice-rebar = Resizable BAR está apagado
advice-rebar-detail = El procesador ve la memoria de la placa de video de a { $current }. Con Resizable BAR la ve toda, y algunos juegos funcionan más rápido. Se activa en la BIOS, si la placa madre y el procesador lo admiten.
advice-link = La placa de video tiene una conexión angosta
advice-link-detail = La placa admite { $card } y el equipo le da { $system }. En una PC de escritorio puede estar en una ranura secundaria: el manual de la placa madre dice cuál es la más rápida.

## CPU

cpu-processor = Procesador
cpu-specification = Especificación
cpu-codename = Nombre en clave
cpu-process = Fabricación
cpu-socket = Zócalo
cpu-cores = Núcleos
cpu-count = { $cores ->
    [one] 1 núcleo
   *[other] { $cores } núcleos
}, { $threads ->
    [one] 1 hilo
   *[other] { $threads } hilos
}
cpu-chip = Chip
cpu-tiles-note = Cada cuadro es un núcleo, con su frecuencia en MHz si entra, y cada barra, el uso de uno de sus hilos.
cpu-chip-note = El color es la temperatura del chip entero.
cpu-threads = Hilos
cpu-tdp = TDP
cpu-clock = Frecuencia (núcleo más rápido)
cpu-multiplier = Multiplicador
cpu-bus = Frecuencia del bus
cpu-clock-range = Rango de frecuencias
cpu-voltage = Voltaje del núcleo
cpu-clock-policy = Política de frecuencia
cpu-clock-driver = Driver de frecuencia
cpu-clock-note = La frecuencia es un promedio entre dos mediciones, según lo que cuenta el propio procesador.
cpu-caches = Cachés
cpu-cache-data = L{ $level } de datos
cpu-cache-instructions = L{ $level } de instrucciones
cpu-cache-text = { $size }, { $ways } vías, líneas de { $line } bytes
cpu-signature = Identificación
cpu-family = Familia
cpu-model = Modelo
cpu-stepping = Stepping
cpu-extended-family = Familia extendida
cpu-extended-model = Modelo extendido
cpu-microcode = Microcódigo
cpu-instructions = Instrucciones
cpu-supported = Admite
cpu-core = Núcleo { $number }
cpu-core-kind = Núcleo { $number } { $kind }

## Placa madre

board-plan = Plano
board-note = Es un esquema de una placa madre común: la tuya puede tener las cosas en otro lugar.
board-version = Revisión
board-chipset = Chipset
board-chipset-device = Dispositivo del chipset
board-host-bridge = Puente del procesador
board-graphics-port = Conexión de la placa de video
bios-date = Fecha

link-system = Máximo del equipo
link-card = Máximo de la placa de video
link-now = En uso ahora
link-note = En reposo la conexión baja de velocidad para ahorrar energía: sube sola cuando la placa tiene trabajo.

## Memoria

memory-installed = Memoria instalada
memory-type = Tipo
memory-speed = Velocidad
memory-frequency = Frecuencia real
memory-channels = Canales
memory-channels-note = Los canales se deducen de los nombres que da la BIOS.
memory-slots = Ranuras ocupadas
memory-soldered = Ninguna: está soldada a la placa
memory-max = Máximo admitido
memory-current-timings = Tiempos en uso
memory-used = Usada
memory-available = Disponible
memory-cached = Caché
memory-total = Total
memory-swap = Swap
memory-slots-title = Ranuras
memory-slots-hint = Elige una para ver su módulo
memory-channel = Canal { $channel }
memory-unlisted = Módulo en { $address }
memory-not-counted = La BIOS no lo cuenta
memory-speed-mark = La marca es la velocidad en uso: { $speed } MT/s.
memory-slot = Ranura
memory-empty = Vacía
memory-each-part = Cada parte soldada
memory-part-number = Número de parte
memory-ranks = Rangos
memory-ecc = Corrección de errores (ECC)
memory-form = Formato
memory-chip-maker = Fabricante de los chips
memory-made = Fecha de fabricación
memory-made-text = Semana { $week } de { $year }
memory-speeds = Lo que admite el módulo
memory-speeds-note = Los números son CL-tRCD-tRP-tRAS-tRC. Es lo que el módulo dice que puede hacer, no lo que está usando ahora.
memory-spd-pending = Leyendo el chip del módulo…
memory-spd-missing = El sistema no da los datos de fábrica de esta memoria, así que no se conocen sus tiempos.
memory-spd-failed = No se pudo leer el chip del módulo sin errores. Si sigue pasando, prueba apagar el equipo y volver a encenderlo.
memory-read-again = Leer de nuevo
memory-unlisted-note = Este módulo responde, pero la BIOS no lo cuenta. Mira «Para revisar» en el resumen.

channels-single = Un solo canal
channels-dual = Doble canal
channels-many = { $count } canales
channels-uneven = Doble canal en { $dual } y uno solo en { $single }

## Placa de video

gpu-none = No se encontró ninguna placa de video.
gpu-board = Placa sin disipador
gpu-chip = Chip
gpu-chip-limit = Límite del chip
gpu-shaders = Unidades de sombreado
gpu-board-maker = Fabricante de la placa
gpu-device-id = Identificador PCI
gpu-driver = Driver
gpu-vbios = BIOS de la placa
gpu-memory = Memoria de la placa
gpu-bus-width = Ancho del bus
gpu-bandwidth = Ancho de banda
gpu-connection = Conexión
gpu-core-clock = Frecuencia del núcleo
gpu-memory-clock = Frecuencia de la memoria
gpu-memory-used = Memoria en uso
gpu-state = Estado de energía
gpu-asleep = Dormida
gpu-not-measured = Sin medir por ahora
gpu-was-asleep = Estaba dormida cuando se leyó: sus demás datos aparecen cuando despierte y abras esta página.
gpu-limit = Qué limita la frecuencia
gpu-basic = Por ahora CPU-W solo muestra datos básicos de esta marca. Si su driver publica sensores, están en «Sensores».
gpu-no-driver = CPU-W mide las placas NVIDIA con su driver oficial, y no se pudo usar.
gpu-needs-restart = El driver de NVIDIA se actualizó y el equipo todavía no se reinició. Reinícialo para ver lo demás.
rebar-on = Encendido ({ $size })
rebar-off = Apagado ({ $size })
limit-none = Nada
limit-idle = No necesita más velocidad
limit-power = El límite de consumo
limit-temperature = La temperatura
limit-hardware = Una protección del hardware
limit-settings = Un límite configurado

## Sensores

sensors-since = Mínimos y máximos desde hace { $time }
sensors-reset = Reiniciar
sensors-no-temperatures = Este equipo no informa ninguna temperatura.
sensors-ruler-note = La barra va del mínimo al máximo, la raya es el promedio y el punto es ahora. Lo rayado pasa del límite, si el fabricante lo publica, y la flecha dice cuánto falta para llegar.
sensors-more = Mostrar { $count } más
sensors-less = Mostrar menos
column-sensor = Sensor
column-value = Valor
column-min = Mín.
column-max = Máx.
column-average = Promedio

sensor-core-clock = Frecuencia del núcleo { $number }
sensor-thread-usage = Uso del hilo { $number }
sensor-swap-used = Swap usada
sensor-hotspot = Punto más caliente
sensor-memory-temperature = Temperatura de la memoria
sensor-memory-controller = Controlador de memoria
sensor-encoder = Codificador de video
sensor-decoder = Decodificador de video
sensor-voltage = Voltaje
sensor-fan = Ventilador
sensor-current = Corriente
chip-board = Placa madre ({ $name })

missing-title = No disponible, y por qué
missing-cpu-power = Consumo de la CPU
missing-cpu-power-detail = Linux solo deja que lo lea el administrador.
missing-fans = Ventiladores y voltajes de la placa madre
missing-fans-detail = Esta placa madre tiene un chip de sensores, pero su driver no está cargado. Puedes probarlo con este comando; dura hasta que reinicies el equipo.
missing-disks = Temperatura de los discos SATA
missing-disks-detail = El driver que la lee no está cargado. Puedes probarlo con este comando; dura hasta que reinicies el equipo. Algunos discos mecánicos no entran en reposo mientras se miden.
