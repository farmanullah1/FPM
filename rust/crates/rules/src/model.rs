// SPDX-License-Identifier: GPL-3.0-or-later
//! Declarative rule models (port of C# `RuleModels.cs`).

use crate::fact::FactValue;

/// Where a rule speaks; mirrors the `scope` enum in `rules.schema.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleScope {
    /// Home page.
    Home,
    /// Health check.
    Health,
    /// Process page.
    Process,
    /// Storage page.
    Storage,
    /// Startup apps page.
    Startup,
    /// Memory and boost.
    Memory,
    /// Cleaner.
    Cleaner,
    /// Audio Guard.
    Audio,
    /// Debloat.
    Debloat,
    /// Floating toolbar.
    Toolbar,
    /// Downloads.
    Downloads,
    /// Documents.
    Documents,
}

impl RuleScope {
    /// Schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Health => "health",
            Self::Process => "process",
            Self::Storage => "storage",
            Self::Startup => "startup",
            Self::Memory => "memory",
            Self::Cleaner => "cleaner",
            Self::Audio => "audio",
            Self::Debloat => "debloat",
            Self::Toolbar => "toolbar",
            Self::Downloads => "downloads",
            Self::Documents => "documents",
        }
    }
}

/// Rule severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSeverity {
    /// Information.
    Info,
    /// Warning.
    Warning,
    /// Critical.
    Critical,
}

impl RuleSeverity {
    /// Schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

/// Comparison operator for one condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleOperator {
    /// `>`
    Greater,
    /// `>=`
    GreaterOrEqual,
    /// `<`
    Less,
    /// `<=`
    LessOrEqual,
    /// `==`
    Equal,
    /// `!=`
    NotEqual,
}

impl RuleOperator {
    /// Readable symbol shared by the UI and the tests.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Greater => ">",
            Self::GreaterOrEqual => ">=",
            Self::Less => "<",
            Self::LessOrEqual => "<=",
            Self::Equal => "==",
            Self::NotEqual => "!=",
        }
    }
}

/// What FPM may offer when a rule fires. `None` is an observation only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSuggestedAction {
    /// Observation only.
    None,
    /// Open a page.
    OpenPage,
    /// Open a review plan.
    ReviewPlan,
    /// Offer to end a process.
    EndProcess,
    /// Offer to disable a startup entry.
    DisableStartup,
    /// Offer a boost.
    Boost,
}

impl RuleSuggestedAction {
    /// Schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::OpenPage => "open-page",
            Self::ReviewPlan => "review-plan",
            Self::EndProcess => "end-process",
            Self::DisableStartup => "disable-startup",
            Self::Boost => "boost",
        }
    }
}

/// Opt-in audio action a rule may request when it fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleAudioAction {
    /// No audio action.
    None,
    /// Mute the speaker.
    MuteSpeaker,
    /// Unmute the speaker.
    UnmuteSpeaker,
    /// Show a notification.
    Notify,
    /// Cap the speaker volume.
    CapSpeaker,
}

impl RuleAudioAction {
    /// Schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::MuteSpeaker => "mute-speaker",
            Self::UnmuteSpeaker => "unmute-speaker",
            Self::Notify => "notify",
            Self::CapSpeaker => "cap-speaker",
        }
    }
}

/// One comparison against one fact.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleCondition {
    /// Fact name.
    pub fact: String,
    /// Comparison operator.
    pub operator: RuleOperator,
    /// Threshold value.
    pub value: FactValue,
    /// Release margin used after the condition latched.
    pub hysteresis: f64,
}

/// Condition tree. Exactly one side is used per rule.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleExpression {
    /// Conditions that all must hold.
    pub all: Vec<RuleCondition>,
    /// Conditions where one is enough.
    pub any: Vec<RuleCondition>,
}

impl RuleExpression {
    /// True when this expression uses the `all` side.
    #[must_use]
    pub const fn is_all(&self) -> bool {
        !self.all.is_empty()
    }

    /// Active condition list.
    #[must_use]
    pub fn conditions(&self) -> &[RuleCondition] {
        if self.is_all() { &self.all } else { &self.any }
    }
}

/// One declarative rule.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// Stable rule id.
    pub id: String,
    /// Where the rule speaks.
    pub scope: RuleScope,
    /// Severity.
    pub severity: RuleSeverity,
    /// Enabled in the file or by an override.
    pub enabled: bool,
    /// Required continuous hold time in seconds.
    pub for_seconds: i32,
    /// Quiet time after firing in seconds.
    pub cooldown_seconds: i32,
    /// Condition tree.
    pub when: RuleExpression,
    /// Explanation shown to the user.
    pub explain: String,
    /// Suggested action.
    pub suggested_action: RuleSuggestedAction,
    /// Whether an opt-in audio action can run automatically.
    pub acts_automatically: bool,
    /// Opt-in audio action.
    pub audio_action: RuleAudioAction,
}

/// A parsed rule file.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleDocument {
    /// Schema version checked by the loader.
    pub schema_version: i32,
    /// Rules in file order.
    pub rules: Vec<Rule>,
}
