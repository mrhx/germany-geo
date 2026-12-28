//! German place-name matching, including umlauts and spelling variants.

pub(crate) fn compare(name: &str, query: &str, allow_spelling_variants: bool) -> bool {
    if name.is_ascii() && query.is_ascii() {
        return name.eq_ignore_ascii_case(query);
    }

    let mut name = name.chars().flat_map(char::to_lowercase).rev();
    let mut query = query.chars().flat_map(char::to_lowercase).rev();
    if !allow_spelling_variants {
        return name.eq(query);
    }

    // Work backwards so Brüel's own e matches before the optional e in ue.
    name.all(|letter| {
        let Some(input) = query.next() else {
            return false;
        };
        match (letter, input) {
            ('ä', 'a') | ('ö', 'o') | ('ü', 'u') => true,
            ('ä', 'e') => query.next() == Some('a'),
            ('ö', 'e') => query.next() == Some('o'),
            ('ü', 'e') => query.next() == Some('u'),
            ('ß', 's') => query.next() == Some('s'),
            _ => letter == input,
        }
    }) && query.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::compare;

    #[test]
    fn both_modes_ignore_case() {
        for (name, query) in [
            ("Aachen", "aACHEN"),
            ("Märkische Höhe", "MÄRKISCHE HÖHE"),
            ("Lübeck", "LÜBECK"),
            ("Groß-Gerau", "GROẞ-GERAU"),
        ] {
            assert!(compare(name, query, false), "{name} / {query}");
            assert!(compare(name, query, true), "{name} / {query}");
        }
    }

    #[test]
    fn only_search_accepts_spelling_variants() {
        for (name, query) in [
            ("Märkisch Linden", "Markisch Linden"),
            ("Märkische Höhe", "Maerkische Hohe"),
            ("Bad Tölz", "BAD TOELZ"),
            ("Köln", "Koln"),
            ("Düsseldorf", "Dusseldorf"),
            ("Lübeck", "LUEBECK"),
            ("Groß-Gerau", "GROSS-GERAU"),
            ("Brüel", "Bruel"),
            ("Brüel", "Brueel"),
        ] {
            assert!(!compare(name, query, false), "{name} / {query}");
            assert!(compare(name, query, true), "{name} / {query}");
        }
    }

    #[test]
    fn strict_lookup_distinguishes_munster_from_muenster() {
        assert!(compare("Munster", "Munster", false));
        assert!(!compare("Münster", "Munster", false));
        assert!(compare("Munster", "Munster", true));
        assert!(compare("Münster", "Munster", true));
        assert!(!compare("Munster", "Münster", true));
    }

    #[test]
    fn both_modes_reject_incomplete_or_incorrect_spellings() {
        for (name, query) in [
            ("Brüel", "Brul"),
            ("Brüel", "Brueeel"),
            ("Groß-Gerau", "Gros-Gerau"),
            ("Köln", "Kueln"),
            ("Köln", "Köln "),
            ("Bad Tölz", "Tölz"),
            ("Lübeck", ""),
        ] {
            assert!(!compare(name, query, false), "{name} / {query}");
            assert!(!compare(name, query, true), "{name} / {query}");
        }
    }
}
