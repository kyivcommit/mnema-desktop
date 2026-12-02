//! Language of a question: script first, then whatlang, then context.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lang {
    pub code: &'static str,
    pub name: &'static str,
}

pub const UK: Lang = Lang {
    code: "uk",
    name: "Ukrainian",
};
const RU: Lang = Lang {
    code: "ru",
    name: "Russian",
};
pub const EN: Lang = Lang {
    code: "en",
    name: "English",
};

pub fn detect(question: &str, previous: Option<Lang>, system: Option<&str>) -> Lang {
    if has_cyrillic_word(question) {
        return cyrillic(question, previous, system);
    }
    if ascii_letters(question) >= 8 {
        return latin(question);
    }
    if let Some(p) = previous {
        return p;
    }
    system.and_then(from_locale).unwrap_or(EN)
}

/// Ukrainian or Russian: a letter only one of them has, then a question word only one has, then
/// whatlang between the two when it is sure, then the previous question's, then the system's, then
/// whatlang's guess. whatlang is rarely sure on a short question, which is why a letterless one
/// once always came back Ukrainian. A wrong `previous` carries over until a letter, a word or a
/// sure guess overrides it.
fn cyrillic(q: &str, previous: Option<Lang>, system: Option<&str>) -> Lang {
    if q.chars().any(|c| "іїєґІЇЄҐ".contains(c)) {
        return UK;
    }
    if q.chars().any(|c| "ыэъёЫЭЪЁ".contains(c)) {
        return RU;
    }
    // Question words only one of the two has; a short question rarely lacks one.
    let has = |list: &[&str]| words(q).any(|w| list.contains(&w.to_lowercase().as_str()));
    let uk_word = has(&[
        "хто",
        "що",
        "це",
        "як",
        "де",
        "чи",
        "чому",
        "навіщо",
        "або",
        "скільки",
        "який",
        "яка",
        "яке",
    ]);
    let ru_word = has(&[
        "кто",
        "что",
        "как",
        "где",
        "ли",
        "почему",
        "зачем",
        "или",
        "сколько",
        "какой",
        "какая",
        "какое",
        "какие",
        "когда",
    ]);
    if uk_word != ru_word {
        return if uk_word { UK } else { RU };
    }
    let guess = whatlang::Detector::with_allowlist(vec![whatlang::Lang::Ukr, whatlang::Lang::Rus])
        .detect(q)
        .map(|i| {
            (
                if i.lang() == whatlang::Lang::Rus {
                    RU
                } else {
                    UK
                },
                i.is_reliable(),
            )
        });
    if let Some((lang, true)) = guess {
        return lang;
    }
    let either = |l: &Lang| *l == UK || *l == RU;
    previous
        .filter(either)
        .or_else(|| system.and_then(from_locale).filter(either))
        .unwrap_or(guess.map_or(UK, |(lang, _)| lang))
}

const LATIN: [(whatlang::Lang, Lang); 6] = [
    (whatlang::Lang::Eng, EN),
    (
        whatlang::Lang::Deu,
        Lang {
            code: "de",
            name: "German",
        },
    ),
    (
        whatlang::Lang::Fra,
        Lang {
            code: "fr",
            name: "French",
        },
    ),
    (
        whatlang::Lang::Spa,
        Lang {
            code: "es",
            name: "Spanish",
        },
    ),
    (
        whatlang::Lang::Ita,
        Lang {
            code: "it",
            name: "Italian",
        },
    ),
    (
        whatlang::Lang::Pol,
        Lang {
            code: "pl",
            name: "Polish",
        },
    ),
];

/// whatlang inside the Latin allowlist; unsure means English.
fn latin(q: &str) -> Lang {
    let detector = whatlang::Detector::with_allowlist(LATIN.iter().map(|(w, _)| *w).collect());
    detector
        .detect(q)
        .filter(|i| i.is_reliable())
        .and_then(|i| LATIN.iter().find(|(w, _)| *w == i.lang()))
        .map_or(EN, |(_, l)| *l)
}

/// Letters in ASCII-only words of 2+ letters. Words like `café` do not count and Greek or CJK
/// text counts nothing, so it falls through to `previous`; the probe this follows does the same.
fn ascii_letters(q: &str) -> usize {
    words(q).filter(|w| w.is_ascii()).map(str::len).sum()
}

/// A word of 2+ letters, all of them Cyrillic.
fn has_cyrillic_word(q: &str) -> bool {
    words(q).any(|w| w.chars().all(|c| ('\u{400}'..='\u{4FF}').contains(&c)))
}

fn words(q: &str) -> impl Iterator<Item = &str> {
    q.split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 2)
}

/// `de-DE` / `de_DE.UTF-8` -> German, if it is one of the languages we know.
fn from_locale(locale: &str) -> Option<Lang> {
    let tag = locale.split(['-', '_', '.']).next()?.to_ascii_lowercase();
    [UK, RU]
        .into_iter()
        .chain(LATIN.map(|(_, l)| l))
        .find(|l| l.code == tag)
}
