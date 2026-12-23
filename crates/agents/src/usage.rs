//! What agents use: tokens and what they cost, and what's left of the plan that pays for them.

/// What one turn used, per model: tokens, and what they cost when the agent says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TurnUsage {
    pub models: Vec<ModelTokens>,
    /// How long the turn took, in ms.
    pub duration_ms: Option<u64>,
    /// How much of that was waiting on the model, in ms.
    pub api_ms: Option<u64>,
}

impl TurnUsage {
    /// The turn's cost, if the agent priced any of it.
    pub fn cost_usd(&self) -> Option<f64> {
        let priced: Vec<f64> = self.models.iter().filter_map(|m| m.cost_usd).collect();
        (!priced.is_empty()).then(|| priced.iter().sum())
    }
}

/// One model's share of a turn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelTokens {
    pub model: String,
    /// Input tokens not read from the cache.
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    /// Output tokens spent reasoning, when reported apart (also counted in `output`).
    pub reasoning: u64,
    pub cost_usd: Option<f64>,
}

impl ModelTokens {
    pub(crate) fn of(model: &str) -> ModelTokens {
        ModelTokens { model: model.into(), ..ModelTokens::default() }
    }

    pub(crate) fn add(&mut self, other: &ModelTokens) {
        self.input += other.input;
        self.output += other.output;
        self.cache_read += other.cache_read;
        self.cache_write += other.cache_write;
        self.reasoning += other.reasoning;
        self.cost_usd = match (self.cost_usd, other.cost_usd) {
            (Some(a), Some(b)) => Some(a + b),
            (a, b) => a.or(b),
        };
    }

    /// What's been used since `before`, of a total that only grows.
    pub(crate) fn since(&self, before: &ModelTokens) -> ModelTokens {
        ModelTokens {
            model: self.model.clone(),
            input: self.input.saturating_sub(before.input),
            output: self.output.saturating_sub(before.output),
            cache_read: self.cache_read.saturating_sub(before.cache_read),
            cache_write: self.cache_write.saturating_sub(before.cache_write),
            reasoning: self.reasoning.saturating_sub(before.reasoning),
            cost_usd: self.cost_usd.map(|c| (c - before.cost_usd.unwrap_or(0.0)).max(0.0)),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.input + self.output + self.cache_read + self.cache_write == 0
    }
}

/// The agent's account is out of usage (Claude's 5-hour or weekly limit, a Codex plan's limit):
/// nothing runs on it until the limit resets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageLimit {
    /// When usage comes back, in Unix seconds, if the agent said.
    pub resets_at: Option<u64>,
    /// What the agent said ("You've hit your 5-hour limit · resets 2:10am (America/New_York)").
    pub message: String,
}

impl UsageLimit {
    /// The limit an agent's error message describes, if it's about running out of usage.
    /// Understands Claude Code's "You've hit your 5-hour limit · resets 2:10am", its older
    /// "Claude AI usage limit reached|1767225600" (with the reset time), and Codex's "You've hit
    /// your usage limit".
    pub fn from_message(text: &str) -> Option<UsageLimit> {
        let t = text.trim();
        let lower = t.to_lowercase();
        let about_usage = (lower.contains("hit your") && lower.contains("limit"))
            || lower.contains("usage limit")
            || (lower.contains("limit reached") && lower.contains("resets"));
        if !about_usage {
            return None;
        }
        let resets_at = t.rsplit_once('|').and_then(|(_, n)| n.trim().parse::<u64>().ok());
        let message = t.split_once('|').map_or(t, |(m, _)| m).trim().to_string();
        Some(UsageLimit { resets_at, message })
    }
}

/// The state of an account that keeps its agent from working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    OutOfUsage(UsageLimit),
    /// Nobody is signed in, or the sign-in expired.
    SignedOut,
}

/// One window of an account's plan (Claude's 5 hours and week, a Codex plan's own): how much of
/// it is used, and when it starts over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// How long it is.
    pub minutes: u32,
    /// How much of it is used, in percent: 100 is all of it.
    pub used: u8,
    /// When it starts over, in Unix seconds, if the agent said.
    pub resets_at: Option<u64>,
}

impl Window {
    /// A window `used` in percent, kept to 0–100. Less than all is never said to be all.
    pub(crate) fn new(minutes: u32, used: f64, resets_at: Option<u64>) -> Window {
        let whole = if used < 100.0 { used.round().clamp(0.0, 99.0) } else { 100.0 };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "kept to 0-100 above")]
        Window { minutes, used: whole as u8, resets_at }
    }
}
