# English: the base language. Every key here must also be in the other languages.

## Shared words

unknown = Unknown
yes = Yes
no = No
name = Name
maker = Manufacturer
model = Model
version = Version
architecture = Architecture
size = Size
usage = Usage
clock = Clock
now = Right now
temperature = Temperature
temperatures = Temperatures
limit = Limit
below-limit = { $difference } below its limit
at-limit = It reached its limit of { $limit }
range = Min. { $min } · average { $average } · max. { $max }
no-data = No data
measuring-for = Measuring for
not-to-scale = Not to scale
last-seconds = Last { $seconds } seconds
last-minutes = { $minutes ->
    [one] Last minute
   *[other] Last { $minutes } minutes
}
max-temperature = Temperature limit
power = Power
needs-root = Linux reserves this for the administrator
amount-of = { $used } of { $total }
with-max = { $now } (limit { $max })
date = { $year }-{ $month }-{ $day }
copy = Copy
copy-all = Copy all of this
copied = Copied

## Window

reading = Reading the hardware…
page-summary = Summary
page-cpu = CPU
page-board = Motherboard
page-memory = Memory
page-graphics = Graphics card
page-sensors = Sensors

menu-file = File
menu-copy-report = Copy report
menu-save-report = Save report…
menu-pause = Pause
menu-resume = Resume
menu-reset = Reset minimums and maximums
menu-preferences = Preferences…
menu-about = About CPU-W

report-saved = Report saved
report-not-saved = The report could not be saved: { $error }
report-not-local = that folder is not on this computer
report-file-type = Text

about = About
about-comments = See what is inside your computer and how it is doing
about-repository = Source code

preferences = Preferences
preferences-measuring = Measuring
preferences-interval = Update every
preferences-fahrenheit = Temperatures in Fahrenheit
preferences-unofficial = Unofficial NVIDIA sensors
preferences-unofficial-detail = Hotspot, memory temperature and voltage. NVIDIA does not document them: turn this off if they show wrong values.
preferences-look = Appearance
preferences-language = Language
preferences-theme = Theme
same-as-system = Same as the system
theme-dark = Dark
theme-light = Light

## Summary

verdict-fine = Nothing is close to its limit
verdict-unknown-limit = There is no published limit for that temperature.
verdict-near-limit = { $part } is close to its limit
verdict-at-limit = { $part } reached its limit
verdict-near-limit-detail = It is at { $temperature }{ $spot ->
    [hotspot] {" "}at its hotspot
    [memory] {" "}in its memory
   *[main] {""}
}, and its manufacturer allows up to { $limit }.
verdict-hottest = Hottest: { $part }, { $temperature }{ $spot ->
    [hotspot] {" "}at its hotspot
    [memory] {" "}in its memory
   *[main] {""}
}
verdict-no-readings = None of these parts reports its temperature

map-title = Exploded view
map-note = Not to scale. Dashed: not measured.
map-parts = Parts
map-hint = Point at a part to see how hot it has been.
map-limit = limit { $limit }

part-ssd = SSD
part-disk = Disk
part-disks = Disks
part-wifi = Wi-Fi card
part-memory = RAM
part-board = Motherboard and fans
part-near-limit = Close to its limit ({ $limit })
part-hotspot = Hotspot { $temperature }
part-memory-spot = Memory { $temperature }
part-no-sensor = It does not report its temperature
part-no-driver = Its driver is not loaded: see how to load it
part-asleep = Asleep to save power
part-not-now = Measured when you open “Sensors”

this-computer = This computer
system = Operating system
kernel = Kernel

advice-title = Worth checking
advice-profile-off = The memory is not using its { $profile } profile
advice-profile-off-detail = It runs at { $current } MT/s, but it is rated for { $rated } MT/s. The profile is turned on in the BIOS, where it may be called XMP, DOCP or EXPO.
advice-below-profile = The memory runs below its { $profile } profile
advice-below-profile-detail = It runs at { $current } MT/s, but it is rated for { $rated } MT/s. The processor or the motherboard may not support more, or the BIOS may have lowered it.
advice-unlisted-module = There may be a memory module that is not working
advice-unlisted-module-detail = A module of { $size } answers at address { $address }, but the BIOS does not count it. It may be loose or faulty: turn off the computer and check that it is properly seated.
advice-channels = The memory does not use all its channels evenly
advice-channels-detail = { $channels }. With equal modules in the slots the motherboard manual recommends, it would be faster.
advice-rebar = Resizable BAR is off
advice-rebar-detail = The processor sees the graphics card's memory through a { $current } window. With Resizable BAR it sees all of it, and some games run faster. It is turned on in the BIOS, if the motherboard and the processor support it.
advice-link = The graphics card has a narrow connection
advice-link-detail = The card supports { $card } and the computer gives it { $system }. In a desktop PC it may be in a secondary slot: the motherboard manual says which one is the fastest.

## CPU

cpu-processor = Processor
cpu-specification = Specification
cpu-codename = Code name
cpu-process = Process
cpu-socket = Socket
cpu-cores = Cores
cpu-count = { $cores ->
    [one] 1 core
   *[other] { $cores } cores
}, { $threads ->
    [one] 1 thread
   *[other] { $threads } threads
}
cpu-chip = Chip
cpu-tiles-note = Each tile is a core, with its clock in MHz if it fits, and each bar is the usage of one of its threads.
cpu-chip-note = The color is the temperature of the whole chip.
cpu-threads = Threads
cpu-tdp = TDP
cpu-clock = Clock (fastest core)
cpu-multiplier = Multiplier
cpu-bus = Bus clock
cpu-clock-range = Clock range
cpu-voltage = Core voltage
cpu-clock-policy = Clock policy
cpu-clock-driver = Clock driver
cpu-clock-note = The clock is an average between two measurements, as the processor itself counts it.
cpu-caches = Caches
cpu-cache-data = L{ $level } data
cpu-cache-instructions = L{ $level } instructions
cpu-cache-text = { $size }, { $ways }-way, { $line }-byte lines
cpu-signature = Identification
cpu-family = Family
cpu-model = Model
cpu-stepping = Stepping
cpu-extended-family = Extended family
cpu-extended-model = Extended model
cpu-microcode = Microcode
cpu-instructions = Instructions
cpu-supported = Supported
cpu-core = Core { $number }
cpu-core-kind = Core { $number } { $kind }

## Motherboard

board-plan = Plan
board-note = This is a diagram of a typical motherboard: yours may have things in other places.
board-version = Revision
board-chipset = Chipset
board-chipset-device = Chipset device
board-host-bridge = Processor bridge
board-graphics-port = Graphics card connection
bios-date = Date

link-system = Computer supports
link-card = Card supports
link-now = In use now
link-note = At rest the connection slows down to save power: it goes up on its own when the card has work to do.

## Memory

memory-installed = Installed memory
memory-type = Type
memory-speed = Speed
memory-frequency = Real clock
memory-channels = Channels
memory-channels-note = The channels are worked out from the names the BIOS gives.
memory-slots = Slots in use
memory-soldered = None: it is soldered to the board
memory-max = Maximum supported
memory-current-timings = Timings in use
memory-used = Used
memory-available = Available
memory-cached = Cache
memory-total = Total
memory-swap = Swap
memory-slots-title = Slots
memory-slots-hint = Choose one to see its module
memory-channel = Channel { $channel }
memory-unlisted = Module at { $address }
memory-not-counted = The BIOS does not count it
memory-speed-mark = The mark is the speed in use: { $speed } MT/s.
memory-slot = Slot
memory-empty = Empty
memory-each-part = Each soldered part
memory-part-number = Part number
memory-ranks = Ranks
memory-ecc = Error correction (ECC)
memory-form = Form factor
memory-chip-maker = Chips made by
memory-made = Manufactured
memory-made-text = Week { $week } of { $year }
memory-speeds = What the module supports
memory-speeds-note = The numbers are CL-tRCD-tRP-tRAS-tRC. This is what the module says it can do, not what it is using now.
memory-spd-pending = Reading the module's chip…
memory-spd-missing = The system does not give the factory data of this memory, so its timings are unknown.
memory-spd-failed = The module's chip could not be read without errors. If it keeps happening, try turning the computer off and on again.
memory-read-again = Read again
memory-unlisted-note = This module answers, but the BIOS does not count it. See “Worth checking” in the summary.

channels-single = Single channel
channels-dual = Dual channel
channels-many = { $count } channels
channels-uneven = Dual channel in { $dual } and single in { $single }

## Graphics card

gpu-none = No graphics card was found.
gpu-board = Board without its cooler
gpu-chip = Chip
gpu-chip-limit = Chip limit
gpu-shaders = Shader units
gpu-board-maker = Card manufacturer
gpu-device-id = PCI identifier
gpu-driver = Driver
gpu-vbios = Card BIOS
gpu-memory = Card memory
gpu-bus-width = Bus width
gpu-bandwidth = Bandwidth
gpu-connection = Connection
gpu-core-clock = Core clock
gpu-memory-clock = Memory clock
gpu-memory-used = Memory in use
gpu-state = Power state
gpu-asleep = Asleep
gpu-not-measured = Not measured right now
gpu-was-asleep = It was asleep when it was read: the rest of its data appears when it wakes up and you open this page.
gpu-limit = What limits the clock
gpu-basic = For now CPU-W only shows basic data of this brand. If its driver publishes sensors, they are in “Sensors”.
gpu-no-driver = CPU-W measures NVIDIA cards through their official driver, and it could not be used.
gpu-needs-restart = The NVIDIA driver was updated and the computer has not been restarted yet. Restart it to see the rest.
rebar-on = On ({ $size })
rebar-off = Off ({ $size })
limit-none = Nothing
limit-idle = It does not need more speed
limit-power = Power limit
limit-temperature = Temperature
limit-hardware = Hardware protection
limit-settings = Configured limit

## Sensors

sensors-since = Minimums and maximums over the last { $time }
sensors-reset = Reset
sensors-no-temperatures = This computer does not report any temperature.
sensors-ruler-note = The bar goes from the minimum to the maximum, the line is the average and the dot is now. The hatched area is past the limit, if the manufacturer publishes it, and the arrow says how far it is.
sensors-more = Show { $count } more
sensors-less = Show less
column-sensor = Sensor
column-value = Value
column-min = Min.
column-max = Max.
column-average = Average

sensor-core-clock = Core { $number } clock
sensor-thread-usage = Thread { $number } usage
sensor-swap-used = Swap used
sensor-hotspot = Hotspot
sensor-memory-temperature = Memory temperature
sensor-memory-controller = Memory controller
sensor-encoder = Video encoder
sensor-decoder = Video decoder
sensor-voltage = Voltage
sensor-fan = Fan
sensor-current = Current
chip-board = Motherboard ({ $name })

missing-title = Not available, and why
missing-cpu-power = CPU power
missing-cpu-power-detail = Linux only lets the administrator read it.
missing-fans = Fans and motherboard voltages
missing-fans-detail = This motherboard has a sensor chip, but its driver is not loaded. You can try it with this command; it lasts until you restart.
missing-disks = Temperature of SATA disks
missing-disks-detail = The driver that reads it is not loaded. You can try it with this command; it lasts until you restart. Some hard disks do not go to sleep while they are measured.
