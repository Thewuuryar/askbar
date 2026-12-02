//! One error shape for every API: RFC 9457 problem details (`application/problem+json`).
//!
//! `error` is the stable code a program branches on; `title` is fixed per code; `detail` is the
//! sentence for a person; extension members (for example `period`) ride alongside. Codes are only
//! ever added, never renamed (see "Versions" in docs/architecture.md).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// How long a client is told to wait before sending again when the audit store is backed up.
pub const AUDIT_BACKLOG_RETRY_SECS: u64 = 5;

/// The media type of every error body.
pub const CONTENT_TYPE: &str = "application/problem+json";

/// Every error the APIs can answer with. The registry is this enum; the OpenAPI files list the same codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    QueueFull,
    BudgetExceeded,
    KillSwitch,
    UserPaused,
    ModelNotApproved,
    /// The request names a role that has no model pinned (plan W4.1). 400.
    RoleNotPinned,
    /// The message holds a value the PII settings block (a card number or a secret). 400; the problem's `types` names the types only.
    PiiBlocked,
    /// Quick search approvals (plan W5.2): each refusal has its own code.
    QuickSearchTool,
    QuickSearchArguments,
    QuickSearchQueryCount,
    QuickSearchFetchCount,
    QuickSearchHourlyLimit,
    /// The administrator turned quick search off for everyone. 503.
    QuickSearchDisabled,
    /// A research task has used its token cap (plan P5B.1). 402.
    TaskTokenCap,
    /// A research task has made all its tool calls. 429.
    TaskToolCalls,
    /// The user already has a running research task. 409.
    ResearchBusy,
    /// The administrator turned research off for everyone. 503.
    ResearchDisabled,
    /// `POST /decide` was asked for a decision the gateway does not take yet. 400.
    DecisionUnsupported,
    AuditKeyMissing,
    /// No backup key is set (ADR 0013): an export cannot be encrypted, so none is made. 503.
    BackupKeyMissing,
    /// A backup was made by a newer release than this one (ADR 0013): restoring it is refused, naming the release to install. 409.
    BackupNewerRelease,
    /// A restore needs an empty install, and this one has data in it (ADR 0013). 409.
    NotEmpty,
    AuditBacklog,
    ClientTooOld,
    ClientVersionMissing,
    Unauthorized,
    Forbidden,
    NotFound,
    MethodNotAllowed,
    BadRequest,
    PayloadTooLarge,
    TooManyAttempts,
    ApiKeyExists,
    SetupRequired,
    ServerUnavailable,
    NotConfigured,
    PasswordChangeRequired,
    Conflict,
    ApprovalUnsignable,
    ApprovalUnsigned,
    ApprovalSignatureInvalid,
    ApprovalActionSwapped,
    ApprovalExpired,
    ApprovalReplayed,
    ToolNotAvailable,
    ToolNotPermitted,
    ToolTimeout,
    ToolResultTooLarge,
    ToolUpstreamFailed,
    FetchRefused,
    /// The admin tried to turn a feature on while a tool it needs is off (plan E3.3). 409.
    FeatureNeedsTool,
    /// The admin tried to turn a tool off while a feature that needs it is on (plan E3.3). 409.
    ToolNeededByFeature,
    Internal,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 53] = [
        ErrorCode::QueueFull,
        ErrorCode::BudgetExceeded,
        ErrorCode::KillSwitch,
        ErrorCode::UserPaused,
        ErrorCode::ModelNotApproved,
        ErrorCode::RoleNotPinned,
        ErrorCode::PiiBlocked,
        ErrorCode::QuickSearchTool,
        ErrorCode::QuickSearchArguments,
        ErrorCode::QuickSearchQueryCount,
        ErrorCode::QuickSearchFetchCount,
        ErrorCode::QuickSearchHourlyLimit,
        ErrorCode::QuickSearchDisabled,
        ErrorCode::TaskTokenCap,
        ErrorCode::TaskToolCalls,
        ErrorCode::ResearchBusy,
        ErrorCode::ResearchDisabled,
        ErrorCode::DecisionUnsupported,
        ErrorCode::AuditKeyMissing,
        ErrorCode::BackupKeyMissing,
        ErrorCode::BackupNewerRelease,
        ErrorCode::NotEmpty,
        ErrorCode::AuditBacklog,
        ErrorCode::ClientTooOld,
        ErrorCode::ClientVersionMissing,
        ErrorCode::Unauthorized,
        ErrorCode::Forbidden,
        ErrorCode::NotFound,
        ErrorCode::MethodNotAllowed,
        ErrorCode::BadRequest,
        ErrorCode::PayloadTooLarge,
        ErrorCode::TooManyAttempts,
        ErrorCode::ApiKeyExists,
        ErrorCode::SetupRequired,
        ErrorCode::ServerUnavailable,
        ErrorCode::NotConfigured,
        ErrorCode::PasswordChangeRequired,
        ErrorCode::Conflict,
        ErrorCode::ApprovalUnsignable,
        ErrorCode::ApprovalUnsigned,
        ErrorCode::ApprovalSignatureInvalid,
        ErrorCode::ApprovalActionSwapped,
        ErrorCode::ApprovalExpired,
        ErrorCode::ApprovalReplayed,
        ErrorCode::ToolNotAvailable,
        ErrorCode::ToolNotPermitted,
        ErrorCode::ToolTimeout,
        ErrorCode::ToolResultTooLarge,
        ErrorCode::ToolUpstreamFailed,
        ErrorCode::FetchRefused,
        ErrorCode::FeatureNeedsTool,
        ErrorCode::ToolNeededByFeature,
        ErrorCode::Internal,
    ];

    /// The stable code, as it appears in the `error` member.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::QueueFull => "queue_full",
            ErrorCode::BudgetExceeded => "budget_exceeded",
            ErrorCode::KillSwitch => "kill_switch",
            ErrorCode::UserPaused => "user_paused",
            ErrorCode::ModelNotApproved => "model_not_approved",
            ErrorCode::RoleNotPinned => "role_not_pinned",
            ErrorCode::PiiBlocked => "pii_blocked",
            ErrorCode::QuickSearchTool => "quick_search_tool",
            ErrorCode::QuickSearchArguments => "quick_search_arguments",
            ErrorCode::QuickSearchQueryCount => "quick_search_query_count",
            ErrorCode::QuickSearchFetchCount => "quick_search_fetch_count",
            ErrorCode::QuickSearchHourlyLimit => "quick_search_hourly_limit",
            ErrorCode::QuickSearchDisabled => "quick_search_disabled",
            ErrorCode::TaskTokenCap => "task_token_cap",
            ErrorCode::TaskToolCalls => "task_tool_calls",
            ErrorCode::ResearchBusy => "research_busy",
            ErrorCode::ResearchDisabled => "research_disabled",
            ErrorCode::DecisionUnsupported => "decision_unsupported",
            ErrorCode::AuditKeyMissing => "audit_key_missing",
            ErrorCode::BackupKeyMissing => "backup_key_missing",
            ErrorCode::BackupNewerRelease => "backup_newer_release",
            ErrorCode::NotEmpty => "not_empty",
            ErrorCode::AuditBacklog => "audit_backlog",
            ErrorCode::ClientTooOld => "client_too_old",
            ErrorCode::ClientVersionMissing => "client_version_missing",
            ErrorCode::Unauthorized => "unauthorized",
            ErrorCode::Forbidden => "forbidden",
            ErrorCode::NotFound => "not_found",
            ErrorCode::MethodNotAllowed => "method_not_allowed",
            ErrorCode::BadRequest => "bad_request",
            ErrorCode::PayloadTooLarge => "payload_too_large",
            ErrorCode::TooManyAttempts => "too_many_attempts",
            ErrorCode::ApiKeyExists => "api_key_exists",
            ErrorCode::SetupRequired => "setup_required",
            ErrorCode::ServerUnavailable => "server_unavailable",
            ErrorCode::NotConfigured => "not_configured",
            ErrorCode::PasswordChangeRequired => "password_change_required",
            ErrorCode::Conflict => "conflict",
            ErrorCode::ApprovalUnsignable => "approval_unsignable",
            ErrorCode::ApprovalUnsigned => "approval_unsigned",
            ErrorCode::ApprovalSignatureInvalid => "approval_signature_invalid",
            ErrorCode::ApprovalActionSwapped => "approval_action_swapped",
            ErrorCode::ApprovalExpired => "approval_expired",
            ErrorCode::ApprovalReplayed => "approval_replayed",
            ErrorCode::ToolNotAvailable => "tool_not_available",
            ErrorCode::ToolNotPermitted => "tool_not_permitted",
            ErrorCode::ToolTimeout => "tool_timeout",
            ErrorCode::ToolResultTooLarge => "tool_result_too_large",
            ErrorCode::ToolUpstreamFailed => "tool_upstream_failed",
            ErrorCode::FetchRefused => "fetch_refused",
            ErrorCode::FeatureNeedsTool => "feature_needs_tool",
            ErrorCode::ToolNeededByFeature => "tool_needed_by_feature",
            ErrorCode::Internal => "internal",
        }
    }

    /// The HTTP status that goes with the code.
    pub fn status(self) -> u16 {
        match self {
            ErrorCode::QueueFull
            | ErrorCode::ApiKeyExists
            | ErrorCode::Conflict
            | ErrorCode::BackupNewerRelease
            | ErrorCode::NotEmpty
            | ErrorCode::FeatureNeedsTool
            | ErrorCode::ToolNeededByFeature
            | ErrorCode::ResearchBusy => 409,
            ErrorCode::TaskTokenCap => 402,
            ErrorCode::BudgetExceeded
            | ErrorCode::TooManyAttempts
            | ErrorCode::TaskToolCalls
            | ErrorCode::QuickSearchQueryCount
            | ErrorCode::QuickSearchFetchCount
            | ErrorCode::QuickSearchHourlyLimit => 429,
            ErrorCode::KillSwitch
            | ErrorCode::QuickSearchDisabled
            | ErrorCode::ResearchDisabled
            | ErrorCode::AuditKeyMissing
            | ErrorCode::BackupKeyMissing
            | ErrorCode::AuditBacklog
            | ErrorCode::SetupRequired
            | ErrorCode::NotConfigured => 503,
            ErrorCode::ClientTooOld => 426,
            ErrorCode::ClientVersionMissing
            | ErrorCode::BadRequest
            | ErrorCode::ModelNotApproved
            | ErrorCode::RoleNotPinned
            | ErrorCode::PiiBlocked
            | ErrorCode::DecisionUnsupported
            | ErrorCode::QuickSearchTool
            | ErrorCode::QuickSearchArguments => 400,
            ErrorCode::Unauthorized => 401,
            ErrorCode::Forbidden
            | ErrorCode::PasswordChangeRequired
            | ErrorCode::UserPaused
            | ErrorCode::ToolNotPermitted
            | ErrorCode::FetchRefused => 403,
            ErrorCode::ApprovalUnsignable => 400,
            ErrorCode::ApprovalUnsigned
            | ErrorCode::ApprovalSignatureInvalid
            | ErrorCode::ApprovalActionSwapped
            | ErrorCode::ApprovalExpired => 403,
            ErrorCode::ApprovalReplayed => 409,
            ErrorCode::ToolNotAvailable => 501,
            ErrorCode::NotFound => 404,
            ErrorCode::MethodNotAllowed => 405,
            ErrorCode::PayloadTooLarge => 413,
            ErrorCode::ServerUnavailable | ErrorCode::ToolResultTooLarge | ErrorCode::ToolUpstreamFailed => 502,
            ErrorCode::ToolTimeout => 504,
            ErrorCode::Internal => 500,
        }
    }

    /// A short fixed summary of the kind of problem (the same for every occurrence).
    pub fn title(self) -> &'static str {
        match self {
            ErrorCode::QueueFull => "Too many messages are waiting",
            ErrorCode::BudgetExceeded => "A usage limit has been reached",
            ErrorCode::KillSwitch => "Replies are switched off",
            ErrorCode::UserPaused => "Replies are paused for this user",
            ErrorCode::ModelNotApproved => "That model is not approved",
            ErrorCode::RoleNotPinned => "That role has no model pinned",
            ErrorCode::PiiBlocked => "The message holds a private value that cannot be sent",
            ErrorCode::QuickSearchTool => "That tool is not part of quick search",
            ErrorCode::QuickSearchArguments => "The quick search arguments are not allowed",
            ErrorCode::QuickSearchQueryCount => "This reply has used all its searches",
            ErrorCode::QuickSearchFetchCount => "This reply has fetched all its pages",
            ErrorCode::QuickSearchHourlyLimit => "This user has used all searches for this hour",
            ErrorCode::QuickSearchDisabled => "Quick search is turned off",
            ErrorCode::TaskTokenCap => "This task has used its token cap",
            ErrorCode::TaskToolCalls => "This task has used all its tool calls",
            ErrorCode::ResearchBusy => "A research task is already running",
            ErrorCode::ResearchDisabled => "Research is turned off",
            ErrorCode::DecisionUnsupported => "That decision is not supported",
            ErrorCode::AuditKeyMissing => "The audit key has not been set up",
            ErrorCode::BackupKeyMissing => "The backup key has not been set up",
            ErrorCode::BackupNewerRelease => "The backup is from a newer release",
            ErrorCode::NotEmpty => "The install is not empty",
            ErrorCode::AuditBacklog => "The server is busy recording",
            ErrorCode::ClientTooOld => "This app is too old for the server",
            ErrorCode::ClientVersionMissing => "The app version is missing",
            ErrorCode::Unauthorized => "Not signed in",
            ErrorCode::Forbidden => "Not allowed",
            ErrorCode::NotFound => "Not found",
            ErrorCode::MethodNotAllowed => "Method not allowed",
            ErrorCode::BadRequest => "Bad request",
            ErrorCode::PayloadTooLarge => "Request too large",
            ErrorCode::TooManyAttempts => "Too many attempts",
            ErrorCode::ApiKeyExists => "An API key already exists",
            ErrorCode::SetupRequired => "Setup is not finished",
            ErrorCode::ServerUnavailable => "The Tetera server cannot be reached",
            ErrorCode::NotConfigured => "The service has not received its settings yet",
            ErrorCode::PasswordChangeRequired => "Change the admin password first",
            ErrorCode::Conflict => "Conflict",
            ErrorCode::ApprovalUnsignable => "The tool action cannot be signed",
            ErrorCode::ApprovalUnsigned => "The approval is not signed",
            ErrorCode::ApprovalSignatureInvalid => "The approval signature is not valid",
            ErrorCode::ApprovalActionSwapped => "The approval is for another action",
            ErrorCode::ApprovalExpired => "The approval has expired",
            ErrorCode::ApprovalReplayed => "The approval was already used",
            ErrorCode::ToolNotAvailable => "The tool is not available",
            ErrorCode::ToolNotPermitted => "The tool is not permitted",
            ErrorCode::ToolTimeout => "The tool took too long",
            ErrorCode::ToolResultTooLarge => "The tool result is too large",
            ErrorCode::ToolUpstreamFailed => "The tool's backing service failed",
            ErrorCode::FetchRefused => "The fetch was refused",
            ErrorCode::FeatureNeedsTool => "A feature needs a tool that is off",
            ErrorCode::ToolNeededByFeature => "A feature that is on needs this tool",
            ErrorCode::Internal => "Something went wrong on the server",
        }
    }

    /// The `type` member: a URN, so nothing needs to be hosted.
    pub fn type_urn(self) -> String {
        format!("urn:tetera:problem:{}", self.as_str())
    }

    /// Looks a code up by its `error` string.
    pub fn parse(s: &str) -> Option<ErrorCode> {
        ErrorCode::ALL.into_iter().find(|c| c.as_str() == s)
    }
}

/// The body of an error response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: u16,
    /// A sentence for a person.
    pub detail: String,
    /// The stable code (`queue_full`, ...). Programs branch on this, never on `detail`.
    pub error: String,
    /// Extension members such as `period`.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Problem {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Problem {
        Problem {
            kind: code.type_urn(),
            title: code.title().into(),
            status: code.status(),
            detail: detail.into(),
            error: code.as_str().into(),
            extra: Map::new(),
        }
    }

    /// Adds an extension member.
    pub fn with(mut self, key: &str, value: impl Into<Value>) -> Problem {
        self.extra.insert(key.into(), value.into());
        self
    }

    /// The registry entry for `error`, if it is a known code.
    pub fn code(&self) -> Option<ErrorCode> {
        ErrorCode::parse(&self.error)
    }

    pub fn to_json_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("a problem serializes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_has_the_rfc_members_the_code_and_extensions() {
        let p = Problem::new(ErrorCode::BudgetExceeded, "The usage limit for today has been reached.").with("period", "daily");
        let v: Value = serde_json::from_slice(&p.to_json_bytes()).unwrap();
        assert_eq!(
            v,
            serde_json::json!({
                "type": "urn:tetera:problem:budget_exceeded",
                "title": "A usage limit has been reached",
                "status": 429,
                "detail": "The usage limit for today has been reached.",
                "error": "budget_exceeded",
                "period": "daily",
            })
        );
        let back: Problem = serde_json::from_value(v).unwrap();
        assert_eq!(back, p);
        assert_eq!(back.extra["period"], "daily");
        assert_eq!(back.code(), Some(ErrorCode::BudgetExceeded));
    }

    #[test]
    fn codes_are_unique_lowercase_snake_and_round_trip() {
        let mut seen = std::collections::BTreeSet::new();
        for c in ErrorCode::ALL {
            let s = c.as_str();
            assert!(s.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'), "{s}");
            assert!(seen.insert(s), "duplicate code {s}");
            assert_eq!(ErrorCode::parse(s), Some(c));
            assert_eq!(c.type_urn(), format!("urn:tetera:problem:{s}"));
            assert!(!c.title().is_empty());
        }
        assert_eq!(ErrorCode::parse("nope"), None);
    }

    #[test]
    fn statuses_are_the_ones_the_apis_already_used() {
        let status = |c: ErrorCode| c.status();
        assert_eq!(status(ErrorCode::QueueFull), 409);
        assert_eq!(status(ErrorCode::BudgetExceeded), 429);
        for c in [ErrorCode::KillSwitch, ErrorCode::AuditKeyMissing, ErrorCode::AuditBacklog, ErrorCode::SetupRequired] {
            assert_eq!(status(c), 503, "{c:?}");
        }
        assert_eq!(status(ErrorCode::BackupNewerRelease), 409);
        assert_eq!(status(ErrorCode::NotEmpty), 409);
        assert_eq!(status(ErrorCode::ClientTooOld), 426);
        assert_eq!(status(ErrorCode::ClientVersionMissing), 400);
        assert_eq!(status(ErrorCode::UserPaused), 403);
        assert_eq!(status(ErrorCode::ModelNotApproved), 400);
        assert_eq!(status(ErrorCode::Unauthorized), 401);
        assert_eq!(status(ErrorCode::NotFound), 404);
        assert_eq!(status(ErrorCode::TooManyAttempts), 429);
        assert_eq!(status(ErrorCode::ApiKeyExists), 409);
        assert_eq!(status(ErrorCode::ServerUnavailable), 502);
        assert_eq!(status(ErrorCode::NotConfigured), 503);
        assert_eq!(status(ErrorCode::ApprovalExpired), 403);
        assert_eq!(status(ErrorCode::ApprovalReplayed), 409);
        assert_eq!((status(ErrorCode::FeatureNeedsTool), status(ErrorCode::ToolNeededByFeature)), (409, 409));
        assert_eq!(status(ErrorCode::ToolNotAvailable), 501);
        assert_eq!(status(ErrorCode::Internal), 500);
    }

    #[test]
    fn every_code_is_listed_in_all() {
        // Adding a variant without adding it to ALL makes this match non-exhaustive at compile time.
        for c in ErrorCode::ALL {
            match c {
                ErrorCode::QueueFull
                | ErrorCode::BudgetExceeded
                | ErrorCode::KillSwitch
                | ErrorCode::UserPaused
                | ErrorCode::ModelNotApproved
                | ErrorCode::RoleNotPinned
                | ErrorCode::PiiBlocked
                | ErrorCode::QuickSearchTool
                | ErrorCode::QuickSearchArguments
                | ErrorCode::QuickSearchQueryCount
                | ErrorCode::QuickSearchFetchCount
                | ErrorCode::QuickSearchHourlyLimit
                | ErrorCode::QuickSearchDisabled
                | ErrorCode::TaskTokenCap
                | ErrorCode::TaskToolCalls
                | ErrorCode::ResearchBusy
                | ErrorCode::ResearchDisabled
                | ErrorCode::DecisionUnsupported
                | ErrorCode::AuditKeyMissing
                | ErrorCode::BackupKeyMissing
                | ErrorCode::BackupNewerRelease
                | ErrorCode::NotEmpty
                | ErrorCode::AuditBacklog
                | ErrorCode::ClientTooOld
                | ErrorCode::ClientVersionMissing
                | ErrorCode::Unauthorized
                | ErrorCode::Forbidden
                | ErrorCode::NotFound
                | ErrorCode::MethodNotAllowed
                | ErrorCode::BadRequest
                | ErrorCode::PayloadTooLarge
                | ErrorCode::TooManyAttempts
                | ErrorCode::ApiKeyExists
                | ErrorCode::SetupRequired
                | ErrorCode::ServerUnavailable
                | ErrorCode::NotConfigured
                | ErrorCode::PasswordChangeRequired
                | ErrorCode::Conflict
                | ErrorCode::ApprovalUnsignable
                | ErrorCode::ApprovalUnsigned
                | ErrorCode::ApprovalSignatureInvalid
                | ErrorCode::ApprovalActionSwapped
                | ErrorCode::ApprovalExpired
                | ErrorCode::ApprovalReplayed
                | ErrorCode::ToolNotAvailable
                | ErrorCode::ToolNotPermitted
                | ErrorCode::ToolTimeout
                | ErrorCode::ToolResultTooLarge
                | ErrorCode::ToolUpstreamFailed
                | ErrorCode::FetchRefused
                | ErrorCode::FeatureNeedsTool
                | ErrorCode::ToolNeededByFeature
                | ErrorCode::Internal => {}
            }
        }
        assert_eq!(ErrorCode::ALL.len(), 53);
    }
}
