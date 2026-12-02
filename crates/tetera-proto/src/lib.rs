//! Wire types shared by the Tetera server and client.
//! IDs are server-generated ULIDs; timestamps are UTC unix seconds.

/// What the model is told when no system prompt has been set.
pub const DEFAULT_SYSTEM_PROMPT: &str = "You are a fast, concise assistant in a quick-question popup. \
Answer directly. Use Markdown when it helps. You cannot access the user's computer, files, or the internet.";

mod sse;
pub use sse::{SseEvent, SseParser};

pub mod alerter;
pub mod approval;
pub mod audit;
pub mod decide;
pub mod egress;
pub mod gateway;
pub mod links;
pub mod manifest;
pub mod mcp;
pub mod paths;
pub mod pii;
pub mod problem;
pub mod quick_search;
pub mod research;
pub mod task;
pub use problem::{ErrorCode, Problem};

#[cfg(feature = "axum")]
pub mod http;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub api_version: u32,
    pub min_client: String,
}

/// One approved model, as clients see it (`GET /api/client/v1/models`, ADR 0014). The `id` is `provider/model`:
/// the provider's id, a slash, and the model's own name (which may contain slashes itself).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelChoice {
    pub id: String,
    pub provider_id: String,
    pub provider_name: String,
    pub model: String,
}

/// `GET /api/client/v1/models`: the approved models, and the one used when a send names none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelList {
    pub models: Vec<ModelChoice>,
    pub default: Option<String>,
}

/// One approved model in the catalog the admin pushes: a provider and one of its models.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub provider_id: String,
    pub model: String,
}

impl CatalogEntry {
    /// The provider-qualified id, `provider/model`.
    pub fn id(&self) -> String {
        model_id(&self.provider_id, &self.model)
    }
}

/// The provider-qualified id of a model: `provider/model`.
pub fn model_id(provider_id: &str, model: &str) -> String {
    format!("{provider_id}/{model}")
}

/// A space the caller is a member of (`GET /api/client/v1/spaces`, ADR 0009). Each user has one
/// `personal` space, listed first; `shared` spaces come later (plan step 1.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceInfo {
    pub id: String,
    /// `personal` or `shared`.
    pub kind: String,
    /// Empty for a personal space.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub updated_at: i64,
    pub message_count: i64,
    /// The model (`provider/model`) the latest message asked for, which the picker shows next. Left out for a
    /// conversation that has none yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: String,
    pub content: String,
    pub created_at: i64,
    /// For a reply: the provider and model that wrote it, as they were then. Left out for questions
    /// and for replies stored before servers recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<ReplyProvider>,
    /// For a question: why its turn failed (it got no reply, or only part of one). Left out when it
    /// did not fail, and for questions stored before servers recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<MessageFailure>,
}

/// Why a question's turn failed. `code` is the same stable reason as the stream's `error` event
/// (`timed_out`, `interrupted`, `kill_switch`, `provider_error`, `internal`); `message` is a sentence
/// for a person, always the server's own words, never a provider's error text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageFailure {
    pub code: String,
    pub message: String,
}

/// Which provider wrote a reply, and with which model. A copy taken when the reply was stored, so a
/// provider renamed or deleted later does not change it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplyProvider {
    pub id: String,
    pub name: String,
    pub model: String,
}

/// Provider metadata in a snapshot. Never carries a key: those go through their own endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotProvider {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ProviderKind,
    #[serde(default)]
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    /// The most input plus output tokens the administrator lets a request use. Missing means no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<u32>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub headers: std::collections::BTreeMap<String, String>,
    /// How the provider is paid for. A `subscription` costs nothing per token; a `metered` one does.
    /// (`allow_as_fallback`, sent by earlier versions, is ignored: v1 has no provider fallback, ADR 0014.)
    #[serde(default)]
    pub billing: Billing,
    /// Price per million tokens, in whatever currency the administrator thinks in. Missing means
    /// unknown (cost is then reported as unknown, never as 0).
    #[serde(default)]
    pub price_in: Option<f64>,
    #[serde(default)]
    pub price_out: Option<f64>,
    #[serde(default)]
    pub price_cached_in: Option<f64>,
}

/// How a provider is paid for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Billing {
    /// Per token; the safe assumption when nothing is said.
    #[default]
    Metered,
    /// A flat plan; tokens cost nothing extra.
    Subscription,
}

/// The API a provider speaks. On the wire and in the admin's database it is `openai` or `anthropic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    /// Any OpenAI-compatible `/chat/completions` endpoint.
    OpenAi,
    /// The Anthropic Messages API.
    Anthropic,
}

impl ProviderKind {
    /// The wire word, for a database parameter.
    pub fn as_str(self) -> &'static str {
        match self {
            ProviderKind::OpenAi => "openai",
            ProviderKind::Anthropic => "anthropic",
        }
    }

    /// The kind a wire word names, for a database column.
    pub fn parse(s: &str) -> Option<ProviderKind> {
        [ProviderKind::OpenAi, ProviderKind::Anthropic].into_iter().find(|k| k.as_str() == s)
    }
}

/// A user, as the admin pushes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotUser {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotPairCode {
    /// SHA-256 (hex) of the code; the code itself is never sent.
    pub hash: String,
    pub user_id: String,
    // `device_name` is the old key, still read from a snapshot stored by an earlier version. names-ok
    #[serde(default, alias = "device_name")] // names-ok
    pub client_name: String,
    pub expires_at: i64,
}

/// Spending limits. `None` means no limit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    #[serde(default)]
    pub daily_tokens: Option<u64>,
    #[serde(default)]
    pub monthly_tokens: Option<u64>,
}

/// Everything the server needs from the admin service to run, as one document.
/// The admin service owns it and pushes the whole thing; the server stores it as-is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Set by the server: 1 for the first snapshot it accepts, then up by one each time.
    #[serde(default)]
    pub version: u64,
    #[serde(default)]
    pub providers: Vec<SnapshotProvider>,
    #[serde(default)]
    pub default_provider_id: Option<String>,
    // `fallback_order`, in snapshots stored by earlier versions, is ignored: there is no provider
    // fallback in v1 (ADR 0014). A failed provider is an error, not another provider's answer.
    #[serde(default)]
    pub system_prompt: Option<String>,
    /// Server-wide display defaults.
    #[serde(default)]
    pub display: DisplaySettings,
    /// Per-user display defaults, by user id.
    #[serde(default)]
    pub user_display_defaults: std::collections::BTreeMap<String, DisplaySettings>,
    /// The users the admin made (ADR 0008). The server keeps them; a pairing key names one of them.
    #[serde(default)]
    pub users: Vec<SnapshotUser>,
    #[serde(default)]
    pub pair_codes: Vec<SnapshotPairCode>,
    // `revoked_device_ids` is the old key, still read from a snapshot stored by an earlier version. names-ok
    #[serde(default, alias = "revoked_device_ids")] // names-ok
    pub revoked_client_ids: Vec<String>,
    /// Users the admin paused: no new reply starts for them, and the gateway stops the ones running (plan step 3.2).
    #[serde(default)]
    pub paused_user_ids: Vec<String>,
    #[serde(default)]
    pub budget: Budget,
    /// When true the server refuses new chats.
    #[serde(default)]
    pub kill_switch: bool,
    /// When the kill switch is turned on: true stops the replies already running (they end
    /// `cancelled`, with error code `kill_switch`), false lets them finish. Queued messages are
    /// cleared either way, and nothing new starts.
    #[serde(default = "default_true")]
    pub kill_switch_aborts_running: bool,
    /// How long audit records are kept. At least 7.
    pub audit_retention_days: u32,
    /// The quick-search limits (plan W5.1), each within its bounds. Absent in an older snapshot: the defaults.
    #[serde(default)]
    pub quick_search: quick_search::QuickSearchLimits,
    /// Whether quick search is on for everyone (plan P8.6e). Absent in an older snapshot: on.
    #[serde(default = "default_true")]
    pub quick_search_enabled: bool,
    /// The research task limits (plan P5B.1), each within its bounds. Absent in an older snapshot: the defaults.
    #[serde(default)]
    pub task_limits: research::TaskLimits,
    /// Whether research is on for everyone (plan P5B.1). Absent in an older snapshot: on.
    #[serde(default = "default_true")]
    pub research_enabled: bool,
    /// Whether each built-in tool is on, by its manifest name (plan E3.3). A tool with no entry is off; absent in an older snapshot: none on.
    #[serde(default)]
    pub tools: std::collections::BTreeMap<String, bool>,
    /// Seconds a generation may run before it is stopped (30 to 3600). Read when it starts.
    #[serde(default = "default_generation_timeout_secs")]
    pub generation_timeout_secs: u32,
    /// How many earlier questions, each with its reply, are sent with a new question (0 to
    /// 1000). 0 sends the whole conversation, which is also what a snapshot without it means.
    #[serde(default)]
    pub history_turns: u32,
    /// The public key the server seals audit content to. Only ever the public half: the private
    /// key does not exist anywhere outside the administrator's passphrase. `None` until the admin
    /// has made one; the server then refuses to start replies.
    #[serde(default)]
    pub audit_public_key: Option<AuditKey>,
    /// The privacy notice and the AI warning, as the admin worked them out (its version hashes the wording and the retention
    /// above). Absent in a snapshot from an older admin: the server then serves the defaults for this retention.
    #[serde(default)]
    pub policy: Option<Policy>,
    /// The backup public key (`age1…`), if the owner has set one (ADR 0013). The server encrypts its export to it, and refuses to
    /// export while there is none. It is a public key: the snapshot holds no private half and no passphrase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_public_key: Option<String>,
}

/// An audit public key and its id (the first 8 bytes of the SHA-256 of the key, in hex).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditKey {
    pub key_id: String,
    /// The 32-byte X25519 public key, as 64 hex characters.
    pub public_key: String,
}

fn default_true() -> bool {
    true
}

/// Five minutes.
pub const DEFAULT_GENERATION_TIMEOUT_SECS: u32 = 300;

/// How long a signed tool approval is good for, in seconds: the default a service uses until its first push, and the
/// bounds the admin and the gateway both enforce.
pub const DEFAULT_APPROVAL_TTL_SECS: u32 = 60;
pub const MIN_APPROVAL_TTL_SECS: u32 = 5;
pub const MAX_APPROVAL_TTL_SECS: u32 = 600;

fn default_generation_timeout_secs() -> u32 {
    DEFAULT_GENERATION_TIMEOUT_SECS
}

/// A user's preferences, shared by all of their clients.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
    /// The model (`provider/model`) new chats use; `None` means "the catalog's default".
    #[serde(default)]
    pub active_model: Option<String>,
}

/// One message that matched a history search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub conversation_id: String,
    pub message_id: String,
    pub role: String,
    /// A short excerpt around the match.
    pub snippet: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationDetail {
    #[serde(flatten)]
    pub conversation: Conversation,
    pub messages: Vec<Message>,
    /// Replies still running or waiting their turn; left out when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<PendingGeneration>,
}

/// A generation that has not finished: `running`, or `queued` behind another reply.
/// `prompt` is the question; for a queued one it is not in the messages yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingGeneration {
    pub generation_id: String,
    pub conversation_id: String,
    pub status: String,
    /// The reply so far, as last saved by the server (it can trail the live stream by a second).
    pub text: String,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_request_id: Option<String>,
}

/// Display defaults served to clients; each client may override fields locally.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    pub theme: String,
    pub width: u32,
    pub max_height: u32,
    pub history_width: u32,
    pub top_percent: f64,
    pub hide_on_blur: bool,
    /// Show a conversation newest first, just under the input bar (each question still above its
    /// reply). False, the default, is oldest first.
    pub newest_first: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            theme: "auto".into(),
            width: 720,
            max_height: 640,
            history_width: 260,
            top_percent: 0.22,
            hide_on_blur: true,
            newest_first: false,
        }
    }
}

/// The wording of the AI warning shown above the input box until the administrator changes it (ADR 0012).
pub const DEFAULT_AI_WARNING: &str = "AI can make mistakes. Check important information.";

/// The wording of the privacy notice until the administrator changes it (ADR 0012): what Tetera records, and who can open it.
/// The notice also shows how many days audit records are kept; that number is not part of this text, so it follows the setting.
pub const DEFAULT_PRIVACY_NOTICE: &str =
    "Tetera saves your questions and the replies in your history on this server, where you can delete \
them. A sealed copy of each goes to the audit record. Only the administrator can open it, with a passphrase that the server does not hold.";

/// A provider that reports fewer input tokens than this share of what we sent has dropped context.
pub const TRUNCATION_RATIO: f32 = 0.6;
/// Below this many estimated input tokens the estimate is too rough to compare with.
pub const MIN_TRUNCATION_CHECK_TOKENS: u64 = 200;

/// The echo canary runs only when the request estimate is at or above this percent of the provider's `context_tokens`.
pub const CANARY_TRIGGER_PCT: u8 = 70;

/// Bounds of a provider's `context_tokens`: below the floor nothing useful fits, above the ceiling it is a typo.
pub const MIN_CONTEXT_TOKENS: u32 = 1_000;
pub const MAX_CONTEXT_TOKENS: u32 = 10_000_000;

/// Audit records are kept this long unless the administrator says otherwise (ADR 0013, ADR 0051).
pub const DEFAULT_AUDIT_RETENTION_DAYS: u32 = 30;

/// The privacy notice a client shows after pairing and whenever it changes (ADR 0012). Consent is assumed when the
/// administrator makes a user, so a client records no acknowledgment: it only remembers the last `version` it showed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    /// False when the administrator turned it off.
    pub enabled: bool,
    /// The wording: the default, or the administrator's.
    pub text: String,
    /// How long audit records are kept, shown with the wording.
    pub retention_days: u32,
    /// A hash of the wording and the retention, so the notice is shown again when either changes.
    pub version: String,
}

/// The warning shown above the input box (ADR 0012).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiWarning {
    pub enabled: bool,
    pub text: String,
}

/// What a client tells its person about the service: the privacy notice and the AI warning. The administrator sets the wording
/// and whether each is shown; the admin computes it into the snapshot and the server serves it as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    pub notice: Notice,
    pub ai_warning: AiWarning,
}

/// A stable hash (64-bit FNV-1a, 16 hex characters) of the notice's wording and the retention. It is a version, not a secret:
/// it needs to change when the content does, and to be the same on every machine.
pub fn notice_version(text: &str, retention_days: u32) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in retention_days.to_string().bytes().chain(std::iter::once(b'\n')).chain(text.bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

impl Policy {
    /// The policy for the given choices. Wording that is empty (after trimming) is the default's.
    pub fn new(notice_enabled: bool, notice_text: &str, warning_enabled: bool, warning_text: &str, retention_days: u32) -> Policy {
        let words = |text: &str, default: &str| {
            let t = text.trim();
            if t.is_empty() {
                default.to_string()
            } else {
                t.to_string()
            }
        };
        let text = words(notice_text, DEFAULT_PRIVACY_NOTICE);
        Policy {
            notice: Notice { enabled: notice_enabled, version: notice_version(&text, retention_days), text, retention_days },
            ai_warning: AiWarning { enabled: warning_enabled, text: words(warning_text, DEFAULT_AI_WARNING) },
        }
    }

    /// Both on, with the default wording: what a client is told when the administrator has chosen nothing.
    pub fn default_for(retention_days: u32) -> Policy {
        Policy::new(true, "", true, "", retention_days)
    }
}

impl Default for Policy {
    fn default() -> Policy {
        Policy::default_for(DEFAULT_AUDIT_RETENTION_DAYS)
    }
}

/// `GET /api/client/v1/settings`. The system prompt is deliberately not part of it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Settings {
    pub display: DisplaySettings,
    /// The privacy notice and the AI warning. Added in 1.0 (additive: an older client ignores it, and a response without it,
    /// from an older server, reads as the default).
    #[serde(default)]
    pub policy: Policy,
    /// Whether the caller holds the web search permission, so the popup offers its toggle. Added after 1.0 (additive: an older
    /// client ignores it, and a response without it reads as `false`).
    #[serde(default)]
    pub web_search: bool,
    /// Whether the caller may research (the `search` and `fetch` tools, the three research roles pinned, research on), so the
    /// popup offers its toggle. Added after 1.0 (additive: absent from an older server, read as `false`).
    #[serde(default)]
    pub research: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
    /// The approved model to answer with, `provider/model`; left out, the catalog's default answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub text: String,
    /// Chosen by the client for each send. A repeat from the same client attaches to the
    /// generation it started instead of starting another, so a retry never doubles a message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_request_id: Option<String>,
    /// Search the web for this message (quick search, plan W5). Left out of the JSON when off, so a request
    /// without it is unchanged; a server that has not turned quick search on for this user ignores it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub web_search: bool,
    /// Write a researched report for this message (plan phase 5B). Left out of the JSON when off. Wins over `web_search` when
    /// both are set; a server that has not turned research on for this user ignores it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub research: bool,
}

/// A page a quick-search reply cites. `fetched` is false for a result the reply did not read (its URL carries query
/// data, which quick search never fetches), so the client shows it as a link only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchSource {
    pub title: String,
    pub url: String,
    pub fetched: bool,
}

/// Server-Sent Event payloads for `POST /api/client/v1/spaces/{space_id}/chat`; the SSE event name is the `event` tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum ChatEvent {
    Meta {
        conversation_id: String,
        /// The generation running this reply; resume with `GET /api/client/v1/spaces/{space_id}/generations/{id}/stream`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        generation_id: Option<String>,
        /// True when another reply in this conversation is still running: this message waits its
        /// turn, and its question is not in the conversation yet.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        queued: bool,
    },
    /// Which provider is serving this reply, sent once before the first delta. It is always the one
    /// asked for (there is no provider fallback). Not a delta: it has no SSE `id`. Clients that do
    /// not know it ignore it.
    Provider {
        id: String,
        name: String,
        /// The model the provider is set to use. Left out by servers from before it was sent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
    Delta {
        text: String,
    },
    Done,
    /// Quick search (plan W5): the queries the reply searched with and the sources it cites, sent once, before the
    /// answer's first delta. An older client does not know it and ignores it.
    Search {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        queries: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sources: Vec<SearchSource>,
    },
    /// Where a research report is (plan phase 5B), sent as it works: `stage` is `splitting`, `researching`, `writing` or
    /// `reviewing`; `done` and `total` count the researchers; `percent` is a task cap crossing. An older client ignores it.
    Progress {
        stage: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        done: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        percent: Option<u8>,
    },
    /// `code` is the stable reason (`timed_out`, `interrupted`, `kill_switch`, `provider_error`, `internal`); clients
    /// branch on it and show `message`. Absent from servers that predate it.
    Error {
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairRequest {
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairResponse {
    pub token: String,
}

/// `POST /api/client/v1/me/pairing-keys`: a paired client asks for a code to pair another client of
/// the same user (ADR 0008). The client builds the pairing key from the code and the server address
/// and certificate pin it already holds; the server knows neither.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingKeyRequest {
    /// What the new client will be called; empty means "client".
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingKeyResponse {
    /// The one-time code, as in [`Pairing::code`].
    pub code: String,
    /// Seconds until it expires.
    pub expires_in: i64,
}

/// Header every client sends on API calls other than health.
pub const CLIENT_VERSION_HEADER: &str = "x-tetera-client-version";

/// Parse "1.2.3" (a leading "v" and any "-suffix" are ignored; missing parts are 0).
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let core = v.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let mut next = || -> Option<u64> { parts.next().map_or(Some(0), |p| p.parse().ok()) };
    let out = (next()?, next()?, next()?);
    parts.next().is_none().then_some(out)
}

pub const PAIR_PREFIX: &str = "tetera-pair:";

/// What a pairing key carries: `tetera-pair:<base64url(json)>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pairing {
    /// The server's address, `https://...` (or `http://` for a server on the same machine).
    pub url: String,
    /// The one-time pairing code.
    pub code: String,
    /// SHA-256 (lowercase hex) of the server's certificate, while the server uses its own certificate
    /// instead of a publicly trusted one. A client trusts exactly that certificate for this server.
    /// Absent when the server has a real certificate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cert_sha256: Option<String>,
}

impl Pairing {
    pub fn encode(&self) -> String {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
        let json = serde_json::to_vec(self).expect("plain struct serializes");
        format!("{PAIR_PREFIX}{}", URL_SAFE_NO_PAD.encode(json))
    }

    /// `None` if `s` is not a pairing key, or names a certificate in a form that is not a SHA-256.
    pub fn decode(s: &str) -> Option<Pairing> {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
        let body = s.trim().strip_prefix(PAIR_PREFIX)?;
        let mut p: Pairing = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(body).ok()?).ok()?;
        if let Some(fp) = &mut p.cert_sha256 {
            *fp = fp.to_ascii_lowercase();
            if fp.len() != 64 || !fp.chars().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
        }
        (!p.url.is_empty() && !p.code.is_empty()).then_some(p)
    }
}

/// A pairing key with no certificate pin.
pub fn encode_pairing(url: &str, code: &str) -> String {
    Pairing { url: url.into(), code: code.into(), cert_sha256: None }.encode()
}

/// Returns `(url, code)`, or `None` if the string is not a pairing key.
pub fn decode_pairing(s: &str) -> Option<(String, String)> {
    Pairing::decode(s).map(|p| (p.url, p.code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notice_version_is_a_stable_hash_of_the_wording_and_the_retention() {
        // The same on every machine, today and later (clients compare it with the one they stored).
        // FNV-1a 64 of "0\n" and of "30\nhello", worked out apart from this code.
        assert_eq!(notice_version("", 0), "07fc1e07b4bd2c5f");
        assert_eq!(notice_version("hello", 30), "c713610046f07ae4");
        assert_eq!(notice_version("hello", 30), notice_version("hello", 30));
        assert_ne!(notice_version("hello", 30), notice_version("hello", 31), "the retention is part of it");
        assert_ne!(notice_version("hello", 30), notice_version("hello!", 30), "so is the wording");
        assert_ne!(notice_version("1", 3), notice_version("", 13), "the retention cannot run into the wording");
        assert_eq!(notice_version("x", 1).len(), 16);
    }

    #[test]
    fn a_policy_is_on_with_the_default_wording_until_the_administrator_says_otherwise() {
        let p = Policy::default_for(45);
        assert!(p.notice.enabled && p.ai_warning.enabled);
        assert_eq!((p.notice.text.as_str(), p.notice.retention_days), (DEFAULT_PRIVACY_NOTICE, 45));
        assert_eq!(p.ai_warning.text, "AI can make mistakes. Check important information.");
        assert_eq!(p.notice.version, notice_version(DEFAULT_PRIVACY_NOTICE, 45));
        // Empty (or blank) wording is the default's; the administrator's is kept, trimmed; off is off.
        let own = Policy::new(false, "  Our rules.  ", true, "   ", 7);
        assert_eq!((own.notice.enabled, own.notice.text.as_str()), (false, "Our rules."));
        assert_eq!(own.ai_warning.text, DEFAULT_AI_WARNING);
        // Changing the retention or the wording changes the version, and nothing else does.
        assert_ne!(Policy::default_for(30).notice.version, Policy::default_for(31).notice.version);
        assert_eq!(Policy::new(true, "", true, "other warning", 30).notice.version, Policy::default_for(30).notice.version);
        assert_eq!(Policy::default().notice.retention_days, DEFAULT_AUDIT_RETENTION_DAYS);
    }

    #[test]
    fn a_settings_or_snapshot_from_before_the_policy_still_reads_and_says_the_default() {
        let old: Settings = serde_json::from_str(r#"{"display":{}}"#).unwrap();
        assert_eq!(old.policy, Policy::default());
        assert!(!old.web_search && !old.research);
        let snap: Snapshot = serde_json::from_str(r#"{"audit_retention_days":30}"#).unwrap();
        assert_eq!(snap.policy, None, "the server then serves the defaults for the snapshot's retention");
        // And the policy round-trips on the wire with the names a client reads.
        let wire = serde_json::to_value(Policy::default_for(30)).unwrap();
        assert_eq!(wire["notice"]["retention_days"], 30);
        assert_eq!(wire["ai_warning"]["enabled"], true);
        assert!(wire["notice"]["version"].as_str().unwrap().len() == 16);
    }

    #[test]
    fn versions() {
        assert_eq!(parse_version("0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_version("v1.2"), Some((1, 2, 0)));
        assert_eq!(parse_version("1.2.3-beta+4"), Some((1, 2, 3)));
        assert!(parse_version("0.9.0") < parse_version("0.10.0"));
        assert_eq!(parse_version("abc"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn pairing_string_round_trip() {
        let s = encode_pairing("https://tetera.example.com:8443", "abc_-123");
        assert!(s.starts_with("tetera-pair:"));
        assert_eq!(decode_pairing(&format!("  {s}\n")), Some(("https://tetera.example.com:8443".into(), "abc_-123".into())));
        assert_eq!(decode_pairing("tetera-pair:!!!"), None);
        assert_eq!(decode_pairing("hello"), None);
        assert_eq!(decode_pairing(&encode_pairing("", "x")), None);
    }

    #[test]
    fn a_pairing_string_can_carry_the_certificate_pin() {
        let fp = "AB".repeat(32);
        let s = Pairing { url: "https://192.168.1.20".into(), code: "c".into(), cert_sha256: Some(fp.clone()) }.encode();
        assert_eq!(Pairing::decode(&s).unwrap().cert_sha256, Some(fp.to_lowercase()), "kept, in lower case");
        // Without a pin the field is left out, so a string looks as it did before pins existed.
        let plain = encode_pairing("https://tetera.example.com", "c");
        assert!(!String::from_utf8(
            base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, &plain[PAIR_PREFIX.len()..]).unwrap()
        )
        .unwrap()
        .contains("cert_sha256"));
        assert_eq!(Pairing::decode(&plain).unwrap().cert_sha256, None);
        let bad = Pairing { url: "https://x".into(), code: "c".into(), cert_sha256: Some("not-a-hash".into()) }.encode();
        assert_eq!(Pairing::decode(&bad), None, "a malformed pin is refused, not ignored");
    }

    #[test]
    fn a_model_id_is_the_provider_a_slash_and_the_model() {
        let e = CatalogEntry { provider_id: "p1".into(), model: "meta/llama-3".into() };
        assert_eq!(e.id(), "p1/meta/llama-3");
        assert_eq!(model_id("p", "m"), "p/m");
    }

    #[test]
    fn a_conversation_without_a_model_reads_and_leaves_it_out() {
        let c: Conversation = serde_json::from_str(r#"{"id":"c","title":"t","updated_at":1,"message_count":0}"#).unwrap();
        assert_eq!(c.model, None);
        assert!(!serde_json::to_string(&c).unwrap().contains("model"));
        let old: Prefs = serde_json::from_str(r#"{"active_provider_id":"p"}"#).unwrap();
        assert_eq!(old, Prefs::default(), "a preference from before the catalog is ignored");
    }

    #[test]
    fn chat_event_round_trip() {
        for e in [
            ChatEvent::Meta { conversation_id: "x".into(), generation_id: None, queued: false },
            ChatEvent::Meta { conversation_id: "x".into(), generation_id: Some("g".into()), queued: true },
            ChatEvent::Provider { id: "p1".into(), name: "OpenAI".into(), model: None },
            ChatEvent::Provider { id: "p1".into(), name: "OpenAI".into(), model: Some("gpt-x".into()) },
            ChatEvent::Delta { text: "hi".into() },
            ChatEvent::Done,
            ChatEvent::Error { message: "bad".into(), code: None },
            ChatEvent::Error { message: "slow".into(), code: Some("timed_out".into()) },
        ] {
            let s = serde_json::to_string(&e).unwrap();
            assert_eq!(serde_json::from_str::<ChatEvent>(&s).unwrap(), e);
        }
        assert_eq!(serde_json::to_string(&ChatEvent::Done).unwrap(), r#"{"event":"done"}"#);
    }

    #[test]
    fn a_reply_names_its_provider_and_older_messages_still_read() {
        let reply = Message {
            id: "m".into(),
            role: "assistant".into(),
            content: "hi".into(),
            created_at: 1,
            provider: Some(ReplyProvider { id: "p1".into(), name: "OpenAI".into(), model: "gpt-x".into() }),
            failed: None,
        };
        let s = serde_json::to_string(&reply).unwrap();
        assert!(s.contains(r#""provider":{"id":"p1","name":"OpenAI","model":"gpt-x"}"#), "{s}");
        assert_eq!(serde_json::from_str::<Message>(&s).unwrap(), reply);
        // A question, or a reply from before replies were labelled: no `provider` key, and one without it reads.
        let question = Message { provider: None, role: "user".into(), ..reply };
        assert!(!serde_json::to_string(&question).unwrap().contains("provider"));
        let old: Message = serde_json::from_str(r#"{"id":"m","role":"assistant","content":"hi","created_at":1}"#).unwrap();
        assert_eq!(old.provider, None);
        // A provider event from an older server, without `model`, still reads.
        let ev: ChatEvent = serde_json::from_str(r#"{"event":"provider","id":"p1","name":"OpenAI"}"#).unwrap();
        assert_eq!(ev, ChatEvent::Provider { id: "p1".into(), name: "OpenAI".into(), model: None });
    }

    #[test]
    fn a_failed_question_says_why_and_older_messages_still_read() {
        let q = Message {
            id: "m".into(),
            role: "user".into(),
            content: "q".into(),
            created_at: 1,
            provider: None,
            failed: Some(MessageFailure { code: "timed_out".into(), message: "Timed out after 5 minutes".into() }),
        };
        let s = serde_json::to_string(&q).unwrap();
        assert!(s.contains(r#""failed":{"code":"timed_out","message":"Timed out after 5 minutes"}"#), "{s}");
        assert_eq!(serde_json::from_str::<Message>(&s).unwrap(), q);
        // One that did not fail has no `failed` key, and a message without it reads.
        assert!(!serde_json::to_string(&Message { failed: None, ..q }).unwrap().contains("failed"));
        let old: Message = serde_json::from_str(r#"{"id":"m","role":"user","content":"q","created_at":1}"#).unwrap();
        assert_eq!(old.failed, None);
    }

    #[test]
    fn pending_is_left_out_when_empty_and_optional_to_read() {
        let d = ConversationDetail {
            conversation: Conversation { id: "c".into(), title: "t".into(), updated_at: 1, message_count: 0, model: None },
            messages: vec![],
            pending: vec![],
        };
        let s = serde_json::to_string(&d).unwrap();
        assert!(!s.contains("pending"), "{s}");
        assert_eq!(serde_json::from_str::<ConversationDetail>(&s).unwrap(), d);
    }

    /// Every object key anywhere in `v`, lower-cased.
    fn all_keys(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(m) => {
                for (k, v) in m {
                    out.push(k.to_lowercase());
                    all_keys(v, out);
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|v| all_keys(v, out)),
            _ => {}
        }
    }

    #[test]
    fn an_older_provider_without_billing_or_prices_parses_as_metered_with_unknown_prices() {
        let p: SnapshotProvider = serde_json::from_str(r#"{"id":"p","name":"n","type":"openai","model":"m"}"#).unwrap();
        assert_eq!(p.billing, Billing::Metered);
        assert_eq!((p.price_in, p.price_out, p.price_cached_in), (None, None, None));
        assert_eq!(p.context_tokens, None, "an old provider has no context limit");
        assert!(!serde_json::to_string(&p).unwrap().contains("context_tokens"));
        let p: SnapshotProvider = serde_json::from_str(
            r#"{"id":"p","name":"n","type":"openai","model":"m","billing":"subscription","allow_as_fallback":true,"price_in":2.5,"price_out":10,"price_cached_in":0.25}"#,
        )
        .unwrap();
        // `allow_as_fallback` from an earlier version is read and dropped.
        assert_eq!((p.billing, p.price_in, p.price_out, p.price_cached_in), (Billing::Subscription, Some(2.5), Some(10.0), Some(0.25)));
        assert!(!serde_json::to_string(&p).unwrap().contains("fallback"));
        assert!(
            serde_json::from_str::<SnapshotProvider>(r#"{"id":"p","name":"n","type":"openai","model":"m","billing":"free"}"#).is_err(),
            "only metered or subscription"
        );
        // And it serializes back to the same words.
        assert!(serde_json::to_string(&p).unwrap().contains(r#""billing":"subscription""#));
    }

    #[test]
    fn a_provider_kind_is_its_wire_word_and_nothing_else() {
        for (k, word) in [(ProviderKind::OpenAi, "openai"), (ProviderKind::Anthropic, "anthropic")] {
            assert_eq!((k.as_str(), ProviderKind::parse(word)), (word, Some(k)));
            assert_eq!(serde_json::to_string(&k).unwrap(), format!("\"{word}\""));
            assert_eq!(serde_json::from_str::<ProviderKind>(&format!("\"{word}\"")).unwrap(), k);
        }
        assert_eq!(ProviderKind::parse("gopher"), None);
        assert!(serde_json::from_str::<ProviderKind>("\"gopher\"").is_err());
        assert!(serde_json::from_str::<SnapshotProvider>(r#"{"id":"p","name":"n","type":"gopher","model":"m"}"#).is_err());
    }

    #[test]
    fn a_snapshot_stored_with_a_fallback_order_still_parses_and_drops_it() {
        let s: Snapshot =
            serde_json::from_str(r#"{"version":3,"audit_retention_days":30,"default_provider_id":"p1","fallback_order":["p2"]}"#).unwrap();
        assert_eq!((s.version, s.default_provider_id.as_deref()), (3, Some("p1")));
        assert!(!serde_json::to_string(&s).unwrap().contains("fallback"));
    }

    #[test]
    fn the_snapshot_carries_a_public_key_and_nothing_that_could_be_a_secret() {
        // A snapshot with every optional part filled in, so every field name shows up.
        let mut s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30}"#).unwrap();
        s.audit_public_key = Some(AuditKey { key_id: "0011223344556677".into(), public_key: "ab".repeat(32) });
        s.default_provider_id = Some("p".into());
        s.system_prompt = Some("x".into());
        s.providers.push(SnapshotProvider {
            id: "p".into(),
            name: "n".into(),
            kind: ProviderKind::OpenAi,
            base_url: String::new(),
            model: "m".into(),
            max_tokens: Some(1),
            context_tokens: None,
            temperature: Some(0.5),
            headers: Default::default(),
            billing: Billing::Subscription,
            price_in: Some(1.0),
            price_out: Some(2.0),
            price_cached_in: Some(0.5),
        });
        let mut keys = Vec::new();
        all_keys(&serde_json::to_value(&s).unwrap(), &mut keys);
        for k in &keys {
            for banned in ["secret", "private", "passphrase", "password", "salt", "argon", "api_key"] {
                assert!(!k.contains(banned), "the snapshot has a field named {k:?}");
            }
            // (`daily_tokens` and `monthly_tokens` are budget counts, not credentials.)
            assert!(!matches!(k.as_str(), "token" | "bearer" | "auth_token" | "access_token"), "the snapshot has a field named {k:?}");
        }
        assert!(keys.contains(&"audit_public_key".to_string()));
        // The key itself is 32 bytes: a public key, not a seed or a derived secret of another size.
        assert_eq!(s.audit_public_key.as_ref().unwrap().public_key.len(), 64);
    }

    #[test]
    fn the_audit_public_key_round_trips_and_an_older_snapshot_without_it_still_parses() {
        let mut s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30}"#).unwrap();
        assert_eq!(s.audit_public_key, None);
        s.audit_public_key = Some(AuditKey { key_id: "0011223344556677".into(), public_key: "ab".repeat(32) });
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Snapshot>(&json).unwrap(), s);
        assert!(json.contains("audit_public_key") && !json.contains("secret") && !json.contains("passphrase"));
    }

    #[test]
    fn a_snapshot_without_the_abort_setting_aborts_running_replies() {
        let s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30}"#).unwrap();
        assert!(s.kill_switch_aborts_running, "the safer default: the switch really stops things");
        assert!(s.quick_search_enabled, "a snapshot that leaves it out keeps quick search on");
        let s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30, "kill_switch_aborts_running": false}"#).unwrap();
        assert!(!s.kill_switch_aborts_running);
    }

    #[test]
    fn a_snapshot_without_a_generation_timeout_loads_as_300() {
        let s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30}"#).unwrap();
        assert_eq!(s.generation_timeout_secs, 300);
        assert_eq!(s.generation_timeout_secs, DEFAULT_GENERATION_TIMEOUT_SECS);
        let s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30, "generation_timeout_secs": 90}"#).unwrap();
        assert_eq!(s.generation_timeout_secs, 90);
    }

    #[test]
    fn a_snapshot_without_a_history_limit_sends_the_whole_conversation() {
        let s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30}"#).unwrap();
        assert_eq!(s.history_turns, 0);
        let s: Snapshot = serde_json::from_str(r#"{"audit_retention_days": 30, "history_turns": 5}"#).unwrap();
        assert_eq!(s.history_turns, 5);
    }

    #[test]
    fn display_settings_without_the_order_are_oldest_first() {
        let d: DisplaySettings = serde_json::from_str(
            r#"{"theme":"dark","width":900,"max_height":700,"history_width":300,"top_percent":0.3,"hide_on_blur":false}"#,
        )
        .unwrap();
        assert!(!d.newest_first);
        assert_eq!(d.width, 900, "the other fields still read");
        let d: DisplaySettings = serde_json::from_str(r#"{"newest_first":true}"#).unwrap();
        assert!(d.newest_first);
    }

    #[test]
    fn meta_without_a_generation_id_still_parses() {
        let e: ChatEvent = serde_json::from_str(r#"{"event":"meta","conversation_id":"c"}"#).unwrap();
        assert_eq!(e, ChatEvent::Meta { conversation_id: "c".into(), generation_id: None, queued: false });
    }

    #[test]
    fn chat_request_conversation_optional() {
        let r: ChatRequest = serde_json::from_str(r#"{"text":"t"}"#).unwrap();
        assert_eq!(r.conversation_id, None);
        assert_eq!(r.client_request_id, None);
    }
}

#[cfg(test)]
mod quick_search_wire {
    use super::*;

    #[test]
    fn a_chat_request_without_web_search_is_unchanged_and_the_flag_round_trips() {
        let old: ChatRequest = serde_json::from_str(r#"{"text":"t"}"#).unwrap();
        assert!(!old.web_search);
        assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"text":"t"}"#, "off is left out");
        let on = ChatRequest { web_search: true, ..old };
        let back: ChatRequest = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
        assert_eq!(back, on);
    }

    #[test]
    fn the_search_event_is_additive() {
        let ev = ChatEvent::Search {
            queries: vec!["q".into()],
            sources: vec![SearchSource { title: "t".into(), url: "https://e.example/".into(), fetched: true }],
        };
        let json = serde_json::to_string(&ev).unwrap();
        assert_eq!(json, r#"{"event":"search","queries":["q"],"sources":[{"title":"t","url":"https://e.example/","fetched":true}]}"#);
        assert_eq!(serde_json::from_str::<ChatEvent>(&json).unwrap(), ev);
        assert_eq!(serde_json::to_string(&ChatEvent::Done).unwrap(), r#"{"event":"done"}"#, "done is unchanged");
        let bare: ChatEvent = serde_json::from_str(r#"{"event":"search"}"#).unwrap();
        assert_eq!(bare, ChatEvent::Search { queries: vec![], sources: vec![] });
    }

    #[test]
    fn research_is_additive_on_the_request_the_settings_the_snapshot_and_the_stream() {
        let old: ChatRequest = serde_json::from_str(r#"{"text":"t"}"#).unwrap();
        assert!(!old.research);
        assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"text":"t"}"#, "off is left out");
        let on = ChatRequest { research: true, ..old };
        assert_eq!(serde_json::from_str::<ChatRequest>(&serde_json::to_string(&on).unwrap()).unwrap(), on);
        assert!(!serde_json::from_str::<Settings>(r#"{"display":{}}"#).unwrap().research);
        let snap: Snapshot = serde_json::from_str(r#"{"audit_retention_days":30}"#).unwrap();
        assert_eq!((snap.task_limits, snap.research_enabled), (research::TaskLimits::DEFAULT, true));
        let ev = ChatEvent::Progress { stage: "researching".into(), done: Some(1), total: Some(3), percent: None };
        let json = serde_json::to_string(&ev).unwrap();
        assert_eq!(json, r#"{"event":"progress","stage":"researching","done":1,"total":3}"#);
        assert_eq!(serde_json::from_str::<ChatEvent>(&json).unwrap(), ev);
        let bare: ChatEvent = serde_json::from_str(r#"{"event":"progress","stage":"writing"}"#).unwrap();
        assert_eq!(bare, ChatEvent::Progress { stage: "writing".into(), done: None, total: None, percent: None });
    }
}
