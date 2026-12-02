//! Manifest format for an built-in tool extension (plan E4).
//!
//! A manifest is a small TOML document that describes one tool: its name, what kind of tool it is,
//! what effect running it has, which user permission guards it, the JSON schema for its inputs,
//! the egress it needs, any credentials it uses, its tests, and a pinned hash.

use crate::ErrorCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One tool manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub kind: Kind,
    pub effect: Effect,
    pub permission: Permission,
    /// JSON schema for the tool's inputs.
    pub inputs: Value,
    #[serde(default)]
    pub egress: Vec<Egress>,
    #[serde(default, rename = "credential")]
    pub credentials: Vec<Credential>,
    #[serde(default)]
    pub tests: Vec<Test>,
    pub hash: String,
}

impl Manifest {
    /// Parse a TOML manifest.
    pub fn parse(s: &str) -> Result<Self, ErrorCode> {
        toml::from_str(s).map_err(|_| ErrorCode::BadRequest)
    }

    /// The manifest as TOML. It goes through `toml::Value`, which writes plain values before tables; the TOML writer
    /// refuses a value that follows a table (`hash` follows `inputs`).
    pub fn to_toml(&self) -> Result<String, ErrorCode> {
        let value = toml::Value::try_from(self).map_err(|_| ErrorCode::Internal)?;
        toml::to_string(&value).map_err(|_| ErrorCode::Internal)
    }
}

/// What kind of tool this manifest describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Search,
    Fetch,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Search => "search",
            Kind::Fetch => "fetch",
        }
    }
}

/// What running the tool does to the approval path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Read,
    SideEffect,
    Outward,
}

impl Effect {
    pub fn as_str(self) -> &'static str {
        match self {
            Effect::Read => "read",
            Effect::SideEffect => "side_effect",
            Effect::Outward => "outward",
        }
    }
}

/// Which per-user permission gates the tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Search,
    Fetch,
}

impl Permission {
    pub fn as_str(self) -> &'static str {
        match self {
            Permission::Search => "search",
            Permission::Fetch => "fetch",
        }
    }
}

/// One egress destination the tool needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Egress {
    pub host: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub plain_http: bool,
    #[serde(default)]
    pub relay: bool,
}

/// One credential the tool needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credential {
    pub name: String,
    pub scope: CredentialScope,
}

/// Scope of a credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CredentialScope {
    Global,
    User,
    Project,
}

impl CredentialScope {
    pub fn as_str(self) -> &'static str {
        match self {
            CredentialScope::Global => "global",
            CredentialScope::User => "user",
            CredentialScope::Project => "project",
        }
    }
}

/// One test for the tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Test {
    pub name: String,
    #[serde(default)]
    pub args: Option<Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    // fixed: a test fixture, not a tunable
    const SAMPLE: &str = r#"
name = "search"
kind = "search"
effect = "read"
permission = "search"
hash = "abc123"

[inputs]
type = "object"
required = ["query"]

[inputs.properties.query]
type = "string"

[[egress]]
host = "searxng.example"
port = 443

[[credential]]
name = "api-key"
scope = "global"

[[tests]]
name = "basic"

[[tests]]
name = "empty"
args = { query = "test" }
"#;

    #[test]
    fn parses_and_round_trips_a_manifest() {
        let manifest = Manifest::parse(SAMPLE).expect("sample parses");

        assert_eq!(manifest.name, "search");
        assert_eq!(manifest.kind, Kind::Search);
        assert_eq!(manifest.kind.as_str(), "search");
        assert_eq!(manifest.effect, Effect::Read);
        assert_eq!(manifest.effect.as_str(), "read");
        assert_eq!(manifest.permission, Permission::Search);
        assert_eq!(manifest.permission.as_str(), "search");

        assert_eq!(manifest.inputs.get("type").and_then(Value::as_str), Some("object"));
        assert_eq!(manifest.inputs.get("required").and_then(Value::as_array).map(Vec::len), Some(1));

        assert_eq!(manifest.egress.len(), 1);
        assert_eq!(manifest.egress[0].host, "searxng.example");
        assert_eq!(manifest.egress[0].port, Some(443));
        assert!(!manifest.egress[0].plain_http);
        assert!(!manifest.egress[0].relay);

        assert_eq!(manifest.credentials.len(), 1);
        assert_eq!(manifest.credentials[0].name, "api-key");
        assert_eq!(manifest.credentials[0].scope, CredentialScope::Global);
        assert_eq!(manifest.credentials[0].scope.as_str(), "global");

        assert_eq!(manifest.tests.len(), 2);
        assert_eq!(manifest.tests[0].name, "basic");
        assert_eq!(manifest.tests[1].name, "empty");
        assert_eq!(manifest.tests[1].args.as_ref().and_then(|v| v.get("query")).and_then(Value::as_str), Some("test"));

        assert_eq!(manifest.hash, "abc123");

        let serialized = manifest.to_toml().expect("serializes");
        let reparsed = Manifest::parse(&serialized).expect("round-trips");
        assert_eq!(reparsed, manifest);
    }

    #[test]
    fn fetch_manifest_parses() {
        let toml = r#"
name = "fetch"
kind = "fetch"
effect = "outward"
permission = "fetch"
inputs = { type = "object" }
hash = "def789"
"#;
        let manifest = Manifest::parse(toml).expect("parses");
        assert_eq!(manifest.kind, Kind::Fetch);
        assert_eq!(manifest.effect, Effect::Outward);
        assert_eq!(manifest.permission, Permission::Fetch);
        assert_eq!(manifest.hash, "def789");
    }

    #[test]
    fn invalid_toml_is_rejected() {
        assert_eq!(Manifest::parse("not toml [").unwrap_err(), ErrorCode::BadRequest);
    }
}
