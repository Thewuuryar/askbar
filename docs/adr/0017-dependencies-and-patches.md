# 0017. Dependencies and patches

Status: Accepted
Date: 2026-11-04
Plan decisions: 18

## Context

A deployer can't patch code they don't maintain, so maintainers and deployers need different duties. The admin also has no Docker access or outbound route. Tetera is licensed under `AGPL-3.0-or-later`, so code built into it must have a compatible license.

## Decision

| Duty | Project maintainer | Deployment admin |
| --- | --- | --- |
| First-party dependencies | Update, test, and release | Install the release |
| Third-party images such as `cpa` and Caddy | Review upstream changes, pin, test, and release | Install the release |
| Host and Docker | Publish minimum requirements | Patch them |
| Alerts | Provide rules and delivery options | Configure delivery and respond |
| Recovery | Document and test the steps | Keep backups and run recovery |

- **Pinning:** pin images and GitHub Actions to digests or commit hashes, the Caddy plugin to a version, and Rust and npm packages through committed lockfiles.
- **Updates:** Dependabot handles security alerts, and Renovate handles version update pull requests.
- **Checks:** require the `cargo deny` check and scheduled CVE scans: `cargo deny` for dependencies, and a Trivy scan of the images (pinned by commit hash, with an ignore file whose entries carry dates). A known-vulnerable fixture must fail `cargo deny`. The CVE alert is GitHub's email for a failed scheduled run. The owner turns on Dependabot alerts and branch protection in the repository settings.
- **Patch alerts:** a new release appears in the admin and sends an alert. `alerter` polls `https://api.github.com/repos/Thewuuryar/tetera/releases/latest` once a day with a fixed `User-Agent` and no install data (`release_available`), and the admin reads the result from it ([0055](0055-alerter.md)).
- **Installation:** the deployment admin pulls updated images from the host, or can automate this via a third party service. 
- **Migrations:** releases with a database migration need a backup first and are marked for manual installation.
- **Patch targets:** internet-facing critical issues within 7 days, and other security updates within 30 days.

**Licenses**
- CI checks Rust crates against a license allowlist with `cargo deny`, and npm packages with a similar check. `deny.toml` holds the one allowlist both use, with one exception: the npm check also allows `PSF-2.0` and `Python-2.0` for packages marked `"dev": true`, a dev-only list in `scripts/check-npm-licenses.js` ([0058](0058-psf-2.0-and-python-2.0-for-dev-tools.md)).
- A dependency outside the allowlist needs an ADR before it is added ([0001](0001-decision-records-and-change-rules.md) rule 3). A library inside it needs a reason in the pull request.
- The docs state that anyone who modifies Tetera and offers it over a network must follow the AGPL's source-offer requirement.

## Alternatives considered

- **Admin-managed updates through Docker access:** rejected, because it would bring back the risk removed in [0005](0005-no-controller-and-self-restart.md).
- **Reviewing licenses by hand:** rejected, because transitive dependencies are easy to miss.

## Consequences

Installing a patch takes a host command unless a deployer chooses automation. An image rollback doesn't undo a migration, so these releases need manual handling. An incompatible license fails CI before it is merged; the check doesn't replace legal advice, and third-party images still need their own license notices when published.

## Amendments

- 2026-11-10: merged in 0026 (dependency license check), as "Licenses", with its alternative and consequences.
- 2026-11-11: CI and repository settings, and the release check (#70, D30 a decision change, D11): a Trivy image scan, a vulnerable fixture, the failed-run email as the CVE alert, Dependabot alerts turned on by the owner, and a daily poll of GitHub's latest-release API. Built in plan steps 4.3 and 7.1.
- 2026-11-12: built the release check (plan step 4.3, PR AA, #82): see [0055](0055-alerter.md). The request carries a fixed `User-Agent` and no install data; the answer is trusted only as a plain version; tested against a mock.
- 2026-11-12: built the image scan and the vulnerable fixture (plan step 7.1, PR AR; D30). Built so: an `images` job in `ci.yml` builds every image the stack runs from the checkout (the isolation job's cache) and scans each with Trivy v0.70.0 (installed by `aquasecurity/setup-trivy` pinned by commit hash, v0.2.6) for HIGH and CRITICAL findings in OS packages and libraries, with `--ignore-unfixed` and `--exit-code 1`; it runs on every pull request, on main and weekly. `.trivyignore.yaml` is the ignore file: `scripts/check-docs.sh` refuses an entry without an ID, a statement and an `expired_at` date, so an ignore is a decision to look again; it starts empty. The mock LLM (a dev-profile image of Python's, for tests) is not scanned. `tests/fixtures/deny/vulnerable.Cargo.toml` (and its lock file) pins `regex` 1.5.4 (RUSTSEC-2022-0013); the `dependencies` job makes it a crate in `.deny-fixture/` with `scripts/check-deny-fixture.sh prepare`, runs the same `cargo-deny-action` on it, and fails if that passes. The fixture is named so that Dependabot and Renovate do not see it as a manifest. CONTRIBUTING.md lists the settings the owner turns on: Dependabot alerts and security updates, branch protection with these checks, and the email for failed workflow runs, which is the CVE alert.
- 2026-11-25 (accepted by the owner): the MCP gateway adds no third-party image. The one third-party image of that work is `tetera-searxng`, built from `docker.io/searxng/searxng` (the upstream SearXNG image, AGPL-3.0, unmodified), pinned by tag and digest in the `Dockerfile` (`searxng` target). The derived image adds only its settings file and a start script (`docker/searxng`). Its licence notice and source link are in [`scripts/third-party-notices.images.md`](../../scripts/third-party-notices.images.md); the AGPL-3.0 reading of a separate, unmodified container is the author's, not legal advice.
- 2026-12-01 (accepted by the owner): the npm license check allows PSF-2.0 and Python-2.0 for packages marked "dev": true only, by [0058](0058-psf-2.0-and-python-2.0-for-dev-tools.md). deny.toml's allowlist and its one-list rule for Rust are unchanged. (PR #169)
