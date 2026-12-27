//! Core logic for a small RU/EN layout switcher.
//!
//! This crate deliberately has no desktop or input-device dependencies. A KDE
//! input adapter can call [`convert_layout`] and [`choose_correction`] later.

/// Supported keyboard layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    English,
    Russian,
}

/// A correction decision for a word typed in the wrong layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Correction {
    Keep,
    Replace(String),
}

/// Convert characters as if the same physical keys were pressed in the other
/// layout. Characters without a known pair pass through unchanged.
pub fn convert_layout(input: &str, from: Layout) -> String {
    input
        .chars()
        .map(|ch| match from {
            Layout::English => english_to_russian(ch).unwrap_or(ch),
            Layout::Russian => russian_to_english(ch).unwrap_or(ch),
        })
        .collect()
}

/// Suggest a correction only when the converted candidate is known and the
/// original is not. This conservative policy avoids guessing without a
/// dictionary or language model.
pub fn choose_correction(
    word: &str,
    typed_in: Layout,
    is_known_word: impl Fn(&str, Layout) -> bool,
) -> Correction {
    let other_layout = match typed_in {
        Layout::English => Layout::Russian,
        Layout::Russian => Layout::English,
    };
    let candidate = convert_layout(word, typed_in);

    if candidate != word
        && is_known_word(&candidate, other_layout)
        && !is_known_word(word, typed_in)
    {
        Correction::Replace(candidate)
    } else {
        Correction::Keep
    }
}

fn english_to_russian(ch: char) -> Option<char> {
    let lower = match ch.to_ascii_lowercase() {
        'q' => 'й', 'w' => 'ц', 'e' => 'у', 'r' => 'к', 't' => 'е',
        'y' => 'н', 'u' => 'г', 'i' => 'ш', 'o' => 'щ', 'p' => 'з',
        '[' => 'х', ']' => 'ъ', 'a' => 'ф', 's' => 'ы', 'd' => 'в',
        'f' => 'а', 'g' => 'п', 'h' => 'р', 'j' => 'о', 'k' => 'л',
        'l' => 'д', ';' => 'ж', '\'' => 'э', 'z' => 'я', 'x' => 'ч',
        'c' => 'с', 'v' => 'м', 'b' => 'и', 'n' => 'т', 'm' => 'ь',
        ',' => 'б', '.' => 'ю', '`' => 'ё', _ => return None,
    };
    Some(if ch.is_ascii_uppercase() { lower.to_uppercase().next()? } else { lower })
}

fn russian_to_english(ch: char) -> Option<char> {
    let lower = match ch.to_lowercase().next()? {
        'й' => 'q', 'ц' => 'w', 'у' => 'e', 'к' => 'r', 'е' => 't',
        'н' => 'y', 'г' => 'u', 'ш' => 'i', 'щ' => 'o', 'з' => 'p',
        'х' => '[', 'ъ' => ']', 'ф' => 'a', 'ы' => 's', 'в' => 'd',
        'а' => 'f', 'п' => 'g', 'р' => 'h', 'о' => 'j', 'л' => 'k',
        'д' => 'l', 'ж' => ';', 'э' => '\'', 'я' => 'z', 'ч' => 'x',
        'с' => 'c', 'м' => 'v', 'и' => 'b', 'т' => 'n', 'ь' => 'm',
        'б' => ',', 'ю' => '.', 'ё' => '`', _ => return None,
    };
    Some(if ch.is_uppercase() { lower.to_ascii_uppercase() } else { lower })
}

