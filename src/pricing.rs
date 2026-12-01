//! Pricing tables: embedded defaults, user overrides, and model lookup.
//!
//! Rates are USD per million tokens, held as [`Decimal`] — floats are for
//! graphs, not ledgers. The default table ships inside the binary via
//! `include_str!`; a user table merges over it per model.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rust_decimal::Decimal;
use serde::Deserialize;

/// The embedded default pricing table (see `pricing/default.toml` for
/// sources and verification date).
const DEFAULT_TOML: &str = include_str!("../pricing/default.toml");

/// USD per million tokens for one model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ModelPricing {
    /// Uncached input tokens.
    pub input: Decimal,
    /// Output tokens.
    pub output: Decimal,
    /// Cache writes with a 5-minute TTL (1.25x input).
    pub cache_write_5m: Decimal,
    /// Cache writes with a 1-hour TTL (2x input).
    pub cache_write_1h: Decimal,
    /// Cache reads (0.1x input).
    pub cache_read: Decimal,
}

/// Errors from loading a pricing table.
#[derive(Debug, thiserror::Error)]
pub enum PricingError {
    /// The TOML failed to parse or had the wrong shape.
    #[error("invalid pricing table: {0}")]
    Parse(#[from] toml::de::Error),
    /// The file could not be read.
    #[error("cannot read pricing file: {0}")]
    Io(#[from] std::io::Error),
    /// A `[shadow]` entry names a model with no pricing entry.
    #[error("shadow mapping for {model:?} names {reference:?}, which has no pricing entry")]
    UnknownShadowReference {
        /// The zero-rated or unpriced model the mapping is for.
        model: String,
        /// The reference id that could not be priced.
        reference: String,
    },
}

/// A set of per-model rates, keyed by model-id prefix.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PricingTable {
    #[serde(default)]
    models: BTreeMap<String, ModelPricing>,
    /// Stand-in rates for models that are deliberately zero-rated or absent:
    /// observed model id -> the id whose rates represent it. Feeds `doctor`'s
    /// shadow estimate only; the cost engine never consults it.
    #[serde(default)]
    shadow: BTreeMap<String, String>,
}

/// Longest-prefix match with a `-` boundary, shared by the rate and shadow
/// maps so the two can never disagree about what an id resolves to.
fn longest_prefix_match<'a, V>(map: &'a BTreeMap<String, V>, model: &str) -> Option<&'a V> {
    map.iter()
        .filter(|(key, _)| {
            model == key.as_str()
                || (model.starts_with(key.as_str())
                    && model.as_bytes().get(key.len()) == Some(&b'-'))
        })
        .max_by_key(|(key, _)| key.len())
        .map(|(_, value)| value)
}

impl PricingTable {
    /// The pricing table compiled into the binary.
    pub fn embedded() -> Self {
        // The embedded TOML is validated by a unit test; if it were ever
        // corrupted, CI fails rather than this panicking at runtime.
        Self::parse(DEFAULT_TOML).unwrap_or_default()
    }

    /// Parse a pricing table from TOML text.
    pub fn parse(text: &str) -> Result<Self, PricingError> {
        Ok(toml::from_str(text)?)
    }

    /// Load a pricing table from a file.
    pub fn load(path: &Path) -> Result<Self, PricingError> {
        Self::parse(&std::fs::read_to_string(path)?)
    }

    /// Find rates for a model id by longest-prefix match with a `-`
    /// boundary, so `claude-opus-4-8-20270101` matches a `claude-opus-4-8`
    /// entry (and a more specific entry always beats a shorter one), while
    /// `gpt-5.41` does *not* spuriously match a `gpt-5.4` entry.
    pub fn lookup(&self, model: &str) -> Option<&ModelPricing> {
        longest_prefix_match(&self.models, model)
    }

    /// The reference model whose rates stand in for `model` in `doctor`'s
    /// shadow estimate, if the table defines one. Resolved by the same
    /// prefix rule as [`Self::lookup`].
    pub fn shadow_reference(&self, model: &str) -> Option<&str> {
        longest_prefix_match(&self.shadow, model).map(String::as_str)
    }

    /// Check that every `[shadow]` value names a model this table can price.
    ///
    /// Run *after* merging user overrides: a user table may legitimately
    /// reference a model defined only in the embedded defaults, so validating
    /// each layer in isolation would reject valid configurations.
    pub fn validate(&self) -> Result<(), PricingError> {
        for (model, reference) in &self.shadow {
            if self.lookup(reference).is_none() {
                return Err(PricingError::UnknownShadowReference {
                    model: model.clone(),
                    reference: reference.clone(),
                });
            }
        }
        Ok(())
    }

    /// Merge `overrides` over this table: per-model replacement, new
    /// models added, and the same for shadow mappings.
    pub fn merge(&mut self, overrides: PricingTable) {
        self.models.extend(overrides.models);
        self.shadow.extend(overrides.shadow);
    }
}

/// Where the user's override table lives: `$XDG_CONFIG_HOME/tycho/pricing.toml`
/// when the variable is set, else `~/.config/tycho/pricing.toml` (accepted on
/// macOS too, per spec). Pure so it is testable without env mutation.
pub fn user_override_path(xdg_config_home: Option<&str>, home: &Path) -> PathBuf {
    match xdg_config_home {
        Some(xdg) => Path::new(xdg).join("tycho/pricing.toml"),
        None => home.join(".config/tycho/pricing.toml"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    #[test]
    fn embedded_table_parses_and_covers_observed_models() {
        let table = PricingTable::embedded();
        for model in [
            "claude-fable-5",
            "claude-mythos-5",
            "claude-fable-5-1",
            "claude-mythos-5-1",
            "claude-fable-5-2",
            "claude-mythos-5-2",
            "claude-opus-5-5",
            "claude-sonnet-5-5",
            "claude-opus-5",
            "claude-opus-4-8",
            "claude-opus-4-7",
            "claude-sonnet-5",
            "claude-sonnet-4-6",
            "claude-haiku-5-5",
            "claude-haiku-4-5-20251001", // dated id resolves via prefix
            "gpt-6.1-terra",
            "gpt-5.6-sol",
            "gpt-5.6-terra",
            "gpt-5.6-luna",
            "gpt-6-astra",
            "gpt-6.1-sol",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-6.2-astra",
            "gpt-6.2-sol",
            "gpt-6.2-astra-law",      // resolves onto gpt-6.2-astra
            "gpt-6.2-sol-healthcare", // resolves onto gpt-6.2-sol
            "gpt-5.6-cyber",
            "gpt-6-cyber",
            "gpt-6-rosalind",
            "gpt-rosalind-research",
            "gpt-rosalind-discovery",
            "gpt-5.5",
            "gpt-5.5-pro",
            "gpt-5.4-mini",
            "gpt-5.3-codex",
            "gpt-5.2-codex",
            "gpt-5.1-codex",
            "gpt-5-codex",
            "chat-latest",
            "codex-auto-review",
            "codex-unknown",
            "gpt-5-chat-latest",
            "gemini-4-argon",
            "gemini-4-argon-cyber-permissive",
            "gemini-4-carbon",
            "gemini-4-carbon-cyber-permissive",
            "gemini-4-neon",
            "gemini-4-hydrogen",
            "gemini-3.8-flash",
            "gemini-3.7-flash",
            "gemini-3.6-flash",
            "gemini-3.5-flash",
            "gemini-3.5-flash-lite",
            "muse-wonder-1.0",
            "muse-ember-1.0",
            "muse-spark-1.3",
            "muse-spark-1.3-contributor",
            "muse-spark-1.1",
            "grok-4.7",
            "grok-4.6",
            "qwen3.8-max",
            "qwen3.8-flash",
            "qwen4-max",
            "qwen4-max-preview", // retired; routes to and resolves onto qwen4-max
            "kimi-k3.1-pro",
            "kimi-k3.1-pro-highspeed",
            "deepseek-v4.1-flash:cloud",
            "mistral-large-4:cloud",
            "muse-spark-open:cloud",
            "minimax-m3.1-flash:cloud",
            "kimi-k3.1-pro:cloud",
            "beam:cloud",
            "mimo-v2.6-flash:cloud",
            "mimo-v2.6-pro:cloud",
            "hy4:cloud",
            "inkling-2-small:cloud",
        ] {
            assert!(table.lookup(model).is_some(), "missing rates for {model}");
        }
        let opus = table.lookup("claude-opus-4-8").unwrap();
        assert_eq!(opus.input, dec("5"));
        assert_eq!(opus.output, dec("25"));
        assert_eq!(opus.cache_write_5m, dec("6.25"));
        assert_eq!(opus.cache_write_1h, dec("10"));
        assert_eq!(opus.cache_read, dec("0.5"));
        // A new major version is never a prefix of the prior one, so
        // claude-opus-5 needs its own stanza rather than inheriting 4.8's.
        let opus5 = table.lookup("claude-opus-5").unwrap();
        assert_eq!(opus5.input, dec("5"));
        assert_eq!(opus5.output, dec("25"));
        assert_eq!(opus5.cache_write_5m, dec("6.25"));
        assert_eq!(opus5.cache_write_1h, dec("10"));
        assert_eq!(opus5.cache_read, dec("0.5"));
        let mythos = table.lookup("claude-mythos-5").unwrap();
        assert_eq!(mythos.input, dec("10"));
        assert_eq!(mythos.output, dec("50"));
        assert_eq!(mythos.cache_read, dec("1"));
        let gpt = table.lookup("gpt-5.5").unwrap();
        assert_eq!(gpt.input, dec("5"));
        assert_eq!(gpt.output, dec("30"));
        assert_eq!(gpt.cache_read, dec("0.5"));
        let pro = table.lookup("gpt-5.5-pro").unwrap();
        assert_eq!(pro.input, dec("30"));
        let luna = table.lookup("gpt-5.6-luna").unwrap();
        assert_eq!(luna.input, dec("0.2"));
        assert_eq!(luna.output, dec("1.2"));
        assert_eq!(luna.cache_read, dec("0.02"));
        // gpt-5.1-codex-max has no stanza of its own; it resolves via the
        // '-' boundary onto gpt-5.1-codex, which is zero-rated.
        let legacy = table.lookup("gpt-5.1-codex-max").unwrap();
        assert_eq!(legacy.input, dec("0"));
        assert_eq!(legacy.output, dec("0"));
        // Ollama-style name:tag ids have no entry at all; doctor lists
        // these as "local" rather than "unpriced".
        assert!(table.lookup("qwen3.6:27b").is_none());
    }

    /// Ollama Cloud is metered per token, so its ids carry real rates. The
    /// runtime id is `<model>:cloud`, and the '-' boundary means a bare
    /// `glm-5.3` key cannot match it — each row needs its own `:cloud`
    /// stanza or the spend silently reports $0.
    #[test]
    fn ollama_cloud_ids_carry_real_rates() {
        let table = PricingTable::embedded();
        let cloud = table.lookup("glm-5.3:cloud").unwrap();
        assert_eq!(cloud.input, dec("1.4"));
        assert_eq!(cloud.output, dec("4.4"));
        assert_eq!(cloud.cache_read, dec("0.26"));
        // Ollama publishes no cache-write rate; writes must not be invented.
        assert_eq!(cloud.cache_write_5m, dec("0"));
        assert_eq!(cloud.cache_write_1h, dec("0"));
        let bare = table.lookup("glm-5.3").unwrap();
        assert_eq!(bare.input, dec("1.4"));
        // Longest-prefix still resolves the flash variant to its own rates.
        let flash = table.lookup("glm-5.3-flash").unwrap();
        assert_eq!(flash.input, dec("0.15"));
        assert_eq!(flash.output, dec("0.5"));
        let kimi = table.lookup("kimi-k3:cloud").unwrap();
        assert_eq!(kimi.output, dec("15"));
        // October's new rows. minimax-m3.1-flash is not a '-' extension of
        // minimax-m3, so without its own pair the `:cloud` id falls under
        // the local rule and reports $0.
        for (id, input, output, cached) in [
            ("mistral-large-4", "0.7", "2.1", "0.07"),
            ("muse-spark-open", "1.25", "4.25", "0.15"),
            ("minimax-m3.1-flash", "0.15", "0.6", "0.015"),
            // November's new rows.
            ("beam", "0.125", "0.4", "0.015"),
            ("mimo-v2.6-flash", "0.14", "0.28", "0.0028"),
            ("mimo-v2.6-pro", "0.435", "0.87", "0.0036"),
            // December's new rows.
            ("hy4", "0.834", "2.501", "0.042"),
            ("inkling-2-small", "0.3", "1", "0.03"),
        ] {
            for key in [id.to_string(), format!("{id}:cloud")] {
                let rates = table.lookup(&key).unwrap();
                assert_eq!(rates.input, dec(input), "{key}");
                assert_eq!(rates.output, dec(output), "{key}");
                assert_eq!(rates.cache_read, dec(cached), "{key}");
                assert_eq!(rates.cache_write_5m, dec("0"), "{key}");
            }
        }
        // Ollama hosts kimi-k3.1-pro at Moonshot's rates. Only the `:cloud`
        // id is Ollama's alone, so it carries no write charge, and the bare
        // id keeps Moonshot's.
        let k31 = table.lookup("kimi-k3.1-pro:cloud").unwrap();
        assert_eq!(k31.input, dec("2"));
        assert_eq!(k31.output, dec("10"));
        assert_eq!(k31.cache_read, dec("0.2"));
        assert_eq!(k31.cache_write_5m, dec("0"));
        assert_eq!(k31.cache_write_1h, dec("0"));
        assert_eq!(
            table.lookup("kimi-k3.1-pro").unwrap().cache_write_1h,
            dec("4")
        );
    }

    /// The cloud table adds a `gemma4` stanza. Locally-run quantization tags
    /// must NOT resolve onto it — that would bill free local inference.
    #[test]
    fn local_quantization_tags_never_resolve_onto_a_cloud_stanza() {
        let table = PricingTable::embedded();
        for local in [
            "gemma4:12b",
            "qwen3.8:27b",
            "qwen3.6:27b-q8_0",
            "qwen3.8:27b-mlx",
        ] {
            assert!(
                table.lookup(local).is_none(),
                "{local} must stay unpriced: it is local inference, billed at nothing"
            );
        }
    }

    /// Fable 5.1 bills cache reads at 0.025x input, not the 0.1x every other
    /// model uses. Without its own stanza the '-' boundary would resolve
    /// `claude-fable-5-1` onto `claude-fable-5` and charge $1 where Anthropic
    /// charges $0.25.
    #[test]
    fn fable_5_1_carries_its_own_cache_read_rate() {
        let table = PricingTable::embedded();
        let fable51 = table.lookup("claude-fable-5-1").unwrap();
        assert_eq!(fable51.input, dec("10"));
        assert_eq!(fable51.output, dec("50"));
        assert_eq!(fable51.cache_write_5m, dec("12.5"));
        assert_eq!(fable51.cache_write_1h, dec("20"));
        assert_eq!(fable51.cache_read, dec("0.25"));
        assert_eq!(
            table.lookup("claude-mythos-5-1").unwrap().cache_read,
            dec("0.25")
        );
        // The 5.0 stanza keeps the standard multiplier.
        assert_eq!(table.lookup("claude-fable-5").unwrap().cache_read, dec("1"));
    }

    /// Fable 5.2 and Mythos 5.2 cost $8/$40, a fifth less than 5.1, and keep
    /// the 0.025x cache-read multiplier ($0.20). Without their own stanzas
    /// the '-' boundary would resolve both onto the 5.0 stanzas and charge
    /// $10/$50 with $1 cache reads.
    #[test]
    fn fable_5_2_does_not_inherit_fable_5_rates() {
        let table = PricingTable::embedded();
        for id in ["claude-fable-5-2", "claude-mythos-5-2"] {
            let rates = table.lookup(id).unwrap();
            assert_eq!(rates.input, dec("8"), "{id}");
            assert_eq!(rates.output, dec("40"), "{id}");
            assert_eq!(rates.cache_write_5m, dec("10"), "{id}");
            assert_eq!(rates.cache_write_1h, dec("16"), "{id}");
            assert_eq!(rates.cache_read, dec("0.2"), "{id}");
        }
        // The 5.1 stanza keeps its own rates.
        assert_eq!(table.lookup("claude-fable-5-1").unwrap().input, dec("10"));
    }

    /// Opus 5.5 is cheaper than Opus 5 and bills cache reads at 0.05x input.
    /// Without its own stanza the '-' boundary would resolve
    /// `claude-opus-5-5` onto `claude-opus-5` and charge $5/$25 with $0.50
    /// cache reads where Anthropic charges $4/$20 and $0.20. Sonnet 5.5 moved
    /// to the same 0.05x multiplier in October ($0.10, down from $0.20).
    #[test]
    fn opus_5_5_does_not_inherit_opus_5_rates() {
        let table = PricingTable::embedded();
        let opus55 = table.lookup("claude-opus-5-5").unwrap();
        assert_eq!(opus55.input, dec("4"));
        assert_eq!(opus55.output, dec("20"));
        assert_eq!(opus55.cache_write_5m, dec("5"));
        assert_eq!(opus55.cache_write_1h, dec("8"));
        assert_eq!(opus55.cache_read, dec("0.2"));
        let sonnet55 = table.lookup("claude-sonnet-5-5").unwrap();
        assert_eq!(sonnet55.input, dec("2"));
        assert_eq!(sonnet55.output, dec("10"));
        assert_eq!(sonnet55.cache_write_5m, dec("2.5"));
        assert_eq!(sonnet55.cache_write_1h, dec("4"));
        assert_eq!(sonnet55.cache_read, dec("0.1"));
        // The 5.0 stanza keeps its own rates.
        assert_eq!(table.lookup("claude-opus-5").unwrap().input, dec("5"));
        assert_eq!(
            table.lookup("claude-sonnet-5").unwrap().cache_read,
            dec("0.2")
        );
    }

    /// Anthropic prices Haiku 5.5 by prompt length, and tycho prices per
    /// model, so the stanza carries the row for prompts up to 100K tokens.
    /// No existing key is a '-' prefix of `claude-haiku-5-5`, so without its
    /// own stanza the model goes unpriced.
    #[test]
    fn haiku_5_5_carries_the_short_prompt_row() {
        let table = PricingTable::embedded();
        let haiku55 = table.lookup("claude-haiku-5-5").unwrap();
        assert_eq!(haiku55.input, dec("0.1"));
        assert_eq!(haiku55.output, dec("0.5"));
        assert_eq!(haiku55.cache_write_5m, dec("0.125"));
        assert_eq!(haiku55.cache_write_1h, dec("0.2"));
        assert_eq!(haiku55.cache_read, dec("0.01"));
        assert_eq!(table.lookup("claude-haiku-4-5").unwrap().input, dec("1"));
    }

    /// OpenAI's flagship rate card prints a cache-write column at 1.25x input,
    /// and the GPT-5.6 family was repriced after the July verification.
    /// gpt-5.6-sol's promotional $4/$20 ended on 2026-11-30.
    #[test]
    fn openai_flagships_carry_the_september_rate_card() {
        let table = PricingTable::embedded();
        let astra = table.lookup("gpt-6-astra").unwrap();
        assert_eq!(astra.input, dec("10"));
        assert_eq!(astra.output, dec("50"));
        assert_eq!(astra.cache_write_5m, dec("12.5"));
        assert_eq!(astra.cache_write_1h, dec("12.5"));
        assert_eq!(astra.cache_read, dec("1"));
        let sol = table.lookup("gpt-5.6-sol").unwrap();
        assert_eq!(sol.input, dec("5"));
        assert_eq!(sol.output, dec("30"));
        assert_eq!(sol.cache_write_5m, dec("6.25"));
        assert_eq!(sol.cache_write_1h, dec("6.25"));
        assert_eq!(sol.cache_read, dec("0.5"));
        // Daybreak aliases track whatever they currently point at.
        assert_eq!(
            table.lookup("gpt-daybreak-blue-latest").unwrap().input,
            dec("5")
        );
        assert_eq!(
            table.lookup("gpt-daybreak-red-latest").unwrap().input,
            dec("12.5")
        );
    }

    /// GPT-6 Sol and GPT-6.1 Sol share every rate except cached input, where
    /// 6.1 bills half. Neither id is a '-' extension of the other, so each
    /// needs its own stanza.
    #[test]
    fn gpt_6_family_carries_the_october_rate_card() {
        let table = PricingTable::embedded();
        let sol = table.lookup("gpt-6-sol").unwrap();
        assert_eq!(sol.input, dec("2"));
        assert_eq!(sol.output, dec("10"));
        assert_eq!(sol.cache_write_5m, dec("2.5"));
        assert_eq!(sol.cache_write_1h, dec("2.5"));
        assert_eq!(sol.cache_read, dec("0.2"));
        let sol61 = table.lookup("gpt-6.1-sol").unwrap();
        assert_eq!(sol61.input, dec("2"));
        assert_eq!(sol61.output, dec("10"));
        assert_eq!(sol61.cache_write_5m, dec("2.5"));
        assert_eq!(sol61.cache_read, dec("0.1"));
        let luna = table.lookup("gpt-6-luna").unwrap();
        assert_eq!(luna.input, dec("0.1"));
        assert_eq!(luna.output, dec("0.5"));
        assert_eq!(luna.cache_write_5m, dec("0.125"));
        assert_eq!(luna.cache_write_1h, dec("0.125"));
        assert_eq!(luna.cache_read, dec("0.01"));
        let terra = table.lookup("gpt-6.1-terra").unwrap();
        assert_eq!(terra.input, dec("1"));
        assert_eq!(terra.output, dec("5"));
        assert_eq!(terra.cache_write_5m, dec("1.25"));
        assert_eq!(terra.cache_write_1h, dec("1.25"));
        assert_eq!(terra.cache_read, dec("0.05"));
        // gpt-6-rosalind is the trusted-access life sciences model. No other
        // gpt-6 key is a '-' prefix of it, so it needs its own stanza. Its
        // $10/$50 is promotional pricing that runs at least through
        // 2026-12-31.
        let rosalind = table.lookup("gpt-6-rosalind").unwrap();
        assert_eq!(rosalind.input, dec("10"));
        assert_eq!(rosalind.output, dec("50"));
        assert_eq!(rosalind.cache_write_5m, dec("12.5"));
        assert_eq!(rosalind.cache_write_1h, dec("12.5"));
        assert_eq!(rosalind.cache_read, dec("1"));
        // The two older Rosalind ids print no cache-write charge, so their
        // write buckets match input.
        for id in ["gpt-rosalind-research", "gpt-rosalind-discovery"] {
            let rates = table.lookup(id).unwrap();
            assert_eq!(rates.input, dec("5"), "{id}");
            assert_eq!(rates.output, dec("25"), "{id}");
            assert_eq!(rates.cache_write_5m, dec("5"), "{id}");
            assert_eq!(rates.cache_write_1h, dec("5"), "{id}");
            assert_eq!(rates.cache_read, dec("0.5"), "{id}");
        }
    }

    /// Every "cyber" variant sits one '-' boundary past its base model.
    /// gpt-5.6-cyber and gpt-5.5-cyber have published rates; without its
    /// stanza 5.5 Cyber billed at gpt-5.5's $5/$30. Vertex AI prices
    /// gemini-3.8-flash-cyber at Flash's post-introductory rate, with no
    /// promotional discount. The Argon and Carbon Cyber Permissive builds
    /// match their bases now that Google's introductory pricing ended on
    /// 2026-11-30, but keep their stanzas because Google excludes them from
    /// promotions, so a future discount on a base must not reach them.
    #[test]
    fn cyber_variants_never_inherit_their_base_model_rate() {
        let table = PricingTable::embedded();
        let cyber = table.lookup("gpt-5.6-cyber").unwrap();
        assert_eq!(cyber.input, dec("12.5"));
        assert_eq!(cyber.output, dec("75"));
        assert_eq!(cyber.cache_write_5m, dec("15.625"));
        assert_eq!(cyber.cache_read, dec("1.25"));
        // OpenAI prints no cache-write charge for 5.5 Cyber, so the write
        // buckets match input, as on the other pre-5.6 rows.
        let cyber55 = table.lookup("gpt-5.5-cyber").unwrap();
        assert_eq!(cyber55.input, dec("12.5"));
        assert_eq!(cyber55.output, dec("75"));
        assert_eq!(cyber55.cache_write_5m, dec("12.5"));
        assert_eq!(cyber55.cache_write_1h, dec("12.5"));
        assert_eq!(cyber55.cache_read, dec("1.25"));
        let flash = table.lookup("gemini-3.8-flash").unwrap();
        assert_eq!(flash.input, dec("0.75"));
        assert_eq!(flash.output, dec("3.75"));
        assert_eq!(flash.cache_read, dec("0.075"));
        let flash_cyber = table.lookup("gemini-3.8-flash-cyber").unwrap();
        assert_eq!(flash_cyber.input, dec("1.5"));
        assert_eq!(flash_cyber.output, dec("7.5"));
        assert_eq!(flash_cyber.cache_write_5m, dec("1.5"));
        assert_eq!(flash_cyber.cache_read, dec("0.15"));
        // Priced now, so it no longer needs a stand-in for doctor's estimate.
        assert_eq!(table.shadow_reference("gemini-3.8-flash-cyber"), None);
        let argon = table.lookup("gemini-4-argon").unwrap();
        assert_eq!(argon.input, dec("4"));
        assert_eq!(argon.output, dec("20"));
        assert_eq!(argon.cache_write_5m, dec("4"));
        assert_eq!(argon.cache_write_1h, dec("4"));
        assert_eq!(argon.cache_read, dec("0.2"));
        let argon_cyber = table.lookup("gemini-4-argon-cyber-permissive").unwrap();
        assert_eq!(argon_cyber.input, dec("4"));
        assert_eq!(argon_cyber.output, dec("20"));
        assert_eq!(argon_cyber.cache_write_5m, dec("4"));
        assert_eq!(argon_cyber.cache_read, dec("0.2"));
        // gpt-6-cyber matches no other gpt-6 key, so it needs a stanza to be
        // priced at all. It carries the short-context row.
        let cyber6 = table.lookup("gpt-6-cyber").unwrap();
        assert_eq!(cyber6.input, dec("20"));
        assert_eq!(cyber6.output, dec("100"));
        assert_eq!(cyber6.cache_write_5m, dec("25"));
        assert_eq!(cyber6.cache_write_1h, dec("25"));
        assert_eq!(cyber6.cache_read, dec("2"));
        // Carbon launched on Argon's introductory schedule, which ended on
        // 2026-11-30, so it now bills the same $4/$20 as its Cyber
        // Permissive build.
        let carbon = table.lookup("gemini-4-carbon").unwrap();
        assert_eq!(carbon.input, dec("4"));
        assert_eq!(carbon.output, dec("20"));
        assert_eq!(carbon.cache_write_5m, dec("4"));
        assert_eq!(carbon.cache_write_1h, dec("4"));
        assert_eq!(carbon.cache_read, dec("0.2"));
        let carbon_cyber = table.lookup("gemini-4-carbon-cyber-permissive").unwrap();
        assert_eq!(carbon_cyber.input, dec("4"));
        assert_eq!(carbon_cyber.output, dec("20"));
        assert_eq!(carbon_cyber.cache_write_5m, dec("4"));
        assert_eq!(carbon_cyber.cache_read, dec("0.2"));
    }

    /// A gemini-3.5-flash key also matches every id one '-' boundary past
    /// it. Flash-Lite has its own lower rate and the Cyber variant has none,
    /// so each needs its own stanza or it bills at 3.5 Flash's $1.50/$9.
    #[test]
    fn older_gemini_flash_tiers_carry_their_own_rates() {
        let table = PricingTable::embedded();
        let flash36 = table.lookup("gemini-3.6-flash").unwrap();
        assert_eq!(flash36.input, dec("0.75"));
        assert_eq!(flash36.output, dec("3.75"));
        assert_eq!(flash36.cache_write_5m, dec("0.75"));
        assert_eq!(flash36.cache_write_1h, dec("0.75"));
        assert_eq!(flash36.cache_read, dec("0.075"));
        let flash35 = table.lookup("gemini-3.5-flash").unwrap();
        assert_eq!(flash35.input, dec("1.5"));
        assert_eq!(flash35.output, dec("9"));
        assert_eq!(flash35.cache_write_5m, dec("1.5"));
        assert_eq!(flash35.cache_read, dec("0.15"));
        let lite = table.lookup("gemini-3.5-flash-lite").unwrap();
        assert_eq!(lite.input, dec("0.3"));
        assert_eq!(lite.output, dec("2.5"));
        assert_eq!(lite.cache_write_5m, dec("0.3"));
        assert_eq!(lite.cache_read, dec("0.03"));
        let cyber = table.lookup("gemini-3.5-flash-cyber").unwrap();
        assert_eq!(cyber.input, dec("0"));
        assert_eq!(cyber.output, dec("0"));
        assert_eq!(
            table.shadow_reference("gemini-3.5-flash-cyber"),
            Some("gemini-3.5-flash")
        );
    }

    /// Meta's contributor tier sits one '-' boundary past the standard id, so
    /// it needs its own stanza or `muse-spark-1.3-contributor` bills at 12.5x
    /// what Meta charges.
    #[test]
    fn muse_contributor_tier_does_not_inherit_the_standard_rate() {
        let table = PricingTable::embedded();
        let standard = table.lookup("muse-spark-1.3").unwrap();
        assert_eq!(standard.input, dec("1.25"));
        assert_eq!(standard.output, dec("4.25"));
        assert_eq!(standard.cache_read, dec("0.15"));
        let contributor = table.lookup("muse-spark-1.3-contributor").unwrap();
        assert_eq!(contributor.input, dec("0.1"));
        assert_eq!(contributor.output, dec("0.2"));
        assert_eq!(contributor.cache_read, dec("0.002"));
        let wonder = table.lookup("muse-wonder-1.0").unwrap();
        assert_eq!(wonder.input, dec("4"));
        assert_eq!(wonder.output, dec("20"));
        assert_eq!(wonder.cache_write_5m, dec("4"));
        assert_eq!(wonder.cache_read, dec("0.2"));
        // Wonder Full is a Muse Code subscription with no API rate. Keying
        // the stanza on the versioned id keeps it from inheriting Wonder's.
        assert!(table.lookup("muse-wonder-full-1.0").is_none());
        // Spark 1.1 is still on Meta's card at the standard Spark rate.
        let spark11 = table.lookup("muse-spark-1.1").unwrap();
        assert_eq!(spark11.input, dec("1.25"));
        assert_eq!(spark11.output, dec("4.25"));
        assert_eq!(spark11.cache_write_5m, dec("1.25"));
        assert_eq!(spark11.cache_read, dec("0.15"));
        // Ember carries the row for prompts under 200K tokens.
        let ember = table.lookup("muse-ember-1.0").unwrap();
        assert_eq!(ember.input, dec("0.1"));
        assert_eq!(ember.output, dec("0.5"));
        assert_eq!(ember.cache_write_5m, dec("0.1"));
        assert_eq!(ember.cache_read, dec("0.004"));
    }

    /// Moonshot's highspeed tiers sit one '-' boundary past the standard id
    /// and cost twice as much, so each needs its own stanza.
    /// kimi-k2.7-code-highspeed used to resolve onto the kimi-k2.7-code
    /// stanza at half its price.
    #[test]
    fn kimi_highspeed_tiers_do_not_inherit_the_standard_rate() {
        let table = PricingTable::embedded();
        let pro = table.lookup("kimi-k3.1-pro").unwrap();
        assert_eq!(pro.input, dec("2"));
        assert_eq!(pro.output, dec("10"));
        assert_eq!(pro.cache_write_5m, dec("2"));
        assert_eq!(pro.cache_write_1h, dec("4"));
        assert_eq!(pro.cache_read, dec("0.2"));
        let fast = table.lookup("kimi-k3.1-pro-highspeed").unwrap();
        assert_eq!(fast.input, dec("4"));
        assert_eq!(fast.output, dec("20"));
        assert_eq!(fast.cache_write_5m, dec("4"));
        assert_eq!(fast.cache_write_1h, dec("8"));
        assert_eq!(fast.cache_read, dec("0.2"));
        let code_fast = table.lookup("kimi-k2.7-code-highspeed").unwrap();
        assert_eq!(code_fast.input, dec("1.9"));
        assert_eq!(code_fast.output, dec("8"));
        assert_eq!(code_fast.cache_read, dec("0.38"));
        assert_eq!(table.lookup("kimi-k2.7-code").unwrap().input, dec("0.95"));
    }

    /// Model Studio snapshot ids (`qwen3.8-max-0902`) resolve onto the base
    /// stanza; grok-4.6 carries xAI's short-context row.
    #[test]
    fn qwen_snapshots_and_grok_resolve() {
        let table = PricingTable::embedded();
        assert_eq!(table.lookup("qwen3.8-max-0902").unwrap().input, dec("2"));
        assert_eq!(
            table.lookup("qwen3.8-max-2026-09-02").unwrap().output,
            dec("6")
        );
        let flash = table.lookup("qwen3.8-flash").unwrap();
        assert_eq!(flash.input, dec("0.15"));
        assert_eq!(flash.output, dec("0.47"));
        assert_eq!(flash.cache_read, dec("0.016"));
        let grok = table.lookup("grok-4.6").unwrap();
        assert_eq!(grok.input, dec("2"));
        assert_eq!(grok.output, dec("6"));
        assert_eq!(grok.cache_read, dec("0.5"));
    }

    /// A point release is never a '-' extension of the one before it:
    /// `grok-4.6` cannot match `grok-4.7`, and `deepseek-v4-flash` cannot
    /// match `deepseek-v4.1-flash`. Without their own stanzas the first goes
    /// unpriced and the `:cloud` form of the second falls under the local
    /// rule, so metered spend reports as free.
    #[test]
    fn point_releases_need_their_own_stanzas() {
        let table = PricingTable::embedded();
        let grok = table.lookup("grok-4.7").unwrap();
        assert_eq!(grok.input, dec("2"));
        assert_eq!(grok.output, dec("6"));
        assert_eq!(grok.cache_write_5m, dec("2"));
        assert_eq!(grok.cache_read, dec("0.5"));
        for id in ["deepseek-v4.1-flash", "deepseek-v4.1-flash:cloud"] {
            let flash = table.lookup(id).unwrap();
            assert_eq!(flash.input, dec("0.3"), "{id}");
            assert_eq!(flash.output, dec("1.2"), "{id}");
            assert_eq!(flash.cache_read, dec("0.006"), "{id}");
            assert_eq!(flash.cache_write_5m, dec("0"), "{id}");
        }
        // The retired V4 Flash row keeps its last published rate for
        // historical transcripts.
        assert_eq!(
            table.lookup("deepseek-v4-flash").unwrap().input,
            dec("0.44")
        );
    }

    /// The 2026-12-01 round adds models that no existing key is a '-' prefix
    /// of, so each goes unpriced without its own stanza. Their variants that
    /// share every token rate resolve onto them through the '-' boundary:
    /// OpenAI's Law and Healthcare configurations, Gemini 4 Neon Cyber, and
    /// the retired qwen4-max-preview, which Alibaba now bills at qwen4-max's
    /// standard rate.
    #[test]
    fn december_releases_carry_their_own_rates() {
        let table = PricingTable::embedded();
        let astra = table.lookup("gpt-6.2-astra").unwrap();
        assert_eq!(astra.input, dec("8"));
        assert_eq!(astra.output, dec("40"));
        assert_eq!(astra.cache_write_5m, dec("10"));
        assert_eq!(astra.cache_write_1h, dec("10"));
        assert_eq!(astra.cache_read, dec("0.4"));
        let sol = table.lookup("gpt-6.2-sol").unwrap();
        assert_eq!(sol.input, dec("2"));
        assert_eq!(sol.output, dec("10"));
        assert_eq!(sol.cache_write_5m, dec("2.5"));
        assert_eq!(sol.cache_write_1h, dec("2.5"));
        assert_eq!(sol.cache_read, dec("0.1"));
        for id in ["gpt-6.2-astra-law", "gpt-6.2-astra-healthcare"] {
            assert_eq!(table.lookup(id).unwrap().input, dec("8"), "{id}");
        }
        assert_eq!(
            table.lookup("gpt-6.2-sol-healthcare").unwrap().output,
            dec("10")
        );
        // Both Gemini models support implicit caching only, so write tokens
        // bill as plain input.
        let neon = table.lookup("gemini-4-neon").unwrap();
        assert_eq!(neon.input, dec("3"));
        assert_eq!(neon.output, dec("15"));
        assert_eq!(neon.cache_write_5m, dec("3"));
        assert_eq!(neon.cache_write_1h, dec("3"));
        assert_eq!(neon.cache_read, dec("0.15"));
        assert_eq!(
            table
                .lookup("gemini-4-neon-cyber-permissive")
                .unwrap()
                .input,
            dec("3")
        );
        let hydrogen = table.lookup("gemini-4-hydrogen").unwrap();
        assert_eq!(hydrogen.input, dec("1.5"));
        assert_eq!(hydrogen.output, dec("7.5"));
        assert_eq!(hydrogen.cache_write_5m, dec("1.5"));
        assert_eq!(hydrogen.cache_write_1h, dec("1.5"));
        assert_eq!(hydrogen.cache_read, dec("0.075"));
        // Explicit cache creation bills at 125% of input. cache_read carries
        // the explicit-hit rate (10% of input), because Alibaba publishes the
        // implicit rate only in its console.
        let qwen4 = table.lookup("qwen4-max").unwrap();
        assert_eq!(qwen4.input, dec("1.5"));
        assert_eq!(qwen4.output, dec("4.5"));
        assert_eq!(qwen4.cache_write_5m, dec("1.875"));
        assert_eq!(qwen4.cache_write_1h, dec("1.875"));
        assert_eq!(qwen4.cache_read, dec("0.15"));
        assert_eq!(
            table.lookup("qwen4-max-preview").unwrap().output,
            dec("4.5")
        );
    }

    #[test]
    fn lookup_requires_a_dash_boundary() {
        let table = PricingTable::embedded();
        assert!(table.lookup("claude-opus-4-8-20270101").is_some()); // dated id, '-' boundary
        assert!(table.lookup("claude-opus-5-20270101").is_some()); // dated id, '-' boundary
        assert!(table.lookup("claude-opus-50").is_none()); // no boundary: must not match claude-opus-5
        assert!(table.lookup("gpt-5.41").is_none()); // no boundary: must not match gpt-5.4
        assert!(table.lookup("gpt-5.1-codex-max").is_some()); // '-' boundary onto gpt-5.1-codex
        assert!(table.lookup("codex-unknown").is_some());
        assert!(table.lookup("gpt-5-chat-latest").is_some());
        assert!(table.lookup("gemma4:12b").is_none()); // stanza deleted; handled as local
    }

    #[test]
    fn shadow_reference_resolves_by_the_same_prefix_rule_as_lookup() {
        let table = PricingTable::embedded();
        assert_eq!(table.shadow_reference("gpt-5-codex"), Some("gpt-5.4"));
        // The '-' boundary applies here too: the -max variant inherits it.
        assert_eq!(table.shadow_reference("gpt-5.1-codex-max"), Some("gpt-5.4"));
        // Priced models need no stand-in.
        assert_eq!(table.shadow_reference("claude-opus-5"), None);
        // codex-unknown is deliberately unmapped: its defining property is
        // that the model is unknown, so no reference rate is justifiable.
        assert_eq!(table.shadow_reference("codex-unknown"), None);
    }

    #[test]
    fn shadow_value_naming_an_unpriced_model_fails_validation() {
        let table = PricingTable::parse(
            r#"
            [models."real-model"]
            input = 1.0
            output = 1.0
            cache_write_5m = 1.0
            cache_write_1h = 1.0
            cache_read = 1.0

            [shadow]
            "legacy" = "does-not-exist"
            "#,
        )
        .unwrap();
        assert!(matches!(
            table.validate(),
            Err(PricingError::UnknownShadowReference { .. })
        ));
    }

    #[test]
    fn embedded_table_validates() {
        PricingTable::embedded().validate().unwrap();
    }

    #[test]
    fn merge_carries_shadow_mappings() {
        let mut base = PricingTable::embedded();
        base.merge(
            PricingTable::parse(
                r#"
                [shadow]
                "gpt-5-codex" = "gpt-5.5"
                "#,
            )
            .unwrap(),
        );
        assert_eq!(base.shadow_reference("gpt-5-codex"), Some("gpt-5.5"));
    }

    #[test]
    fn lookup_prefers_the_longest_prefix() {
        let table = PricingTable::parse(
            r#"
            [models."claude-opus-4"]
            input = 1.0
            output = 1.0
            cache_write_5m = 1.0
            cache_write_1h = 1.0
            cache_read = 1.0

            [models."claude-opus-4-8"]
            input = 5.0
            output = 25.0
            cache_write_5m = 6.25
            cache_write_1h = 10.0
            cache_read = 0.5
            "#,
        )
        .unwrap();
        assert_eq!(
            table.lookup("claude-opus-4-8-20270101").unwrap().input,
            dec("5")
        );
        assert_eq!(table.lookup("claude-opus-4-1").unwrap().input, dec("1"));
    }

    #[test]
    fn lookup_unknown_model_is_none() {
        let table = PricingTable::embedded();
        assert!(table.lookup("gpt-9-mega").is_none());
        assert!(table.lookup("<synthetic>").is_none());
    }

    #[test]
    fn merge_replaces_per_model_and_adds_new() {
        let mut table = PricingTable::embedded();
        let overrides = PricingTable::parse(
            r#"
            [models."claude-opus-4-8"]
            input = 4.0
            output = 20.0
            cache_write_5m = 5.0
            cache_write_1h = 8.0
            cache_read = 0.4

            [models."my-fine-tune"]
            input = 99.0
            output = 99.0
            cache_write_5m = 99.0
            cache_write_1h = 99.0
            cache_read = 99.0
            "#,
        )
        .unwrap();
        table.merge(overrides);
        assert_eq!(table.lookup("claude-opus-4-8").unwrap().input, dec("4"));
        assert_eq!(table.lookup("my-fine-tune").unwrap().input, dec("99"));
        // untouched models keep their defaults
        assert_eq!(table.lookup("claude-haiku-4-5").unwrap().input, dec("1"));
    }

    #[test]
    fn parse_rejects_invalid_toml() {
        assert!(PricingTable::parse("not toml [[[").is_err());
        assert!(PricingTable::parse(r#"[models."x"]"#).is_err()); // missing fields
    }

    #[test]
    fn user_override_path_prefers_xdg_config_home() {
        assert_eq!(
            user_override_path(Some("/xdg"), Path::new("/home/v")),
            PathBuf::from("/xdg/tycho/pricing.toml")
        );
        assert_eq!(
            user_override_path(None, Path::new("/home/v")),
            PathBuf::from("/home/v/.config/tycho/pricing.toml")
        );
    }
}
