const IRREGULAR_VERBS: [(&str, &str); 37] = [
    ("be", "was"),
    ("become", "became"),
    ("begin", "began"),
    ("break", "broke"),
    ("bring", "brought"),
    ("buy", "bought"),
    ("choose", "chose"),
    ("come", "came"),
    ("do", "did"),
    ("drink", "drank"),
    ("eat", "ate"),
    ("fall", "fell"),
    ("find", "found"),
    ("fly", "flew"),
    ("forget", "forgot"),
    ("get", "got"),
    ("give", "gave"),
    ("go", "went"),
    ("have", "had"),
    ("hear", "heard"),
    ("know", "knew"),
    ("make", "made"),
    ("meet", "met"),
    ("run", "ran"),
    ("say", "said"),
    ("see", "saw"),
    ("sell", "sold"),
    ("send", "sent"),
    ("sing", "sang"),
    ("sit", "sat"),
    ("speak", "spoke"),
    ("stand", "stood"),
    ("take", "took"),
    ("teach", "taught"),
    ("tell", "told"),
    ("think", "thought"),
    ("write", "wrote"),
];

/// The past tense of an English verb, as the PHP package's `Helpers::convertToPastTense` forms it.
pub fn past_tense(word: &str) -> String {
    if let Some((_, past)) = IRREGULAR_VERBS.iter().find(|(verb, _)| *verb == word) {
        return (*past).into();
    }

    match word.chars().last() {
        Some('e') => format!("{word}d"),
        Some(last @ ('a' | 'i' | 'o' | 'u' | 'l' | 'r' | 'n')) => format!("{word}{last}ed"),
        _ => format!("{word}ed"),
    }
}

#[cfg(test)]
mod tests {
    use super::past_tense;

    #[test]
    fn it_forms_the_past_tense() {
        assert_eq!(past_tense("save"), "saved");
        assert_eq!(past_tense("react"), "reacted");
        assert_eq!(past_tense("vote"), "voted");
        assert_eq!(past_tense("give"), "gave");
        assert_eq!(past_tense("star"), "starred");
    }
}
