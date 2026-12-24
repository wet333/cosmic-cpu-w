//! Los nombres para mostrar, sacados de los textos largos de `pci.ids`.

/// Palabras que no son parte del nombre con el que se conoce a una empresa.
const COMPANY_WORDS: [&str; 13] = [
    "co",
    "company",
    "computer",
    "corp",
    "corporation",
    "inc",
    "incorporated",
    "incorporation",
    "international",
    "limited",
    "ltd",
    "microsystems",
    "technology",
];

/// `GA102` en `GA102 [GeForce RTX 3090]`. Sin corchetes no se sabe si el texto es el chip o el modelo.
pub fn chip(device: &str) -> Option<&str> {
    let (chip, _) = device.split_once(" [")?;
    Some(chip)
}

/// `GeForce RTX 3090` en `GA102 [GeForce RTX 3090]`. Sin corchetes, el texto entero.
pub fn model(device: &str) -> &str {
    in_brackets(device).unwrap_or(device)
}

/// Una empresa, corta: `MSI` en `Micro-Star International Co., Ltd. [MSI]`, y `Gigabyte` en
/// `Gigabyte Technology Co., Ltd`.
pub fn company(vendor: &str) -> String {
    if let Some(short) = in_brackets(vendor) {
        return short.to_string();
    }
    // `Tul Corporation / PowerColor`: después de la barra está la marca que se conoce.
    let brand = vendor.rsplit(" / ").next().unwrap_or(vendor);
    let mut words = Vec::new();
    for word in brand.split_whitespace() {
        // La primera palabra se queda siempre: sin ella no hay nombre.
        if !words.is_empty() && is_company_word(word) {
            break;
        }
        words.push(word);
    }
    words.join(" ").trim_end_matches(['.', ',']).to_string()
}

/// Cuando nadie sabe el modelo: `NVIDIA GPU (10DE:2204)`.
pub fn unknown_model(vendor: u16, device_id: &str) -> String {
    let brand = match vendor {
        0x1002 => "AMD ",
        0x10de => "NVIDIA ",
        0x8086 => "Intel ",
        _ => "",
    };
    format!("{brand}GPU ({device_id})")
}

fn in_brackets(text: &str) -> Option<&str> {
    let (_, rest) = text.split_once(" [")?;
    rest.strip_suffix(']')
}

fn is_company_word(word: &str) -> bool {
    let word = word.trim_end_matches(['.', ',']).to_lowercase();
    COMPANY_WORDS.contains(&word.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chip_and_model_come_from_the_same_text() {
        let text = "GA102 [GeForce RTX 3090]";
        assert_eq!(chip(text), Some("GA102"));
        assert_eq!(model(text), "GeForce RTX 3090");
    }

    #[test]
    fn a_text_without_brackets_is_the_model() {
        assert_eq!(chip("HD Graphics 5500"), None);
        assert_eq!(model("HD Graphics 5500"), "HD Graphics 5500");
    }

    #[test]
    fn board_makers_have_short_names() {
        assert_eq!(company("Micro-Star International Co., Ltd. [MSI]"), "MSI");
        assert_eq!(company("ASUSTeK Computer Inc."), "ASUSTeK");
        assert_eq!(company("Gigabyte Technology Co., Ltd"), "Gigabyte");
        assert_eq!(company("eVga.com. Corp."), "eVga.com");
        assert_eq!(company("PNY"), "PNY");
        assert_eq!(company("Tul Corporation / PowerColor"), "PowerColor");
        let sapphire = "PC Partner Limited / Sapphire Technology";
        assert_eq!(company(sapphire), "Sapphire");
    }

    #[test]
    fn an_unknown_model_shows_its_numbers() {
        let name = unknown_model(0x10de, "10DE:2204");
        assert_eq!(name, "NVIDIA GPU (10DE:2204)");
        assert_eq!(unknown_model(0x1a03, "1A03:2000"), "GPU (1A03:2000)");
    }
}
