//! Images déposées : reconnues à leurs premiers octets, renommées au hasard.

/// Au-delà, une image qu'aucune fiche ne montre est effacée.
pub const DELAI_ABANDON: std::time::Duration = std::time::Duration::from_secs(3600);
pub const TAILLE_MAXIMALE: usize = 5 * 1024 * 1024;

const TYPES: [(&str, &str); 4] = [("png", "image/png"), ("jpg", "image/jpeg"), ("gif", "image/gif"), ("webp", "image/webp")];

pub fn extension(octets: &[u8]) -> Option<&'static str> {
    if octets.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if octets.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if octets.starts_with(b"GIF87a") || octets.starts_with(b"GIF89a") {
        Some("gif")
    } else if octets.starts_with(b"RIFF") && octets.get(8..12) == Some(b"WEBP") {
        Some("webp")
    } else {
        None
    }
}

/// Type d'un nom d'image valide : 32 chiffres hexadécimaux puis une extension connue.
pub fn type_du_nom(nom: &str) -> Option<&'static str> {
    let (racine, ext) = nom.split_once('.')?;
    let sain = racine.len() == 32 && racine.bytes().all(|o| matches!(o, b'0'..=b'9' | b'a'..=b'f'));
    TYPES.iter().find(|(e, _)| sain && *e == ext).map(|(_, t)| *t)
}
