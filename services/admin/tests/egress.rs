//! The admin and the egress proxy (ADR 0056): the admin derives the allowlists from the providers, ntfy and SMTP settings,
//! pushes them when the proxy is unconfigured or runs another version, records each push without a host, does not push
//! when it cannot record, and puts no token, key or topic in a push.

mod common;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, put};
use axum::{Json, Router};
use common::{serve, T};
use reqwest::Method as M;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tetera_admin::egress_link::{EgressLink, Sync};

const TOKEN: &str = "admegr_test_token";
const TOPIC: &str = "marker-topic-8d3f";
const NTFY_TOKEN: &str = "marker-token-52ab";
const KEY: &str = "sk-marker-key-77";

/// A stand-in for the proxy's admin listener: it keeps the config it is given and reports its version (none until one is given).
#[derive(Default)]
struct FakeProxy {
    running: Mutex<Option<u64>>,
    pushes: Mutex<Vec<Value>>,
    denied: Mutex<Vec<Value>>,
    /// Extra source names `GET /status` reports (a proxy that has the `mcp-tools` and `fetch` listeners).
    listeners: Mutex<Vec<&'static str>>,
    /// Which process this is: a restart makes a new one that runs no config.
    boot: Mutex<u32>,
}
type Fake = Arc<FakeProxy>;

fn authorized(h: &HeaderMap) -> bool {
    h.get("authorization").and_then(|v| v.to_str().ok()) == Some(&format!("Bearer {TOKEN}"))
}

async fn status(State(f): State<Fake>, h: HeaderMap) -> Result<Json<Value>, StatusCode> {
    if !authorized(&h) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let v = *f.running.lock().unwrap();
    let sources: serde_json::Map<String, Value> =
        f.listeners.lock().unwrap().iter().map(|s| (s.to_string(), json!({ "allowed": 0, "denied": {} }))).collect();
    Ok(Json(
        json!({ "configured": v.is_some(), "version": v, "boot_id": format!("boot-{}", f.boot.lock().unwrap()), "open_tunnels": 0, "sources": sources, "recent_denied": *f.denied.lock().unwrap() }),
    ))
}

async fn restart(State(f): State<Fake>, h: HeaderMap) -> Result<(StatusCode, Json<Value>), StatusCode> {
    if !authorized(&h) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let old = format!("boot-{}", f.boot.lock().unwrap());
    *f.boot.lock().unwrap() += 1;
    *f.running.lock().unwrap() = None;
    Ok((StatusCode::ACCEPTED, Json(json!({ "boot_id": old }))))
}

async fn config(State(f): State<Fake>, h: HeaderMap, Json(body): Json<Value>) -> Result<Json<Value>, StatusCode> {
    if !authorized(&h) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let cfg: tetera_proto::egress::EgressConfig = serde_json::from_value(body.clone()).map_err(|_| StatusCode::BAD_REQUEST)?;
    // Like the real proxy (`egress-proxy/src/lib.rs`): a source with no listener is refused. `model-gateway` and `alerter` always have one.
    let listeners = f.listeners.lock().unwrap();
    if cfg.sources.keys().any(|s| !["model-gateway", "alerter"].contains(&s.as_str()) && !listeners.contains(&s.as_str())) {
        return Err(StatusCode::BAD_REQUEST);
    }
    *f.running.lock().unwrap() = Some(cfg.version());
    f.pushes.lock().unwrap().push(body);
    Ok(Json(json!({})))
}

async fn rig() -> (T, Fake, Arc<EgressLink>) {
    let t = common::start(true).await;
    let fake = Fake::default();
    let url = serve(
        Router::new()
            .route("/api/egress-proxy/v1/status", get(status))
            .route("/api/egress-proxy/v1/config", put(config))
            .route("/api/egress-proxy/v1/restart", axum::routing::post(restart))
            .with_state(fake.clone()),
    )
    .await;
    let link = EgressLink::new(&url, TOKEN.into());
    t.admin.egress.set(link.clone()).ok().unwrap();
    (t, fake, link)
}

fn hosts(push: &Value, source: &str) -> Vec<(String, u64, bool, bool)> {
    push["sources"][source]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["host"].as_str().unwrap().to_string(),
                e["port"].as_u64().unwrap_or(443),
                e["plain_http"].as_bool().unwrap_or(false),
                e["relay"].as_bool().unwrap_or(false),
            )
        })
        .collect()
}

async fn add_provider(t: &T, base_url: &str) {
    let (st, body) = t
        .call(
            M::POST,
            "/api/admin/v1/providers",
            json!({ "name": base_url, "type": "openai", "base_url": base_url, "model": "m", "api_key": KEY }),
        )
        .await;
    assert_eq!(st, 201, "{body}");
}

#[tokio::test]
async fn the_allowlists_come_from_providers_ntfy_and_smtp_and_a_change_or_a_restart_pushes_again() {
    let (t, fake, link) = rig().await;
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let first = fake.pushes.lock().unwrap().last().cloned().unwrap();
    assert!(hosts(&first, "model-gateway").is_empty());
    assert_eq!(hosts(&first, "alerter"), [("api.github.com".to_string(), 443, false, false)]);
    // No `cpa` source: a proxy without that listener takes the push (the fake refuses a source it has no listener for).
    assert!(first["sources"].get("cpa").is_none());
    assert_eq!(link.sync(&t.admin).await, Sync::Current);

    // A provider: one entry for its host and port, plain only for http.
    add_provider(&t, "http://mock:8765/v1").await;
    add_provider(&t, "https://api.example.com/v1").await;
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        hosts(&push, "model-gateway"),
        [("api.example.com".to_string(), 443, false, false), ("mock".to_string(), 8765, true, false)]
    );

    // ntfy and SMTP.
    {
        use tetera_proto::alerter::{NtfyConfig, SmtpConfig, SmtpTls};
        let db = t.admin.db.lock().await;
        let ntfy = NtfyConfig { server: "http://ntfy.lan:8080".into(), topic: TOPIC.into(), token: Some(NTFY_TOKEN.into()) };
        tetera_admin::alerter_link::write_ntfy(db.conn(), &t.admin.secrets, Some(&ntfy)).unwrap();
        let mail = SmtpConfig {
            host: "Smtp.Example.com".into(),
            port: 587,
            tls: SmtpTls::Starttls,
            user: None,
            password: None,
            from: "a@example.com".into(),
            to: "b@example.com".into(),
        };
        tetera_admin::alerter_link::write_email(db.conn(), &t.admin.secrets, Some(&mail)).unwrap();
    }
    link.sync(&t.admin).await;
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        hosts(&push, "alerter"),
        [
            ("api.github.com".to_string(), 443, false, false),
            ("ntfy.lan".to_string(), 8080, true, false),
            ("smtp.example.com".to_string(), 587, false, true)
        ]
    );
    assert!(!push.to_string().contains("allow_private\":true"));
    let text = push.to_string();
    for secret in [TOPIC, NTFY_TOKEN, KEY] {
        assert!(!text.contains(secret), "{secret} is in the push");
    }

    // A restarted proxy has no config and is given it again.
    let n = fake.pushes.lock().unwrap().len();
    *fake.running.lock().unwrap() = None;
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    assert_eq!(fake.pushes.lock().unwrap().len(), n + 1);
    assert_eq!(link.sync(&t.admin).await, Sync::Current);
}

#[tokio::test]
async fn each_push_is_recorded_without_a_host_and_is_not_made_when_it_cannot_be_recorded() {
    let (t, fake, link) = rig().await;
    add_provider(&t, "https://marker-host.example/v1").await;
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let rows = t.rig.rows("SELECT outcome, detail_json FROM admin_actions WHERE action = 'egress-proxy' ORDER BY at, rowid");
    let outcomes: Vec<&str> = rows.iter().map(|r| r[0].as_str().unwrap()).collect();
    assert_eq!(outcomes, ["requested", "done"]);
    let detail: Value = serde_json::from_str(rows[0][1].as_str().unwrap()).unwrap();
    assert_eq!(detail["sources"], json!({ "alerter": 1, "model-gateway": 1 }));
    assert!(detail["version"].as_u64().is_some());
    assert!(!format!("{rows:?}").contains("marker-host"), "a host is in the record");

    // An auditor that takes nothing: the push is not made.
    let auditor =
        serve(Router::new().route("/api/audit/v1/admin-actions", axum::routing::post(|| async { StatusCode::SERVICE_UNAVAILABLE }))).await;
    let admin = tetera_admin::AdminState::new(tetera_admin::AdminDb::open_in_memory().unwrap());
    admin.actions.set(tetera_admin::actions::ActionLog::new(&auditor, "t".into())).ok().unwrap();
    let n = fake.pushes.lock().unwrap().len();
    assert!(matches!(link.sync(&admin).await, Sync::NotReady(_)));
    assert_eq!(fake.pushes.lock().unwrap().len(), n, "nothing was pushed");
}

#[tokio::test]
async fn a_proxy_that_is_down_or_refuses_is_reported_and_does_not_block_saving_a_provider() {
    let t = common::start(true).await;
    let dead = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", l.local_addr().unwrap())
    };
    let link = EgressLink::new(&dead, TOKEN.into());
    t.admin.egress.set(link.clone()).ok().unwrap();
    add_provider(&t, "https://api.example.com/v1").await;
    assert_eq!(link.sync(&t.admin).await, Sync::Unreachable);
    assert!(!link.online());
    assert_eq!(link.last_error().as_deref(), Some("The egress proxy does not answer."));

    // A wrong token is a refusal to read, not a push.
    let (_, _fake, wrong) = {
        let (_, fake, _) = rig().await;
        let url = serve(Router::new().route("/api/egress-proxy/v1/status", get(status)).with_state(fake.clone())).await;
        (0, fake, EgressLink::new(&url, "other".into()))
    };
    assert_eq!(wrong.sync(&t.admin).await, Sync::Unreachable);
    assert!(wrong.last_error().unwrap().contains("token"));
}

#[tokio::test]
async fn an_approval_is_an_allow_private_entry_for_its_source_only_and_is_audited_and_removable() {
    let (t, fake, link) = rig().await;
    let a = "/api/admin/v1/egress/approvals";
    let (st, body) =
        t.call(M::PUT, a, json!({ "source": "model-gateway", "host": "Mock-LLM.", "port": 8765, "plain_http": true, "note": "dev" })).await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(body["host"], "mock-llm");
    // A derived entry of the same destination keeps its other flags and becomes private; another source is untouched.
    add_provider(&t, "http://lan-llm:9000/v1").await;
    t.call(M::PUT, a, json!({ "source": "model-gateway", "host": "lan-llm", "port": 9000 })).await;
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    let private = |src: &str| -> Vec<String> {
        push["sources"][src]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["allow_private"] == true)
            .map(|e| format!("{}:{}:{}", e["host"].as_str().unwrap(), e["port"], e["plain_http"]))
            .collect()
    };
    assert_eq!(private("model-gateway"), ["lan-llm:9000:true", "mock-llm:8765:true"]);
    assert!(private("alerter").is_empty());
    let (st, list) = t.call(M::GET, a, json!(null)).await;
    assert_eq!((st, list.as_array().unwrap().len()), (200, 2));

    // Audited, with the destination (not a secret).
    let rows = t.rig.rows("SELECT outcome, detail_json FROM admin_actions WHERE category = 'egress' ORDER BY at, rowid");
    assert!(rows.len() >= 4 && rows[0][0] == "requested" && rows[1][0] == "done");
    assert!(rows[1][1].as_str().unwrap().contains("mock-llm"));

    // Delete removes it, and the proxy is given the change.
    let (st, _) = t.call(M::DELETE, &format!("{a}?source=model-gateway&host=mock-llm&port=8765"), json!(null)).await;
    assert_eq!(st, 204);
    let (st, _) = t.call(M::DELETE, &format!("{a}?source=model-gateway&host=mock-llm&port=8765"), json!(null)).await;
    assert_eq!(st, 404);
    link.sync(&t.admin).await;
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    assert!(!push.to_string().contains("mock-llm"));
}

#[tokio::test]
async fn an_approval_with_a_bad_source_host_or_port_is_refused() {
    let t = common::start(true).await;
    let a = "/api/admin/v1/egress/approvals";
    for bad in [
        json!({ "source": "nobody", "host": "ok.lan" }),
        json!({ "source": "alerter", "host": "ünï.lan" }),
        json!({ "source": "alerter", "host": "a.lan:25" }),
        json!({ "source": "alerter", "host": "*.lan" }),
        json!({ "source": "alerter", "host": "0x7f.1" }),
        json!({ "source": "alerter", "host": "ok.lan", "port": 0 }),
        json!({ "source": "alerter", "host": "ok.lan", "note": "x".repeat(201) }),
    ] {
        let (st, body) = t.call(M::PUT, a, bad.clone()).await;
        assert_eq!(st, 400, "{bad} {body}");
    }
    let (_, list) = t.call(M::GET, a, json!(null)).await;
    assert!(list.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn the_denied_attempts_are_the_last_status_and_a_proxy_that_is_down_is_not_an_empty_list() {
    let (t, fake, link) = rig().await;
    let path = "/api/admin/v1/egress/denied";
    let (st, body) = t.call(M::GET, path, json!(null)).await;
    assert_eq!((st, body["denied"].as_array().unwrap().len()), (200, 0));
    let one = json!({ "source": "alerter", "host": "<img src=x>.example", "port": 443, "reason": "not_listed", "at": 1700000000 });
    *fake.denied.lock().unwrap() = vec![one.clone()];
    link.sync(&t.admin).await;
    let (_, body) = t.call(M::GET, path, json!(null)).await;
    assert_eq!((body["online"].clone(), body["denied"].clone()), (json!(true), json!([one])));

    let down = EgressLink::new("http://127.0.0.1:1", TOKEN.into());
    let t2 = common::start(true).await;
    t2.admin.egress.set(down.clone()).ok().unwrap();
    down.sync(&t2.admin).await;
    let (_, body) = t2.call(M::GET, path, json!(null)).await;
    assert_eq!((body["online"].clone(), body["error"].clone()), (json!(false), json!("The egress proxy does not answer.")));
}

#[tokio::test]
async fn mcp_tools_and_fetch_are_pushed_only_to_a_proxy_that_reports_them_and_none_is_private() {
    let (t, fake, link) = rig().await;
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    assert!(push["sources"].get("mcp-tools").is_none() && push["sources"].get("fetch").is_none());

    *fake.listeners.lock().unwrap() = vec!["mcp-tools", "fetch"];
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    let want: Vec<String> = tetera_admin::constants::SEARXNG_EGRESS_HOSTS.iter().map(|h| h.to_string()).collect();
    let mut got = hosts(&push, "mcp-tools");
    assert!(got.iter().all(|e| e.1 == 443 && !e.2 && !e.3));
    got.sort();
    assert_eq!(got.into_iter().map(|e| e.0).collect::<Vec<_>>(), {
        let mut w = want.clone();
        w.sort();
        w
    });
    let fetch = push["sources"]["fetch"]["entries"].as_array().unwrap();
    assert_eq!(fetch.len(), 2);
    for (port, plain) in [(443, false), (80, true)] {
        let e = fetch.iter().find(|e| e["port"].as_u64().unwrap_or(443) == port).unwrap();
        assert_eq!(
            (e["any_public"].as_bool(), e["plain_http"].as_bool().unwrap_or(false), e["host"].as_str().unwrap_or("")),
            (Some(true), plain, "")
        );
    }
    assert!(!push.to_string().contains("\"allow_private\":true"));
    let sources = push["sources"].as_object().unwrap();
    assert_eq!(sources.len(), 4);

    // A proxy that loses the listeners gets the sources dropped again (no error).
    fake.listeners.lock().unwrap().retain(|s| *s != "mcp-tools");
    assert!(matches!(link.sync(&t.admin).await, Sync::Pushed(_)));
    let push = fake.pushes.lock().unwrap().last().cloned().unwrap();
    assert!(push["sources"].get("mcp-tools").is_none() && push["sources"].get("fetch").is_some());
}

#[tokio::test]
async fn the_status_tags_each_entry_with_where_it_comes_from_and_says_what_the_proxy_runs() {
    let (t, fake, link) = rig().await;
    fake.listeners.lock().unwrap().extend(["mcp-tools", "fetch"]);
    add_provider(&t, "https://api.provider.example/v1").await;
    t.call(M::PUT, "/api/admin/v1/egress/approvals", json!({ "source": "alerter", "host": "lan-box", "port": 8080 })).await;
    link.sync(&t.admin).await;
    link.status_now().await; // the proxy's status after the push
    let (st, b) = t.call(M::GET, "/api/admin/v1/egress/status", json!(null)).await;
    assert_eq!((st, b["configured"].clone(), b["open_tunnels"].clone()), (200, json!(true), json!(0)), "{b}");
    assert!(b["version"].is_u64());
    let origins = |src: &str| -> Vec<(String, String)> {
        b["sources"][src]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["host"].as_str().unwrap().to_string(), e["origin"].as_str().unwrap().to_string()))
            .collect()
    };
    assert_eq!(origins("model-gateway"), [("api.provider.example".to_string(), "provider".to_string())]);
    assert!(origins("alerter").contains(&("lan-box".into(), "approval".into())));
    assert!(origins("alerter").iter().filter(|(h, _)| h != "lan-box").all(|(_, o)| o == "alerts"));
    assert!(origins("mcp-tools").iter().all(|(_, o)| o == "searxng_hosts") && !origins("mcp-tools").is_empty());
    assert!(origins("fetch").iter().all(|(_, o)| o == "fetch_rule"));
    // Read only: asking changes nothing the proxy runs.
    assert_eq!(fake.pushes.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn restarting_the_egress_proxy_is_audited_and_gives_the_new_process_its_allowlists_again() {
    let (t, fake, link) = rig().await;
    link.sync(&t.admin).await;
    let (_, list) = t.call(M::GET, "/api/admin/v1/services", json!(null)).await;
    let card = list["services"].as_array().unwrap().iter().find(|s| s["name"] == "egress-proxy").unwrap().clone();
    assert_eq!(card["state"], "running", "{card}");
    let before = fake.pushes.lock().unwrap().len();
    let (st, body) = t.call(M::POST, "/api/admin/v1/services/egress-proxy/restart", json!(null)).await;
    assert_eq!(st, 200, "{body}");
    assert!(body["status"].as_str().unwrap().contains("with its allowlists"), "{body}");
    assert_eq!((*fake.boot.lock().unwrap(), fake.pushes.lock().unwrap().len()), (1, before + 1));
    let rows = t.rig.rows("SELECT outcome FROM admin_actions WHERE action = 'restart'");
    assert!(rows.len() == 2 && rows[0][0] == "requested" && rows[1][0] == "done", "{rows:?}");
    // An API key may not restart (session only).
    let (_, made) = t.call(M::POST, "/api/admin/v1/keys", json!({ "name": "ci" })).await;
    let r = t
        .http
        .post(format!("{}/api/admin/v1/services/egress-proxy/restart", t.adm))
        .header("x-tetera-admin", "1")
        .bearer_auth(made["key"].as_str().unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn a_restart_of_the_egress_proxy_is_refused_when_the_record_cannot_be_appended() {
    let db = tetera_admin::AdminDb::open_in_memory().unwrap();
    tetera_admin::web::init_password(&db, common::PW).unwrap();
    let admin = tetera_admin::AdminState::new(db);
    let fake = Fake::default();
    let proxy = serve(Router::new().route("/api/egress-proxy/v1/restart", axum::routing::post(restart)).with_state(fake.clone())).await;
    admin.egress.set(EgressLink::new(&proxy, TOKEN.into())).ok().unwrap();
    let auditor =
        serve(Router::new().route("/api/audit/v1/admin-actions", axum::routing::post(|| async { StatusCode::SERVICE_UNAVAILABLE }))).await;
    admin.actions.set(tetera_admin::actions::ActionLog::new(&auditor, "t".into())).ok().unwrap();
    let adm = serve(tetera_admin::router(admin.clone())).await;
    let http = reqwest::Client::new();
    let r = http
        .post(format!("{adm}/api/admin/v1/session"))
        .header("x-tetera-admin", "1")
        .json(&json!({ "password": common::PW }))
        .send()
        .await
        .unwrap();
    let cookie = r.headers()["set-cookie"].to_str().unwrap().split(';').next().unwrap().to_string();
    let r = http
        .post(format!("{adm}/api/admin/v1/services/egress-proxy/restart"))
        .header("x-tetera-admin", "1")
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 503);
    assert_eq!(*fake.boot.lock().unwrap(), 0, "the proxy was not asked");
}
