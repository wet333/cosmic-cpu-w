#!/usr/bin/env bash
# Muestra, avanza, cambia o publica la versión de CPU-W.
#   tools/version.sh              dice cuál es
#   tools/version.sh minor        la avanza: patch (0.2.0 -> 0.2.1), minor (-> 0.3.0) o major (-> 1.0.0)
#   tools/version.sh 0.3.0        pone esa
#   tools/version.sh --notas      muestra las notas de la versión actual
#   tools/version.sh --publicar   pone el tag de la versión actual y lo manda: GitHub arma el release
#
# La versión vive en Cargo.toml: de ahí la toma el programa. Al cambiarla se agrega también una entrada en el
# changelog del paquete, que son las notas del release, y otra en el metainfo, que leen las tiendas de aplicaciones.
set -euo pipefail
cd "$(dirname "$0")/.."

changelog=packaging/debian/changelog
metainfo=packaging/io.github.wet333.CpuW.metainfo.xml
no_notes="TODO: what changed"

fail() {
    echo "$1" >&2
    exit 1
}

read_version() {
    sed -n 's/^version = "\(.*\)"$/\1/p'
}

# La que sigue a la actual: `next minor`.
next() {
    local major minor patch
    major=${current%%.*}
    minor=${current#*.}
    minor=${minor%.*}
    patch=${current##*.}
    case "$1" in
        patch) echo "$major.$minor.$((patch + 1))" ;;
        minor) echo "$major.$((minor + 1)).0" ;;
        major) echo "$((major + 1)).0.0" ;;
    esac
}

change_to() {
    local new="$1" committed number='(0|[1-9][0-9]*)'
    [[ "$new" =~ ^$number\.$number\.$number$ ]] ||
        fail "No entiendo «$new». Va patch, minor, major o tres números, por ejemplo: tools/version.sh 0.3.0"

    committed=$(git show HEAD:Cargo.toml | read_version)
    [ "$(printf '%s\n' "$new" "$committed" | sort -V | tail -1)" != "$committed" ] ||
        fail "La versión nueva tiene que ser mayor que la $committed, la del último commit."

    # Si la actual todavía no tiene commit, sus entradas ya están: solo cambian de número.
    if [ "$current" = "$committed" ]; then
        add_entries "$new"
    else
        sed -i "1s/($current-/($new-/" "$changelog"
        sed -i "s/<release version=\"$current\"/<release version=\"$new\"/" "$metainfo"
    fi
    sed -i "s/^version = .*/version = \"$new\"/" Cargo.toml
    # Pone el número nuevo también en Cargo.lock.
    cargo update --workspace --quiet

    echo "Versión: $current -> $new"
    echo "Notas del release, para revisar en $changelog:"
    notes
    echo "Para publicarla: hacé el commit y después tools/version.sh --publicar"
}

add_entries() {
    local new="$1" since changes maintainer previous
    # Las notas arrancan con los títulos de los commits hechos desde la última versión publicada. Si todavía no hay
    # ninguna, desde que se puso la actual.
    since=$(git describe --tags --abbrev=0 --match 'v*' 2>/dev/null ||
        git log -1 --format=%H -G'^version = ' -- Cargo.toml)
    changes=$(git log --reverse --no-merges --format='%w(79,2,4)* %s' "$since..HEAD")
    maintainer=$(sed -n 's/^Maintainer: //p' packaging/debian/control)
    previous=$(cat "$changelog")
    printf '%s\n' "cpu-w ($new-1) noble; urgency=medium" "" "${changes:-  * $no_notes}" "" \
        " -- $maintainer  $(date -R)" "" "$previous" >"$changelog"
    sed -i "s|^  <releases>$|&\n    <release version=\"$new\" date=\"$(date +%F)\"/>|" "$metainfo"
}

# La última entrada del changelog en Markdown. Los renglones cortados se vuelven a unir, porque GitHub respeta los
# cortes de línea.
notes() {
    dpkg-parsechangelog -l "$changelog" -S Changes | sed '1,/^\.$/d; s/^\.$//; s/^  \* /- /' |
        sed -zE 's/\n {4,}([^ -])/ \1/g'
}

publish() {
    local tag="v$current" branch published answer="" web
    branch=$(git symbolic-ref --short -q HEAD) || fail "No estás parado en ninguna rama."
    if [ -n "$(git status --porcelain)" ]; then
        git status --short
        fail "Esos cambios no tienen commit y no entrarían en el release."
    fi
    [ "$(dpkg-parsechangelog -l "$changelog" -S Version)" = "$current-1" ] ||
        fail "La primera entrada de $changelog no es la de la $current."
    [[ "$(notes)" != *"$no_notes"* ]] || fail "Faltan las notas de la $current en $changelog"
    # En dos pasos: si no hay conexión, corta acá en vez de creer que el tag no existe.
    published=$(git ls-remote --tags origin "refs/tags/$tag")
    [ -z "$published" ] || fail "El tag $tag ya está en GitHub. Si el release salió, avanzá la versión:
  tools/version.sh patch
Si el armado falló y ya lo corregiste, borrá ese tag y volvé a publicar:
  git push origin --delete $tag"

    echo "Reviso el código y corro los tests..."
    just lint test >/dev/null || fail "No se publicó nada. Para ver qué falla: just lint test"

    echo "Notas del release:"
    notes
    echo "Voy a subir la rama $branch y el tag $tag, con este commit:"
    git log -1 --format='  %h %s'
    read -r -p "¿Publico la $current? [s/N] " answer || true
    [[ "$answer" =~ ^[sS] ]] || fail "No se publicó nada."

    # Las dos cosas juntas o ninguna: si GitHub rechaza la rama, tampoco queda el tag.
    git push --atomic origin "HEAD:refs/heads/$branch" "HEAD:refs/tags/$tag"
    git tag -f "$tag" >/dev/null
    web=$(git remote get-url origin | sed -E 's#^git@github.com:#https://github.com/#; s#\.git$##')
    echo "Listo. GitHub ya está armando la $current: $web/actions"
    echo "Cuando termine, queda en: $web/releases/tag/$tag"
}

current=$(read_version <Cargo.toml)
[ -n "$current" ] || fail "No encontré la versión en Cargo.toml"

case "${1:-}" in
    "") echo "$current" ;;
    --notas) notes ;;
    --publicar) publish ;;
    patch | minor | major) change_to "$(next "$1")" ;;
    *) change_to "${1#v}" ;;
esac
