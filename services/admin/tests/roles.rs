#![cfg(unix)]
//! The model pinned to each role (plan W4.2): set, list, clear; only an approved model; audited; a pin that stops being
//! approved is listed as not approved and is not given to the gateway.

mod common;
use reqwest::Method as M;
use serde_json::json;
use tetera_proto::gateway::{Role, WeightedPin};

async fn config(t: &common::T) -> tetera_proto::gateway::GatewayConfig {
    let db = t.admin.db.lock().await;
    tetera_admin::gateway_link::build_config(db.conn(), &t.admin.secrets, None).unwrap()
}

#[tokio::test]
async fn pins_round_trip_need_an_approved_model_are_audited_and_only_approved_ones_are_pushed() {
    let t = common::start(true).await;
    let (_, p) = t
        .call(M::POST, "/api/admin/v1/providers", json!({ "name": "one", "type": "openai", "base_url": "http://x/v1", "model": "m" }))
        .await;
    let pid = p["id"].as_str().unwrap().to_string();
    let roles = "/api/admin/v1/roles";
    let none = |r: &str| json!({ "role": r, "pin": null, "approved": false });
    let at = |role: &str, pin: &serde_json::Value, approved: bool| json!({ "role": role, "pin": pin, "approved": approved });
    let (st, list) = t.call(M::GET, roles, json!(null)).await;
    assert_eq!(
        (st, &list),
        (
            200,
            &json!([none("chat"), none("writer"), none("worker"), none("planner"), none("judge"), none("decider")])
        )
    );
    assert!(config(&t).await.role_pins.is_empty());
    assert_eq!(config(&t).await.quick_search, tetera_proto::quick_search::QuickSearchLimits::DEFAULT, "the pushed defaults");

    // An unapproved model is refused, an unknown role is a 404, and nothing changes.
    let pin = json!({ "provider_id": pid, "model": "gpt-x" });
    let stored = json!({ "provider_id": pid, "model": "gpt-x", "weight": 1 });
    let (st, b) = t.call(M::PUT, &format!("{roles}/worker"), pin.clone()).await;
    assert_eq!((st, b["error"].as_str()), (400, Some("model_not_approved")), "{b}");
    assert_eq!(t.call(M::PUT, &format!("{roles}/nope"), pin.clone()).await.0, 404);
    assert_eq!(t.call(M::DELETE, &format!("{roles}/worker"), json!(null)).await.0, 404, "nothing to clear");
    assert_eq!(t.call(M::GET, roles, json!(null)).await.1, list);

    let cat = json!({ "models": [{ "provider_id": pid, "model": "gpt-x" }], "default": format!("{pid}/gpt-x") });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/catalog", cat).await.0, 200);
    // The old purpose name is an alias of the role that replaced it, and the weight defaults to one.
    let (st, b) = t.call(M::PUT, &format!("{roles}/search.query"), pin.clone()).await;
    assert_eq!((st, &b), (200, &stored));
    let (_, list) = t.call(M::GET, roles, json!(null)).await;
    assert_eq!(list[2], at("worker", &stored, true));
    let heavy = json!({ "provider_id": pid, "model": "gpt-x", "weight": 3 });
    assert_eq!(t.call(M::PUT, &format!("{roles}/worker"), heavy.clone()).await.0, 200);
    assert_eq!(t.call(M::GET, roles, json!(null)).await.1[2], at("worker", &heavy, true), "the weight is stored and listed");
    let zero = json!({ "provider_id": pid, "model": "gpt-x", "weight": 0 });
    assert_eq!(t.call(M::PUT, &format!("{roles}/worker"), zero).await.0, 400, "a weight is one or more");
    let before = config(&t).await;
    assert_eq!(
        before.role_pins.get(&Role::Worker),
        Some(&WeightedPin { provider_id: pid.clone(), model: "gpt-x".into(), weight: 3 }),
        "the gateway config is keyed by role and carries the weight"
    );

    // The other roles pin like the worker, are listed, and reach the gateway.
    for r in ["writer", "judge"] {
        assert_eq!(t.call(M::PUT, &format!("{roles}/{r}"), pin.clone()).await.0, 200, "{r}");
    }
    let (_, list) = t.call(M::GET, roles, json!(null)).await;
    assert_eq!(list[4], at("judge", &stored, true));
    let pins = config(&t).await.role_pins;
    assert_eq!(pins.len(), 3, "worker, writer and judge are the three roles with pins");
    assert!(pins.contains_key(&Role::Worker));
    assert!(pins.contains_key(&Role::Writer));
    assert!(pins.contains_key(&Role::Judge));

    // Audited with the role and the model, no more.
    let rows = t.rig.rows("SELECT outcome, detail_json FROM admin_actions WHERE category = 'roles' ORDER BY at, rowid");
    assert!(rows.iter().any(|r| r[0] == "refused"), "{rows:?}");
    assert!(rows.iter().any(|r| r[0] == "done" && r[1].as_str().unwrap().contains("worker")), "{rows:?}");

    // The model leaves the catalog: the pin stays listed, marked not approved, and is not pushed.
    let off = json!({ "models": [], "default": null });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/catalog", off).await.0, 200);
    let (_, list) = t.call(M::GET, roles, json!(null)).await;
    assert_eq!(list[2], at("worker", &heavy, false));
    let after = config(&t).await;
    assert!(after.role_pins.is_empty());
    assert_ne!(after.version, before.version, "the push carries the change");

    assert_eq!(t.call(M::DELETE, &format!("{roles}/worker"), json!(null)).await.0, 204);
    assert_eq!(t.call(M::GET, roles, json!(null)).await.1[2], none("worker"));
    // Deleting by the old purpose name (an alias) works too.
    assert_eq!(t.call(M::DELETE, &format!("{roles}/judge.review"), json!(null)).await.0, 204);
}
