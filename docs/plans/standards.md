---
status: in-progress
---
# Plan: standards, docs and the foundations for extension

Next: [Order of work](priorities.md) · Tracker: [task-tracker.md](../task-tracker.md)

Status: proposed, 2026-12-01. Runs as [orchestration.md](../orchestration.md) says. The checks come first, each with a shrink-only baseline that records today's violations per file and fails only on new ones; stages 1-4 lower those baselines to zero, and every doc and `AGENTS.md` rule lands in the same commit as the check or code it describes. Nothing here changes behaviour: it records and enforces the standards the other tracks build on.

## Why

Reviewed at `main` `5d4ef56` there are roughly 374 `const` items and 178 literal durations outside the two constants files, no Stylelint, ESLint or `@playwright/test` in any `package.json`, and two UIs whose palettes still differ from the target in [ui-ux.md](../style/ui-ux.md). The later tracks (routing, agents, script library) each add features that repeat the same decisions. This plan fixes the ground under them, in order: checks (stage 1), extension foundations (stage 2), the constants split (stage 3), UI tokens and components (stage 4), the docs that describe all of it (stage 5), and the CI wiring (stage 6).

## Rules that apply to everything

Condensed from the owner's standards; where a doc already says it, this plan links instead of copying.

1. **Every fact lives in one place.**
2. **Only tunables move into constants.** Protocol facts and security parameters stay beside their code with `// fixed: <why>` (anthropic-version, the hash-chain GENESIS, `NONCE_LEN`, audit key KDF params, file modes, default ports 80/443, copy buffer sizes). See [architecture.md](../architecture.md) for the boundaries they protect.
3. **Bounds are build-time only.**
4. **Wiring stays in `compose.yaml`, `.env` and `Dockerfile` `ENV`.**
5. **No plugins that load code into a service.** A plugin is an MCP server behind `mcp-gateway`.
6. **No `Provider` trait.** An OpenAI-compatible provider is a database row; a new wire format is one enum arm. See the model-choice decision in [architecture.md](../architecture.md#decisions).
7. **Roles pick a model; they don't grant access.**
8. **No new admin page per feature.**
9. **The judge checks actions that leave the house.** Read = fixed rules; side effect = signed approval + judge; outward in the user's name = signed approval + judge + the person's confirmation. See [architecture.md](../architecture.md#why-each-boundary-exists).
10. **Show setup gaps; alert only on breakage.**
11. **Untrusted text never causes an action.** It is datamarked and answered in a fixed format.
12. **Code before model:** built-in handler > promoted library script > decider > worker > planner/chat.
13. **The least data to a model.** A typed input struct per role call in `tetera-proto`; schema-checked outputs.
14. **Models write the rule; code runs it.**
15. **UI code uses only tokens and components.** See [ui-ux.md](../style/ui-ux.md).
16. **Don't add a rule nobody checks.**

## Rules for every step

- **One concern per commit**, with the exact subject below. Tests and docs go in the same commit as the code.
- **Accept check:** the step's named check passes; `cargo test` and the client and e2e suites pass; `scripts/check-isolation.sh` passes when the step touches what it covers; every stage-4 check that exists by then passes; the step's baseline is lower or unchanged, never higher.
- **Never get past a check:** no new entry in a suppressions file or baseline, and no disable comment, to make a check pass.
- **Models:** a step runs on `worker` or `fast`. A step with a migration or that touches audit or approval also carries `deep`, the model that reviews it. See [orchestration.md](../orchestration.md) for the mapping.
- **`AGENTS.md` lines** land with their checks: the Constants line in C0.2, and the UI token, component, look and exception lines in U1.4, each named in that step's `Do`.

## S1: standards checks

Branch `ci/standards-checks`. PR title `ci(ci): add the standards checks with shrink-only baselines`.

- [x] **C0.1** `ci(ci): add the constants check with a shrink-only baseline` · worker
  Files: new `scripts/check-constants.sh`, new `scripts/constants-baseline.txt`.
  Do: a POSIX-sh check with inline Python over non-test Rust under `services/` and `crates/`. It fails on a `const` or `static` holding a number, string or array literal outside the two constants files, and on `Duration::from_*` called with a number. A line after `// fixed: <why>` is exempt. The per-file baseline fails when a file goes above its count, and also when below without the baseline being lowered. Note `drift.rs` already has `no_script_or_template_types_in_a_number_the_constants_define`.
  Accept: `scripts/check-constants.sh` fails on a fresh literal and records today's per-file counts.

- [x] **C0.2** `ci(ci): wire the constants check into npm test and AGENTS.md` · fast · after C0.1
  Files: `package.json`, `AGENTS.md` (Commands, Conventions: Constants).
  Do: run `scripts/check-constants.sh` in `test:services:core`. Add it to the Commands list and add the Conventions Constants line: two files, `DEFAULT_*`, `MIN_*`/`MAX_*` and a LIMITS row only when the admin may change it on the Advanced page; a protocol fact or security parameter stays beside its code with `// fixed: <why>`.
  Accept: `npm run test:services:core` reaches the check; the AGENTS.md lines read true.

- [x] **C0.3** `test(admin): the LIMITS invariant test` · worker · after C0.1
  Files: `services/admin/tests/`.
  Do: one admin test on LIMITS: `min <= default <= max` per row and unique group names. Written now to guard C1's rows.
  Accept: the test passes and fails when a C1 row breaks the invariant.

- [x] **U0.1** `chore(deps): pin playwright exactly and add @playwright/test` · worker
  Files: `package.json`, `clients/desktop/package.json`.
  Do: pin `playwright` to an exact version in both files and add `@playwright/test` at the matching version (same project as playwright).
  Accept: both lockfiles resolve the pinned version; `playwright` and `@playwright/test` agree.

- [x] **U0.2** `ci(ci): admin page visual tests and the update wrapper` · worker · after U0.1
  Files: new `tests/visual/`, `scripts/`, `package.json`.
  Do: `tests/visual/` covers every admin page in `PAGE_SLUGS` at 1280 and 390 wide, light and dark, reusing `tests/e2e/page-shots.js` boot code. Mask times, counts, boot id and live chart values; fixed seed data; animation off; a few-pixels tolerance. `npm run visual` and `npm run visual:update` wrap the official Playwright Docker image pinned by digest; baselines are made and checked only inside it.
  Accept: `npm run visual` runs against the pinned image; no differences on a clean checkout.

- [x] **U0.3** `ci(ci): popup visual tests` · worker · after U0.1
  Files: new `tests/visual/`, `clients/desktop/tests/ui.test.js`.
  Do: cover the main popup states at both widths, light and dark, reusing the desktop screenshot hooks.
  Accept: the popup baselines cover every state; the test runs in the pinned image.

- [ ] **U0.4** `ci(ci): commit the first visual baselines` · fast · after U0.2, U0.3
  Files: the baseline PNGs.
  Do: commit the first baselines generated by `npm run visual:update`.
  Accept: `npm run visual` reports no differences; the baselines are tracked.

- [x] **U1.1** `refactor(ui): add the line-width, focus-width and leading tokens` · fast
  Files: `clients/desktop/ui/tokens.css`, `services/admin/src/ui/tokens.css`.
  Do: decide and add `--line-w: 1px`, `--focus-w: 2px`, `--leading` to the shared token file (both copies).
  Accept: the two token copies stay byte-identical; `scripts/check-ui-tokens.sh` passes.

- [x] **U1.2** `ci(ci): add Stylelint with per-UI overrides and suppressions` · worker · after U1.1
  Files: `package.json`, `clients/desktop/package.json`, Stylelint config, new `stylelint-suppressions.json`.
  Do: pin Stylelint exactly. Core rules only: per-property-family allowed lists, `color-no-hex`, `color-named`, colour-function disallowed list, breakpoint value list, with per-UI overrides (desktop may use only base + `--d-*`). Bulk suppressions are the shrink-only baseline; `reportDisableComments` refuses disable comments.
  Accept: `npx stylelint` passes on the suppressions and fails on a new literal.

- [x] **U1.3** `ci(ci): add ESLint with noInlineConfig and suppressions` · worker
  Files: `package.json`, `clients/desktop/package.json`, ESLint config, new `eslint-suppressions.json`.
  Do: pin ESLint exactly. `no-restricted-syntax` only: string literals assigned to `*.style.*`, `+ 'px'` on a number, `style=` in a string. Bulk suppressions as the baseline; `linterOptions.noInlineConfig`.
  Accept: `npx eslint` passes on the suppressions and fails on a new literal.

- [x] **U1.4** `ci(ci): trim check-ui-tokens.sh and add the AGENTS.md UI lines` · worker · after U1.2, U1.3
  Files: `scripts/check-ui-tokens.sh`, `AGENTS.md` (Conventions: UI tokens, Admin components, Desktop components, The look, Exceptions).
  Do: trim `check-ui-tokens.sh` (its font-size/weight part moves to Stylelint) and add the layer rules: a layer file may not define a colour or redefine a base token; only base + two layer files define `--` variables. Add the AGENTS.md UI-tokens, Admin-components, Desktop-components, The-look and Exceptions lines.
  Accept: `scripts/check-ui-tokens.sh` passes and fails on a layer file that defines a colour.

## S2: extension foundations

Branch `refactor/extension-foundations`. PR title `refactor(proto): extension foundations: roles, features and manifests`.

- [x] **E1.1** `refactor(proto): finish ProviderKind where a String remains` · worker
  Files: `crates/tetera-proto/`, `services/admin/src/{admin_api,cost,cpa}.rs`, `services/server/src/snapshot.rs`, `services/model-gateway/src/lib.rs`.
  Do: one `ProviderKind` enum in `tetera-proto`, used everywhere `Kind` is a `String` today (about 87 uses; find what remains and finish it).
  Accept: no `String` kind remains outside the enum; `cargo test` passes.

- [x] **E1.2** `refactor(admin): drop the provider type CHECK with a table rebuild` · worker · deep · after E1.1
  Files: `services/admin/src/db.rs`.
  Do: a new migration drops the `CHECK (type IN ('openai','anthropic'))`, which needs a table rebuild. Append; never edit an earlier migration.
  Accept: the rebuild migration runs; `cargo test` passes; the CHECK is gone.

- [x] **E6.1** `refactor(proto): six roles with serde aliases and a purpose span` · worker
  Files: `crates/tetera-proto/src/gateway.rs`, tests.
  Do: `Role` with six variants — chat, writer, worker, planner, judge, decider. Old names parse via `#[serde(alias)]`. Each call keeps a `purpose` on its span.
  Accept: old config and request JSON parse unchanged; `cargo test` passes.

- [x] **E6.2** `refactor(admin): turn role pins into weighted lists` · worker · deep · after E6.1
  Files: `services/admin/src/{db,gateway_link}.rs`, a migration.
  Do: the same migration turns `role_pins` into weighted lists (`role, provider_id, model, weight`). When two old pins merge and point at different models, discard both and show a gap. Only chat uses Auto.
  Accept: old pins parse; a merged pin that differs shows a setup gap, not a silent skip; `cargo test` passes.

- [x] **E6.3** `refactor(admin): the roles UI and docs for six roles` · worker · after E6.2
  Files: `services/admin/src/ui/` roles templates and JS, the admin roles docs.
  Do: the roles UI edits six roles with weighted lists and shows the merge gap; update the admin docs.
  Accept: the admin browser tests pass; `scripts/check-docs.sh` passes.

- [x] **E3.1** `feat(proto): a Feature enum and per-feature settings booleans` · worker
  Files: `crates/tetera-proto/`, `/settings`.
  Do: one `Feature` enum in `tetera-proto`, one boolean per feature on `/settings`. `quick_search_enabled` and `research_enabled` become its first rows and keep their JSON names.
  Accept: the two toggles keep their JSON names and behaviour; `cargo test` passes.

- [x] **E3.2** `feat(admin): feature rows in the constants file` · worker · after E3.1
  Files: `services/admin/src/constants.rs`.
  Do: one row per feature naming its limits group, tools and handlers, roles, and whether it is private. Features are global; per-user access is a tool permission.
  Accept: `cargo test` passes; the constants baseline is unchanged.

- [x] **E4.1** `feat(proto): the manifest TOML format and parser` · worker
  Files: `crates/tetera-proto/`.
  Do: one TOML format — name, kind, effect, permission, inputs (JSON schema), `[[egress]]`, `[[credential]]` (scope `global|user|project`), tests, hash — and its parser.
  Accept: the parser round-trips a manifest; `cargo test` passes.

- [ ] **E4.2** `feat(proto): search and fetch manifests with egress from manifests` · worker · after E4.1
  Files: the `search` and `fetch` manifests, `services/admin/src/egress_link.rs`, `services/admin/src/constants.rs`.
  Do: `search` and `fetch` are the first manifests; `egress_link.rs` builds egress sources from manifests, removing `CPA_EGRESS_HOSTS` and `SEARXNG_EGRESS_HOSTS` from admin constants. `fetch` keeps `any_public` as the stated exception. Removing a manifest drops its egress and credentials.
  Accept: egress sources come from the manifests; removing a manifest drops its egress; `cargo test` passes.

- [ ] **E4.3** `refactor(model-gateway): take the approval path from the manifest effect` · worker · deep · after E4.1
  Files: `services/model-gateway/src/call.rs`.
  Do: `call.rs` takes the approval path from the manifest's `effect` instead of a hard-coded branch.
  Accept: `cargo test` passes; the approval path matches each manifest's effect.

- [ ] **E2.1** `feat(admin): the setup gaps endpoint with the first arms` · worker · deep · after E3.2, E4.3
  Files: new `services/admin/src/setup.rs`, `services/admin/src/{admin_api,roles}.rs`, `docs/openapi/admin.v1.yaml`.
  Do: `GET /api/admin/v1/setup/gaps` with `Need` arms `FeatureOn`, `Approved`, `Tested`, `ListUsable`, `PrivateOk`, `ContextLimit`, `EgressOk`, `PrivateApproval`, `Credential`, `Permission`, `Restarted`, and functions `provider_needs`, `manifest_needs`, `feature_needs`; each arm added with the feature that first needs it. Fix the unapproved-model gap: a role-list entry pointing at a model no longer approved is skipped silently today (`roles.rs`); make it a shown gap.
  Accept: the endpoint returns the gaps and the unapproved-model gap; `docs/openapi/admin.v1.yaml` matches the route.

- [ ] **E2.2** `refactor(admin): move SETUP_GAPS server-side` · worker · after E2.1
  Files: `services/admin/src/app.js`, `services/admin/src/setup.rs`.
  Do: move the browser `SETUP_GAPS` logic server-side so the gaps come from the endpoint.
  Accept: the admin browser tests pass; the gaps shown match the endpoint.

## S3: constants

Branch `refactor/constants`. PR title `refactor(proto): two constants files and no literals outside them`.

- [ ] **C1.0** `refactor(proto): one constants file with re-exports` · worker
  Files: new `crates/tetera-proto/src/constants.rs`, `services/admin/src/constants.rs`, `services/mcp-gateway/src/constants.rs`, the `mcp.rs`, `quick_search.rs`, `research.rs`, `audit.rs`, `pii.rs` modules.
  Do: `crates/tetera-proto/src/constants.rs` holds every value a service other than the admin reads, and the default and bounds of every value the admin may change, one module per owner (`links`, `service`, `server`, `model_gateway`, `mcp`, `quick_search`, `research`, `auditor`, `alerter`, `egress`, `cpa_supervisor`, `settings`); each tunable has `DEFAULT_*`, plus `MIN_*`/`MAX_*` when the admin may change it. `services/admin/src/constants.rs` grows the admin's own values. `mcp-gateway/src/constants.rs` folds in and is deleted. No call-site changes: old modules re-export (`pub use crate::constants::mcp::*;`). Each `*Limits` struct stays in its module with `validate()`; only numbers move.
  Accept: `cargo test` passes; `scripts/check-constants.sh` baseline unchanged; no caller changes its value.

- [ ] **C1.1** `refactor(proto): audit retention bounds in one place` · worker
  Files: `services/server/src/snapshot.rs`, `services/admin/src/constants.rs`, `crates/tetera-audit/src/lib.rs`, `services/auditor/src/lib.rs`.
  Do: `settings::MIN/MAX_AUDIT_RETENTION_DAYS` (floor 7, cap 3650). The SQLite trigger keeps its 7; a test asserts it matches.
  Accept: the floor and cap read from one constant; the trigger still matches.

- [ ] **C1.2** `refactor(proto): generation timeout bounds in one place` · worker
  Files: `services/server/src/snapshot.rs`, `services/admin/src/constants.rs`.
  Do: `settings::` bounds 30..3600.
  Accept: both checks read the same constant.

- [ ] **C1.3** `refactor(proto): history turns maximum in one place` · worker
  Files: `services/server/src/snapshot.rs`, `services/admin/src/constants.rs`.
  Do: `settings::` max 1000.
  Accept: both checks read the same constant.

- [ ] **C1.4** `refactor(proto): query length in one place` · worker
  Files: `services/server/src/client_api.rs`, `services/mcp-gateway/src/search.rs`, `quick_search`.
  Do: `quick_search::MAX_QUERY_CHARS` (200), used by all three.
  Accept: the three checks read the same constant.

- [ ] **C1.5** `refactor(proto): pairing code TTL in one place` · worker
  Files: `services/server/src/auth.rs`, `services/admin/src/constants.rs`.
  Do: `server::PAIR_CODE_TTL_SECS` (600).
  Accept: both read the same constant.

- [ ] **C1.6** `refactor(proto): passphrase minimum in one place` · worker
  Files: `services/admin/src/constants.rs`, `crates/tetera-service/src/backup.rs`, four admin messages.
  Do: `service::MIN_PASSPHRASE_CHARS` (20); the messages format it in instead of a literal "20".
  Accept: no literal "20" remains in the messages.

- [ ] **C1.7** `refactor(proto): sealed payload cap in one place` · worker
  Files: `services/server/src/generation.rs`, `services/model-gateway/src/lib.rs`.
  Do: `service::MAX_PAYLOAD_BYTES` (256 KiB).
  Accept: both read the same constant.

- [ ] **C1.8** `refactor(admin): display bounds in constants only` · worker
  Files: `services/admin/src/admin_api/settings.rs`, `services/admin/src/constants.rs`.
  Do: move the display bounds to `constants.rs` only.
  Accept: the page renders the same bounds.

- [ ] **C1.9** `refactor(admin): backup keep bounds in constants only` · worker
  Files: `services/admin/src/backup_schedule.rs`, `services/admin/src/constants.rs`.
  Do: move the backup keep bounds to `constants.rs` only.
  Accept: the schedule reads the same bounds.

- [ ] **C1.10** `refactor(admin): sign-in and passphrase lockout in constants only` · worker
  Files: `services/admin/src/auth.rs`, `services/admin/src/audit_key.rs`.
  Do: `MAX_FAILURES` and `LOCKOUT_SECS` live in `constants.rs` only.
  Accept: the lockout reads the same constants.

- [ ] **C1.11** `refactor(proto): trace page cap in one place` · worker
  Files: `services/admin/src/usage.rs`, `crates/tetera-audit/src/lib.rs`.
  Do: `auditor::MAX_TRACE_LIMIT` (200).
  Accept: both read the same constant.

- [ ] **C1.12** `refactor(proto): auditor URL default in one place` · worker
  Files: `services/{server,model-gateway,mcp-gateway,admin,alerter}`.
  Do: `links::AUDITOR_URL`, used by all five.
  Accept: each service reads the same default. (Budget percentages stay separate, each with its own named constant.)

- [ ] **C2.1** `refactor(server): server literals into the constants file` · fast
  Files: `services/server/src/`.
  Do: move scattered literals (numbers, durations) into `constants.rs`; mechanical, no logic. Rule-2 `// fixed:` values stay.
  Accept: `cargo test` passes; the baseline for `services/server` is lower, never higher.

- [ ] **C2.2** `refactor(admin): admin literals into the constants file` · fast
  Files: `services/admin/src/`.
  Do: as C2.1, for the admin.
  Accept: the baseline for `services/admin` is lower, never higher.

- [ ] **C2.3** `refactor(model-gateway): model-gateway literals into the constants file` · fast
  Files: `services/model-gateway/src/`.
  Do: as C2.1, for `model-gateway`.
  Accept: the baseline for `services/model-gateway` is lower, never higher.

- [ ] **C2.4** `refactor(proto): mcp-gateway literals into the constants file` · fast
  Files: `services/mcp-gateway/src/`.
  Do: as C2.1, for `mcp-gateway` (the values land in the shared constants file).
  Accept: the baseline for `services/mcp-gateway` is lower, never higher.

- [ ] **C2.5** `refactor(auditor): auditor literals into the constants file` · fast
  Files: `services/auditor/src/`, `crates/tetera-audit/src/`.
  Do: as C2.1, for the auditor and `tetera-audit`.
  Accept: the baseline for the auditor is lower, never higher.

- [ ] **C2.6** `refactor(alerter): alerter literals into the constants file` · fast
  Files: `services/alerter/src/`.
  Do: as C2.1, for the alerter.
  Accept: the baseline for `services/alerter` is lower, never higher.

- [ ] **C2.7** `refactor(proto): supervisor literals into the constants file` · fast
  Files: `services/cpa-supervisor/src/`.
  Do: as C2.1, for `cpa-supervisor` (the values land in the shared constants file).
  Accept: the baseline for `services/cpa-supervisor` is lower, never higher.

- [ ] **C2.8** `refactor(proto): proxy literals and drop the baseline` · fast
  Files: `services/egress-proxy/src/`, `scripts/constants-baseline.txt`.
  Do: as C2.1, for `egress-proxy` (the values land in the shared constants file). When every count is zero, delete `scripts/constants-baseline.txt`; from then on `check-constants.sh` fails on any new literal.
  Accept: the baseline file is gone; `scripts/check-constants.sh` still fails on a fresh literal.

## S4: UI tokens and components

Branch `refactor/ui-tokens`. PR title `refactor(ui): tokens and components for both UIs`. UI steps run `cargo test -p tetera-admin` and `npm test`; visual baselines must not change.

- [ ] **U2.1** `refactor(ui): admin border and focus widths onto tokens` · fast
  Files: `services/admin/src/ui/style.css`.
  Do: move the 1px/2px border literals onto `--line-w` and `--focus-w`. Mechanical; no visual change.
  Accept: the visual baselines are unchanged.

- [ ] **U2.2** `refactor(ui): admin spacing, breakpoints and radii onto tokens` · fast
  Files: `services/admin/src/ui/style.css`.
  Do: move spacing and breakpoint literals and exact token matches onto tokens. Mechanical; no visual change.
  Accept: the visual baselines are unchanged.

- [ ] **U2.3** `refactor(ui): admin colours and text onto tokens` · fast
  Files: `services/admin/src/ui/style.css`.
  Do: move the remaining literal colours and text sizes onto tokens. Mechanical; no visual change.
  Accept: the visual baselines are unchanged; `npx stylelint` passes without new suppressions.

- [ ] **U4.1** `refactor(ui): admin createElement calls onto ui.el` · worker
  Files: `services/admin/src/ui/{app,audit}.js`, `drift.rs`, the ESLint config.
  Do: replace the 9 `document.createElement` calls in `app.js` and the helper in `audit.js` with `ui.el`. Add `<button`, `<input`, `<select`, `<textarea`, `<table` to `drift.rs` `COVERED`. ESLint: `createElement`, `innerHTML`, `insertAdjacentHTML` only in `components.js`.
  Accept: `drift.rs` passes; ESLint fails on a new `createElement` outside `components.js`.

- [ ] **U4.2** `refactor(ui): notifications template onto macros` · fast
  Files: `services/admin/src/ui/templates/notifications.html`, `drift.rs` exemptions.
  Do: move raw `<button>`/`<input>`/`<select>`/`<textarea>`/`<table>` onto macros, or record each remaining as a `drift.rs` exemption with a reason (a stale exemption fails).
  Accept: the rendered page is unchanged; `drift.rs` passes.

- [ ] **U4.3** `refactor(ui): providers template onto macros` · fast
  Files: `services/admin/src/ui/templates/providers.html`.
  Do: as U4.2, for `providers.html`.
  Accept: the rendered page is unchanged; `drift.rs` passes.

- [ ] **U4.4** `refactor(ui): base template onto macros` · fast
  Files: `services/admin/src/ui/templates/base.html`.
  Do: as U4.2, for `base.html`.
  Accept: the rendered page is unchanged; `drift.rs` passes.

- [ ] **U4.5** `test(ui): the component catalogue test and components.md fix` · worker
  Files: `docs/reference/admin-ui/components.md`, the catalogue test.
  Do: a catalogue test asserting every macro and `window.ui` export has a section in `components.md` and every section names one that exists. Remove `ui.button` (no callers) from `components.md` and add each new macro or builder.
  Accept: the catalogue test passes; `scripts/check-docs.sh` passes.

- [ ] **U3.1** `refactor(ui): split the shared and admin token files` · fast
  Files: `clients/desktop/ui/tokens.css`, new `services/admin/src/ui/tokens-admin.css`, `scripts/check-ui-tokens.sh`.
  Do: `tokens.css` stays the shared base (colours both themes, `--sans`, `--mono`, weights, motion, `--line-w`, `--focus-w`, `--leading`); `tokens-admin.css` gains `--space-1..8`, `--text-*`, `--radius-*` and layout (`--rail-w`, `--panel-w`, `--btn-h*`, `--status-h`, `--chart-h`, `--box-w`), names unchanged. `check-ui-tokens.sh` adds the layer rules.
  Accept: `scripts/check-ui-tokens.sh` passes; `--space-*` names are unchanged.

- [ ] **U3.2** `refactor(ui): desktop tokens and popup CSS` · fast
  Files: new `clients/desktop/ui/tokens-desktop.css`, `clients/desktop/ui/` CSS.
  Do: `--d-` prefixed scale + layout (`--d-space-1..8` = 2,4,6,8,10,12,14,20 px; `--d-radius-s/m/l/card`; `--d-text-*`; heading sizes; `--d-pad`, `--d-card-w`, `--d-hist-w`, `--d-card-max-h`, `--d-input-max-h` = the 180 px `main.js` repeats). Move the popup CSS onto them. Exact steps chosen by looking at image diffs.
  Accept: the popup's visual baselines are unchanged; Stylelint passes with the desktop override.

- [ ] **U3.3** `refactor(ui): desktop components.js and live.html` · worker
  Files: new `clients/desktop/ui/components.js`, new `clients/desktop/ui/live.html`, `clients/desktop/ui/main.js`.
  Do: `window.ui` exposes `el`, `iconButton`, `turn`, `historyRow`, `notice`; the 30 `createElement` calls in `main.js` use `ui.el`, and one-offs stay in `main.js` via `ui.el`. No code shared with admin. `live.html` (not shipped) shows each component in both themes. Add the desktop catalogue test (Node, same as U4.5, against `docs/style/desktop-components.md`).
  Accept: ESLint passes; the desktop catalogue test passes.

- [ ] **U3.4** `docs(docs): ui-ux token split and desktop-components` · fast
  Files: `docs/style/ui-ux.md`, new `docs/style/desktop-components.md`.
  Do: in `ui-ux.md` record the base+layer token split and the desktop scale next to the admin's. Add `desktop-components.md` with one section per desktop component.
  Accept: `scripts/check-docs.sh` passes; the catalogue tests (U4.5 and U3.3) still match.

## S5: extension points and constants docs

Branch `docs/architecture-extension-points`. PR title `docs(docs): extension points, constants and UI rules`.

- [ ] **E5** `docs(docs): the extension points table and its test` · fast
  Files: `docs/architecture.md`, the table test.
  Do: a table of extension points (provider, wire format, native tool or handler, upstream MCP server, library script, feature, container; role deliberately missing) with the code, admin and ADR per row, and a test asserting each row's references exist.
  Accept: `scripts/check-docs.sh` passes; the table test passes.

- [ ] **C5** `docs(docs): the constants and tunables section` · fast
  Files: `docs/architecture.md`.
  Do: a short "Constants and tunables" section: the two files, build-time vs the Advanced page, rules 2-4.
  Accept: `scripts/check-docs.sh` passes.

- [ ] **U5** `docs(docs): ui-ux targets, writing, focus and fixes` · fast
  Files: `docs/style/ui-ux.md`.
  Do: Targets: "WCAG 2.2 AA for both UIs; Apple HIG, Microsoft Fluent and GNOME HIG for the popup's window behaviour." Writing: voice (plain, direct, second person), sentence case, buttons named by verb, dates/numbers in the reader's locale. Focus: stays in the open dialog, returns to the opener. Fixes: the line 38 empty state becomes "popup:"; the stale gap note is rewritten.
  Accept: `scripts/check-docs.sh` passes.

- [ ] **P5** `docs(docs): plan-admin-redesign token wording` · fast
  Files: `docs/plans/_archive/admin-redesign.md`.
  Do: align its token wording with the base+layer split in `ui-ux.md`.
  Accept: `scripts/check-docs.sh` passes.

## S6: standards workflows

Branch `ci/standards-workflows`. PR title `ci(ci): standards workflows and the required checks`. The owner's: agents don't edit `.github/`.

- [ ] **CI** `ci(ci): the standards workflows and required checks` · owner
  Files: `.github/workflows/`.
  Do: make lint a required check; add the visual job with a path filter (runs only when `ui/`, `tokens.css`, templates or `tests/visual/` change); add `third-party-notices --check` to the CI lint job.
  Accept: the three checks run in CI as described.

## Later

Not broken down yet; IDs only.

- **4.5** axe on the popup.
- **4.6** reflow at 320px and zoom 200%, 24px targets, dialog focus.
- **4.7** perf budgets.
- **4.8** Vale (with `docs/style/naming.md`'s glossary as the substitution source; its "there is no script" line goes).
- **4.9** docs-sync gaps: wire-contract codes test, tracker check, guide placeholders, PR checkbox removal, E5 table test (the CI wiring part is S6). `CONTRIBUTING.md`'s release-checklist usability check and the PR-template docs checkbox replacement land here.
- **Stage 5** (not in scope now): the Advanced page (`C3`/`C4`), notifications, scheduler, uploads, calendars, mail, upstream MCP, coding agent, routing, Audit → Decisions, usability checks, and `docs/reference/settings/advanced.md`.

## Open owner decisions

- **Budget percentages.** `model-gateway/task.rs` 75/90, `admin/budget_watch.rs` 80/100, `tetera-proto/alerter.rs` 90/100 and 75/80/90/100: do not merge; each gets its own named constant. The final split is open.
- **Task tracker.** Whether `docs/task-tracker.md` stays, and where this plan sits in [plan-priorities.md](priorities.md)'s order.
- **CODEOWNERS.**
