# Recetas de CPU-W. `just` solo muestra la lista.

# Dónde instala `just install`: en ~/.local, sin sudo. Para todo el sistema es mejor el paquete (`just deb`),
# que usa estas dos variables para armarse.
PREFIX := env("PREFIX", env("HOME") / ".local")
DESTDIR := env("DESTDIR", "")

# Perfil de cargo (ver Cargo.toml). `local` es optimizado pero rápido de recompilar; `release` es el
# más optimizado, el del .deb.
PROFILE := env("PROFILE", "local")

app_id := "io.github.wet333.CpuW"
bin_dir := PREFIX / "bin"
share_dir := PREFIX / "share"
apps_dir := share_dir / "applications"
icon := "icons/hicolor/scalable/apps" / app_id + ".svg"

default:
    @just --list

# Abre la app sin instalarla: `just run`, `just run --page sensors`, `just run --report`.
run *args:
    cargo run -p cpu-w -- {{args}}

# Abre la app con los datos de otra máquina, de la carpeta fixtures/.
demo machine="ryzen-5600g" *args:
    CPUW_SYSROOT="fixtures/{{machine}}" cargo run -p cpu-w -- {{args}}

# Corre todos los tests.
test:
    cargo test --workspace

# Formato y clippy, sin ninguna advertencia, y los archivos del paquete.
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    desktop-file-validate packaging/{{app_id}}.desktop
    appstreamcli validate --no-net packaging/{{app_id}}.metainfo.xml

# Compila la app con el perfil PROFILE.
build:
    cargo build -p cpu-w --profile {{PROFILE}} --locked --target-dir target

# Instala en PREFIX (por defecto ~/.local): el programa, su ícono y su entrada en el lanzador.
install: build
    install -Dm755 target/{{PROFILE}}/cpu-w "{{DESTDIR}}{{bin_dir}}/cpu-w"
    install -Dm644 "packaging/{{icon}}" "{{DESTDIR}}{{share_dir}}/{{icon}}"
    install -Dm644 packaging/{{app_id}}.metainfo.xml "{{DESTDIR}}{{share_dir}}/metainfo/{{app_id}}.metainfo.xml"
    install -Dm644 packaging/{{app_id}}.desktop "{{DESTDIR}}{{apps_dir}}/{{app_id}}.desktop"
    # Con la ruta completa: ~/.local/bin puede no estar en el PATH del lanzador.
    sed -i "s|^Exec=cpu-w|Exec={{bin_dir}}/cpu-w|" "{{DESTDIR}}{{apps_dir}}/{{app_id}}.desktop"
    @echo "Instalado en {{DESTDIR}}{{PREFIX}}"

# Deshace `just install` (con el mismo PREFIX). No borra las preferencias.
uninstall:
    rm -f "{{DESTDIR}}{{bin_dir}}/cpu-w"
    rm -f "{{DESTDIR}}{{share_dir}}/{{icon}}"
    rm -f "{{DESTDIR}}{{share_dir}}/metainfo/{{app_id}}.metainfo.xml"
    rm -f "{{DESTDIR}}{{apps_dir}}/{{app_id}}.desktop"

# Muestra, avanza o publica la versión: `just version`, `just version minor`, `just version --publicar`.
version *args:
    @tools/version.sh {{args}}

# Se instala con `sudo apt install --reinstall ./target/debian/cpu-w_*.deb`.
# Arma el paquete .deb en target/debian/.
deb:
    bash packaging/build-deb.sh
