//! Las instrucciones, con sus nombres conocidos: `SSE4.2`, y no el `sse4_2` del kernel.

/// El nombre del kernel y el conocido, en el orden en que se muestran. AMD e Intel comparten la lista, aunque
/// cada uno llame distinto a la virtualización (`svm` y `vmx`).
const NAMES: &[(&str, &str)] = &[
    ("mmx", "MMX"),
    ("sse", "SSE"),
    ("sse2", "SSE2"),
    ("pni", "SSE3"),
    ("ssse3", "SSSE3"),
    ("sse4_1", "SSE4.1"),
    ("sse4_2", "SSE4.2"),
    ("sse4a", "SSE4A"),
    ("lm", "x86-64"),
    ("svm", "AMD-V"),
    ("vmx", "VT-x"),
    ("aes", "AES"),
    ("avx", "AVX"),
    ("avx2", "AVX2"),
    ("avx_vnni", "AVX-VNNI"),
    ("avx512f", "AVX-512"),
    ("amx_tile", "AMX"),
    ("fma", "FMA3"),
    ("sha_ni", "SHA"),
];

/// `flags` es el texto de `/proc/cpuinfo`.
pub fn parse(flags: &str) -> Vec<&'static str> {
    let flags: Vec<&str> = flags.split_whitespace().collect();
    let mut names = Vec::new();
    for (flag, name) in NAMES {
        if flags.contains(flag) {
            names.push(*name);
        }
    }
    // El «+» son las extensiones de AMD a MMX.
    if flags.contains(&"mmxext")
        && let Some(mmx) = names.iter_mut().find(|name| **name == "MMX")
    {
        *mmx = "MMX(+)";
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_names_become_known_names_in_order() {
        assert_eq!(
            parse("fma svm lm pni sse mmx"),
            ["MMX", "SSE", "SSE3", "x86-64", "AMD-V", "FMA3"]
        );
    }

    #[test]
    fn mmx_with_amd_extensions_has_a_plus() {
        assert_eq!(parse("mmx mmxext"), ["MMX(+)"]);
    }

    #[test]
    fn a_flag_is_not_matched_by_its_beginning() {
        assert_eq!(parse("avx512f sse4a"), ["SSE4A", "AVX-512"]);
    }
}
