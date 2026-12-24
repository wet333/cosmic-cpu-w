//! Las cachés, de `/sys/devices/system/cpu/cpu*/cache`.

use crate::Topology;
use std::path::Path;

/// Un grupo de cachés iguales: «6 × 32 KB, 8 vías».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cache {
    /// 1, 2, 3 o 4.
    pub level: u8,
    pub kind: CacheKind,
    /// Cuántas hay de este tamaño.
    pub count: usize,
    /// El tamaño de cada una, en KiB.
    pub size_kib: u32,
    pub ways: u32,
    /// Lo que se trae de una vez, en bytes.
    pub line_size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CacheKind {
    Data,
    Instruction,
    Unified,
}

/// Todas las cachés, agrupadas por tamaño: en un híbrido, las de los núcleos rápidos y las de los
/// que ahorran energía son grupos distintos.
pub fn read(root: &Path, topology: &Topology) -> Vec<Cache> {
    let mut found = Vec::new();
    for cpu in topology.cpus() {
        let dir = root.join(format!("sys/devices/system/cpu/cpu{cpu}/cache"));
        for index in cpuw_sysfs::entries(dir) {
            // Cada hilo que usa una caché la vuelve a listar: solo cuenta la del primero.
            if first_user(&index) == Some(cpu) {
                found.extend(read_one(&index));
            }
        }
    }
    group(found)
}

/// El primer hilo de los que comparten esta caché.
fn first_user(index: &Path) -> Option<usize> {
    let users = cpuw_sysfs::text(index.join("shared_cpu_list"))?;
    cpuw_sysfs::parse_list(&users).first().copied()
}

fn read_one(index: &Path) -> Option<Cache> {
    Some(Cache {
        level: cpuw_sysfs::number(index.join("level"))?,
        kind: parse_kind(&cpuw_sysfs::text(index.join("type"))?)?,
        count: 1,
        size_kib: parse_size(&cpuw_sysfs::text(index.join("size"))?)?,
        ways: cpuw_sysfs::number(index.join("ways_of_associativity"))?,
        line_size: cpuw_sysfs::number(index.join("coherency_line_size"))?,
    })
}

fn parse_kind(text: &str) -> Option<CacheKind> {
    match text {
        "Data" => Some(CacheKind::Data),
        "Instruction" => Some(CacheKind::Instruction),
        "Unified" => Some(CacheKind::Unified),
        _ => None,
    }
}

/// El kernel siempre escribe el tamaño en KiB: `16384K`.
fn parse_size(text: &str) -> Option<u32> {
    text.strip_suffix('K')?.parse().ok()
}

/// Suma las que son iguales y las deja en orden: L1 de datos, L1 de instrucciones, L2 y L3.
fn group(found: Vec<Cache>) -> Vec<Cache> {
    let mut groups: Vec<Cache> = Vec::new();
    for cache in found {
        match groups.iter_mut().find(|group| is_same(group, &cache)) {
            Some(group) => group.count += 1,
            None => groups.push(cache),
        }
    }
    groups.sort_by_key(|group| (group.level, group.kind));
    groups
}

fn is_same(a: &Cache, b: &Cache) -> bool {
    (a.level, a.kind, a.size_kib, a.ways, a.line_size)
        == (b.level, b.kind, b.size_kib, b.ways, b.line_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(level: u8, kind: CacheKind, size_kib: u32) -> Cache {
        Cache {
            level,
            kind,
            count: 1,
            size_kib,
            ways: 8,
            line_size: 64,
        }
    }

    #[test]
    fn size_is_in_kib() {
        assert_eq!(parse_size("16384K"), Some(16384));
        assert_eq!(parse_size("32"), None);
    }

    #[test]
    fn equal_caches_are_counted_together_and_sorted() {
        let groups = group(vec![
            cache(2, CacheKind::Unified, 512),
            cache(1, CacheKind::Instruction, 32),
            cache(1, CacheKind::Data, 32),
            cache(1, CacheKind::Data, 32),
        ]);
        let summary: Vec<_> = groups.iter().map(|g| (g.level, g.kind, g.count)).collect();
        assert_eq!(
            summary,
            [
                (1, CacheKind::Data, 2),
                (1, CacheKind::Instruction, 1),
                (2, CacheKind::Unified, 1),
            ]
        );
    }

    #[test]
    fn hybrid_cores_make_two_groups_of_the_same_level() {
        let groups = group(vec![
            cache(1, CacheKind::Data, 48),
            cache(1, CacheKind::Data, 48),
            cache(1, CacheKind::Data, 32),
        ]);
        let summary: Vec<_> = groups.iter().map(|g| (g.size_kib, g.count)).collect();
        assert_eq!(summary, [(48, 2), (32, 1)]);
    }
}
