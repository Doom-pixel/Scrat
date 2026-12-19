/// Public approximate USD pricing per 1,000,000 tokens: (input_rate, output_rate).
/// Returns `Some((0.0, 0.0))` for CLI subscriptions, local engines, and explicitly free models.
/// Returns `None` for unknown models so we never fabricate a fake rate.
pub fn lookup_model_rates_per_million(
    engine_type: &str,
    engine_id: &str,
    model: &str,
) -> Option<(f64, f64)> {
    if engine_type == "cli" || matches!(engine_id, "ollama" | "lmstudio") {
        return Some((0.0, 0.0));
    }

    let raw = model.trim().to_lowercase();
    if raw.is_empty() {
        return None;
    }

    if raw.ends_with(":free") || raw.ends_with("-free") {
        return Some((0.0, 0.0));
    }

    // Strip common provider/aggregator prefixes
    let normalized = raw
        .strip_prefix("accounts/fireworks/models/")
        .or_else(|| raw.strip_prefix("models/"))
        .or_else(|| raw.strip_prefix("openai/"))
        .or_else(|| raw.strip_prefix("google/"))
        .or_else(|| raw.strip_prefix("anthropic/"))
        .or_else(|| raw.strip_prefix("deepseek/"))
        .or_else(|| raw.strip_prefix("meta-llama/"))
        .or_else(|| raw.strip_prefix("mistralai/"))
        .or_else(|| raw.strip_prefix("x-ai/"))
        .unwrap_or(&raw);

    // OpenAI
    if normalized.contains("gpt-5-nano") {
        return Some((0.05, 0.40));
    }
    if normalized.contains("gpt-5-mini") {
        return Some((0.25, 2.00));
    }
    if normalized.contains("gpt-5") {
        return Some((1.25, 10.00));
    }
    if normalized.contains("gpt-4.1-nano") {
        return Some((0.10, 0.40));
    }
    if normalized.contains("gpt-4.1-mini") {
        return Some((0.40, 1.60));
    }
    if normalized.contains("gpt-4.1") {
        return Some((2.00, 8.00));
    }
    if normalized.contains("gpt-4o-mini") {
        return Some((0.15, 0.60));
    }
    if normalized.contains("gpt-4o") {
        return Some((2.50, 10.00));
    }
    if normalized.contains("o4-mini") || normalized.contains("o3-mini") {
        return Some((1.10, 4.40));
    }
    if normalized == "o3" || normalized.starts_with("o3-") {
        return Some((2.00, 8.00));
    }
    if normalized == "o1" || normalized.starts_with("o1-") {
        return Some((15.00, 60.00));
    }

    // Anthropic
    if normalized.contains("claude-opus-4") || normalized.contains("claude-3-opus") {
        return Some((15.00, 75.00));
    }
    if normalized.contains("claude-sonnet-4")
        || normalized.contains("claude-3-7-sonnet")
        || normalized.contains("claude-3.7-sonnet")
        || normalized.contains("claude-3-5-sonnet")
        || normalized.contains("claude-3.5-sonnet")
    {
        return Some((3.00, 15.00));
    }
    if normalized.contains("claude-haiku-4")
        || normalized.contains("claude-3-5-haiku")
        || normalized.contains("claude-3.5-haiku")
    {
        return Some((0.80, 4.00));
    }

    // Google Gemini
    if normalized.contains("gemini-2.5-flash-lite") {
        return Some((0.10, 0.40));
    }
    if normalized.contains("gemini-2.0-flash-lite") {
        return Some((0.075, 0.30));
    }
    if normalized.contains("gemini-2.5-flash") {
        return Some((0.30, 2.50));
    }
    if normalized.contains("gemini-2.0-flash") {
        return Some((0.10, 0.40));
    }
    if normalized.contains("gemini-1.5-flash") {
        return Some((0.075, 0.30));
    }
    if normalized.contains("gemini-2.5-pro") || normalized.contains("gemini-1.5-pro") {
        return Some((1.25, 10.00));
    }

    // DeepSeek
    if normalized.contains("deepseek-reasoner") || normalized.contains("deepseek-r1") {
        return Some((0.55, 2.19));
    }
    if normalized.contains("deepseek-chat")
        || normalized.contains("deepseek-v4")
        || normalized.contains("deepseek-flash")
        || normalized.contains("deepseek-v3")
    {
        return Some((0.27, 1.10));
    }

    // Mistral
    if normalized.contains("mistral-large") || normalized.contains("pixtral-large") {
        return Some((2.00, 6.00));
    }
    if normalized.contains("mistral-medium") {
        return Some((0.40, 2.00));
    }
    if normalized.contains("codestral") {
        return Some((0.30, 0.90));
    }
    if normalized.contains("mistral-small") {
        return Some((0.10, 0.30));
    }
    if normalized.contains("ministral") {
        return Some((0.10, 0.10));
    }

    // xAI (Grok)
    if normalized.contains("grok-3-mini") {
        return Some((0.30, 0.50));
    }
    if normalized.contains("grok-4") || normalized.contains("grok-3") {
        return Some((3.00, 15.00));
    }
    if normalized.contains("grok-2") {
        return Some((2.00, 10.00));
    }

    // Meta Llama / Groq / Cerebras / Together / Fireworks
    if normalized.contains("llama-4-scout") {
        return Some((0.11, 0.34));
    }
    if normalized.contains("llama-4-maverick") {
        return Some((0.20, 0.60));
    }
    if normalized.contains("llama-3.3-70b")
        || normalized.contains("llama-v3p3-70b")
        || normalized.contains("llama-3.1-70b")
    {
        return Some((0.59, 0.79));
    }
    if normalized.contains("llama-3.1-8b") || normalized.contains("llama-3.2") {
        return Some((0.05, 0.08));
    }
    if normalized.contains("qwen") {
        return Some((0.30, 0.90));
    }

    None
}

pub fn estimate_cost_usd(
    engine_type: &str,
    engine_id: &str,
    model: &str,
    input_tokens: i64,
    output_tokens: i64,
) -> f64 {
    let Some((in_rate, out_rate)) = lookup_model_rates_per_million(engine_type, engine_id, model)
    else {
        return 0.0;
    };
    let in_tok = input_tokens.max(0) as f64;
    let out_tok = output_tokens.max(0) as f64;
    ((in_tok * in_rate) + (out_tok * out_rate)) / 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::{estimate_cost_usd, lookup_model_rates_per_million};

    #[test]
    fn cli_local_and_free_models_cost_zero() {
        assert_eq!(
            estimate_cost_usd("cli", "opencode", "opencode/nemotron-3.5-super-vl-free", 5000, 1000),
            0.0
        );
        assert_eq!(
            estimate_cost_usd("api", "ollama", "qwen2.5-coder:7b", 5000, 1000),
            0.0
        );
        assert_eq!(
            estimate_cost_usd("api", "lmstudio", "local-model", 5000, 1000),
            0.0
        );
        assert_eq!(
            estimate_cost_usd("api", "openrouter", "google/gemini-2.5-flash:free", 5000, 1000),
            0.0
        );
    }

    #[test]
    fn computes_known_provider_and_openrouter_prefixed_costs() {
        let gpt = estimate_cost_usd("api", "openai", "gpt-4o-mini", 1_000_000, 1_000_000);
        assert!((gpt - 0.75).abs() < 1e-9);

        let gemini = estimate_cost_usd("api", "google_gemini", "gemini-2.5-flash", 100_000, 10_000);
        assert!((gemini - 0.055).abs() < 1e-9);

        let claude = estimate_cost_usd(
            "api",
            "openrouter",
            "anthropic/claude-sonnet-4",
            100_000,
            20_000,
        );
        assert!((claude - 0.60).abs() < 1e-9);

        let deepseek = estimate_cost_usd("api", "deepseek", "deepseek-chat", 1_000_000, 1_000_000);
        assert!((deepseek - 1.37).abs() < 1e-9);
    }

    #[test]
    fn unknown_models_return_none_and_zero_cost() {
        assert_eq!(
            lookup_model_rates_per_million("api", "custom_openai", "totally-unknown-xyz-99"),
            None
        );
        assert_eq!(
            estimate_cost_usd("api", "custom_openai", "totally-unknown-xyz-99", 50_000, 10_000),
            0.0
        );
    }
}
