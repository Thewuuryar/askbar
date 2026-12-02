//! The model pinned to each role (plan W4.2, P5B.3, E6.2): each of the six `Role`s uses one approved model. The pins go to
//! `model-gateway` in `PUT /config` (`role_pins`), which uses them for a request that names a role. A pin whose model is no
//! longer approved stays listed, marked not approved, and is not pushed. Each change is an audited admin action (role and
//! `provider/model`, no more), refused when the record cannot be appended.

use crate::web::{err, Failure};
use crate::AdminState;
use axum::{extract::Path, extract::State, http::StatusCode, Json};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use tetera_proto::gateway::{Role, WeightedPin};
use tetera_proto::{CatalogEntry, ErrorCode};

/// Every role, in the order the page lists them.
const ROLES: [Role; 6] = [Role::Chat, Role::Writer, Role::Worker, Role::Planner, Role::Judge, Role::Decider];

fn role_name(r: Role) -> String {
    serde_json::to_value(r).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

type St = State<Arc<AdminState>>;
fn internal<E>(_: E) -> Failure {
    err(StatusCode::INTERNAL_SERVER_ERROR, "The admin could not read or store the role pins.")
}

/// A role word, or an old purpose name (`search.query`, `judge.review`, ...), which `Role` takes as an alias.
fn parse(role: &str) -> Result<Role, Failure> {
    serde_json::from_value(role.into()).map_err(|_| err(StatusCode::NOT_FOUND, "No such role."))
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub provider_id: String,
    pub model: String,
    /// One or more. Stored, but the gateway uses a role's single model for now.
    #[serde(default = "one")]
    pub weight: u32,
}

#[derive(Debug, Serialize)]
pub struct RoleRow {
    pub role: String,
    pub pin: Option<Pin>,
    /// False when the pinned model is no longer approved: the gateway is not given the pin.
    pub approved: bool,
}

fn approved(conn: &Connection, p: &Pin) -> rusqlite::Result<bool> {
    Ok(crate::catalog::read(conn)?.models.contains(&CatalogEntry { provider_id: p.provider_id.clone(), model: p.model.clone() }))
}

fn saved(conn: &Connection) -> rusqlite::Result<BTreeMap<Role, Pin>> {
    let mut stmt = conn.prepare("SELECT role, provider_id, model, weight FROM role_pins")?;
    let rows = stmt.query_map([], |r| {
        let role: String = r.get(0)?;
        let role = serde_json::from_value::<Role>(role.into())
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))?;
        Ok((role, Pin { provider_id: r.get(1)?, model: r.get(2)?, weight: r.get(3)? }))
    })?;
    rows.collect()
}

/// The pins the gateway is given, `provider/model` per role: only those whose model is still approved.
pub fn pushed(conn: &Connection) -> rusqlite::Result<BTreeMap<Role, WeightedPin>> {
    let mut out = BTreeMap::new();
    for (role, pin) in saved(conn)? {
        if approved(conn, &pin)? {
            out.insert(role, WeightedPin { provider_id: pin.provider_id, model: pin.model, weight: pin.weight });
        }
    }
    Ok(out)
}

/// `GET /api/admin/v1/roles`: every role, each with its pin or none.
pub async fn list(State(state): St) -> Result<Json<Vec<RoleRow>>, Failure> {
    let db = state.db.lock().await;
    let conn = db.conn();
    let mut pins = saved(conn).map_err(internal)?;
    let mut rows = Vec::new();
    for r in ROLES {
        let pin = pins.remove(&r);
        let approved = match &pin {
            Some(p) => approved(conn, p).map_err(internal)?,
            None => false,
        };
        rows.push(RoleRow { role: role_name(r), pin, approved });
    }
    Ok(Json(rows))
}

/// `PUT /api/admin/v1/roles/{role}`: pin an approved model to the role.
pub async fn put(
    State(state): St,
    notes: Option<axum::Extension<crate::actions::ActionNotes>>,
    Path(role): Path<String>,
    tetera_proto::http::ApiJson(pin): tetera_proto::http::ApiJson<Pin>,
) -> Result<Json<Pin>, Failure> {
    let r = parse(&role)?;
    if let Some(axum::Extension(n)) = &notes {
        n.add("role", role_name(r).into());
        n.add("model", tetera_proto::model_id(&pin.provider_id, &pin.model).into());
    }
    if pin.weight == 0 {
        return Err(tetera_proto::http::ApiError::new(ErrorCode::BadRequest, "The weight must be one or more."));
    }
    let db = state.db.lock().await;
    let conn = db.conn();
    if !approved(conn, &pin).map_err(internal)? {
        return Err(tetera_proto::http::ApiError::new(
            ErrorCode::ModelNotApproved,
            "That model is not approved. Approve it under Providers first.",
        ));
    }
    // One pin per role until the gateway picks among weights: clear any existing pin before saving the new one.
    conn.execute("DELETE FROM role_pins WHERE role = ?1", [role_name(r)]).map_err(internal)?;
    conn.execute(
        "INSERT INTO role_pins (role, provider_id, model, weight) VALUES (?1, ?2, ?3, ?4)",
        params![role_name(r), pin.provider_id, pin.model, pin.weight],
    )
    .map_err(internal)?;
    drop(db);
    if let Some(g) = state.gateway.get() {
        g.mark_dirty();
    }
    Ok(Json(pin))
}

/// `DELETE /api/admin/v1/roles/{role}`: the role has no pin again.
pub async fn delete(
    State(state): St,
    notes: Option<axum::Extension<crate::actions::ActionNotes>>,
    Path(role): Path<String>,
) -> Result<StatusCode, Failure> {
    let r = parse(&role)?;
    if let Some(axum::Extension(n)) = &notes {
        n.add("role", role_name(r).into());
    }
    let gone = state.db.lock().await.conn().execute("DELETE FROM role_pins WHERE role = ?1", [role_name(r)]).map_err(internal)?;
    if gone == 0 {
        return Err(err(StatusCode::NOT_FOUND, "That role has no pin."));
    }
    if let Some(g) = state.gateway.get() {
        g.mark_dirty();
    }
    Ok(StatusCode::NO_CONTENT)
}
