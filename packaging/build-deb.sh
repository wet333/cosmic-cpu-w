#!/usr/bin/env bash
# Arma el .deb en target/debian/. Lo llama `just deb`.
#
# Usa solo las herramientas de Debian (paquete dpkg-dev, que viene con build-essential) y python3. Los datos del
# paquete están en packaging/debian/: control, changelog (de ahí sale la versión) y copyright.
set -euo pipefail
# Los permisos dentro del paquete no tienen que depender de quién lo arma.
umask 022
cd "$(dirname "$0")/.."

out="$PWD/target/debian"
root="$out/root"
docs="$root/usr/share/doc/cpu-w"
rm -rf "$out"
mkdir -p "$root/DEBIAN" "$docs"

version=$(dpkg-parsechangelog -l packaging/debian/changelog -S Version)
cargo_version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
if [ "${version%-*}" != "$cargo_version" ]; then
    echo "La versión de packaging/debian/changelog ($version) no es la de Cargo.toml ($cargo_version)" >&2
    exit 1
fi

# Sin esto, el programa lleva adentro la ruta de la carpeta personal de quien lo arma.
export RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"
just PROFILE=release PREFIX=/usr DESTDIR="$root" install
install -m644 packaging/debian/copyright "$docs/copyright"
gzip -9nc packaging/debian/changelog >"$docs/changelog.Debian.gz"
python3 packaging/third-party-notices.py | gzip -9n >"$docs/THIRD-PARTY-NOTICES.gz"

# Estas dos herramientas buscan la carpeta debian/ donde están paradas.
cd packaging
# De qué paquetes salen las bibliotecas que enlaza el programa.
dpkg-shlibdeps -T"$out/substvars" -e"$root/usr/bin/cpu-w"
dpkg-gencontrol -pcpu-w -P"$root" -T"$out/substvars" -f"$out/files"

dpkg-deb --root-owner-group --build "$root" "$out"
