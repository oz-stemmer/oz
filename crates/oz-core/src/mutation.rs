use crate::harmony::syllable_count;

/// Apply the Turkish final-consonant voicing alternation to the last character
/// of `stem`, returning the mutated form.
///
/// Rules (applied after suffix stripping):
///   p → b,  ç → c,  t → d,  k → ğ  (polysyllabic) / g (monosyllabic)
///
/// The reverse direction (b→p, etc.) is handled during suffix matching when the
/// FSM detects a voicing-assimilation allomorph.
pub fn apply_final_mutation(stem: &str) -> String {
    if stem.is_empty() {
        return stem.to_owned();
    }

    let syllables = syllable_count(stem);

    // Find the byte offset of the last char so we can replace it.
    let last_char_start = stem.char_indices().last().map(|(i, _)| i).unwrap_or(0);
    let last_char = stem.chars().last().unwrap();

    let replacement: Option<&str> = match last_char {
        'p' => Some("b"),
        'ç' => Some("c"),
        't' => Some("d"),
        // k → ğ only in polysyllabic stems; monosyllabic keeps k (e.g. "tek")
        'k' if syllables >= 2 => Some("ğ"),
        _ => None,
    };

    match replacement {
        Some(r) => format!("{}{}", &stem[..last_char_start], r),
        None => stem.to_owned(),
    }
}

/// Reverse: given a surface consonant in the suffixed form, recover the
/// citation-form final consonant (used by the FSM when it sees a voiced
/// initial consonant on the suffix).
pub fn devoice_final(c: char) -> Option<char> {
    match c {
        'b' => Some('p'),
        'c' => Some('ç'),
        'd' => Some('t'),
        'ğ' => Some('k'),
        _ => None,
    }
}

/// Normalize a stripped stem to its citation form by devoicing the final consonant.
/// b→p, c→ç, d→t, ğ→k — the reverse of `apply_final_mutation`.
///
/// A one-syllable stem keeps its ğ: k turns into ğ in words of two or more syllables
/// (çocuk → çocuğu, but ok → oku), so a one-syllable stem that ends in ğ nearly always has
/// ğ in its citation form (dağ, bağ, çağ, sağ, yağ). The two common exceptions, çok → çoğu
/// and gök → göğe, are handled by name.
pub fn devoice_stem(stem: &str) -> String {
    if stem.is_empty() {
        return stem.to_owned();
    }
    let last_char = stem.chars().last().unwrap();
    // After n, k turns into g, not ğ (renk → rengi, denk → dengi, ahenk → ahengi). Only
    // -eng is restored: loanwords keep a final ng (miting, holding, ring, gong).
    if stem.ends_with("eng") {
        return format!("{}k", &stem[..stem.len() - 1]);
    }
    if last_char == 'ğ' && syllable_count(stem) < 2 {
        return match stem {
            "çoğ" => "çok".to_owned(),
            "göğ" => "gök".to_owned(),
            _ => stem.to_owned(),
        };
    }
    match devoice_final(last_char) {
        Some(r) => {
            let last_start = stem.char_indices().last().map(|(i, _)| i).unwrap_or(0);
            format!("{}{}", &stem[..last_start], r)
        }
        None => stem.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_voicing() {
        assert_eq!(apply_final_mutation("kitap"), "kitab");
        assert_eq!(apply_final_mutation("ağaç"), "ağac");
        assert_eq!(apply_final_mutation("kanat"), "kanad");
    }

    #[test]
    fn k_polysyllabic() {
        assert_eq!(apply_final_mutation("ayak"), "ayağ");
        assert_eq!(apply_final_mutation("çocuk"), "çocuğ");
    }

    #[test]
    fn k_monosyllabic_unchanged() {
        // "tek", "ak", "ok" — single syllable: k stays
        assert_eq!(apply_final_mutation("tek"), "tek");
        assert_eq!(apply_final_mutation("ok"), "ok");
    }

    #[test]
    fn no_mutation_for_other_consonants() {
        assert_eq!(apply_final_mutation("ev"), "ev");
        assert_eq!(apply_final_mutation("araba"), "araba");
    }

    #[test]
    fn devoice_stem_basic() {
        assert_eq!(devoice_stem("kitab"), "kitap");
        assert_eq!(devoice_stem("ağac"), "ağaç");
        assert_eq!(devoice_stem("kanad"), "kanat");
        assert_eq!(devoice_stem("ayağ"), "ayak");
        // Stems already in citation form are unchanged
        assert_eq!(devoice_stem("kitap"), "kitap");
        assert_eq!(devoice_stem("gel"), "gel");
        assert_eq!(devoice_stem("ev"), "ev");
    }

    #[test]
    fn devoice_eng_to_enk_but_keeps_loanword_ng() {
        assert_eq!(devoice_stem("deng"), "denk"); // dengi
        assert_eq!(devoice_stem("çeleng"), "çelenk"); // çelengi
        assert_eq!(devoice_stem("miting"), "miting"); // mitingi
        assert_eq!(devoice_stem("holding"), "holding");
    }

    #[test]
    fn devoice_keeps_g_breve_in_one_syllable_stems() {
        // bağ+ı, çağ+a, yağ+ı, sağ+a: the ğ is part of the word
        assert_eq!(devoice_stem("bağ"), "bağ");
        assert_eq!(devoice_stem("çağ"), "çağ");
        assert_eq!(devoice_stem("yağ"), "yağ");
        // the two common exceptions: çok → çoğu, gök → göğe
        assert_eq!(devoice_stem("çoğ"), "çok");
        assert_eq!(devoice_stem("göğ"), "gök");
        // two or more syllables: ğ comes from k (bıçağı, yaprağı)
        assert_eq!(devoice_stem("bıçağ"), "bıçak");
        assert_eq!(devoice_stem("yaprağ"), "yaprak");
    }
}
