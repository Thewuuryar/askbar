#![cfg(unix)]
//! The quick search and MCP limits (plan P8.6d): listed with default and range, changed in part, reset with null, refused
//! outside their range with nothing saved or pushed, audited, and carried to the server, the gateway config and the front.

mod common;
use axum::{
    extract::State,
    routing::{get, put},
    Json, Router,
};
use reqwest::Method as M;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tetera_admin::mcp_link::{McpLink, Sync};
use tetera_proto::mcp as m;
use tetera_proto::quick_search as q;

const URL: &str = "/api/admin/v1/limits";
const TOKEN: &str = "admmcp_test_token";

#[derive(Default)]
struct Front(Mutex<Vec<Value>>);

async fn status(State(f): State<Arc<Front>>) -> Json<Value> {
    let v = f.0.lock().unwrap().last().map(|c| {
        let cfg: tetera_mcp_gateway::config::Config = serde_json::from_value(c.clone()).unwrap();
        cfg.version()
    });
    Json(json!({ "config_version": v, "boot_id": "b", "calls": {} }))
}

async fn config(State(f): State<Arc<Front>>, Json(b): Json<Value>) -> Json<Value> {
    f.0.lock().unwrap().push(b);
    Json(json!({}))
}

async fn server_limits(t: &common::T) -> q::QuickSearchLimits {
    tetera_server::snapshot::current(&t.server.db.lock().unwrap()).unwrap().unwrap().quick_search
}

async fn gateway_limits(t: &common::T) -> q::QuickSearchLimits {
    let db = t.admin.db.lock().await;
    tetera_admin::gateway_link::build_config(db.conn(), &t.admin.secrets, None).unwrap().quick_search
}

#[tokio::test]
async fn limits_list_change_reset_and_reach_the_server_the_gateway_and_the_front() {
    let t = common::start(true).await;
    let front = Arc::new(Front::default());
    let url = common::serve(
        Router::new()
            .route("/api/mcp-gateway/v1/status", get(status))
            .route("/api/mcp-gateway/v1/config", put(config))
            .with_state(front.clone()),
    )
    .await;
    let link = McpLink::new(&url, TOKEN.into());
    t.admin.mcp.set(link.clone()).ok().unwrap();

    // Listed with value, default and range.
    let (st, list) = t.call(M::GET, URL, json!(null)).await;
    assert_eq!(st, 200);
    assert_eq!(
        list["quick_search"][0],
        json!({ "name": "max_queries", "value": 3, "default": q::DEFAULT_QUERIES, "min": q::MIN_QUERIES, "max": q::MAX_QUERIES })
    );
    assert_eq!(list["quick_search"].as_array().unwrap().len(), 4);
    let results = list["mcp"].as_array().unwrap().iter().find(|r| r["name"] == "search_results").unwrap();
    assert_eq!(
        results,
        &json!({ "name": "search_results", "value": 8, "default": m::DEFAULT_SEARCH_RESULTS, "min": m::MIN_SEARCH_RESULTS, "max": m::MAX_SEARCH_RESULTS })
    );
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));

    // A change reaches the server before the answer, the gateway config and the front's next push.
    let (st, body) = t.call(M::PUT, URL, json!({ "max_queries": 5, "search_results": 12 })).await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(body["quick_search"][0]["value"], 5);
    assert_eq!(server_limits(&t).await.max_queries, 5);
    assert_eq!(gateway_limits(&t).await.max_queries, 5);
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    assert_eq!(front.0.lock().unwrap().last().unwrap()["search_results"], 12);
    let rows = t.rig.rows("SELECT outcome, detail_json FROM admin_actions WHERE category = 'limits' AND action = 'set' ORDER BY at, rowid");
    assert_eq!(rows.last().unwrap()[0], "done", "{rows:?}");
    let detail = rows.last().unwrap()[1].as_str().unwrap();
    assert!(detail.contains("max_queries") && detail.contains("search_results"), "{detail}");

    // Out of range, unknown or not a number: refused with an error code, nothing saved or pushed.
    let pushes = front.0.lock().unwrap().len();
    for bad in [
        json!({ "max_queries": 6 }),
        json!({ "max_pages": 0 }),
        json!({ "fetch_redirects": 99, "max_pages": 2 }),
        json!({ "nope": 1 }),
        json!({ "max_pages": -1 }),
    ] {
        let (st, b) = t.call(M::PUT, URL, bad.clone()).await;
        assert_eq!((st, b["error"].as_str()), (400, Some("bad_request")), "{bad} {b}");
    }
    let (_, b) = t.call(M::PUT, URL, json!({ "max_queries": 6 })).await;
    assert!(b["detail"].as_str().unwrap().contains("max_queries"), "{b}");
    assert_eq!(t.call(M::GET, URL, json!(null)).await.1["quick_search"][2]["value"], q::DEFAULT_PAGES);
    assert_eq!(server_limits(&t).await.max_pages, q::DEFAULT_PAGES);
    assert_eq!(link.sync(&t.admin).await, Sync::Current);
    assert_eq!(front.0.lock().unwrap().len(), pushes, "the front saw nothing new");

    // null resets to the default, and the push returns to it.
    let (st, body) = t.call(M::PUT, URL, json!({ "max_queries": null, "search_results": null })).await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(server_limits(&t).await, q::QuickSearchLimits::DEFAULT);
    assert_eq!(gateway_limits(&t).await, q::QuickSearchLimits::DEFAULT);
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    assert_eq!(front.0.lock().unwrap().last().unwrap()["search_results"], m::DEFAULT_SEARCH_RESULTS);
}

#[tokio::test]
async fn the_task_limits_and_the_research_switch_ride_the_snapshot_and_the_gateway_config_as_defaults() {
    let t = common::start(true).await;
    let db = t.admin.db.lock().await;
    let snap = tetera_admin::server_link::build_snapshot(db.conn()).unwrap();
    let cfg = tetera_admin::gateway_link::build_config(db.conn(), &t.admin.secrets, None).unwrap();
    assert_eq!((snap.task_limits, cfg.task_limits), (tetera_admin::constants::TASK_LIMITS, tetera_admin::constants::TASK_LIMITS));
    assert_eq!(tetera_admin::constants::TASK_LIMITS, tetera_proto::research::TaskLimits::DEFAULT);
    // A fresh database has the tools off, so a feature with no row reads off; with the tools on it reads on.
    assert!(!snap.research_enabled && !cfg.research_enabled);
    drop(db);
    tools_on(&t).await;
    let db = t.admin.db.lock().await;
    let snap = tetera_admin::server_link::build_snapshot(db.conn()).unwrap();
    let cfg = tetera_admin::gateway_link::build_config(db.conn(), &t.admin.secrets, None).unwrap();
    assert!(snap.research_enabled && cfg.research_enabled);
}

#[tokio::test]
async fn a_feature_with_no_row_reads_on_only_when_its_tools_are_on_and_an_explicit_row_wins() {
    let t = common::start(true).await;
    let read = || async { t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1 };
    let b = read().await;
    assert_eq!((b["quick_search_enabled"].clone(), b["research_enabled"].clone()), (json!(false), json!(false)), "fresh: tools off");
    tools_on(&t).await;
    let b = read().await;
    assert_eq!((b["quick_search_enabled"].clone(), b["research_enabled"].clone()), (json!(true), json!(true)), "tools on");
    let body = json!({ "system_prompt": "p", "display": tetera_proto::DisplaySettings::default(), "research_enabled": false });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/settings", body).await.0, 204);
    let b = read().await;
    assert_eq!((b["quick_search_enabled"].clone(), b["research_enabled"].clone()), (json!(true), json!(false)), "an explicit row wins");
}

#[tokio::test]
async fn sending_a_feature_switch_back_as_read_does_not_pin_it_so_it_keeps_following_its_tools() {
    let t = common::start(true).await;
    // What a client does: read everything (both features read off on a fresh install), turn the tools on, send it all back.
    let mut body = t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1;
    assert_eq!((body["quick_search_enabled"].clone(), body["research_enabled"].clone()), (json!(false), json!(false)));
    body["tools"] = json!({ "search": true, "fetch": true });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/settings", body).await.0, 204);
    let b = t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1;
    assert_eq!((b["quick_search_enabled"].clone(), b["research_enabled"].clone()), (json!(true), json!(true)), "they follow the tools");
    let db = t.admin.db.lock().await;
    let pinned: i64 = db
        .conn()
        .query_row("SELECT COUNT(*) FROM settings WHERE key IN ('quick_search_enabled', 'research_enabled')", [], |r| r.get(0))
        .unwrap();
    assert_eq!(pinned, 0, "no row was written");
}

#[tokio::test]
async fn quick_search_on_off_round_trips_is_audited_and_changes_what_the_server_and_gateway_are_pushed() {
    let t = common::start(true).await;
    let put = |on: Value| {
        let body = json!({ "system_prompt": "p", "display": tetera_proto::DisplaySettings::default(), "quick_search_enabled": on });
        async { t.call(M::PUT, "/api/admin/v1/settings", body).await.0 }
    };
    let read = || async { t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1["quick_search_enabled"].clone() };
    tools_on(&t).await;
    let pushed = || async {
        let on_server = tetera_server::snapshot::current(&t.server.db.lock().unwrap()).unwrap().unwrap().quick_search_enabled;
        let db = t.admin.db.lock().await;
        let cfg = tetera_admin::gateway_link::build_config(db.conn(), &t.admin.secrets, None).unwrap();
        (on_server, cfg.quick_search_enabled, cfg.version)
    };
    // On by default, apart from the kill switch.
    assert_eq!(read().await, json!(true));
    assert_eq!(put(json!(true)).await, 204);
    let (srv, gw, _) = pushed().await;
    assert!(srv && gw);
    let (_, _, v_on) = pushed().await;
    assert_eq!(put(json!(false)).await, 204);
    let (srv, gw, v_off) = pushed().await;
    assert_eq!((read().await, srv, gw), (json!(false), false, false));
    assert_ne!(v_on, v_off, "the gateway sees a new version and is pushed again");
    // A save that leaves it out keeps it.
    let body = json!({ "system_prompt": "p2", "display": tetera_proto::DisplaySettings::default() });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/settings", body).await.0, 204);
    assert_eq!(read().await, json!(false));
    assert_eq!(put(json!(true)).await, 204);
    assert_eq!(pushed().await, (true, true, v_on));
    let rows = t.rig.rows("SELECT detail_json FROM admin_actions WHERE category = 'settings' AND outcome = 'done' ORDER BY at, rowid");
    assert!(rows.iter().any(|r| r[0].as_str().is_some_and(|d| d.contains("\"quick_search_enabled\":false"))), "{rows:?}");
}

async fn gateway_task(t: &common::T) -> (tetera_proto::research::TaskLimits, bool, u64) {
    let db = t.admin.db.lock().await;
    let cfg = tetera_admin::gateway_link::build_config(db.conn(), &t.admin.secrets, None).unwrap();
    (cfg.task_limits, cfg.research_enabled, cfg.version)
}

fn server_task(t: &common::T) -> (tetera_proto::research::TaskLimits, bool) {
    let s = tetera_server::snapshot::current(&t.server.db.lock().unwrap()).unwrap().unwrap();
    (s.task_limits, s.research_enabled)
}

#[tokio::test]
async fn research_limits_list_change_reset_and_reach_the_server_and_the_gateway_in_one_push() {
    use tetera_proto::research as r;
    let t = common::start(true).await;
    let (_, list) = t.call(M::GET, URL, json!(null)).await;
    assert_eq!(list["research"].as_array().unwrap().len(), 6);
    assert_eq!(
        list["research"][1],
        json!({ "name": "token_cap", "value": r::DEFAULT_TOKEN_CAP, "default": r::DEFAULT_TOKEN_CAP, "min": r::MIN_TOKEN_CAP, "max": r::MAX_TOKEN_CAP })
    );
    let (st, _) = t.call(M::PUT, URL, json!({ "tool_calls": 12, "token_cap": 50_000, "stage_secs": 30 })).await;
    assert_eq!(st, 200);
    let want = r::TaskLimits { tool_calls: 12, token_cap: 50_000, stage_secs: 30, ..r::TaskLimits::DEFAULT };
    assert_eq!(server_task(&t).0, want);
    assert_eq!(gateway_task(&t).await.0, want);
    let rows = t.rig.rows("SELECT detail_json FROM admin_actions WHERE category = 'limits' AND action = 'set' AND outcome = 'done'");
    assert!(rows.iter().any(|r| r[0].as_str().is_some_and(|d| d.contains("token_cap"))), "{rows:?}");

    // Out of range: refused, nothing saved or pushed.
    let v = gateway_task(&t).await.2;
    for bad in [
        json!({ "tool_calls": 33 }),
        json!({ "token_cap": 19_999 }),
        json!({ "researchers_max": 5 }),
        json!({ "summary_tokens": 0, "stage_secs": 40 }),
    ] {
        let (st, b) = t.call(M::PUT, URL, bad.clone()).await;
        assert_eq!((st, b["error"].as_str()), (400, Some("bad_request")), "{bad} {b}");
    }
    assert_eq!((server_task(&t).0, gateway_task(&t).await.0, gateway_task(&t).await.2), (want, want, v));

    // null resets to the default.
    assert_eq!(t.call(M::PUT, URL, json!({ "tool_calls": null, "token_cap": null, "stage_secs": null })).await.0, 200);
    assert_eq!(server_task(&t).0, r::TaskLimits::DEFAULT);
    assert_eq!(gateway_task(&t).await.0, r::TaskLimits::DEFAULT);
}

#[tokio::test]
async fn research_on_off_round_trips_is_audited_and_changes_the_server_snapshot_and_the_gateway_config() {
    let t = common::start(true).await;
    let put = |on: Value| {
        let body = json!({ "system_prompt": "p", "display": tetera_proto::DisplaySettings::default(), "research_enabled": on });
        async { t.call(M::PUT, "/api/admin/v1/settings", body).await.0 }
    };
    let read = || async { t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1 };
    tools_on(&t).await;
    let b = read().await;
    assert_eq!((b["research_enabled"].clone(), b["quick_search_enabled"].clone()), (json!(true), json!(true)), "on by default");
    let (_, _, v_on) = gateway_task(&t).await;
    assert_eq!(put(json!(false)).await, 204);
    let b = read().await;
    assert_eq!((b["research_enabled"].clone(), b["quick_search_enabled"].clone()), (json!(false), json!(true)), "apart from quick search");
    let (_, gw, v_off) = gateway_task(&t).await;
    assert_eq!((server_task(&t).1, gw), (false, false));
    assert_ne!(v_on, v_off, "the gateway sees a new version and is pushed again");
    // A save that leaves it out keeps it.
    let body = json!({ "system_prompt": "p2", "display": tetera_proto::DisplaySettings::default() });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/settings", body).await.0, 204);
    assert_eq!(read().await["research_enabled"], json!(false));
    assert_eq!(put(json!(true)).await, 204);
    assert_eq!((server_task(&t).1, gateway_task(&t).await.1, gateway_task(&t).await.2), (true, true, v_on));
    let rows = t.rig.rows("SELECT detail_json FROM admin_actions WHERE category = 'settings' AND outcome = 'done' ORDER BY at, rowid");
    assert!(rows.iter().any(|r| r[0].as_str().is_some_and(|d| d.contains("\"research_enabled\":false"))), "{rows:?}");
}

/// Turns `search` and `fetch` on: a fresh database has every tool off (plan E3.3).
async fn tools_on(t: &common::T) {
    let body =
        json!({ "system_prompt": "p", "display": tetera_proto::DisplaySettings::default(), "tools": { "search": true, "fetch": true } });
    assert_eq!(t.call(M::PUT, "/api/admin/v1/settings", body).await.0, 204);
}

#[tokio::test]
async fn tools_start_off_turn_on_and_off_are_audited_pushed_and_held_to_the_features_that_need_them() {
    let t = common::start(true).await;
    let tr = &t;
    let put = |extra: Value| {
        let mut body = json!({ "system_prompt": "p", "display": tetera_proto::DisplaySettings::default() });
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        async move { tr.call(M::PUT, "/api/admin/v1/settings", body).await }
    };
    let read = || async { t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1["tools"].clone() };
    let pushed = || async {
        let db = t.admin.db.lock().await;
        let front = tetera_admin::mcp_link::build_config(db.conn()).tools;
        let server = tetera_admin::server_link::build_snapshot(db.conn()).unwrap().tools;
        (front, server)
    };
    // A fresh database: every tool listed, every one off; a save that sends back what it read is accepted.
    assert_eq!(read().await, json!({ "fetch": false, "search": false }));
    let back = t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1;
    assert_eq!(t.call(M::PUT, "/api/admin/v1/settings", back).await.0, 204);
    // An unknown name is refused and nothing changes.
    let (st, b) = put(json!({ "tools": { "shell": true } })).await;
    assert_eq!((st, b["error"].as_str()), (400, Some("bad_request")), "{b}");
    assert_eq!(read().await, json!({ "fetch": false, "search": false }));
    // A feature cannot be turned on while a tool it needs is off.
    assert_eq!(put(json!({ "research_enabled": false })).await.0, 204);
    let (st, b) = put(json!({ "research_enabled": true })).await;
    assert_eq!((st, b["error"].as_str()), (409, Some("feature_needs_tool")), "{b}");
    // Turned on: saved, pushed to the front and the server, audited; a tool left out keeps its state.
    assert_eq!(put(json!({ "tools": { "search": true } })).await.0, 204);
    assert_eq!(put(json!({ "tools": { "fetch": true } })).await.0, 204);
    assert_eq!(read().await, json!({ "fetch": true, "search": true }));
    let on: std::collections::BTreeMap<String, bool> = [("fetch".into(), true), ("search".into(), true)].into();
    assert_eq!(pushed().await, (on.clone(), on));
    assert_eq!(put(json!({ "research_enabled": true })).await.0, 204, "both tools on, so research may be turned on");
    // A tool cannot be turned off while a feature that needs it is on; turning the feature off in the same save is allowed.
    let (st, b) = put(json!({ "tools": { "fetch": false } })).await;
    assert_eq!((st, b["error"].as_str()), (409, Some("tool_needed_by_feature")), "{b}");
    assert_eq!(read().await["fetch"], json!(true));
    let off = json!({ "quick_search_enabled": false, "research_enabled": false, "tools": { "fetch": false } });
    assert_eq!(put(off).await.0, 204);
    assert_eq!(read().await, json!({ "fetch": false, "search": true }));
    assert_eq!(pushed().await.0.get("fetch"), Some(&false));
    let rows = t.rig.rows("SELECT detail_json FROM admin_actions WHERE category = 'settings' AND outcome = 'done' ORDER BY at, rowid");
    for want in ["\"tools\":{\"search\":true}", "\"tools\":{\"fetch\":true}", "\"tools\":{\"fetch\":false}"] {
        assert!(rows.iter().any(|r| r[0].as_str().is_some_and(|d| d.contains(want))), "{want} {rows:?}");
    }
}

#[tokio::test]
async fn a_refused_tool_save_says_where_to_go_and_its_record_shows_the_change_it_tried() {
    let t = common::start(true).await;
    let put = |extra: Value| {
        let mut body = json!({ "system_prompt": "p", "display": tetera_proto::DisplaySettings::default() });
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let t = &t;
        async move { t.call(M::PUT, "/api/admin/v1/settings", body).await }
    };
    let rows = |outcome: &str| {
        let sql = format!("SELECT detail_json FROM admin_actions WHERE category = 'settings' AND outcome = '{outcome}' ORDER BY at, rowid");
        t.rig.rows(&sql)
    };
    let has = |rows: &[Vec<Value>], want: &str| rows.iter().any(|r| r[0].as_str().is_some_and(|d| d.contains(want)));
    // A feature turned on while its tool is off: refused, with the way out in the text.
    let (st, b) = put(json!({ "research_enabled": true })).await;
    assert_eq!((st, b["error"].as_str()), (409, Some("feature_needs_tool")), "{b}");
    assert_eq!(b["detail"], "Research needs the Search tool, which is off. Turn the tool on first.");
    // A tool that turns on with no feature row turns its features on: the record of that save says so.
    tools_on(&t).await;
    let done = rows("done");
    assert!(has(&done, "\"quick_search_enabled\":true") && has(&done, "\"research_enabled\":true"), "{done:?}");
    // A tool turned off under a feature that is on: refused, and the record shows the tool change that was tried.
    let (st, b) = put(json!({ "tools": { "fetch": false } })).await;
    assert_eq!((st, b["error"].as_str()), (409, Some("tool_needed_by_feature")), "{b}");
    assert_eq!(b["detail"], "Quick search is on and needs the Fetch tool. Turn quick search off on the Search page first.");
    let refused = rows("refused");
    assert!(has(&refused, "\"tools\":{\"fetch\":false}"), "{refused:?}");
    let read = t.call(M::GET, "/api/admin/v1/settings", json!(null)).await.1;
    assert_eq!(read["tools"], json!({ "fetch": true, "search": true }), "nothing was written");
}
