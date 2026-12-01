//! The book languages Metadata offers: BCP 47 tags (what `dc:language`
//! holds), each named in its own language so no UI translation is needed,
//! plus its English name for searching. Plain tags ("en") stay beside the
//! regional ones ("en-US", "en-GB"): many books carry only the language.

pub struct BookLang {
    pub tag: &'static str,
    /// The language's name in itself.
    pub name: &'static str,
    /// English name, matched by the filter only.
    pub english: &'static str,
}

const fn l(tag: &'static str, name: &'static str, english: &'static str) -> BookLang {
    BookLang { tag, name, english }
}

/// Sorted by tag, so a language's regions follow it.
pub const BOOK_LANGS: &[BookLang] = &[
    l("af", "Afrikaans", "Afrikaans"),
    l("am", "አማርኛ", "Amharic"),
    l("ar", "العربية", "Arabic"),
    l("ar-EG", "العربية (مصر)", "Arabic (Egypt)"),
    l("ar-SA", "العربية (السعودية)", "Arabic (Saudi Arabia)"),
    l("az", "Azərbaycan", "Azerbaijani"),
    l("be", "Беларуская", "Belarusian"),
    l("bg", "Български", "Bulgarian"),
    l("bn", "বাংলা", "Bengali"),
    l("bo", "བོད་སྐད་", "Tibetan"),
    l("bs", "Bosanski", "Bosnian"),
    l("ca", "Català", "Catalan"),
    l("cs", "Čeština", "Czech"),
    l("cy", "Cymraeg", "Welsh"),
    l("da", "Dansk", "Danish"),
    l("de", "Deutsch", "German"),
    l("de-AT", "Deutsch (Österreich)", "German (Austria)"),
    l("de-CH", "Deutsch (Schweiz)", "German (Switzerland)"),
    l("de-DE", "Deutsch (Deutschland)", "German (Germany)"),
    l("el", "Ελληνικά", "Greek"),
    l("en", "English", "English"),
    l("en-AU", "English (Australia)", "English (Australia)"),
    l("en-CA", "English (Canada)", "English (Canada)"),
    l("en-GB", "English (United Kingdom)", "English (British)"),
    l("en-IE", "English (Ireland)", "English (Ireland)"),
    l("en-IN", "English (India)", "English (India)"),
    l("en-NZ", "English (New Zealand)", "English (New Zealand)"),
    l("en-US", "English (United States)", "English (American)"),
    l("en-ZA", "English (South Africa)", "English (South Africa)"),
    l("eo", "Esperanto", "Esperanto"),
    l("es", "Español", "Spanish"),
    l(
        "es-419",
        "Español (Latinoamérica)",
        "Spanish (Latin America)",
    ),
    l("es-AR", "Español (Argentina)", "Spanish (Argentina)"),
    l("es-ES", "Español (España)", "Spanish (Spain)"),
    l("es-MX", "Español (México)", "Spanish (Mexico)"),
    l("et", "Eesti", "Estonian"),
    l("eu", "Euskara", "Basque"),
    l("fa", "فارسی", "Persian"),
    l("fi", "Suomi", "Finnish"),
    l("fil", "Filipino", "Filipino"),
    l("fo", "Føroyskt", "Faroese"),
    l("fr", "Français", "French"),
    l("fr-BE", "Français (Belgique)", "French (Belgium)"),
    l("fr-CA", "Français (Canada)", "French (Canada)"),
    l("fr-CH", "Français (Suisse)", "French (Switzerland)"),
    l("fr-FR", "Français (France)", "French (France)"),
    l("fy", "Frysk", "Frisian"),
    l("ga", "Gaeilge", "Irish"),
    l("gd", "Gàidhlig", "Scottish Gaelic"),
    l("gl", "Galego", "Galician"),
    l("grc", "Ἀρχαία ἑλληνική", "Ancient Greek"),
    l("gu", "ગુજરાતી", "Gujarati"),
    l("he", "עברית", "Hebrew"),
    l("hi", "हिन्दी", "Hindi"),
    l("hr", "Hrvatski", "Croatian"),
    l("hu", "Magyar", "Hungarian"),
    l("hy", "Հայերեն", "Armenian"),
    l("id", "Bahasa Indonesia", "Indonesian"),
    l("is", "Íslenska", "Icelandic"),
    l("it", "Italiano", "Italian"),
    l("it-CH", "Italiano (Svizzera)", "Italian (Switzerland)"),
    l("ja", "日本語", "Japanese"),
    l("ka", "ქართული", "Georgian"),
    l("kk", "Қазақ тілі", "Kazakh"),
    l("km", "ខ្មែរ", "Khmer"),
    l("kn", "ಕನ್ನಡ", "Kannada"),
    l("ko", "한국어", "Korean"),
    l("ku", "Kurdî", "Kurdish"),
    l("ky", "Кыргызча", "Kyrgyz"),
    l("la", "Latina", "Latin"),
    l("lb", "Lëtzebuergesch", "Luxembourgish"),
    l("lo", "ລາວ", "Lao"),
    l("lt", "Lietuvių", "Lithuanian"),
    l("lv", "Latviešu", "Latvian"),
    l("mk", "Македонски", "Macedonian"),
    l("ml", "മലയാളം", "Malayalam"),
    l("mn", "Монгол", "Mongolian"),
    l("mr", "मराठी", "Marathi"),
    l("ms", "Bahasa Melayu", "Malay"),
    l("mt", "Malti", "Maltese"),
    l("my", "မြန်မာ", "Burmese"),
    l("nb", "Norsk bokmål", "Norwegian Bokmål"),
    l("ne", "नेपाली", "Nepali"),
    l("nl", "Nederlands", "Dutch"),
    l("nl-BE", "Nederlands (België)", "Dutch (Belgium, Flemish)"),
    l("nl-NL", "Nederlands (Nederland)", "Dutch (Netherlands)"),
    l("nn", "Norsk nynorsk", "Norwegian Nynorsk"),
    l("no", "Norsk", "Norwegian"),
    l("ota", "لسان عثمانى", "Ottoman Turkish"),
    l("pa", "ਪੰਜਾਬੀ", "Punjabi"),
    l("pl", "Polski", "Polish"),
    l("ps", "پښتو", "Pashto"),
    l("pt", "Português", "Portuguese"),
    l("pt-BR", "Português (Brasil)", "Portuguese (Brazil)"),
    l("pt-PT", "Português (Portugal)", "Portuguese (Portugal)"),
    l("ro", "Română", "Romanian"),
    l("ru", "Русский", "Russian"),
    l("sa", "संस्कृतम्", "Sanskrit"),
    l("si", "සිංහල", "Sinhala"),
    l("sk", "Slovenčina", "Slovak"),
    l("sl", "Slovenščina", "Slovenian"),
    l("sq", "Shqip", "Albanian"),
    l("sr", "Српски", "Serbian"),
    l("sr-Latn", "Srpski (latinica)", "Serbian (Latin)"),
    l("sv", "Svenska", "Swedish"),
    l("sw", "Kiswahili", "Swahili"),
    l("ta", "தமிழ்", "Tamil"),
    l("te", "తెలుగు", "Telugu"),
    l("tg", "Тоҷикӣ", "Tajik"),
    l("th", "ไทย", "Thai"),
    l("tk", "Türkmen", "Turkmen"),
    l("tr", "Türkçe", "Turkish"),
    l("tt", "Татар", "Tatar"),
    l("ug", "ئۇيغۇرچە", "Uyghur"),
    l("uk", "Українська", "Ukrainian"),
    l("ur", "اردو", "Urdu"),
    l("uz", "Oʻzbek", "Uzbek"),
    l("vi", "Tiếng Việt", "Vietnamese"),
    l("yi", "ייִדיש", "Yiddish"),
    l("zh", "中文", "Chinese"),
    l("zh-Hans", "中文（简体）", "Chinese (Simplified)"),
    l("zh-Hant", "中文（繁體）", "Chinese (Traditional)"),
];

/// The entry for a tag, ignoring case ("en-us" is en-US).
pub fn find(tag: &str) -> Option<&'static BookLang> {
    let t = tag.trim();
    BOOK_LANGS.iter().find(|b| b.tag.eq_ignore_ascii_case(t))
}

/// The entries the filter text matches (tag, own name or English name).
pub fn matching(filter: &str) -> Vec<&'static BookLang> {
    let q = filter.trim().to_lowercase();
    BOOK_LANGS
        .iter()
        .filter(|b| {
            q.is_empty()
                || b.tag.to_lowercase().starts_with(&q)
                || b.name.to_lowercase().contains(&q)
                || b.english.to_lowercase().contains(&q)
        })
        .collect()
}

/// A well-formed language tag in shape (primary 2–3 letters, then subtags of
/// 1–8 letters or digits): what a typed value must look like to be used.
pub fn well_formed(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let first = parts.next().unwrap_or("");
    (2..=3).contains(&first.len())
        && first.chars().all(|c| c.is_ascii_alphabetic())
        && parts.all(|p| (1..=8).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_is_sorted_unique_and_well_formed() {
        for w in BOOK_LANGS.windows(2) {
            assert!(w[0].tag < w[1].tag, "{} before {}", w[0].tag, w[1].tag);
        }
        for b in BOOK_LANGS {
            assert!(well_formed(b.tag), "{}", b.tag);
        }
    }

    #[test]
    fn finds_and_filters() {
        assert_eq!(find("en-us").unwrap().tag, "en-US");
        assert!(find("x-none").is_none());
        let en: Vec<_> = matching("british").iter().map(|b| b.tag).collect();
        assert_eq!(en, ["en-GB"]);
        assert!(matching("türk").iter().any(|b| b.tag == "tr"));
        assert_eq!(matching("").len(), BOOK_LANGS.len());
        assert!(well_formed("en-GB") && well_formed("es-419") && well_formed("zh-Hant"));
        assert!(!well_formed("e") && !well_formed("english") && !well_formed("en_GB"));
    }
}
