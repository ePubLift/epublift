//! The UI's languages: one Fluent file per language under `locales/`, embedded.
//! Every file holds exactly the message ids of `en.ftl` (a test checks it), so
//! there is no English fallback at run time.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub struct Lang {
    pub code: &'static str,
    /// The language's own name.
    pub name: &'static str,
    src: &'static str,
}

/// The same 20 languages as the web app, in its order.
pub const LANGS: [Lang; 20] = [
    Lang {
        code: "en",
        name: "English",
        src: include_str!("../locales/en.ftl"),
    },
    Lang {
        code: "es",
        name: "Español",
        src: include_str!("../locales/es.ftl"),
    },
    Lang {
        code: "tr",
        name: "Türkçe",
        src: include_str!("../locales/tr.ftl"),
    },
    Lang {
        code: "de",
        name: "Deutsch",
        src: include_str!("../locales/de.ftl"),
    },
    Lang {
        code: "fr",
        name: "Français",
        src: include_str!("../locales/fr.ftl"),
    },
    Lang {
        code: "pt",
        name: "Português",
        src: include_str!("../locales/pt.ftl"),
    },
    Lang {
        code: "it",
        name: "Italiano",
        src: include_str!("../locales/it.ftl"),
    },
    Lang {
        code: "nl",
        name: "Nederlands",
        src: include_str!("../locales/nl.ftl"),
    },
    Lang {
        code: "pl",
        name: "Polski",
        src: include_str!("../locales/pl.ftl"),
    },
    Lang {
        code: "cs",
        name: "Čeština",
        src: include_str!("../locales/cs.ftl"),
    },
    Lang {
        code: "sv",
        name: "Svenska",
        src: include_str!("../locales/sv.ftl"),
    },
    Lang {
        code: "ro",
        name: "Română",
        src: include_str!("../locales/ro.ftl"),
    },
    Lang {
        code: "hu",
        name: "Magyar",
        src: include_str!("../locales/hu.ftl"),
    },
    Lang {
        code: "id",
        name: "Bahasa Indonesia",
        src: include_str!("../locales/id.ftl"),
    },
    Lang {
        code: "vi",
        name: "Tiếng Việt",
        src: include_str!("../locales/vi.ftl"),
    },
    Lang {
        code: "ru",
        name: "Русский",
        src: include_str!("../locales/ru.ftl"),
    },
    Lang {
        code: "uk",
        name: "Українська",
        src: include_str!("../locales/uk.ftl"),
    },
    Lang {
        code: "ja",
        name: "日本語",
        src: include_str!("../locales/ja.ftl"),
    },
    Lang {
        code: "ko",
        name: "한국어",
        src: include_str!("../locales/ko.ftl"),
    },
    Lang {
        code: "zh",
        name: "中文",
        src: include_str!("../locales/zh.ftl"),
    },
];

/// One argument to a message.
pub enum Arg<'a> {
    /// A count: drives plural forms.
    N(i64),
    /// Already formatted text (a decimal number, a version, a name).
    S(&'a str),
}

pub struct I18n {
    pub code: &'static str,
    bundle: FluentBundle<FluentResource>,
}

impl I18n {
    /// `code` is one of [`LANGS`]; anything else gets English.
    pub fn new(code: &str) -> Self {
        let lang = LANGS.iter().find(|l| l.code == code).unwrap_or(&LANGS[0]);
        let id: LanguageIdentifier = lang.code.parse().expect("language code");
        let mut bundle = FluentBundle::new(vec![id]);
        // No Unicode isolation marks around arguments: egui would draw them.
        bundle.set_use_isolating(false);
        let res = FluentResource::try_new(lang.src.to_string()).expect("valid .ftl");
        bundle.add_resource(res).expect("unique ids");
        I18n {
            code: lang.code,
            bundle,
        }
    }

    pub fn t(&self, id: &str) -> String {
        self.ta(id, &[])
    }

    pub fn ta(&self, id: &str, args: &[(&str, Arg)]) -> String {
        // An error the app shows, kept for Settings › Report a problem.
        if let Some((_, Arg::S(reason))) = args.iter().find(|(k, _)| *k == "reason") {
            crate::diag::error(id, reason);
        }
        let Some(msg) = self.bundle.get_message(id) else {
            return id.to_string();
        };
        let Some(pattern) = msg.value() else {
            return id.to_string();
        };
        let mut fa = FluentArgs::new();
        for (k, v) in args {
            match v {
                Arg::N(n) => fa.set(*k, FluentValue::from(*n)),
                Arg::S(s) => fa.set(*k, FluentValue::from(*s)),
            }
        }
        let mut errors = vec![];
        self.bundle
            .format_pattern(pattern, Some(&fa), &mut errors)
            .into_owned()
    }

    /// Upper case by the language's rules: Turkish and Azeri keep the dot
    /// (i → İ, ı → I), which `str::to_uppercase` does not.
    pub fn upper(&self, s: &str) -> String {
        upper(self.code, s)
    }

    /// A decimal with `places` digits and the language's decimal sign.
    pub fn dec(&self, x: f64, places: usize) -> String {
        let s = format!("{x:.places$}");
        if uses_comma(self.code) {
            s.replace('.', ",")
        } else {
            s
        }
    }
}

pub fn upper(code: &str, s: &str) -> String {
    if matches!(code, "tr" | "az") {
        s.chars()
            .map(|c| match c {
                'i' => "İ".to_string(),
                'ı' => "I".to_string(),
                c => c.to_uppercase().collect(),
            })
            .collect()
    } else {
        s.to_uppercase()
    }
}

fn uses_comma(code: &str) -> bool {
    matches!(
        code,
        "es" | "tr"
            | "de"
            | "fr"
            | "pt"
            | "it"
            | "nl"
            | "pl"
            | "cs"
            | "sv"
            | "ro"
            | "hu"
            | "id"
            | "vi"
            | "ru"
            | "uk"
    )
}

/// The system's language if we have it, else English.
pub fn system_code() -> &'static str {
    let loc = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    let primary = loc.split(['-', '_']).next().unwrap_or("");
    LANGS
        .iter()
        .find(|l| l.code == primary)
        .map(|l| l.code)
        .unwrap_or("en")
}

pub fn name_of(code: &str) -> &'static str {
    LANGS
        .iter()
        .find(|l| l.code == code)
        .map(|l| l.name)
        .unwrap_or("English")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn ids(src: &str) -> BTreeSet<String> {
        src.lines()
            .filter(|l| !l.starts_with([' ', '#', '*', '[', '}']) && l.contains(" ="))
            .map(|l| l.split(" =").next().unwrap().trim().to_string())
            .collect()
    }

    #[test]
    fn every_language_has_every_message_and_parses() {
        let en = ids(LANGS[0].src);
        assert!(en.len() > 50);
        for l in &LANGS {
            let got = ids(l.src);
            let missing: Vec<_> = en.difference(&got).collect();
            let extra: Vec<_> = got.difference(&en).collect();
            assert!(
                missing.is_empty() && extra.is_empty(),
                "{}: missing {missing:?} extra {extra:?}",
                l.code
            );
            FluentResource::try_new(l.src.to_string())
                .unwrap_or_else(|e| panic!("{}: {:?}", l.code, e.1));
            // Every message formats without errors for typical arguments.
            let i = I18n::new(l.code);
            for id in &en {
                let msg = i.bundle.get_message(id).unwrap();
                let mut errs = vec![];
                let mut a = FluentArgs::new();
                for k in [
                    "n", "done", "total", "errors", "warnings", "shown", "new", "changed",
                    "folders",
                ] {
                    a.set(k, FluentValue::from(3));
                }
                for k in [
                    "secs", "ms", "mb", "version", "name", "file", "reason", "kb", "fields", "tag",
                    "d", "dd", "m", "mm", "month", "y", "isbn", "provider", "s", "f", "field",
                    "files", "kinds", "mode", "folder", "digit",
                ] {
                    a.set(k, FluentValue::from("1"));
                }
                i.bundle
                    .format_pattern(msg.value().unwrap(), Some(&a), &mut errs);
                assert!(errs.is_empty(), "{} {id}: {errs:?}", l.code);
            }
        }
    }

    #[test]
    fn turkish_upper_case_keeps_the_dot() {
        assert_eq!(
            upper("tr", "dil · kitaplar · ışık"),
            "DİL · KİTAPLAR · IŞIK"
        );
        assert_eq!(upper("en", "file"), "FILE");
    }

    #[test]
    fn plurals_follow_the_language() {
        let en = I18n::new("en");
        assert_eq!(en.ta("missing", &[("n", Arg::N(1))]), "1 field missing");
        assert_eq!(en.ta("missing", &[("n", Arg::N(2))]), "2 fields missing");
        let ru = I18n::new("ru");
        let (one, few, many) = (
            ru.ta("missing", &[("n", Arg::N(1))]),
            ru.ta("missing", &[("n", Arg::N(3))]),
            ru.ta("missing", &[("n", Arg::N(5))]),
        );
        // Compare the words, not the numbers: three distinct forms.
        let w = |s: &str| {
            s.chars()
                .filter(|c| !c.is_ascii_digit())
                .collect::<String>()
        };
        assert!(
            w(&one) != w(&few) && w(&few) != w(&many),
            "{one} / {few} / {many}"
        );
    }

    #[test]
    fn months_beside_a_day() {
        for l in &LANGS {
            let i = I18n::new(l.code);
            for id in ["cal-months", "cal-months-day"] {
                assert_eq!(i.t(id).split(' ').count(), 12, "{} {id}", l.code);
            }
        }
        let nov = |code: &str| {
            let all = I18n::new(code).t("cal-months-day");
            all.split(' ').nth(10).unwrap().to_string()
        };
        assert_eq!(nov("tr"), "Kasım");
        assert_eq!(nov("pl"), "listopada");
    }

    #[test]
    fn decimals_use_the_language_sign() {
        assert_eq!(I18n::new("tr").dec(3.54, 1), "3,5");
        assert_eq!(I18n::new("ja").dec(3.54, 1), "3.5");
    }
}
