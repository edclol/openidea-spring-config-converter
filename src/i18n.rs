//! Plugin language.
//!
//! Manifest text is written in **English** and translated by the IDE from
//! `locales/zh-CN.json` (English source → translation). Text the plugin builds
//! itself (notifications, error messages) is not translated by the IDE: it uses
//! the same catalog, embedded with `include_str!`, and `host::locale()` to pick
//! the language. English is the default; any `zh*` locale selects Chinese.

use openidea_plugin::host;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const ZH_CN: &str = include_str!("../locales/zh-CN.json");

fn catalog() -> &'static BTreeMap<String, String> {
    static CATALOG: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(ZH_CN).unwrap_or_default())
}

fn chinese() -> bool {
    host::locale().to_ascii_lowercase().starts_with("zh")
}

/// Translate a plain string. Text without a catalog entry stays English.
pub fn t(en: &str) -> String {
    if chinese() {
        catalog().get(en).cloned().unwrap_or_else(|| en.into())
    } else {
        en.into()
    }
}

/// Translate a string with `{name}` placeholders.
pub fn tf(en: &str, args: &[(&str, &str)]) -> String {
    let mut out = t(en);
    for (key, value) in args {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;

    #[test]
    fn catalog_is_valid_json() {
        let parsed: BTreeMap<String, String> = serde_json::from_str(ZH_CN).expect("zh-CN.json");
        assert!(!parsed.is_empty());
    }

    #[test]
    fn english_is_the_default() {
        let _host = MockHost::install();
        assert_eq!(t("Spring Config Converter"), "Spring Config Converter");
        assert_eq!(
            tf("Generated {file}", &[("file", "application.yml")]),
            "Generated application.yml"
        );
    }

    #[test]
    fn follows_a_chinese_locale() {
        let host = MockHost::install();
        host.set_locale("zh-CN");
        assert_eq!(t("Spring Config Converter"), "Spring 配置转换");
        assert_eq!(
            tf("Generated {file}", &[("file", "application.yml")]),
            "已生成 application.yml"
        );
    }

    /// String literals passed to `i18n::t(` / `i18n::tf(` in a source file.
    fn literals_in(source: &str) -> Vec<String> {
        let mut found = Vec::new();
        for marker in ["i18n::t(", "i18n::tf("] {
            for (at, _) in source.match_indices(marker) {
                let rest = source[at + marker.len()..].trim_start();
                let Some(body) = rest.strip_prefix('"') else { continue };
                let mut text = String::new();
                let mut chars = body.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => text.push(chars.next().unwrap_or('\\')),
                        c => text.push(c),
                    }
                }
                found.push(text);
            }
        }
        found
    }

    #[test]
    fn every_text_has_a_chinese_translation() {
        let mut texts = literals_in(include_str!("lib.rs"));
        texts.extend(literals_in(include_str!("converter.rs")));
        for line in include_str!("../plugin.toml").lines() {
            for key in ["description", "change-notes", "title", "category", "submenu"] {
                if let Some(value) = line.strip_prefix(&format!("{key} = \"")) {
                    texts.push(value.trim_end_matches('"').to_string());
                }
            }
        }
        assert!(texts.len() > 20, "scanner found only {} texts", texts.len());
        let missing: Vec<_> = texts.iter().filter(|text| !catalog().contains_key(*text)).collect();
        assert!(missing.is_empty(), "missing zh-CN entries: {missing:?}");
    }

    #[test]
    fn escape_errors_translate_with_their_backslash() {
        let host = MockHost::install();
        host.set_locale("zh-CN");
        assert_eq!(
            tf("Not enough hex digits in \\{kind} escape", &[("kind", "u")]),
            "\\u 转义的十六进制位数不足"
        );
    }

    #[test]
    fn unknown_text_falls_back_to_english() {
        let host = MockHost::install();
        host.set_locale("zh-CN");
        assert_eq!(t("Not in the catalog"), "Not in the catalog");
    }
}
