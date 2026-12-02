//! Every error the server and the admin answer with, as an axum response: `application/problem+json`
//! (RFC 9457). Only built with the `axum` feature. See `problem` for the shape and the registry of codes.

use crate::problem::{ErrorCode, Problem, CONTENT_TYPE};
use axum::{
    extract::rejection::JsonRejection,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};

/// A problem plus the header that goes with some of them.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub problem: Problem,
    retry_after: Option<u64>,
    challenge: bool,
}

impl ApiError {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> ApiError {
        let retry_after = (code == ErrorCode::AuditBacklog).then_some(crate::problem::AUDIT_BACKLOG_RETRY_SECS);
        ApiError { problem: Problem::new(code, detail), retry_after, challenge: true }
    }

    /// The code with its stock sentence.
    pub fn code(code: ErrorCode) -> ApiError {
        ApiError::new(code, default_detail(code))
    }

    /// Replaces the sentence for a person.
    pub fn detail(mut self, detail: impl Into<String>) -> ApiError {
        self.problem.detail = detail.into();
        self
    }

    /// Adds an extension member such as `period`.
    pub fn with(mut self, key: &str, value: impl Into<serde_json::Value>) -> ApiError {
        self.problem = self.problem.with(key, value);
        self
    }

    /// A 401 normally says `WWW-Authenticate: Bearer`; the admin site's cookie sign-in has no such challenge.
    pub fn no_challenge(mut self) -> ApiError {
        self.challenge = false;
        self
    }

    /// Sets `Retry-After` (seconds).
    pub fn retry_after(mut self, secs: u64) -> ApiError {
        self.retry_after = Some(secs);
        self
    }
}

/// The sentence for a person when a call site has nothing more specific to say.
pub fn default_detail(code: ErrorCode) -> &'static str {
    match code {
        ErrorCode::QueueFull => "Five messages are already waiting in this conversation.",
        ErrorCode::BudgetExceeded => "A usage limit has been reached.",
        ErrorCode::KillSwitch => "Replies have been switched off by the administrator.",
        ErrorCode::UserPaused => "Replies are paused for you by the administrator.",
        ErrorCode::ModelNotApproved => "That model is not approved. Pick another one.",
        ErrorCode::PiiBlocked => {
            "The message contains a private value that cannot be sent (a card number or a secret). Remove it and try again."
        }
        ErrorCode::RoleNotPinned => "No model is pinned for that role. Pin one, or send without a role.",
        ErrorCode::QuickSearchTool => "Quick search can only search or fetch.",
        ErrorCode::QuickSearchArguments => "The search or fetch arguments are not allowed.",
        ErrorCode::QuickSearchQueryCount => "This reply has already searched as many times as it may.",
        ErrorCode::QuickSearchFetchCount => "This reply has already fetched as many pages as it may.",
        ErrorCode::QuickSearchHourlyLimit => "This user has searched as often as an hour allows. Try again later.",
        ErrorCode::QuickSearchDisabled => "Quick search has been turned off by the administrator.",
        ErrorCode::TaskTokenCap => "This task has used all the tokens it may.",
        ErrorCode::TaskToolCalls => "This task has already made as many tool calls as it may.",
        ErrorCode::ResearchBusy => "You already have a research report running. Wait for it to finish.",
        ErrorCode::ResearchDisabled => "Research has been turned off by the administrator.",
        ErrorCode::DecisionUnsupported => "The gateway does not take that decision yet.",
        ErrorCode::AuditKeyMissing => "The administrator has not set up the audit key yet.",
        ErrorCode::BackupKeyMissing => "The administrator has not set up the backup key yet, so nothing can be backed up.",
        ErrorCode::BackupNewerRelease => "This backup was made by a newer release of Tetera. Install that release to restore it.",
        ErrorCode::NotEmpty => "A backup can only be restored into an empty install.",
        ErrorCode::AuditBacklog => "The server is busy recording and asked for a short wait.",
        ErrorCode::ClientTooOld => "This version of Tetera is too old for the server. Update the app.",
        ErrorCode::ClientVersionMissing => "The request did not say which version of Tetera sent it.",
        ErrorCode::Unauthorized => "Missing or invalid credentials.",
        ErrorCode::Forbidden => "This is not allowed.",
        ErrorCode::NotFound => "There is nothing at this address.",
        ErrorCode::MethodNotAllowed => "This address does not accept that method.",
        ErrorCode::BadRequest => "The request could not be understood.",
        ErrorCode::PayloadTooLarge => "The request is too large.",
        ErrorCode::TooManyAttempts => "Too many attempts. Try again later.",
        ErrorCode::ApiKeyExists => "An API key already exists. Revoke it first.",
        ErrorCode::SetupRequired => "Setup is not finished.",
        ErrorCode::ServerUnavailable => "The Tetera server cannot be reached.",
        ErrorCode::NotConfigured => "The service has not received its settings yet. Try again in a few seconds.",
        ErrorCode::PasswordChangeRequired => "The admin password is still the published one. Change it before anything else.",
        ErrorCode::Conflict => "The request conflicts with the current state.",
        ErrorCode::ApprovalUnsignable => "The tool action cannot be signed.",
        ErrorCode::ApprovalUnsigned => "The approval carries no signature.",
        ErrorCode::ApprovalSignatureInvalid => "The approval signature is not valid.",
        ErrorCode::ApprovalActionSwapped => "The approval is for a different action.",
        ErrorCode::ApprovalExpired => "The approval has expired.",
        ErrorCode::ApprovalReplayed => "The approval was already used.",
        ErrorCode::ToolNotAvailable => "The tool is not available yet.",
        ErrorCode::ToolNotPermitted => "The user does not hold this tool.",
        ErrorCode::ToolTimeout => "The tool did not finish in time.",
        ErrorCode::ToolResultTooLarge => "The tool result is over the size limit and was not returned.",
        ErrorCode::ToolUpstreamFailed => "The tool's backing service failed.",
        ErrorCode::FetchRefused => "The fetch was refused.",
        ErrorCode::FeatureNeedsTool => "A tool this feature needs is off. Turn the tool on first.",
        ErrorCode::ToolNeededByFeature => "A feature that is on needs this tool. Turn the feature off first.",
        ErrorCode::Internal => "Something went wrong on the server.",
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.problem.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut res = (status, self.problem.to_json_bytes()).into_response();
        let h = res.headers_mut();
        h.insert(header::CONTENT_TYPE, HeaderValue::from_static(CONTENT_TYPE));
        if let Some(secs) = self.retry_after {
            h.insert(header::RETRY_AFTER, HeaderValue::from(secs));
        }
        if self.problem.status == 401 && self.challenge {
            h.insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        res
    }
}

/// Lets handlers that still say `StatusCode::X` become problems with `?` or `.into()`.
impl From<StatusCode> for ApiError {
    fn from(s: StatusCode) -> ApiError {
        let code = match s.as_u16() {
            400 => ErrorCode::BadRequest,
            401 => ErrorCode::Unauthorized,
            403 => ErrorCode::Forbidden,
            404 => ErrorCode::NotFound,
            405 => ErrorCode::MethodNotAllowed,
            409 => ErrorCode::Conflict,
            413 => ErrorCode::PayloadTooLarge,
            426 => ErrorCode::ClientTooOld,
            429 => ErrorCode::TooManyAttempts,
            502 => ErrorCode::ServerUnavailable,
            503 => ErrorCode::SetupRequired,
            _ => ErrorCode::Internal,
        };
        ApiError::code(code)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(r: JsonRejection) -> ApiError {
        let code = if r.status() == StatusCode::PAYLOAD_TOO_LARGE { ErrorCode::PayloadTooLarge } else { ErrorCode::BadRequest };
        // The body text names the field that failed; it holds nothing the caller did not send.
        ApiError::new(code, r.body_text())
    }
}

/// A JSON body whose parse failures are problems instead of plain text.
pub struct ApiJson<T>(pub T);

impl<S, T> axum::extract::FromRequest<S> for ApiJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: axum::extract::Request, state: &S) -> Result<Self, ApiError> {
        axum::Json::<T>::from_request(req, state).await.map(|j| ApiJson(j.0)).map_err(ApiError::from)
    }
}

impl<T: serde::Serialize> IntoResponse for ApiJson<T> {
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}

/// Router fallback: no route matches.
pub async fn not_found() -> ApiError {
    ApiError::code(ErrorCode::NotFound)
}

/// Router fallback: the path exists, the method does not.
pub async fn method_not_allowed() -> ApiError {
    ApiError::code(ErrorCode::MethodNotAllowed)
}
