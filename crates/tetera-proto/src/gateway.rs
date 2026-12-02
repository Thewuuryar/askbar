//! Wire types of the model-gateway API, `/api/model-gateway/v1` (ADR 0054, ADR 0014).
//!
//! What the admin pushes (`PUT /config`, with the provider keys) and what the server sends and gets back
//! (`POST /chat`, a Server-Sent Events stream). A provider's error text is not here: the server gets a
//! code and a class, and the text goes to the auditor sealed.

use crate::{AuditKey, Billing, Budget, CatalogEntry, ErrorCode, ProviderKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// One provider as the gateway runs it. Holds the key: no `Debug` output, log line or error shows it.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GatewayProvider {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ProviderKind,
    #[serde(default)]
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u32>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// The provider's API key. Empty for a provider that needs none (a local server). Never returned by
    /// any endpoint.
    #[serde(default)]
    pub api_key: String,
    /// How it is paid for: a subscription's tokens do not count toward the budget (plan step 3.2).
    #[serde(default)]
    pub billing: Billing,
}

impl fmt::Debug for GatewayProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayProvider")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("type", &self.kind)
            .field("model", &self.model)
            .field("api_key", &if self.api_key.is_empty() { "(none)" } else { "(set)" })
            .finish_non_exhaustive()
    }
}

/// The approval signing key (plan step P5.3): the PKCS#8 Ed25519 private key, base64url without padding, and the version
/// of the pair, which changes on rotation. Held in memory only; no `Debug` output shows the key.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalSigningKey {
    pub version: u64,
    pub pkcs8: String,
}

impl fmt::Debug for ApprovalSigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApprovalSigningKey").field("version", &self.version).field("pkcs8", &"(set)").finish()
    }
}

/// The six roles of a model call (plan E6), the label a span carries in `role`. The old names parse as aliases of the
/// role that replaced them; the wire word of a role is its lowercase name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    #[serde(alias = "chat.manual", alias = "chat.auto")]
    Chat,
    #[serde(alias = "search.writer", alias = "research.writer")]
    Writer,
    #[serde(alias = "search.query", alias = "research.researcher", alias = "agent.worker", alias = "library.fill")]
    Worker,
    #[serde(alias = "agent.planner", alias = "agent.fixer", alias = "library.author")]
    Planner,
    #[serde(alias = "judge.review", alias = "code.review")]
    Judge,
    #[serde(alias = "watch.match", alias = "library.match", alias = "step_check")]
    Decider,
}

/// What a call is for: the old role name, which a request and the task cap still go by (plan W4.1) and the
/// `purpose` of a span. A fixed set of labels, never text. The pins were re-keyed to `Role` in E6.2; a request's
/// `role` field is still keyed by purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Purpose {
    #[serde(rename = "chat.manual")]
    ChatManual,
    #[serde(rename = "search.query")]
    SearchQuery,
    #[serde(rename = "search.writer")]
    SearchWriter,
    #[serde(rename = "research.researcher")]
    ResearchResearcher,
    #[serde(rename = "research.writer")]
    ResearchWriter,
    #[serde(rename = "judge.review")]
    JudgeReview,
}

impl Purpose {
    /// The role that replaced this name.
    pub fn role(self) -> Role {
        match self {
            Purpose::ChatManual => Role::Chat,
            Purpose::SearchQuery | Purpose::ResearchResearcher => Role::Worker,
            Purpose::SearchWriter | Purpose::ResearchWriter => Role::Writer,
            Purpose::JudgeReview => Role::Judge,
        }
    }

    /// The purposes of a research task: their calls count against the task's token cap, keyed by the generation id.
    pub fn is_task(self) -> bool {
        matches!(self, Purpose::ResearchResearcher | Purpose::ResearchWriter | Purpose::JudgeReview)
    }
}

/// A feature the admin can toggle with a per-feature settings boolean (plan E3). The wire word is the settings key
/// that controls it, so a map keyed by `Feature` serializes to the existing per-feature booleans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Feature {
    /// Whether quick search is on for everyone (plan P8.6e).
    #[serde(rename = "quick_search_enabled")]
    QuickSearch,
    /// Whether research is on for everyone (plan P5B.1).
    #[serde(rename = "research_enabled")]
    Research,
}

impl Feature {
    /// The settings key that controls this feature, e.g. `quick_search_enabled`.
    pub fn settings_key(self) -> &'static str {
        match self {
            Feature::QuickSearch => "quick_search_enabled",
            Feature::Research => "research_enabled",
        }
    }
}

/// One weighted entry in a role's pin list (plan E6.2). A single entry per role after the migration; the schema is ready
/// for weighted choice later.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeightedPin {
    pub provider_id: String,
    pub model: String,
    #[serde(default = "one")]
    pub weight: u32,
}

fn one() -> u32 {
    1
}

impl WeightedPin {
    /// The pin as `provider/model`, the form the gateway turns into a call.
    pub fn model_id(&self) -> String {
        crate::model_id(&self.provider_id, &self.model)
    }
}

impl<'de> Deserialize<'de> for WeightedPin {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = WeightedPin;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a weighted pin object or a provider/model string")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                let (provider_id, model) = v.split_once('/').ok_or_else(|| E::custom("expected provider/model"))?;
                Ok(WeightedPin { provider_id: provider_id.into(), model: model.into(), weight: 1 })
            }

            fn visit_map<M>(self, map: M) -> Result<Self::Value, M::Error>
            where
                M: serde::de::MapAccess<'de>,
            {
                #[derive(Deserialize)]
                struct Fields {
                    provider_id: String,
                    model: String,
                    #[serde(default = "one")]
                    weight: u32,
                }
                let fields: Fields = Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                Ok(WeightedPin { provider_id: fields.provider_id, model: fields.model, weight: fields.weight })
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

fn deserialize_role_pins<'de, D>(deserializer: D) -> Result<BTreeMap<Role, WeightedPin>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct Visitor;

    impl<'de> serde::de::Visitor<'de> for Visitor {
        type Value = BTreeMap<Role, WeightedPin>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a map of role pins")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
            M: serde::de::MapAccess<'de>,
        {
            let mut groups: BTreeMap<Role, Vec<WeightedPin>> = BTreeMap::new();
            while let Some((role, pin)) = map.next_entry::<Role, WeightedPin>()? {
                groups.entry(role).or_default().push(pin);
            }
            let mut out = BTreeMap::new();
            for (role, pins) in groups {
                if pins.len() == 1 {
                    out.insert(role, pins.into_iter().next().unwrap());
                    continue;
                }
                let first = &pins[0];
                if pins.iter().all(|p| p.provider_id == first.provider_id && p.model == first.model) {
                    out.insert(role, first.clone());
                }
                // Different models: discard all (owner's merge rule for old purpose collisions).
            }
            Ok(out)
        }
    }

    deserializer.deserialize_map(Visitor)
}

/// The model a request's purpose is pinned to, as `provider/model`. `Ok(None)` when the request names none. A purpose
/// with no pin is refused: `role_not_pinned`.
pub fn pinned_model(pins: &BTreeMap<Role, WeightedPin>, purpose: Option<Purpose>) -> Result<Option<String>, ErrorCode> {
    match purpose {
        None => Ok(None),
        Some(r) => match pins.get(&r.role()) {
            Some(pin) => Ok(Some(pin.model_id())),
            None => Err(ErrorCode::RoleNotPinned),
        },
    }
}

/// `PUT /config`: everything the gateway needs to run. Replaces the whole of the earlier one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GatewayConfig {
    /// Which configuration this is; `GET /status` reports it back, so the admin sees whether a push is due.
    pub version: u64,
    pub providers: Vec<GatewayProvider>,
    /// The key provider errors are sealed to. Without one the gateway refuses to call a provider: it could not
    /// record what the provider said.
    pub audit_public_key: Option<AuditKey>,
    /// How long a generation may run, so a turn the server never finishes is ended 60 seconds after it.
    #[serde(default = "default_timeout")]
    pub generation_timeout_secs: u32,
    /// The token budget, authoritative here (ADR 0014): the server holds a copy to refuse early and to show usage.
    #[serde(default)]
    pub budget: Budget,
    /// While on, the gateway starts no reply.
    #[serde(default)]
    pub kill_switch: bool,
    /// When the switch goes on, also stop the replies already running (the default).
    #[serde(default = "yes")]
    pub kill_switch_aborts_running: bool,
    /// Users whose replies are stopped, whatever else is allowed: the emergency stop for one person. Their running
    /// replies are stopped too.
    #[serde(default)]
    pub paused_users: Vec<String>,
    /// The approved models (ADR 0014): a reply may use one of these and nothing else, so an empty catalog approves
    /// nothing. The gateway serves it to the server (`GET /catalog`).
    #[serde(default)]
    pub catalog: Vec<CatalogEntry>,
    /// The catalog's default, `provider/model`: what a send that names no model uses. Present exactly when the catalog
    /// is not empty.
    #[serde(default)]
    pub default_model: Option<String>,
    /// The key approvals are signed with. Absent until the admin has one to push; the gateway then signs nothing.
    #[serde(default)]
    pub approval_key: Option<ApprovalSigningKey>,
    /// How long a signed approval lasts (plan step P5.4).
    #[serde(default = "default_approval_ttl")]
    pub approval_ttl_secs: u32,
    /// The model each role uses, `provider/model` (plan E6.2). Empty until the admin pins one, and left out of the JSON
    /// while empty, so a configuration without pins keeps its version. Old purpose-keyed pins still parse: aliases map
    /// them to their role, and a role with two old pins pointing at different models is left empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", deserialize_with = "deserialize_role_pins")]
    pub role_pins: BTreeMap<Role, WeightedPin>,
    /// The quick-search limits (plan W5.1), each within its bounds. Absent before the admin pushes them: the defaults.
    #[serde(default)]
    pub quick_search: crate::quick_search::QuickSearchLimits,
    /// Whether quick search is on for everyone (plan P8.6e). A configuration that leaves it out keeps search on.
    #[serde(default = "yes")]
    pub quick_search_enabled: bool,
    /// The research task limits (plan P5B.1), each within its bounds. Absent before the admin pushes them: the defaults.
    #[serde(default)]
    pub task_limits: crate::research::TaskLimits,
    /// Whether research is on for everyone (plan P5B.1). A configuration that leaves it out keeps research on.
    #[serde(default = "yes")]
    pub research_enabled: bool,
    /// The PII settings (plan PII-P1.1). Off until the admin turns detection on; left out of the JSON while off.
    #[serde(default, skip_serializing_if = "crate::pii::PiiConfig::is_default")]
    pub pii: crate::pii::PiiConfig,
    /// Whether the gateway plants and checks the context canary (ADR 0054). A configuration that leaves it out keeps it on.
    #[serde(default = "yes")]
    pub canary_enabled: bool,
}

fn default_approval_ttl() -> u32 {
    crate::DEFAULT_APPROVAL_TTL_SECS
}

fn yes() -> bool {
    true
}

fn default_timeout() -> u32 {
    crate::DEFAULT_GENERATION_TIMEOUT_SECS
}

/// One message of a request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn new(role: &str, content: &str) -> Self {
        Self { role: role.into(), content: content.into() }
    }
}

/// Drop empty messages and leading assistant turns, and never send two messages with the same role
/// in a row (some APIs reject that).
///
/// Two user messages in a row mean the earlier one got no reply: its turn failed, or was stopped,
/// timed out or interrupted before any text. Only the last of them is kept. Sending the unanswered
/// ones again would repeat whatever made them fail (a question the provider refuses would stick the
/// conversation for good) and mix old questions into the new one; the person retries a question on
/// purpose instead. Consecutive assistant messages are joined.
pub fn normalize(messages: &[ChatMessage]) -> Vec<ChatMessage> {
    let mut out: Vec<ChatMessage> = Vec::new();
    for m in messages {
        if m.content.trim().is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.role == m.role && m.role == "user" => *last = m.clone(),
            Some(last) if last.role == m.role => {
                last.content.push_str("\n\n");
                last.content.push_str(&m.content);
            }
            None if m.role != "user" => continue,
            _ => out.push(m.clone()),
        }
    }
    out
}

/// Of a `normalize`d history (question, reply, ..., the new question), the new question and the
/// `turns` question-and-reply pairs before it. 0 keeps everything.
pub fn last_turns(messages: Vec<ChatMessage>, turns: u32) -> Vec<ChatMessage> {
    let keep = (turns as usize).saturating_mul(2).saturating_add(1);
    if turns == 0 || messages.len() <= keep {
        return messages;
    }
    messages[messages.len() - keep..].to_vec()
}

/// `POST /chat`: one generation. The ids are the caller's own; the gateway records them with the turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatRequest {
    pub provider_id: String,
    /// The model to call, one the catalog approves for this provider.
    pub model: String,
    /// What the request is for: the old role name, a `Purpose` (`Purpose::role` is its `Role`), so an old server and a
    /// new gateway understand each other. Left out of the JSON when none, so a request without it is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Purpose>,
    pub user_id: String,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub space_id: Option<String>,
    #[serde(default)]
    pub conversation_id: Option<String>,
    /// The generation id: the trace id of every span of this reply.
    pub generation_id: String,
    pub system: String,
    pub messages: Vec<ChatMessage>,
}

/// What a failed try means (the router's three classes, ADR 0014).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    /// Worth another try: the network, a rate limit, the provider's own trouble.
    Retryable,
    /// The provider does not accept the key (or there is none). The administrator should be told.
    AuthFailed,
    /// The provider refuses the request itself.
    Fatal,
}

/// The events of the `POST /chat` stream, in the order they come: `span` once, then any number of `delta` and
/// `usage`, then one `done` or one `error`. The `event:` line carries the name and `data:` the JSON of the
/// matching variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum ChatEvent {
    /// The turn span the gateway opened, acknowledged by the auditor. The server adds its payloads and its
    /// finish record to it.
    Span { span_id: String, trace_id: String },
    /// A piece of the reply, and which try it belongs to.
    Delta { text: String },
    /// Tokens as the provider has counted them so far.
    Usage { input: Option<u64>, output: Option<u64>, cache_read: Option<u64>, cache_write: Option<u64>, estimated: bool },
    /// The reply is complete.
    Done { finish_reason: Option<String>, ttft_ms: Option<u64>, attempts: u32 },
    /// The generation failed. A code, never the provider's words.
    Error { code: String, class: FailureClass, retry_after_secs: Option<u64>, attempts: u32 },
}

impl ChatEvent {
    /// The `event:` name on the wire.
    pub fn name(&self) -> &'static str {
        match self {
            ChatEvent::Span { .. } => "span",
            ChatEvent::Delta { .. } => "delta",
            ChatEvent::Usage { .. } => "usage",
            ChatEvent::Done { .. } => "done",
            ChatEvent::Error { .. } => "error",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(role: &str, c: &str) -> ChatMessage {
        ChatMessage::new(role, c)
    }

    #[test]
    fn last_turns_keeps_the_new_question_and_the_pairs_before_it() {
        let conv = || vec![m("user", "q1"), m("assistant", "a1"), m("user", "q2"), m("assistant", "a2"), m("user", "q3")];
        assert_eq!(last_turns(conv(), 0), conv(), "0 sends everything");
        assert_eq!(last_turns(conv(), 1), vec![m("user", "q2"), m("assistant", "a2"), m("user", "q3")]);
        assert_eq!(last_turns(conv(), 2), conv());
        assert_eq!(last_turns(conv(), 1000), conv(), "more than there is sends all");
        assert_eq!(last_turns(vec![m("user", "only")], 1), vec![m("user", "only")], "the new question is always sent");
        // After normalize, a failed question takes no place in the count.
        let h = normalize(&[
            m("user", "q1"),
            m("assistant", "a1"),
            m("user", "failed"),
            m("user", "q2"),
            m("assistant", "a2"),
            m("user", "q3"),
        ]);
        assert_eq!(last_turns(h, 1), vec![m("user", "q2"), m("assistant", "a2"), m("user", "q3")]);
    }

    #[test]
    fn normalize_keeps_the_last_unanswered_question_and_trims() {
        let out = normalize(&[
            m("assistant", "stray"),
            m("user", "a"),
            m("user", "b"),
            m("assistant", "  "),
            m("assistant", "c"),
            m("user", "d"),
        ]);
        assert_eq!(out, vec![m("user", "b"), m("assistant", "c"), m("user", "d")], "a got no reply, so only b is sent");
        assert!(normalize(&[m("assistant", "only")]).is_empty());
        // A failed question is not carried into the next turn.
        let out = normalize(&[m("user", "hello"), m("assistant", "hi"), m("user", "fail"), m("user", "429"), m("user", "hello again")]);
        assert_eq!(out, vec![m("user", "hello"), m("assistant", "hi"), m("user", "hello again")]);
        // Two assistant messages in a row are still joined.
        assert_eq!(normalize(&[m("user", "q"), m("assistant", "x"), m("assistant", "y")]), vec![m("user", "q"), m("assistant", "x\n\ny")]);
    }

    #[test]
    fn a_provider_never_shows_its_key_in_debug_output() {
        let p = GatewayProvider {
            id: "p".into(),
            name: "n".into(),
            kind: ProviderKind::OpenAi,
            base_url: String::new(),
            model: "m".into(),
            max_tokens: None,
            context_tokens: None,
            temperature: None,
            headers: Default::default(),
            api_key: "sk-marker-secret".into(),
            billing: Billing::Metered,
        };
        let cfg = GatewayConfig {
            version: 1,
            providers: vec![p.clone()],
            audit_public_key: None,
            generation_timeout_secs: 300,
            budget: Budget::default(),
            kill_switch: false,
            kill_switch_aborts_running: true,
            paused_users: vec![],
            catalog: vec![],
            default_model: None,
            approval_key: Some(ApprovalSigningKey { version: 1, pkcs8: "marker-approval-key".into() }),
            approval_ttl_secs: 60,
            role_pins: BTreeMap::new(),
            quick_search: Default::default(),
            quick_search_enabled: true,
            task_limits: Default::default(),
            research_enabled: true,
            pii: Default::default(),
            canary_enabled: true,
        };
        for shown in [format!("{p:?}"), format!("{p:#?}"), format!("{cfg:?}")] {
            assert!(!shown.contains("sk-marker-secret"), "{shown}");
            assert!(!shown.contains("marker-approval-key"), "{shown}");
            assert!(shown.contains("(set)"));
        }
    }

    #[test]
    fn a_configuration_from_before_the_budget_has_no_limits_no_stop_and_aborts_running_ones() {
        let cfg: GatewayConfig = serde_json::from_str(r#"{"version":1,"providers":[],"audit_public_key":null}"#).unwrap();
        assert_eq!(cfg.pii, crate::pii::PiiConfig::default(), "a configuration without PII settings has detection off");
        let old = serde_json::to_value(&cfg).unwrap();
        assert!(old.get("pii").is_none(), "the default PII settings are left out, so the version does not change");
        assert_eq!(
            (cfg.budget, cfg.kill_switch, cfg.kill_switch_aborts_running, cfg.paused_users),
            (Budget::default(), false, true, vec![])
        );
        assert!(cfg.quick_search_enabled, "a configuration that leaves it out keeps quick search on");
        assert!(cfg.research_enabled, "a configuration that leaves it out keeps research on");
        assert!(cfg.canary_enabled, "a configuration that leaves it out keeps the canary on");
        assert_eq!(cfg.task_limits, crate::research::TaskLimits::DEFAULT);
        assert_eq!((cfg.catalog, cfg.default_model), (vec![], None), "no catalog approves no model");
        let p: GatewayProvider = serde_json::from_str(r#"{"id":"p","name":"n","type":"openai","model":"m"}"#).unwrap();
        assert_eq!(p.billing, Billing::Metered, "metered unless it says it is a subscription");
    }

    #[test]
    fn events_round_trip_and_each_names_itself() {
        let events = [
            ChatEvent::Span { span_id: "s".into(), trace_id: "t".into() },
            ChatEvent::Delta { text: "hi".into() },
            ChatEvent::Usage { input: Some(1), output: None, cache_read: None, cache_write: None, estimated: false },
            ChatEvent::Done { finish_reason: Some("stop".into()), ttft_ms: Some(5), attempts: 1 },
            ChatEvent::Error { code: "http_401".into(), class: FailureClass::AuthFailed, retry_after_secs: None, attempts: 1 },
        ];
        for e in events {
            let wire = serde_json::to_value(&e).unwrap();
            assert_eq!(wire["event"], e.name(), "the tag is the event name");
            assert_eq!(serde_json::from_value::<ChatEvent>(wire).unwrap(), e);
        }
    }

    #[test]
    fn a_config_and_request_from_before_roles_parse_unchanged_and_purposes_are_dotted_strings() {
        let cfg: GatewayConfig = serde_json::from_str(r#"{"version":1,"providers":[],"audit_public_key":null}"#).unwrap();
        assert!(cfg.role_pins.is_empty());
        let old = r#"{"provider_id":"p","model":"m","user_id":"u","generation_id":"g","system":"","messages":[]}"#;
        let req: ChatRequest = serde_json::from_str(old).unwrap();
        assert_eq!(req.role, None);
        assert!(serde_json::to_value(&req).unwrap().get("role").is_none(), "no role, no key");
        let pinned: GatewayConfig =
            serde_json::from_str(r#"{"version":1,"providers":[],"audit_public_key":null,"role_pins":{"search.query":"p/m"}}"#).unwrap();
        assert_eq!(
            pinned.role_pins,
            BTreeMap::from([(Role::Worker, WeightedPin { provider_id: "p".into(), model: "m".into(), weight: 1 })]),
            "old purpose key parses as its role"
        );
        assert_eq!(
            serde_json::to_value(&pinned).unwrap()["role_pins"],
            serde_json::json!({"worker": {"provider_id":"p","model":"m","weight":1}}),
            "pins serialize under their new role key"
        );
        let purposes = [
            (Purpose::ChatManual, "chat.manual", Role::Chat, false),
            (Purpose::SearchQuery, "search.query", Role::Worker, false),
            (Purpose::SearchWriter, "search.writer", Role::Writer, false),
            (Purpose::ResearchResearcher, "research.researcher", Role::Worker, true),
            (Purpose::ResearchWriter, "research.writer", Role::Writer, true),
            (Purpose::JudgeReview, "judge.review", Role::Judge, true),
        ];
        for (purpose, s, role, task) in purposes {
            assert_eq!(serde_json::to_value(purpose).unwrap(), s);
            assert_eq!(serde_json::from_value::<Purpose>(serde_json::json!(s)).unwrap(), purpose);
            assert_eq!((purpose.role(), purpose.is_task()), (role, task));
            // An old request keeps its purpose, so the task cap is counted as before.
            let req = old.replacen(r#""system""#, &format!(r#""role":"{s}","system""#), 1);
            let req: ChatRequest = serde_json::from_str(&req).unwrap();
            assert_eq!((req.role, req.role.is_some_and(Purpose::is_task)), (Some(purpose), task));
            assert_eq!(serde_json::to_value(&req).unwrap()["role"], s, "and sends it on unchanged");
        }
        assert!(serde_json::from_value::<Purpose>(serde_json::json!("agent.worker")).is_err(), "no call has that purpose yet");
        assert!(serde_json::from_value::<Purpose>(serde_json::json!("research.editor")).is_err(), "a purpose outside the list fails");
    }

    #[test]
    fn six_roles_have_lowercase_words_and_every_old_name_is_an_alias() {
        let names: [(Role, &str, &[&str]); 6] = [
            (Role::Chat, "chat", &["chat.manual", "chat.auto"]),
            (Role::Writer, "writer", &["search.writer", "research.writer"]),
            (Role::Worker, "worker", &["search.query", "research.researcher", "agent.worker", "library.fill"]),
            (Role::Planner, "planner", &["agent.planner", "agent.fixer", "library.author"]),
            (Role::Judge, "judge", &["judge.review", "code.review"]),
            (Role::Decider, "decider", &["watch.match", "library.match", "step_check"]),
        ];
        for (role, word, old) in names {
            assert_eq!(serde_json::to_value(role).unwrap(), word);
            for s in std::iter::once(word).chain(old.iter().copied()) {
                assert_eq!(serde_json::from_value::<Role>(serde_json::json!(s)).unwrap(), role, "{s}");
            }
        }
        assert!(serde_json::from_value::<Role>(serde_json::json!("research.editor")).is_err(), "a role outside the list fails");
    }

    #[test]
    fn a_purpose_with_no_pin_is_refused_and_a_pinned_purpose_resolves_to_its_model() {
        let pins = BTreeMap::from([(Role::Worker, WeightedPin { provider_id: "p".into(), model: "m".into(), weight: 1 })]);
        assert_eq!(pinned_model(&pins, None), Ok(None), "no purpose: nothing to resolve");
        assert_eq!(pinned_model(&pins, Some(Purpose::SearchQuery)), Ok(Some("p/m".to_string())));
        let refused = pinned_model(&pins, Some(Purpose::ChatManual)).unwrap_err();
        assert_eq!((refused, refused.as_str(), refused.status()), (ErrorCode::RoleNotPinned, "role_not_pinned", 400));
    }

    #[test]
    fn old_purpose_pins_merge_on_their_role_and_discard_different_models() {
        // Same model for the two purposes that became worker: one entry kept.
        let same: GatewayConfig = serde_json::from_str(
            r#"{"version":1,"providers":[],"audit_public_key":null,"role_pins":{"search.query":"p/m","research.researcher":"p/m"}}"#,
        )
        .unwrap();
        assert_eq!(same.role_pins.len(), 1);
        assert_eq!(same.role_pins[&Role::Worker].model_id(), "p/m");

        // Different models for worker: discarded entirely.
        let different: GatewayConfig = serde_json::from_str(
            r#"{"version":1,"providers":[],"audit_public_key":null,"role_pins":{"search.query":"p/m","research.researcher":"q/n"}}"#,
        )
        .unwrap();
        assert!(!different.role_pins.contains_key(&Role::Worker));

        // A single old pin is kept.
        let single: GatewayConfig =
            serde_json::from_str(r#"{"version":1,"providers":[],"audit_public_key":null,"role_pins":{"chat.manual":"p/m"}}"#).unwrap();
        assert_eq!(single.role_pins.len(), 1);
        assert_eq!(single.role_pins[&Role::Chat].model_id(), "p/m");
    }

    #[test]
    fn features_round_trip_and_name_their_settings_keys() {
        let cases = [
            (Feature::QuickSearch, "quick_search_enabled"),
            (Feature::Research, "research_enabled"),
        ];
        for (feature, key) in cases {
            assert_eq!(feature.settings_key(), key);
            let wire = serde_json::to_value(feature).unwrap();
            assert_eq!(wire, key, "a feature serializes to its settings key");
            assert_eq!(serde_json::from_value::<Feature>(wire).unwrap(), feature);
        }
    }
}
