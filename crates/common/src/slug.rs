//! File and folder names derived from user-typed titles.
//!
//! Std-only on purpose: no Unicode tables crate, so the rules below are the
//! whole story and can be read (and tested) in one place.

/// Longest slug we produce. Keeps a series folder plus its book folder and
/// chapter file comfortably under Windows' 260-character `MAX_PATH`.
pub const MAX_SLUG_LEN: usize = 64;

/// Lowercases, transliterates accented Latin letters to ASCII and replaces
/// runs of anything else with a single `-`, trimming leading/trailing dashes.
/// E.g. "Lyra Vance" -> "lyra-vance", "Şehir" -> "sehir",
/// "Babaların Günahları" -> "babalarin-gunahlari".
///
/// The result is plain ASCII so it means the same thing on every file system:
/// no NFC/NFD differences between macOS and the rest, no case-folding
/// surprises (Turkish `I`/`ı`/`İ`/`i`) on case-insensitive volumes, and it
/// survives zips, git and sync tools untouched.
///
/// Scripts with no Latin spelling here (Cyrillic, Greek, CJK, …) drop out, so
/// the result can be empty: callers must handle that (see [`join_slug`]).
pub fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = false;
    for c in input.to_lowercase().chars() {
        if is_combining_mark(c) {
            // "İ".to_lowercase() is "i" + U+0307, and text pasted from macOS
            // may arrive decomposed ("s" + U+0327): the mark belongs to the
            // letter before it, so it must not split the word.
            continue;
        }
        if c.is_ascii_alphanumeric() {
            slug.push(c);
            last_was_dash = false;
        } else if let Some(ascii) = transliterate(c) {
            slug.push_str(ascii);
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    // Every char is ASCII by now, so byte slicing is char slicing.
    let slug = if slug.len() > MAX_SLUG_LEN {
        slug[..MAX_SLUG_LEN].trim_end_matches('-')
    } else {
        slug
    };
    slug.to_string()
}

/// Joins the non-empty parts with `-`, so an empty slug never leaves a
/// leading, trailing or doubled dash: `["", "1a2b3c4d"]` -> `"1a2b3c4d"`,
/// `["3", ""]` -> `"3"`.
pub fn join_slug(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("-")
}

/// Names Windows refuses for a file or folder whatever the extension
/// (`con`, `nul`, `com1`, …). Only matters for a bare slug used as a whole
/// name, like a series folder; slugs with an id suffix can't hit it.
pub fn is_windows_reserved_name(slug: &str) -> bool {
    const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
    let lower = slug.to_ascii_lowercase();
    if RESERVED.contains(&lower.as_str()) {
        return true;
    }
    match lower
        .strip_prefix("com")
        .or_else(|| lower.strip_prefix("lpt"))
    {
        Some(digit) => digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit(),
        None => false,
    }
}

/// U+0300..U+036F, the combining diacritical marks block.
fn is_combining_mark(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

/// ASCII spelling for a lowercase Latin letter with a diacritic. Covers
/// Turkish fully plus the other Latin-1 / Latin Extended-A letters writers
/// are likely to type in a title.
fn transliterate(c: char) -> Option<&'static str> {
    Some(match c {
        // Turkish
        'ç' => "c",
        'ğ' => "g",
        'ı' => "i",
        'ö' => "o",
        'ş' => "s",
        'ü' => "u",
        // Other Latin-1 and Latin Extended-A
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'æ' => "ae",
        'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' | 'ð' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'ĝ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' => "h",
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => "i",
        'ĳ' => "ij",
        'ĵ' => "j",
        'ķ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'œ' => "oe",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ș' | 'š' => "s",
        'ß' => "ss",
        'ţ' | 'ț' | 'ť' | 'ŧ' => "t",
        'þ' => "th",
        'ù' | 'ú' | 'û' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_lowercases_and_dashes_non_alphanumeric_runs() {
        assert_eq!(slugify("Lyra Vance"), "lyra-vance");
        assert_eq!(slugify("  The Obsidian   Gate! "), "the-obsidian-gate");
        assert_eq!(slugify("Book #1: The Awakening"), "book-1-the-awakening");
        assert_eq!(slugify("---already---dashed---"), "already-dashed");
    }

    #[test]
    fn slugify_keeps_turkish_letters_as_ascii() {
        assert_eq!(slugify("Şehir"), "sehir");
        assert_eq!(slugify("Babaların Günahları"), "babalarin-gunahlari");
        assert_eq!(slugify("ÇĞIİÖŞÜ çğıiöşü"), "cgiiosu-cgiiosu");
        assert_eq!(slugify("Işığın Ağıtı"), "isigin-agiti");
        assert_eq!(slugify("Önsöz"), "onsoz");
    }

    #[test]
    fn slugify_does_not_split_on_dotted_capital_i() {
        // "İ".to_lowercase() is "i" followed by U+0307 COMBINING DOT ABOVE.
        assert_eq!(slugify("İstanbul"), "istanbul");
        assert_eq!(slugify("İİ"), "ii");
    }

    #[test]
    fn slugify_treats_decomposed_input_like_composed() {
        // "Şehir" as macOS may hand it over: S + U+0327 COMBINING CEDILLA.
        assert_eq!(slugify("S\u{0327}ehir"), slugify("Şehir"));
        assert_eq!(slugify("Gu\u{0308}nes"), "gunes");
    }

    #[test]
    fn slugify_transliterates_other_latin_letters() {
        assert_eq!(slugify("Crème Brûlée"), "creme-brulee");
        assert_eq!(slugify("Straße"), "strasse");
        assert_eq!(slugify("Łódź"), "lodz");
        assert_eq!(slugify("Ærø"), "aero");
    }

    #[test]
    fn slugify_can_be_empty_for_unsupported_scripts_and_punctuation() {
        assert_eq!(slugify("日本"), "");
        assert_eq!(slugify("Война"), "");
        assert_eq!(slugify("?!…"), "");
        assert_eq!(slugify(""), "");
    }

    #[test]
    fn slugify_caps_length_without_a_trailing_dash() {
        let long = "word ".repeat(40);
        let slug = slugify(&long);
        assert!(slug.len() <= MAX_SLUG_LEN, "{} chars", slug.len());
        assert!(!slug.ends_with('-'));
        assert!(slug.starts_with("word-word"));
    }

    #[test]
    fn join_slug_skips_empty_parts() {
        assert_eq!(
            join_slug(&["lyra-vance", "1a2b3c4d"]),
            "lyra-vance-1a2b3c4d"
        );
        assert_eq!(join_slug(&["", "1a2b3c4d"]), "1a2b3c4d");
        assert_eq!(join_slug(&["3", ""]), "3");
        assert_eq!(join_slug(&["", ""]), "");
    }

    #[test]
    fn detects_windows_reserved_names() {
        for name in ["con", "CON", "prn", "aux", "nul", "com1", "lpt9"] {
            assert!(is_windows_reserved_name(name), "{name}");
        }
        for name in ["console", "com", "com10", "lpt", "sehir", ""] {
            assert!(!is_windows_reserved_name(name), "{name}");
        }
    }
}
