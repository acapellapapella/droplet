use droplet::search::*;

fn score(name: &str, extra: &str, query: &str) -> Option<u32> {
    SearchKeys::new(name, extra).score(&Query::new(query))
}

#[test]
fn token_scores() {
    assert_eq!(score("Firefox", "", "fire"), Some(0));
    assert_eq!(score("GNU Image Manipulation", "", "image"), Some(1));
    assert_eq!(score("LibreOffice-Writer", "", "writer"), Some(1));
    assert_eq!(score("Firefox", "", "fox"), Some(2));
    assert_eq!(score("Firefox", "web browser", "browser"), Some(3));
    assert_eq!(score("Firefox", "", "chrome"), None);
}

#[test]
fn all_tokens_must_match() {
    assert_eq!(
        score("GNU Image Manipulation", "gimp", "gnu  gimp"),
        Some(3)
    );
    assert_eq!(score("GNU Image Manipulation", "", "gnu xyz"), None);
    assert_eq!(score("Anything", "", "   "), Some(0));
}

#[test]
fn word_start_after_punctuation() {
    assert_eq!(score("xab-ab", "", "ab"), Some(1));
}

#[test]
fn folds_case_and_unicode() {
    assert_eq!(score("ÉDITEUR", "", "éd"), Some(0));
    assert_eq!(score("Telegram", "", "TELE"), Some(0));
}

#[test]
fn swaps_layouts() {
    assert_eq!(swap_layout("ыеуфь"), "steam");
    assert_eq!(swap_layout("steam"), "ыеуфь");
    assert_eq!(swap_layout("ё1 "), "`1 ");
}
