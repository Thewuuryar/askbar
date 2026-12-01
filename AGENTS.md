# AGENTS.md

Rules for AI coding agents working on Tetera (Claude Code, Codex, Cursor, Copilot, others). Humans follow them too; the long form is [CONTRIBUTING.md](CONTRIBUTING.md). Plans with numbered steps run as [docs/orchestration.md](docs/orchestration.md) says.

"Agent" here means a coding agent working on this repo. Tetera itself has none through 1.0 ([ADR 0002](docs/adr/0002-v1-scope-limits-and-ship-criteria.md)): do not add tools, a shell or file access for the model.

## Precedence

When rules conflict, the higher one wins:

1. Security and audit invariants (below, [SECURITY.md](SECURITY.md)).
2. Architecture: [docs/architecture.md](docs/architecture.md) and [ADRs](docs/adr/README.md). Check each ADR's status.
3. API contract: [docs/openapi/](docs/openapi/) and [docs/wire-contract.md](docs/wire-contract.md).
4. Style: [docs/style/](docs/style/).

If code and `docs/architecture.md` disagree on behaviour the target has already reached, one is a bug: fix it in the same commit. If the code hasn't reached the target yet, say so in the PR. If a rule is unclear or two rules clash, stop and ask.

## Commands

```sh
cargo build --workspace
cargo fmt --all --check                # CI runs it, here and in clients/desktop
cargo clippy --workspace --all-targets -- -D warnings   # here and in clients/desktop
cargo test --workspace                 # services and crates; needs python3 (mock LLM)
npm install && npm --prefix clients/desktop install && npx playwright install chromium
npm test                               # docs checks, cargo tests (root and clients/desktop), markdown, UI and admin browser tests
scripts/smoke.sh                       # end to end, no Docker
scripts/check-constants.sh             # numbers and strings only in the two constants files
scripts/check-isolation.sh             # needs Docker; throwaway stack
```

Before you finish:
- `npm test` and `scripts/smoke.sh` pass.
- Clippy is clean in both workspaces.
- If you touched `compose.yaml`, a `Dockerfile`, Caddy, a network, a volume or who can reach what, `scripts/check-isolation.sh` passes too.

If you cannot run something, say so in the PR; never imply it passed.

## Hard rules (MUST NOT)

- The server side never reads or writes the admin's data or settings, and never calls the admin. The admin pushes to the server over the server API only. A model, tool or reply must never be able to change settings.
- The admin stays in its own container and image, with no admin code in the server image. The admin and server share only their authenticated API link and no data volumes. The admin site is at `/admin` and its API at `/api/admin/v1` on the one host name; no second domain or certificate.
- Never route `/api/server/*` or another internal API publicly. Only Caddy publishes ports.
- No service gets the Docker socket.
- Secrets never go in `.env`, logs, error messages, test output or commits. Backups contain secrets only under the encryption in [ADR 0013](docs/adr/0013-backups.md). The admin stores provider keys, `model-gateway` holds them in memory, and no endpoint returns them. An environment variable holds a path or an address, never a secret.
- Audit content stays sealed. The server and auditor never hold the audit passphrase or private key. Prompts, replies and provider errors appear in the audit store only as sealed payloads, never in logs or error text. Retention never goes below 7 days.
- Every path that calls a model or provider is recorded in the audit trace. Only `model-gateway` opens model-call spans, and a provider call doesn't start until the auditor acknowledges its span.
- The admin records its own actions in the auditor, and refuses an action if its record can't be appended.
- Never rename a Docker volume that holds data. Never edit an earlier database migration; append.
- After 1.0, within `/api/client/v1`, never remove or rename a field, endpoint or error code. Add only.
- The admin site writes text with `textContent`, never `innerHTML`, and keeps its CSP. In the popup, only `renderMarkdown` output may reach `innerHTML`.
- Do not loosen or delete a test unless the contract changed, and say so in the commit message.
- A dependency outside the license allowlist, or a new container, image or service, needs an ADR ([ADR 0026](docs/adr/0026-dependency-license-check.md)). `cargo deny check` and the npm license check must pass.
- Do not change `.github/workflows/` or repository settings, push to `main`, merge a pull request, accept an ADR or force-push a shared branch without the owner's approval.

## How to work

- **Write code the ponytail way:** the smallest complete change, no code nobody asked for, deletion over addition. Load the [ponytail skill](.claude/skills/ponytail/SKILL.md) (`/ponytail`) for every coding task.
- **Read only the code you change.** Use Graphify first, then grep and line ranges, as [Reading the code](docs/orchestration.md#reading-the-code) says. Read [docs/architecture.md](docs/architecture.md) before changing anything that crosses a crate, container, network or volume.
- **Commits.** One concern per commit. Tests and docs go in the same commit as the code. One place per fact: link to it, do not copy it.
- **New endpoint:** follow "Adding an endpoint, end to end" in CONTRIBUTING.md. The OpenAPI test fails if a route and its file disagree.
- **Errors:** return `ApiError` with an `ErrorCode`. Clients branch on `error`, never on prose ([ADR 0023](docs/adr/0023-api-error-format.md)).
- **Conventions:**
  - Constants: `services/admin/src/constants.rs` and `services/mcp-gateway/src/constants.rs` are the only two. A number or string the admin may change on the Advanced page gets `DEFAULT_*`, `MIN_*`/`MAX_*` and a row in `LIMITS`; a protocol fact or security parameter stays beside its code with `// fixed: <why>`. `scripts/check-constants.sh` fails on a literal anywhere else.
  - API paths: [ADR 0022](docs/adr/0022-api-path-conventions.md)
  - decisions and changes: [ADR 0001](docs/adr/0001-decision-records-and-change-rules.md)
  - logs and audit: [logging-and-audit.md](docs/style/logging-and-audit.md)
  - names, including the [glossary](docs/architecture.md#glossary): [naming.md](docs/style/naming.md)
  - UI tokens: colours, sizes, spacing, radii and weights are the CSS variables defined once in `clients/desktop/ui/tokens.css` (byte-identical in `services/admin/src/ui/tokens.css`); `scripts/check-ui-tokens.sh` fails on a divergence or a text colour under 4.5:1.
  - Admin components: pages are built from the macros in `ui/templates/components.html` and the builders in `ui/components.js` (`window.ui`); `drift.rs` fails on markup a component covers but a page hand-writes.
  - Desktop components: the popup is plain HTML, CSS and JavaScript with no build step; `ui/markdown.js` HTML-escapes everything, then adds only its allowlisted markup.
  - The look: a quiet card, the input bar the only loud thing; no hard-coded colour, size or radius in a rule or in script — Stylelint and ESLint fail on a new one.
  - Exceptions: a UI rule's exception is a named list with a file, context and reason (`MARKUP_EXEMPT`, `LITERAL_EXEMPT`, the e2e `EXEMPT`), and an exemption that matches nothing fails.

## Stop and ask first

- A change that touches a hard rule above, a network, a volume, or who can reach what.
- A new dependency (say why in the PR), container, published port, audience or API prefix.
- A decision that no doc or ADR records. Propose an ADR instead of deciding alone.
- A failing test you do not understand.

## Branches and commits

- Branch: `<type>/<short-kebab-description>`, type one of `feat fix docs refactor test chore ci`.
- Commit: [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): subject`. Imperative, lower case, no full stop, 72 characters or fewer. Scope is one of `proto server admin auditor model-gateway alerter client ui compose docs ci deps`.
- Body: why, not what. List any deviation from the plan or any test you changed. Breaking change: `!` after the scope and a `BREAKING CHANGE:` footer.
- Pull request title is a commit subject. Fill in the PR template, and say what you verified and what you did not.
- Merging: squash by default. A stepwise series, where each commit stands alone, is rebase-merged; say so in the PR.
