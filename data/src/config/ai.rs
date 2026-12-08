use serde::{Deserialize, Serialize};
use std::fmt;

const KEYCHAIN_SERVICE: &str = "ai";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum AiProvider {
    #[default]
    OpenAi,
    OpenRouter,
    DeepSeek,
    XAi,
    Groq,
    Mistral,
    Anthropic,
    Gemini,
    Custom,
}

impl AiProvider {
    pub const ALL: [Self; 9] = [
        Self::OpenAi,
        Self::OpenRouter,
        Self::DeepSeek,
        Self::XAi,
        Self::Groq,
        Self::Mistral,
        Self::Anthropic,
        Self::Gemini,
        Self::Custom,
    ];
}

impl fmt::Display for AiProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpenAi => write!(f, "OpenAI"),
            Self::OpenRouter => write!(f, "OpenRouter"),
            Self::DeepSeek => write!(f, "DeepSeek"),
            Self::XAi => write!(f, "xAI (Grok)"),
            Self::Groq => write!(f, "Groq"),
            Self::Mistral => write!(f, "Mistral"),
            Self::Anthropic => write!(f, "Anthropic"),
            Self::Gemini => write!(f, "Gemini"),
            Self::Custom => write!(f, "Custom (OpenAI-compatible)"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct AiConfig {
    pub provider: AiProvider,
    pub base_url: String,
    pub model: String,
    pub short_bars: u16,
    pub long_bars: u16,
    pub timeout_secs: u16,
    /// Draw the AI result on the analysed chart.
    pub show_on_chart: bool,
    /// Support and resistance lines.
    pub chart_levels: bool,
    /// Entry, stop loss, targets and the entry marker.
    pub chart_trade: bool,
    /// Local MCP server for external AI clients.
    pub mcp_enabled: bool,
    /// Expose order tools over MCP; each order still needs in-app confirmation.
    pub mcp_trading: bool,
    pub mcp_port: u16,
    /// Providers pinned to the AI panel tab bar, each remembering its endpoint and model.
    pub providers: Vec<ProviderProfile>,
    /// Limits of the active model; auto-filled from the provider's model list.
    pub limits: ModelLimits,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ProviderProfile {
    pub provider: AiProvider,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub limits: ModelLimits,
}

/// Token limits of a model; 0 means unknown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct ModelLimits {
    pub context_tokens: u32,
    pub max_output_tokens: u32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self::for_provider(AiProvider::OpenAi)
    }
}

impl AiConfig {
    pub fn for_provider(provider: AiProvider) -> Self {
        let (base_url, model) = match provider {
            AiProvider::OpenAi => ("https://api.openai.com/v1", "gpt-4.1-mini"),
            AiProvider::OpenRouter => ("https://openrouter.ai/api/v1", "openai/gpt-4.1-mini"),
            AiProvider::DeepSeek => ("https://api.deepseek.com/v1", "deepseek-chat"),
            AiProvider::XAi => ("https://api.x.ai/v1", "grok-4"),
            AiProvider::Groq => ("https://api.groq.com/openai/v1", "llama-3.3-70b-versatile"),
            AiProvider::Mistral => ("https://api.mistral.ai/v1", "mistral-small-latest"),
            AiProvider::Anthropic => ("https://api.anthropic.com/v1", "claude-sonnet-4-20250514"),
            AiProvider::Gemini => (
                "https://generativelanguage.googleapis.com/v1beta",
                "gemini-2.5-flash",
            ),
            AiProvider::Custom => ("http://127.0.0.1:11434/v1", ""),
        };
        Self {
            provider,
            base_url: base_url.to_string(),
            model: model.to_string(),
            short_bars: 30,
            long_bars: 120,
            timeout_secs: 180,
            show_on_chart: true,
            chart_levels: true,
            chart_trade: true,
            mcp_enabled: false,
            mcp_trading: false,
            mcp_port: 47821,
            providers: Vec::new(),
            limits: ModelLimits::default(),
        }
    }

    pub fn is_pinned(&self) -> bool {
        self.providers.iter().any(|p| p.provider == self.provider)
    }

    pub fn set_pinned(&mut self, pinned: bool) {
        self.providers.retain(|p| p.provider != self.provider);
        if pinned {
            self.providers.push(ProviderProfile {
                provider: self.provider,
                base_url: self.base_url.clone(),
                model: self.model.clone(),
                limits: self.limits,
            });
        }
    }

    /// Copies the active endpoint and model into its pinned profile, if any.
    pub fn sync_profile(&mut self) {
        if let Some(profile) = self
            .providers
            .iter_mut()
            .find(|p| p.provider == self.provider)
        {
            profile.base_url = self.base_url.clone();
            profile.model = self.model.clone();
            profile.limits = self.limits;
        }
    }

    /// Switches provider, restoring a pinned profile or falling back to the preset.
    pub fn switch_provider(&mut self, provider: AiProvider) {
        self.sync_profile();
        let preset = Self::for_provider(provider);
        let saved = self.providers.iter().find(|p| p.provider == provider);
        self.base_url = saved.map_or(preset.base_url, |p| p.base_url.clone());
        self.model = saved.map_or(preset.model, |p| p.model.clone());
        self.limits = saved.map_or(preset.limits, |p| p.limits);
        self.provider = provider;
    }
}

fn entry_for(config: &AiConfig) -> Result<keyring::Entry, keyring::Error> {
    let account = format!(
        "{}:{}",
        config.provider,
        config.base_url.trim_end_matches('/')
    );
    super::keychain::entry(KEYCHAIN_SERVICE, &account)
}

pub fn load_api_key(config: &AiConfig) -> Option<String> {
    entry_for(config).ok()?.get_password().ok()
}

pub fn save_api_key(config: &AiConfig, api_key: &str) -> Result<(), String> {
    if api_key.trim().is_empty() {
        return Err("API key cannot be empty.".to_string());
    }
    entry_for(config)
        .map_err(|error| format!("Failed to access the system keychain: {error}"))?
        .set_password(api_key)
        .map_err(|error| format!("Failed to store the API key: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_saved_state_uses_ai_defaults() {
        let config: AiConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(config, AiConfig::default());
        assert_eq!(config.timeout_secs, 180);
    }

    #[test]
    fn pinned_providers_keep_their_own_model() {
        let mut config = AiConfig {
            model: "my-openai-model".to_string(),
            ..AiConfig::default()
        };
        config.set_pinned(true);
        config.switch_provider(AiProvider::Anthropic);
        assert_eq!(config.model, "claude-sonnet-4-20250514");
        config.model = "my-claude".to_string();
        config.set_pinned(true);
        config.switch_provider(AiProvider::OpenAi);
        assert_eq!(config.model, "my-openai-model");
        config.switch_provider(AiProvider::Anthropic);
        assert_eq!(config.model, "my-claude");
        assert_eq!(config.providers.len(), 2);
    }

    #[test]
    fn provider_presets_have_endpoints_and_models() {
        for provider in AiProvider::ALL {
            let config = AiConfig::for_provider(provider);
            assert!(!config.base_url.is_empty());
            if provider != AiProvider::Custom {
                assert!(!config.model.is_empty());
            }
        }
    }
}
