use i18n_embed::LanguageLoader;
use i18n_embed::fluent::FluentLanguageLoader;
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;
use unic_langid::{LanguageIdentifier, langid};

#[derive(RustEmbed)]
#[folder = "locales"]
struct LocaleAssets;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum UiLanguage {
    // Read old English preferences as Chinese without resetting other settings.
    #[serde(
        rename = "zh-CN",
        alias = "simplified-chinese",
        alias = "zh-cn",
        alias = "en-US",
        alias = "english",
        alias = "en-us"
    )]
    #[default]
    SimplifiedChinese,
}

impl UiLanguage {
    pub(super) const fn available() -> &'static [Self] {
        &[Self::SimplifiedChinese]
    }

    fn language_identifier(self) -> LanguageIdentifier {
        match self {
            Self::SimplifiedChinese => langid!("zh-CN"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Translator {
    loader: &'static FluentLanguageLoader,
}

impl Translator {
    pub(super) fn new(language: UiLanguage) -> Self {
        Self {
            loader: cached_loader(language),
        }
    }

    pub(super) fn text(&self, key: &str) -> String {
        if self.loader.has(key) {
            self.loader.get(key)
        } else {
            key.to_string()
        }
    }

    pub(super) fn text_args(&self, key: &str, args: &[(&str, String)]) -> String {
        if !self.loader.has(key) {
            return key.to_string();
        }
        let args = args
            .iter()
            .map(|(key, value)| (*key, value.clone()))
            .collect();
        self.loader.get_args(key, args)
    }
}

fn cached_loader(language: UiLanguage) -> &'static FluentLanguageLoader {
    static SIMPLIFIED_CHINESE: OnceLock<FluentLanguageLoader> = OnceLock::new();

    match language {
        UiLanguage::SimplifiedChinese => {
            SIMPLIFIED_CHINESE.get_or_init(|| load_translator(language))
        }
    }
}

fn load_translator(language: UiLanguage) -> FluentLanguageLoader {
    let loader =
        FluentLanguageLoader::new("ui", UiLanguage::SimplifiedChinese.language_identifier());
    let languages = [language.language_identifier()];
    let _ = loader.load_languages(&LocaleAssets, &languages);
    loader.set_use_isolating(false);
    loader
}

/// Audits the embedded resources without relying on fallback translations.
pub(super) fn verify_bundled_translations() -> Result<usize, String> {
    let mut expected_ids: Option<BTreeSet<String>> = None;
    for language in UiLanguage::available() {
        let language_id = language.language_identifier();
        let path = format!("{language_id}/ui.ftl");
        let file =
            LocaleAssets::get(&path).ok_or_else(|| format!("Missing bundled locale: {path}"))?;
        let source =
            std::str::from_utf8(&file.data).map_err(|_| format!("Invalid UTF-8 in {path}"))?;
        if source.contains('\u{fffd}') {
            return Err(format!("Replacement character in {path}"));
        }
        let variables: BTreeSet<String> = source
            .split('$')
            .skip(1)
            .map(|tail| {
                tail.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                    .collect()
            })
            .filter(|name: &String| !name.is_empty())
            .collect();
        let loader = FluentLanguageLoader::new("ui", language_id.clone());
        loader
            .load_languages(&LocaleAssets, std::slice::from_ref(&language_id))
            .map_err(|error| format!("Cannot load {path}: {error}"))?;
        loader.set_use_isolating(false);
        let ids: Vec<String> = loader.with_message_iter(&language_id, |messages| {
            messages
                .map(|message| message.id.name.to_string())
                .collect()
        });
        let unique_ids: BTreeSet<String> = ids.iter().cloned().collect();
        if unique_ids.is_empty() || unique_ids.len() != ids.len() {
            return Err(format!(
                "Empty locale or duplicate message identifiers in {path}"
            ));
        }
        if let Some(expected) = &expected_ids {
            if expected != &unique_ids {
                return Err(format!("Bundled message identifiers differ in {path}"));
            }
        } else {
            expected_ids = Some(unique_ids.clone());
        }
        verify_message_patterns(&loader, &unique_ids, &variables)
            .map_err(|error| format!("{path}: {error}"))?;
    }
    Ok(expected_ids.map_or(0, |ids| ids.len()))
}

fn verify_message_patterns(
    loader: &FluentLanguageLoader,
    message_ids: &BTreeSet<String>,
    variables: &BTreeSet<String>,
) -> Result<(), String> {
    for id in message_ids {
        loader
            .with_fluent_message_and_bundle(id, |message, bundle| -> Result<(), String> {
                let pattern = message
                    .value()
                    .ok_or_else(|| format!("Message has no value: {id}"))?;
                let arguments = variables
                    .iter()
                    .map(|name| (name.as_str(), 1_i64))
                    .collect();
                let mut errors = Vec::new();
                let rendered = bundle.format_pattern(pattern, Some(&arguments), &mut errors);
                if rendered.trim().is_empty() || rendered.contains('\u{fffd}') || !errors.is_empty()
                {
                    return Err(format!("Cannot format message {id}: {errors:?}"));
                }
                Ok(())
            })
            .ok_or_else(|| format!("Missing message: {id}"))??;
    }
    Ok(())
}

pub(super) fn args<const N: usize>(args: [(&str, String); N]) -> [(&str, String); N] {
    args
}

#[cfg(test)]
mod tests {
    use super::{Translator, UiLanguage, args};

    #[test]
    fn every_bundled_chinese_ui_message_formats_without_errors() {
        assert!(super::verify_bundled_translations().unwrap() >= 893);
    }

    #[test]
    fn translation_audit_rejects_missing_format_arguments_and_unknown_messages() {
        let loader = super::cached_loader(UiLanguage::SimplifiedChinese);
        let ids = std::collections::BTreeSet::from(["message-turn-finished".to_string()]);
        assert!(super::verify_message_patterns(loader, &ids, &Default::default()).is_err());
        assert!(
            super::verify_message_patterns(
                loader,
                &ids,
                &std::collections::BTreeSet::from(["count".to_string()])
            )
            .is_ok()
        );
        assert!(
            super::verify_message_patterns(
                loader,
                &std::collections::BTreeSet::from(["missing-audit-message".to_string()]),
                &Default::default()
            )
            .is_err()
        );
    }

    #[test]
    fn default_language_is_simplified_chinese() {
        assert_eq!(UiLanguage::default(), UiLanguage::SimplifiedChinese);
        assert_eq!(UiLanguage::available(), &[UiLanguage::SimplifiedChinese]);
        for old in ["en-US", "en-us", "english"] {
            let language: UiLanguage = serde_json::from_str(&format!("\"{old}\"")).unwrap();
            assert_eq!(language, UiLanguage::SimplifiedChinese);
            assert_eq!(serde_json::to_string(&language).unwrap(), "\"zh-CN\"");
        }
        assert!(<super::LocaleAssets as rust_embed::RustEmbed>::get("en-US/ui.ftl").is_none());
    }

    #[test]
    fn translator_resolves_known_keys_in_chinese() {
        let zh = Translator::new(UiLanguage::SimplifiedChinese);
        for key in [
            "main-menu-new-game",
            "settings-title",
            "hud-guide",
            "guide-title",
            "guide-background-fallback",
            "guide-history-note",
            "guide-goal-title",
            "guide-goal",
            "guide-start-title",
            "guide-start",
            "guide-orders",
            "guide-economy",
            "guide-logistics",
            "guide-equipment",
            "guide-study",
            "command-study",
            "study-progress-title",
            "guide-war",
            "guide-retreat",
            "guide-sortie",
            "command-sortie",
            "sortie-resolution-hint",
            "command-recall",
            "recall-commander-hint",
            "guide-events",
            "guide-small-factions",
            "command-demolish-facility",
            "command-demolish-facility-hint",
            "guide-saves",
            "guide-return",
        ] {
            let zh_text = zh.text(key);
            assert!(!zh_text.is_empty(), "zh text for '{key}' must not be empty");
            assert_ne!(zh_text, key);
        }
    }

    #[test]
    fn translator_formats_arguments_and_falls_back_to_key() {
        let zh = Translator::new(UiLanguage::SimplifiedChinese);

        let count = "3".to_string();
        let zh_rendered = zh.text_args("message-turn-finished", &args([("count", count.clone())]));
        assert!(
            zh_rendered.contains(&count),
            "Chinese rendering must contain the substituted count"
        );

        // Fallback: an unknown key is returned verbatim.
        assert_eq!(zh.text("missing-key-for-test"), "missing-key-for-test");
    }

    #[test]
    fn translator_formats_city_slot_labels() {
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            let level_slots = t.text_args(
                "city-level-slots",
                &args([("level", "3".to_string()), ("slots", "5".to_string())]),
            );
            let slots = t.text_args("city-slots", &args([("slots", "5".to_string())]));

            assert!(level_slots.contains('3'));
            assert!(level_slots.contains('5'));
            assert!(slots.contains('5'));
        }
    }

    #[test]
    fn diplomacy_and_spendable_budget_previews_format_in_chinese() {
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            for (key, values, expected) in [
                (
                    "diplomacy-threshold",
                    vec![("score", "-40".into())],
                    vec!["-40"],
                ),
                (
                    "diplomacy-offer-shortfall",
                    vec![("value", "500".into())],
                    vec!["500"],
                ),
                (
                    "diplomacy-treaty-preview",
                    vec![("turn", "6".into())],
                    vec!["6"],
                ),
                (
                    "resource-available-after-orders",
                    vec![
                        ("gold", "80".into()),
                        ("food", "250".into()),
                        ("materials", "150".into()),
                    ],
                    vec!["80", "250", "150"],
                ),
            ] {
                let rendered = t.text_args(key, &values);
                assert_ne!(rendered, key);
                assert!(!rendered.contains("{$"));
                assert!(!rendered.contains('�'));
                for value in expected {
                    assert!(rendered.contains(value), "{key}: {rendered}");
                }
            }
            assert_ne!(t.text("diplomacy-value-hint"), "diplomacy-value-hint");
        }
    }

    #[test]
    fn event_supply_choices_format_inventory_and_default_labels_in_chinese() {
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            for key in ["event-default-choice", "event-immediate-choice-hint"] {
                assert_ne!(t.text(key), key);
            }
            let rendered = t.text_args(
                "event-choice-item-stock",
                &args([
                    ("item", "TEST_ITEM".into()),
                    ("stock", "9".into()),
                    ("available", "8".into()),
                    ("required", "1".into()),
                    ("change", "-1".into()),
                ]),
            );
            for value in ["TEST_ITEM", "9", "8", "1", "-1"] {
                assert!(rendered.contains(value));
            }
            assert!(!rendered.contains("{$"));
        }
    }

    #[test]
    fn save_recovery_messages_include_the_loaded_date_in_chinese() {
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            for key in ["load-game-safety-hint", "load-game-load-backup"] {
                assert_ne!(t.text(key), key);
            }
            let restored = t.text_args(
                "message-save-backup-loaded",
                &args([
                    ("name", "CAMPAIGN".into()),
                    ("year", "200".into()),
                    ("month", "2".into()),
                    ("turn", "14".into()),
                ]),
            );
            for value in ["CAMPAIGN", "200", "2", "14"] {
                assert!(restored.contains(value));
            }
            let error = t.text_args(
                "message-save-load-failed",
                &args([("error", "ERR_DETAIL".into())]),
            );
            assert!(error.contains("ERR_DETAIL"));
            assert!(!restored.contains("{$"));
        }
    }
}
