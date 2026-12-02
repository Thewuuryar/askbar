# AGENTS.md

Rules for AI coding agents working on Tetera (Claude Code, Codex, Cursor, Copilot, others). Humans follow them too; the long form is [CONTRIBUTING.md](CONTRIBUTING.md): the commands, conventions and the branch and commit rules live there. Plans with numbered steps run as [docs/orchestration.md](docs/orchestration.md) says.

"Agent" here means a coding agent working on this repo. Tetera itself has none through 1.0 ([ADR 0002](docs/adr/0002-v1-scope-limits-and-ship-criteria.md)): do not add tools, a shell or file access for the model.

## Precedence

When rules conflict, the higher one wins:

1. Security and audit invariants (below, [SECURITY.md](SECURITY.md)).
2. Architecture: [docs/architecture.md](docs/architecture.md) and [ADRs](docs/adr/README.md). Check each ADR's status.
3. API contract: [docs/openapi/](docs/openapi/) and [docs/wire-contract.md](docs/wire-contract.md).
4. Style: [docs/style/](docs/style/).

If code and `docs/architecture.md` disagree on behaviour the target has already reached, one is a bug: fix it in the same commit. If the code hasn't reached the target yet, say so in the PR. If a rule is unclear or two rules clash, stop and ask.

## How to work

Write code the ponytail way (smallest complete change; load the `ponytail` skill), read only the code you change, and return `ApiError` with an `ErrorCode`. The rest is in [CONTRIBUTING.md](CONTRIBUTING.md).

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

## Stop and ask first

- A change that touches a hard rule above, a network, a volume, or who can reach what.
- A new dependency (say why in the PR), container, published port, audience or API prefix.
- A decision that no doc or ADR records. Propose an ADR instead of deciding alone.
- A failing test you do not understand.
