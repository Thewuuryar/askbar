# Task tracker

As of 2026-11-25, on `main` at `82cf7881`. One line for every numbered step in the plans listed in [plan-priorities.md](plans/priorities.md). The plans hold the step text; this file holds only the state.

A step is `[x]` only when its box is ticked on `main`. A step whose branch or pull request is open is In progress and stays `[ ]`. Tick the step's line here in the same commit that ticks its box in the plan. The admin redesign plan has no per-step boxes (finished, merged in #117), so it is not listed. The `W` stages are those of track 1 in [plan-priorities.md](plans/priorities.md#stages).

| Plan | Completed | In progress | Not started | Total |
| --- | --- | --- | --- | --- |
| [Refactor](plans/_archive/refactor.md) | 37 | 0 | 0 | 37 |
| [Standards](plans/standards.md) | 1 | 16 | 44 | 61 |
| [Order of work and web search](plans/priorities.md) | 11 | 0 | 0 | 11 |
| [Audit viewer](plans/audit-viewer.md) | 4 | 0 | 5 | 9 |
| [Tiered routing Phase 0: records and docs](plans/tiered-routing/phase-0-docs.md) | 3 | 0 | 14 | 17 |
| [Tiered routing Phase 1: records](plans/tiered-routing/phase-1-records.md) | 0 | 0 | 29 | 29 |
| [Tiered routing Phase 2: shadow](plans/tiered-routing/phase-2-shadow.md) | 0 | 0 | 20 | 20 |
| [Tiered routing Phase 3: Auto](plans/tiered-routing/phase-3-auto.md) | 0 | 0 | 28 | 28 |
| [Tiered routing Phase 4: egress proxy](plans/tiered-routing/phase-4-egress-proxy.md) | 23 | 0 | 0 | 23 |
| [Tiered routing Phase 5A: MCP gateway](plans/tiered-routing/phase-5a-mcp-gateway.md) | 41 | 0 | 1 | 42 |
| [Tiered routing Phase 5B: research and judge](plans/tiered-routing/phase-5b-research-judge.md) | 14 | 0 | 4 | 18 |
| [Tiered routing Phase 6: agents](plans/tiered-routing/phase-6-agents.md) | 0 | 0 | 31 | 31 |
| [Tiered routing Phase 8: admin UI](plans/tiered-routing/phase-8-admin-ui.md) | 7 | 0 | 10 | 17 |
| [Tiered routing Phase 9: executor](plans/tiered-routing/phase-9-executor.md) | 0 | 0 | 6 | 6 |
| [Tiered routing Phase 10: script library](plans/tiered-routing/phase-10-script-library.md) | 0 | 0 | 10 | 10 |
| [PII detection and redaction](plans/pii-redaction.md) | 11 | 0 | 0 | 11 |
| [Context checks and canaries](plans/canaries.md) | 9 | 0 | 0 | 9 |
| **Total** | **160** | **15** | **204** | **379** |

## Completed (160)

### Refactor (track 0)

- [x] **[R1.1](plans/_archive/refactor.md)** remove the unused span recorder from tetera-audit
- [x] **[R1.2](plans/_archive/refactor.md)** pin the audit chain hash
- [x] **[R1.3](plans/_archive/refactor.md)** drop the cost hook from audit stats
- [x] **[R1.4](plans/_archive/refactor.md)** group audit stats in SQL
- [x] **[R1.5](plans/_archive/refactor.md)** move tetera-audit unit tests to their own file
- [x] **[R1.6](plans/_archive/refactor.md)** one sqlite open and migrate helper
- [x] **[R1.7](plans/_archive/refactor.md)** one function interrupts a generation
- [x] **[R1.8](plans/_archive/refactor.md)** map a generation outcome in one place
- [x] **[R1.9](plans/_archive/refactor.md)** remove unused cancel and catalog code
- [x] **[R1.10](plans/_archive/refactor.md)** remove stream_chat
- [x] **[R1.11](plans/_archive/refactor.md)** remove unused split_model_id
- [x] **[R2.1](plans/_archive/refactor.md)** define docker helpers once in check-isolation
- [x] **[R2.2](plans/_archive/refactor.md)** one http helper in check-isolation
- [x] **[R2.3](plans/_archive/refactor.md)** admin setup and cleanup helpers in check-isolation
- [x] **[R2.4](plans/_archive/refactor.md)** check each service from one profile table
- [x] **[R2.5](plans/_archive/refactor.md)** check declared networks and mounts from compose config
- [x] **[R3.1](plans/_archive/refactor.md)** move service boot helpers into tetera-service
- [x] **[R3.2](plans/_archive/refactor.md)** share link routing with the alerter
- [x] **[R3.3](plans/_archive/refactor.md)** one table of link names
- [x] **[R3.4](plans/_archive/refactor.md)** share the append step of the append handlers
- [x] **[R3.5](plans/_archive/refactor.md)** remove a re-export, a single-use trait and an unused parameter
- [x] **[R3.6](plans/_archive/refactor.md)** one runtime base stage in the Dockerfile
- [x] **[R4.1](plans/_archive/refactor.md)** one token reader and env default for the links
- [x] **[R4.2](plans/_archive/refactor.md)** one link client for the alerter and gateway links
- [x] **[R4.3](plans/_archive/refactor.md)** split admin_api.rs into modules
- [x] **[R4.4](plans/_archive/refactor.md)** share fake link servers
- [x] **[R4.5](plans/_archive/refactor.md)** settings section and number field macros
- [x] **[R4.6](plans/_archive/refactor.md)** share audit page helpers and inline errors
- [x] **[R4.7](plans/_archive/refactor.md)** remove the unused button helper and ETag cache
- [x] **[R5.1](plans/_archive/refactor.md)** one mock model launcher and serve helper
- [x] **[R5.2](plans/_archive/refactor.md)** share test setup
- [x] **[R5.3](plans/_archive/refactor.md)** one invoke wrapper and one refresh in the popup
- [x] **[R5.4](plans/_archive/refactor.md)** one turn starter and shared action buttons
- [x] **[R5.5](plans/_archive/refactor.md)** match 404 by status and share the cancel slot
- [x] **[R5.6](plans/_archive/refactor.md)** one HTTP stub helper for the Python fixtures
- [x] **[RL.1](plans/_archive/refactor.md)** share normalize and last_turns
- [x] **[RL.2](plans/_archive/refactor.md)** decode stream events in one place

### Order of work and web search (track 1)

- [x] **[O0.1](plans/priorities.md)** amend 0019: order of work after 1.0 · W0
- [x] **[O0.2](plans/priorities.md)** point the tiered routing plan at the new order · W0
- [x] **[O0.3](plans/priorities.md)** reorder the post-v1 plan · W0
- [x] **[W4.1](plans/priorities.md)** add model roles and role pins · W4
- [x] **[W4.2](plans/priorities.md)** pin a model for each role · W4
- [x] **[W5.1](plans/priorities.md)** add quick search types, limits and constants · W5
- [x] **[W5.2](plans/priorities.md)** approve quick search calls by fixed rules · W5
- [x] **[W5.3](plans/priorities.md)** answer a message with quick search · W5
- [x] **[W5.4](plans/priorities.md)** search toggle and sources · W5
- [x] **[W5.5](plans/priorities.md)** quick search with the mock model and a fixture search engine · W5
- [x] **[W5.6](plans/priorities.md)** quick search in the user and admin guides · W5

### Audit viewer (tracks 1 and 5)

- [x] **[AV0.2](plans/audit-viewer.md)** amend 0010, 0051 and 0052: step spans and payload roles · W0
- [x] **[AV2.1](plans/audit-viewer.md)** add the step span kind · W1
- [x] **[AV2.2](plans/audit-viewer.md)** seal the new message as the prompt payload · W1
- [x] **[AV2.3](plans/audit-viewer.md)** seal provider_request on the attempt · W1

### Tiered routing Phase 0: records and docs (track 4)

- [x] **[P0.1](plans/tiered-routing/phase-0-docs.md)** add the tiered routing design
- [x] **[P0.2](plans/tiered-routing/phase-0-docs.md)** replace the tiered routing plan
- [x] **[P0.12](plans/tiered-routing/phase-0-docs.md)** amend 0009: task state in the space file

### Tiered routing Phase 4: egress proxy (track 1)

- [x] **[P4.1](plans/tiered-routing/phase-4-egress-proxy.md)** confirm ADR coverage for the egress proxy · W2
- [x] **[P4.1a](plans/tiered-routing/phase-4-egress-proxy.md)** add the host and address policy · W2
- [x] **[P4.1b](plans/tiered-routing/phase-4-egress-proxy.md)** serve the proxy listeners and /api/egress-proxy/v1 · W2
- [x] **[P4.1c](plans/tiered-routing/phase-4-egress-proxy.md)** add the admin-egress-proxy link · W2
- [x] **[P4.2](plans/tiered-routing/phase-4-egress-proxy.md)** add the egress proxy service · W2
- [x] **[P4.2a](plans/tiered-routing/phase-4-egress-proxy.md)** check the egress proxy's isolation · W2
- [x] **[P4.4](plans/tiered-routing/phase-4-egress-proxy.md)** push per-source allowlists to the proxy · W2
- [x] **[P4.4a](plans/tiered-routing/phase-4-egress-proxy.md)** approve private egress destinations per source · W2
- [x] **[P4.4b](plans/tiered-routing/phase-4-egress-proxy.md)** show blocked outbound requests · W2
- [x] **[P4.3a](plans/tiered-routing/phase-4-egress-proxy.md)** send model-gateway traffic through the proxy · W2
- [x] **[P4.3b](plans/tiered-routing/phase-4-egress-proxy.md)** send cpa traffic through the proxy · W2
- [x] **[P4.3c](plans/tiered-routing/phase-4-egress-proxy.md)** send alerter traffic through the proxy · W2
- [x] **[P4.3](plans/tiered-routing/phase-4-egress-proxy.md)** send gateway, cpa, alerter and searxng traffic through the proxy · W2
- [x] **[P4.5](plans/tiered-routing/phase-4-egress-proxy.md)** prove default deny and private-address blocking · W2
- [x] **[P4.6](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0006: egress through the proxy · W2
- [x] **[P4.7](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0032: proxy container limits · W2
- [x] **[P4.7a](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0022: the egress proxy API prefix · W2
- [x] **[P4.7b](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0049: the admin-egress-proxy link · W2
- [x] **[P4.7c](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0054: the gateway reaches providers through the proxy · W2
- [x] **[P4.7d](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0055: the alerter delivers through the proxy · W2
- [x] **[P4.7e](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0042: cpa reaches providers through the proxy · W2
- [x] **[P4.7f](plans/tiered-routing/phase-4-egress-proxy.md)** amend 0040: the admin pushes the egress allowlists · W2
- [x] **[P4.8](plans/tiered-routing/phase-4-egress-proxy.md)** update the architecture network table and diagram · W2

### Tiered routing Phase 5A: MCP gateway (track 1)

- [x] **[P5A.1](plans/tiered-routing/phase-5a-mcp-gateway.md)** evaluate agentgateway as the MCP gateway · W3
- [x] **[P5A.2](plans/tiered-routing/phase-5a-mcp-gateway.md)** propose the MCP gateway and its front · W3
- [x] **[P5A.3](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the agentgateway image pinned by digest · W3
- [x] **[P5A.7](plans/tiered-routing/phase-5a-mcp-gateway.md)** generate agentgateway config from pushed config · W3
- [x] **[P5.2](plans/tiered-routing/phase-5a-mcp-gateway.md)** add task, approval and decide types · W3
- [x] **[P5.5](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the approval feature: keys, sign and verify · W3
- [x] **[P5A.31](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0036: the approval feature · W3
- [x] **[P5.3](plans/tiered-routing/phase-5a-mcp-gateway.md)** create and push the approval signing key · W3
- [x] **[P5.4](plans/tiered-routing/phase-5a-mcp-gateway.md)** sign approvals · W3
- [x] **[P5A.4](plans/tiered-routing/phase-5a-mcp-gateway.md)** scan the searxng image for vulnerabilities · W3
- [x] **[P5A.5](plans/tiered-routing/phase-5a-mcp-gateway.md)** add MCP gateway values to constants.rs · W3
- [x] **[P5A.6](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the front service with status and config push · W3
- [x] **[P5A.6a](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the server and admin links of the MCP gateway · W3
- [x] **[P5A.8](plans/tiered-routing/phase-5a-mcp-gateway.md)** verify the signed approval before any tool call · W3
- [x] **[P5A.9a](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the mcp-gateway audit link · W3
- [x] **[P5A.9](plans/tiered-routing/phase-5a-mcp-gateway.md)** write the audit span before each call · W3
- [x] **[P5A.10](plans/tiered-routing/phase-5a-mcp-gateway.md)** check per-user tool permissions · W3
- [x] **[P5A.11](plans/tiered-routing/phase-5a-mcp-gateway.md)** list tools and run approved calls through the registry · W3
- [x] **[P5A.11b](plans/tiered-routing/phase-5a-mcp-gateway.md)** serve the server and admin links on their own listeners · W3
- [x] **[P5A.12](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the mcp-gateway service and the fetch egress source · W3
- [x] **[P5A.13](plans/tiered-routing/phase-5a-mcp-gateway.md)** add searxng · W3
- [x] **[P5A.14](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the native search tool · W3
- [x] **[P5A.15](plans/tiered-routing/phase-5a-mcp-gateway.md)** add the native fetch tool and the ADR 0019 fetch rules · W3
- [x] **[P5A.17](plans/tiered-routing/phase-5a-mcp-gateway.md)** set per-user MCP tool permissions · W3
- [x] **[P5A.18](plans/tiered-routing/phase-5a-mcp-gateway.md)** push MCP config to the front · W3
- [x] **[P5A.19](plans/tiered-routing/phase-5a-mcp-gateway.md)** push the searxng and fetch egress entries · W3
- [x] **[P5A.20](plans/tiered-routing/phase-5a-mcp-gateway.md)** refuse unsigned, replayed, swapped and expired approvals · W3
- [x] **[P5A.21](plans/tiered-routing/phase-5a-mcp-gateway.md)** refuse the call when the audit write fails or the permission is off · W3
- [x] **[P5A.22](plans/tiered-routing/phase-5a-mcp-gateway.md)** the fetch SSRF matrix at the front · W3
- [x] **[P5A.23](plans/tiered-routing/phase-5a-mcp-gateway.md)** search and fetch end to end · W3
- [x] **[P5A.24](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0019: the MCP gateway is an own front with native tools · W3
- [x] **[P5A.25](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0028: MCP gateway config and the approval public key · W3
- [x] **[P5A.26](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0032: MCP gateway and searxng container limits · W3
- [x] **[P5A.27](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0017: the one third-party image is searxng · W3
- [x] **[P5A.28](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0026: scan third-party images · W3
- [x] **[P5A.29](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0016: tool servers as an attack surface · W3
- [x] **[P5A.30](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0056: an any_public entry for fetch · W3
- [x] **[P5A.32](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0022: the MCP gateway API prefix · W3
- [x] **[P5A.33](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0049: the MCP gateway links · W3
- [x] **[P5A.34](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0010: the mcp-gateway audit link · W3
- [x] **[P5A.35](plans/tiered-routing/phase-5a-mcp-gateway.md)** amend 0051: the mcp-gateway may start tool spans · W3

### Tiered routing Phase 5B: research and judge (tracks 1 and 4)

- [x] **[P5B.1](plans/tiered-routing/phase-5b-research-judge.md)** add the research flag, the research roles and the task limits · W7
- [x] **[P5.9](plans/tiered-routing/phase-5b-research-judge.md)** add task tables and mark running tasks interrupted on start · W7
- [x] **[P5.10](plans/tiered-routing/phase-5b-research-judge.md)** enforce the tool-call limit and the task token cap · W7
- [x] **[P5.6](plans/tiered-routing/phase-5b-research-judge.md)** add POST /decide for the judge role · W7
- [x] **[P5B.2](plans/tiered-routing/phase-5b-research-judge.md)** approve research calls by fixed rules · W7
- [x] **[P5B.3](plans/tiered-routing/phase-5b-research-judge.md)** pin the research roles and edit the research limits · W7
- [x] **[P5B.4](plans/tiered-routing/phase-5b-research-judge.md)** alert when a task passes 75% and 90% of its token cap · W7
- [x] **[P5B.5](plans/tiered-routing/phase-5b-research-judge.md)** split a question and gather summaries with researchers · W7
- [x] **[P5.13](plans/tiered-routing/phase-5b-research-judge.md)** run research reports · W7
- [x] **[P5B.6](plans/tiered-routing/phase-5b-research-judge.md)** research toggle, progress and sources · W7
- [x] **[P5B.7](plans/tiered-routing/phase-5b-research-judge.md)** research report with the mock model and fixture pages · W7
- [x] **[P5B.8](plans/tiered-routing/phase-5b-research-judge.md)** research reports in the user and admin guides · W7
- [x] **[P5.17](plans/tiered-routing/phase-5b-research-judge.md)** amend 0004 and 0049, 0023 · W7
- [x] **[P5.18](plans/tiered-routing/phase-5b-research-judge.md)** amend 0054, 0039, 0040 for research and the judge · W7

### Tiered routing Phase 8: admin UI (tracks 1 and 4)

- [x] **[P8.6a](plans/tiered-routing/phase-8-admin-ui.md)** add the MCP page · W6
- [x] **[P8.6c](plans/tiered-routing/phase-8-admin-ui.md)** add the egress page · W6
- [x] **[P8.6d](plans/tiered-routing/phase-8-admin-ui.md)** make the quick search and MCP limits editable · W6
- [x] **[P8.6e](plans/tiered-routing/phase-8-admin-ui.md)** turn quick search on and off · W6
- [x] **[P8.6f](plans/tiered-routing/phase-8-admin-ui.md)** add the search page · W6
- [x] **[P8.8a](plans/tiered-routing/phase-8-admin-ui.md)** cover the MCP, egress and search pages at 1280 and 390 · W6
- [x] **[P8.9a](plans/tiered-routing/phase-8-admin-ui.md)** the MCP, egress and search pages in the admin guide · W6

### PII detection and redaction (track 2)

- [x] **[PII-P0.1](plans/pii-redaction.md)** amend 0054 and 0014: PII detection and placeholders
- [x] **[PII-P0.2](plans/pii-redaction.md)** amend 0011 and 0051: provider request payload and PII attributes
- [x] **[PII-P1.1](plans/pii-redaction.md)** add PII settings
- [x] **[PII-P1.2](plans/pii-redaction.md)** detect PII and record counts
- [x] **[PII-P2.1](plans/pii-redaction.md)** replace PII with placeholders
- [x] **[PII-P2.2](plans/pii-redaction.md)** add the reply filter and restore placeholders
- [x] **[PII-P2.3](plans/pii-redaction.md)** refuse a turn with blocked PII
- [x] **[PII-P2.4](plans/pii-redaction.md)** record the redact step
- [x] **[PII-P3.1](plans/pii-redaction.md)** store and push PII settings
- [x] **[PII-P2.6](plans/pii-redaction.md)** check search queries and fetch URLs for PII
- [x] **[PII-P3.2](plans/pii-redaction.md)** Privacy page

### Context checks and canaries (track 3)

- [x] **[C0.1](plans/canaries.md)** amend 0054 and 0014: context checks and canaries
- [x] **[C0.2](plans/canaries.md)** amend 0051 and 0055: canary attributes and ContextTruncated
- [x] **[C1.1](plans/canaries.md)** record the provider's finish reason
- [x] **[C1.2](plans/canaries.md)** compare reported input tokens with the estimate
- [x] **[C2.1](plans/canaries.md)** add a context limit to providers
- [x] **[C2.2](plans/canaries.md)** trim history to the provider's context limit
- [x] **[C3.1](plans/canaries.md)** plant and check the context canary
- [x] **[C3.2](plans/canaries.md)** alert on truncated context
- [x] **[C3.3](plans/canaries.md)** context canary checkbox

## In progress (16)

The S1 standards-checks steps are on branch `ci/standards-checks`.

### Standards

- [ ] **[C0.1](plans/standards.md)** add the constants check with a shrink-only baseline
- [ ] **[C0.2](plans/standards.md)** wire the constants check into npm test and AGENTS.md
- [ ] **[C0.3](plans/standards.md)** the LIMITS invariant test
- [ ] **[U0.1](plans/standards.md)** pin playwright exactly and add @playwright/test
- [ ] **[U0.2](plans/standards.md)** admin page visual tests and the update wrapper
- [ ] **[U0.3](plans/standards.md)** popup visual tests
- [ ] **[U1.1](plans/standards.md)** add the line-width, focus-width and leading tokens
- [ ] **[U1.2](plans/standards.md)** add Stylelint with per-UI overrides and suppressions
- [ ] **[U1.3](plans/standards.md)** add ESLint with noInlineConfig and suppressions
- [ ] **[U1.4](plans/standards.md)** trim check-ui-tokens.sh and add the AGENTS.md UI lines
- [ ] **[E1.1](plans/standards.md)** finish ProviderKind where a String remains
- [ ] **[E1.2](plans/standards.md)** drop the provider type CHECK with a table rebuild
- [ ] **[E6.1](plans/standards.md)** six roles with serde aliases and a purpose span
- [ ] **[E6.2](plans/standards.md)** turn role pins into weighted lists
- [x] **[E6.3](plans/standards.md)** the roles UI and docs for six roles
- [ ] **[E3.1](plans/standards.md)** a Feature enum and per-feature settings booleans
- [ ] **[E3.2](plans/standards.md)** feature rows in the constants file
- [ ] **[E4.1](plans/standards.md)** the manifest TOML format and parser

## Not started (202)

### Standards
- [ ] **[U0.4](plans/standards.md)** commit the first visual baselines
- [ ] **[E4.2](plans/standards.md)** search and fetch manifests with egress from manifests
- [ ] **[E4.3](plans/standards.md)** take the approval path from the manifest effect
- [ ] **[E2.1](plans/standards.md)** the setup gaps endpoint with the first arms
- [ ] **[E2.2](plans/standards.md)** move SETUP_GAPS server-side
- [ ] **[C1.0](plans/standards.md)** one constants file with re-exports
- [ ] **[C1.1](plans/standards.md)** audit retention bounds in one place
- [ ] **[C1.2](plans/standards.md)** generation timeout bounds in one place
- [ ] **[C1.3](plans/standards.md)** history turns maximum in one place
- [ ] **[C1.4](plans/standards.md)** query length in one place
- [ ] **[C1.5](plans/standards.md)** pairing code TTL in one place
- [ ] **[C1.6](plans/standards.md)** passphrase minimum in one place
- [ ] **[C1.7](plans/standards.md)** sealed payload cap in one place
- [ ] **[C1.8](plans/standards.md)** display bounds in constants only
- [ ] **[C1.9](plans/standards.md)** backup keep bounds in constants only
- [ ] **[C1.10](plans/standards.md)** sign-in and passphrase lockout in constants only
- [ ] **[C1.11](plans/standards.md)** trace page cap in one place
- [ ] **[C1.12](plans/standards.md)** auditor URL default in one place
- [ ] **[C2.1](plans/standards.md)** server literals into the constants file
- [ ] **[C2.2](plans/standards.md)** admin literals into the constants file
- [ ] **[C2.3](plans/standards.md)** model-gateway literals into the constants file
- [ ] **[C2.4](plans/standards.md)** mcp-gateway literals into the constants file
- [ ] **[C2.5](plans/standards.md)** auditor literals into the constants file
- [ ] **[C2.6](plans/standards.md)** alerter literals into the constants file
- [ ] **[C2.7](plans/standards.md)** supervisor literals into the constants file
- [ ] **[C2.8](plans/standards.md)** proxy literals and drop the baseline
- [ ] **[U2.1](plans/standards.md)** admin border and focus widths onto tokens
- [ ] **[U2.2](plans/standards.md)** admin spacing, breakpoints and radii onto tokens
- [ ] **[U2.3](plans/standards.md)** admin colours and text onto tokens
- [ ] **[U4.1](plans/standards.md)** admin createElement calls onto ui.el
- [ ] **[U4.2](plans/standards.md)** notifications template onto macros
- [ ] **[U4.3](plans/standards.md)** providers template onto macros
- [ ] **[U4.4](plans/standards.md)** base template onto macros
- [ ] **[U4.5](plans/standards.md)** the component catalogue test and components.md fix
- [ ] **[U3.1](plans/standards.md)** split the shared and admin token files
- [ ] **[U3.2](plans/standards.md)** desktop tokens and popup CSS
- [ ] **[U3.3](plans/standards.md)** desktop components.js and live.html
- [ ] **[U3.4](plans/standards.md)** ui-ux token split and desktop-components
- [ ] **[E5](plans/standards.md)** the extension points table and its test
- [ ] **[C5](plans/standards.md)** the constants and tunables section
- [ ] **[U5](plans/standards.md)** ui-ux targets, writing, focus and fixes
- [ ] **[P5](plans/standards.md)** plan-admin-redesign token wording
- [ ] **[CI](plans/standards.md)** the standards workflows and required checks

### Audit viewer (tracks 1 and 5)

- [ ] **[AV0.1](plans/audit-viewer.md)** amend 0011: open a conversation as one action
- [ ] **[AV1.1](plans/audit-viewer.md)** filter traces by conversation
- [ ] **[AV1.2](plans/audit-viewer.md)** conversation list and open conversation
- [ ] **[AV1.3](plans/audit-viewer.md)** conversation view
- [ ] **[AV2.4](plans/audit-viewer.md)** show steps and side-by-side payloads

### Tiered routing Phase 0: records and docs (track 4)

- [ ] **[P0.3](plans/tiered-routing/phase-0-docs.md)** propose the tiered routing ADR
- [ ] **[P0.4](plans/tiered-routing/phase-0-docs.md)** amend 0014: tiers, deciders, dollar budgets, fallback
- [ ] **[P0.5](plans/tiered-routing/phase-0-docs.md)** amend 0002: routing after 1.0 and latency budgets
- [ ] **[P0.6](plans/tiered-routing/phase-0-docs.md)** amend 0010: decision records and task spans
- [ ] **[P0.7](plans/tiered-routing/phase-0-docs.md)** amend 0011: shared questions and hosted decider
- [ ] **[P0.8](plans/tiered-routing/phase-0-docs.md)** amend 0012: notices for sharing and the decider
- [ ] **[P0.9](plans/tiered-routing/phase-0-docs.md)** amend 0016: routing and library risks
- [ ] **[P0.10](plans/tiered-routing/phase-0-docs.md)** amend 0019: order, judge role, writer and pins
- [ ] **[P0.11](plans/tiered-routing/phase-0-docs.md)** amend 0020: approvals, library scripts and the executor deferred
- [ ] **[P0.13](plans/tiered-routing/phase-0-docs.md)** amend 0022: the judge is a role, not a caller
- [ ] **[P0.14](plans/tiered-routing/phase-0-docs.md)** add tiered routing terms to the architecture
- [ ] **[P0.15](plans/tiered-routing/phase-0-docs.md)** describe Auto, tiers and /decide in the architecture
- [ ] **[P0.16](plans/tiered-routing/phase-0-docs.md)** replaced by O0.3 (reorder the post-v1 plan)
- [ ] **[P0.17](plans/tiered-routing/phase-0-docs.md)** update the claude.ai project doc (owner)

### Tiered routing Phase 1: records (track 4)

- [ ] **[P1.1](plans/tiered-routing/phase-1-records.md)** add routing config and chat request fields
- [ ] **[P1.1a](plans/tiered-routing/phase-1-records.md)** add shared bounds and defaults for routing values
- [ ] **[P1.1e](plans/tiered-routing/phase-1-records.md)** share the generation timeout maximum
- [ ] **[P1.1b](plans/tiered-routing/phase-1-records.md)** add routing values to constants.rs
- [ ] **[P1.1c](plans/tiered-routing/phase-1-records.md)** push constants in each service's config
- [ ] **[P1.1d](plans/tiered-routing/phase-1-records.md)** amend 0028: constants in pushed config
- [ ] **[P1.2](plans/tiered-routing/phase-1-records.md)** accept and validate routing config
- [ ] **[P1.3](plans/tiered-routing/phase-1-records.md)** add weights and in-tier choice
- [ ] **[P1.4](plans/tiered-routing/phase-1-records.md)** record a routing decision on each chat span
- [ ] **[P1.5](plans/tiered-routing/phase-1-records.md)** look up spans by decision id
- [ ] **[P1.6](plans/tiered-routing/phase-1-records.md)** add a routing decision lookup
- [ ] **[P1.7](plans/tiered-routing/phase-1-records.md)** relay the decision id to clients
- [ ] **[P1.8](plans/tiered-routing/phase-1-records.md)** move prices to each model
- [ ] **[P1.9](plans/tiered-routing/phase-1-records.md)** add tiers, effort levels and weight overrides to models
- [ ] **[P1.10](plans/tiered-routing/phase-1-records.md)** push routing config to the gateway
- [ ] **[P1.11](plans/tiered-routing/phase-1-records.md)** records-only end to end
- [ ] **[P1.12](plans/tiered-routing/phase-1-records.md)** return token counts per model
- [ ] **[P1.13](plans/tiered-routing/phase-1-records.md)** compute spend in dollars
- [ ] **[P1.14](plans/tiered-routing/phase-1-records.md)** set budgets in dollars and switch the unit
- [ ] **[P1.15](plans/tiered-routing/phase-1-records.md)** alert at 75 and 90 percent of a budget
- [ ] **[P1.16](plans/tiered-routing/phase-1-records.md)** read subscription usage through cpa
- [ ] **[P1.17](plans/tiered-routing/phase-1-records.md)** poll subscription limits and estimate tokens left
- [ ] **[P1.18](plans/tiered-routing/phase-1-records.md)** alert at 75 and 90 percent of a subscription window
- [ ] **[P1.19](plans/tiered-routing/phase-1-records.md)** add a subscription limits route
- [ ] **[P1.20](plans/tiered-routing/phase-1-records.md)** amend 0054: routes, prices and decision records
- [ ] **[P1.21](plans/tiered-routing/phase-1-records.md)** amend 0051: decision fields and lookup
- [ ] **[P1.22](plans/tiered-routing/phase-1-records.md)** amend 0042: usage reads through api-call
- [ ] **[P1.23](plans/tiered-routing/phase-1-records.md)** amend 0039: relay the decision id
- [ ] **[P1.24](plans/tiered-routing/phase-1-records.md)** amend 0040: model prices, tiers, dollar budgets, subscription reads, constants.rs

### Tiered routing Phase 2: shadow (track 4)

- [ ] **[P2.1](plans/tiered-routing/phase-2-shadow.md)** add decider config
- [ ] **[P2.2](plans/tiered-routing/phase-2-shadow.md)** map scores to tiers
- [ ] **[P2.3](plans/tiered-routing/phase-2-shadow.md)** add a System One decision client
- [ ] **[P2.3b](plans/tiered-routing/phase-2-shadow.md)** add a second decider adapter
- [ ] **[P2.4](plans/tiered-routing/phase-2-shadow.md)** add a mock decider
- [ ] **[P2.5](plans/tiered-routing/phase-2-shadow.md)** build the chat questions and the state the decider sees
- [ ] **[P2.6](plans/tiered-routing/phase-2-shadow.md)** ask the decider in shadow beside the chosen model
- [ ] **[P2.7](plans/tiered-routing/phase-2-shadow.md)** add decider settings and the zero-retention record
- [ ] **[P2.8](plans/tiered-routing/phase-2-shadow.md)** store labeled examples
- [ ] **[P2.9](plans/tiered-routing/phase-2-shadow.md)** push labeled examples to the gateway
- [ ] **[P2.12](plans/tiered-routing/phase-2-shadow.md)** report accuracy on held-back examples
- [ ] **[P2.13](plans/tiered-routing/phase-2-shadow.md)** add a dry-run route
- [ ] **[P2.14](plans/tiered-routing/phase-2-shadow.md)** expose check and dry-run
- [ ] **[P2.15](plans/tiered-routing/phase-2-shadow.md)** report shadow results from decision records
- [ ] **[P2.17](plans/tiered-routing/phase-2-shadow.md)** amend 0006: private route to the self-hosted decider host
- [ ] **[P2.19](plans/tiered-routing/phase-2-shadow.md)** name the hosted decider's provider in the privacy notice
- [ ] **[P2.20](plans/tiered-routing/phase-2-shadow.md)** amend 0028: the decider key is pushed like provider keys
- [ ] **[P2.22](plans/tiered-routing/phase-2-shadow.md)** amend 0013: labeled examples are in admin.db
- [ ] **[P2.23](plans/tiered-routing/phase-2-shadow.md)** amend 0054: decider client, check and dry-run
- [ ] **[P2.24](plans/tiered-routing/phase-2-shadow.md)** amend 0040: decider settings and examples

### Tiered routing Phase 3: Auto (track 4)

- [ ] **[P3.1](plans/tiered-routing/phase-3-auto.md)** skip a failing model for five minutes
- [ ] **[P3.2](plans/tiered-routing/phase-3-auto.md)** fall back within the tier before the first token
- [ ] **[P3.3](plans/tiered-routing/phase-3-auto.md)** map effort to each provider's field
- [ ] **[P3.4](plans/tiered-routing/phase-3-auto.md)** route Auto chats
- [ ] **[P3.5](plans/tiered-routing/phase-3-auto.md)** step Auto down at the chat budget point
- [ ] **[P3.6](plans/tiered-routing/phase-3-auto.md)** run the decider beside the gates
- [ ] **[P3.7](plans/tiered-routing/phase-3-auto.md)** queue shared questions in memory
- [ ] **[P3.8](plans/tiered-routing/phase-3-auto.md)** store a conversation's tier and effort
- [ ] **[P3.9](plans/tiered-routing/phase-3-auto.md)** send roles and tiers to the gateway
- [ ] **[P3.10](plans/tiered-routing/phase-3-auto.md)** set a conversation's tier and effort
- [ ] **[P3.11](plans/tiered-routing/phase-3-auto.md)** ask again on a stronger model
- [ ] **[P3.12](plans/tiered-routing/phase-3-auto.md)** collect shared questions
- [ ] **[P3.13](plans/tiered-routing/phase-3-auto.md)** set Auto routing options
- [ ] **[P3.14](plans/tiered-routing/phase-3-auto.md)** lower accounts near their subscription limit
- [ ] **[P3.15](plans/tiered-routing/phase-3-auto.md)** list Auto in the catalog when live
- [ ] **[P3.16](plans/tiered-routing/phase-3-auto.md)** default new chats to Auto when listed
- [ ] **[P3.17](plans/tiered-routing/phase-3-auto.md)** show Auto and a reply's tier
- [ ] **[P3.18](plans/tiered-routing/phase-3-auto.md)** add tier and effort controls
- [ ] **[P3.19](plans/tiered-routing/phase-3-auto.md)** ask again and the shared marker
- [ ] **[P3.20](plans/tiered-routing/phase-3-auto.md)** Auto end to end
- [ ] **[P3.21](plans/tiered-routing/phase-3-auto.md)** measure decider latency against the 200 ms target
- [ ] **[P3.22](plans/tiered-routing/phase-3-auto.md)** describe Auto in the guide and the wire contract
- [ ] **[P3.23](plans/tiered-routing/phase-3-auto.md)** amend 0054: routing, fallback, effort, share queue
- [ ] **[P3.24](plans/tiered-routing/phase-3-auto.md)** amend 0013: shared questions in admin.db
- [ ] **[P3.25](plans/tiered-routing/phase-3-auto.md)** amend 0039: roles, tiers and ask again
- [ ] **[P3.26](plans/tiered-routing/phase-3-auto.md)** amend 0040: routing settings, shared questions, account demotion
- [ ] **[P3.27](plans/tiered-routing/phase-3-auto.md)** amend 0044: Auto, tier and effort controls
- [ ] **[P3.28](plans/tiered-routing/phase-3-auto.md)** amend 0023: request_blocked problem type

### Tiered routing Phase 5A: MCP gateway (track 1)

- [ ] **[P5A.16](plans/tiered-routing/phase-5a-mcp-gateway.md)** register MCP servers and their credentials · W3

### Tiered routing Phase 5B: research and judge (tracks 1 and 4)

- [ ] **[P5.7](plans/tiered-routing/phase-5b-research-judge.md)** run the decider cascade for the judge in shadow
- [ ] **[P5.8](plans/tiered-routing/phase-5b-research-judge.md)** add step_check and research decisions to /decide
- [ ] **[P5.14](plans/tiered-routing/phase-5b-research-judge.md)** add role pins and the role table
- [ ] **[P5.15](plans/tiered-routing/phase-5b-research-judge.md)** set roles, decider thresholds and task caps

### Tiered routing Phase 6: agents (track 4)

- [ ] **[P6.1](plans/tiered-routing/phase-6-agents.md)** add plan and step types
- [ ] **[P6.2](plans/tiered-routing/phase-6-agents.md)** add agent values to constants.rs and push them to the server
- [ ] **[P6.3](plans/tiered-routing/phase-6-agents.md)** read the user's permitted MCP tools through the front
- [ ] **[P6.4](plans/tiered-routing/phase-6-agents.md)** ask the planner for a plan limited to the permitted tools
- [ ] **[P6.5](plans/tiered-routing/phase-6-agents.md)** validate the plan before any step runs
- [ ] **[P6.6](plans/tiered-routing/phase-6-agents.md)** run a worker step with its step context only
- [ ] **[P6.7](plans/tiered-routing/phase-6-agents.md)** send each tool call through the judge, a signed approval and the MCP front
- [ ] **[P6.8](plans/tiered-routing/phase-6-agents.md)** check steps against a JSON schema
- [ ] **[P6.9](plans/tiered-routing/phase-6-agents.md)** review a step with the planner when no deterministic check applies
- [ ] **[P6.10](plans/tiered-routing/phase-6-agents.md)** check steps with the decider's pass answer
- [ ] **[P6.11](plans/tiered-routing/phase-6-agents.md)** retry once on standard, then the fixer
- [ ] **[P6.12](plans/tiered-routing/phase-6-agents.md)** stop at the tool-call limit or cost cap and answer from finished work
- [ ] **[P6.13](plans/tiered-routing/phase-6-agents.md)** mark provider failures interrupted and resume
- [ ] **[P6.14](plans/tiered-routing/phase-6-agents.md)** add the client API to start an agent task and stream progress
- [ ] **[P6.15](plans/tiered-routing/phase-6-agents.md)** add the client API to resume and cancel a task
- [ ] **[P6.16](plans/tiered-routing/phase-6-agents.md)** add planner, worker and fixer role defaults
- [ ] **[P6.17](plans/tiered-routing/phase-6-agents.md)** set pins for the planner, worker and fixer
- [ ] **[P6.18](plans/tiered-routing/phase-6-agents.md)** shadow decider step checks against the planner
- [ ] **[P6.19](plans/tiered-routing/phase-6-agents.md)** report step-check shadow results
- [ ] **[P6.20](plans/tiered-routing/phase-6-agents.md)** show agent tasks and progress
- [ ] **[P6.21](plans/tiered-routing/phase-6-agents.md)** add Resume, Cancel and the rerun confirmation
- [ ] **[P6.22](plans/tiered-routing/phase-6-agents.md)** add a mock MCP tool server
- [ ] **[P6.23](plans/tiered-routing/phase-6-agents.md)** script mock LLM plans
- [ ] **[P6.24](plans/tiered-routing/phase-6-agents.md)** run agent tasks against the mock tool server and scripted plans
- [ ] **[P6.25](plans/tiered-routing/phase-6-agents.md)** tool output that asks for other tools or settings is refused
- [ ] **[P6.26](plans/tiered-routing/phase-6-agents.md)** agent task smoke
- [ ] **[P6.27](plans/tiered-routing/phase-6-agents.md)** amend 0019: agents use MCP tools, executor deferred
- [ ] **[P6.28](plans/tiered-routing/phase-6-agents.md)** amend 0054: agent roles and step checks
- [ ] **[P6.29](plans/tiered-routing/phase-6-agents.md)** amend 0039: the agent loop and task API
- [ ] **[P6.30](plans/tiered-routing/phase-6-agents.md)** amend 0040: agent role pins and step-check report
- [ ] **[P6.31](plans/tiered-routing/phase-6-agents.md)** amend 0044: agent tasks, Resume and rerun confirmation

### Tiered routing Phase 8: admin UI (tracks 1 and 4)

- [ ] **[P8.2](plans/tiered-routing/phase-8-admin-ui.md)** add the routing page
- [ ] **[P8.3](plans/tiered-routing/phase-8-admin-ui.md)** add decider settings
- [ ] **[P8.4](plans/tiered-routing/phase-8-admin-ui.md)** add the dry-run panel and decider comparison
- [ ] **[P8.5](plans/tiered-routing/phase-8-admin-ui.md)** add example labeling and shared-question review
- [ ] **[P8.6](plans/tiered-routing/phase-8-admin-ui.md)** add spend and subscription limit views
- [ ] **[P8.6g](plans/tiered-routing/phase-8-admin-ui.md)** add MCP server registry pages
- [ ] **[P8.6b](plans/tiered-routing/phase-8-admin-ui.md)** add agent task views
- [ ] **[P8.7](plans/tiered-routing/phase-8-admin-ui.md)** add script review
- [ ] **[P8.8](plans/tiered-routing/phase-8-admin-ui.md)** cover the routing and task pages at 1280 and 390
- [ ] **[P8.9](plans/tiered-routing/phase-8-admin-ui.md)** update the admin guide

### Tiered routing Phase 9: executor (deferrable)

- [ ] **[P9.1](plans/tiered-routing/phase-9-executor.md)** add executor work and output types
- [ ] **[P9.2](plans/tiered-routing/phase-9-executor.md)** add the service, pairing and approval check
- [ ] **[P9.3](plans/tiered-routing/phase-9-executor.md)** add executor-link
- [ ] **[P9.4](plans/tiered-routing/phase-9-executor.md)** add code and file tools that run in the executor
- [ ] **[P9.5](plans/tiered-routing/phase-9-executor.md)** check steps by exit code and tests
- [ ] **[P9.6](plans/tiered-routing/phase-9-executor.md)** amend 0020, 0054, 0039, 0040 for the executor

### Tiered routing Phase 10: script library (deferrable)

- [ ] **[P10.1](plans/tiered-routing/phase-10-script-library.md)** add the script catalog and entry format
- [ ] **[P10.2](plans/tiered-routing/phase-10-script-library.md)** run tests for a draft in a sandbox
- [ ] **[P10.3](plans/tiered-routing/phase-10-script-library.md)** author drafts from finished tasks
- [ ] **[P10.4](plans/tiered-routing/phase-10-script-library.md)** review, promote, edit and reject scripts (API)
- [ ] **[P10.5](plans/tiered-routing/phase-10-script-library.md)** match requests to scripts in shadow
- [ ] **[P10.6](plans/tiered-routing/phase-10-script-library.md)** fill inputs and validate against the schema
- [ ] **[P10.7](plans/tiered-routing/phase-10-script-library.md)** run a matched script with a signed approval
- [ ] **[P10.8](plans/tiered-routing/phase-10-script-library.md)** track success, demote and retire scripts
- [ ] **[P10.9](plans/tiered-routing/phase-10-script-library.md)** unpromoted or changed scripts do not run
- [ ] **[P10.10](plans/tiered-routing/phase-10-script-library.md)** amend 0016, 0054, 0039, 0040 for the library
