---
status: in-progress
---
# Restructure Tetera's plans into an ICM record library
Goal: move every plan into `docs/plans/` with a `status:` field and a script-generated index, delete `docs/orchestration.md` and `docs/task-tracker.md`, and leave the ADRs, code and CI untouched apart from link fixes and one proposed amendment.
Branch: agent/plans-icm

## Context

### How this plan runs
It runs on the OpenChamber agents in `~/.config/opencode/agents/` (checked 2026-12-05), not on the retired `docs/orchestration.md` workflow:
- The **`execute`** agent (`lite/deep`) runs the plan. It hands each step to **@general** (`lite/worker`), which edits files and runs checks but never commits, pushes or calls `gh`. `execute` ticks the step, commits code and plan together, and pushes once at the end.
- **@explore** (`lite/fast`, read-only) answers "where is X". **@logs** (`lite/fast`) reads CI results. **@plan-expert** (`lite/planner`) handles escalations. `/review` (`lite/deep`) may review the diff before the push.
- No step pushes, runs `gh`, or merges: `execute`'s Finish does the push and the PR.

### Where the tests run
- There is no toolbox container yet, and the OpenChamber container has no cargo and no docker. So `cargo`, `npm test`, `scripts/smoke.sh` and `scripts/check-isolation.sh` run **only on GitHub CI**. No step may run them locally or wait on them.
- The only local check is `scripts/check-docs.sh`, which runs `scripts/check-reference.sh` first. It needs only `python3`, which is present; it was verified to exit 0 on 2026-12-05.
- CI runs `scripts/check-docs.sh` in the `lint` job (`.github/workflows/ci.yml:107`) and again through `npm run test:services:core` (`package.json:9`).

### Owner decisions (this chat)
- Do the full proposal.
- `docs/orchestration.md` is retired (the owner works differently now). Delete it and every reference to it, with no replacement workflow doc. The repo points at the OpenChamber agents only through `docs/plans/CONTEXT.md` (step 6).
- ADRs are **not** reorganized, renumbered or rewritten. The only ADR changes are (a) link-path fixes and (b) one amendment to ADR 0033.

### Decided by the repo's own rules
- **Link-only ADR fixes are editorial** under ADR 0001 rule 17 (`docs/adr/0001-decision-records-and-change-rules.md:61`). They get no Amendments line and go in their own commit, `docs(adr): editorial: <what>`, with no change of meaning.
- **ADR 0033 needs an amendment.** It lists the contents of `docs/` (`docs/adr/0033-repository-layout.md:26`), so adding `plans/` amends an accepted ADR. Write it as an amendment marked "proposed, not yet accepted by the owner", following the pattern at `docs/adr/0014-model-gateway-and-providers.md:45`. Only the owner accepts it (ADR 0001 rule 2).

### Defaults taken where the owner did not answer (owner may override in review)
- From `orchestration.md`, keep only the **Checks** table and the **Compatibility rules**, moved into `CONTRIBUTING.md`. Both apply to any change, not just to running plans.
- Drop **Reading the code** (the Graphify-first section). Trim the sentence that links to it at `CONTRIBUTING.md:115`.
- Drop the rest: roles, loop, briefs, the Haiku/Sonnet mapping, retries.
- **Map the model names in old plans to today's agents.** Old plans name the models `worker`, `fast` and `deep`. They map to @general (`lite/worker`), @explore and @logs (`lite/fast`), and `/review` (`lite/deep`).

### Plan-file format: both forms must work
- **Old plans** write a step as `- [ ] **ID** \`subject\`` with Do/Accept lines.
- **New plans** come from the `plan` agent with the `plan-doc` skill. They go in `docs/plans/<topic>.md`, and the `plan` agent may edit only `docs/plans/**`. Their steps look like `- [ ] N. Title`, with Files, Change and Done when. They start with `# Title`, with no frontmatter.
- **The index script handles both.** It counts both step forms, and a file with no `status:` frontmatter is listed as `proposed` rather than failing. That way a new plan-doc plan never breaks CI.
- **`execute` cannot run old-format plans:** its start check stops on steps without Files, Change and Done when. `CONTEXT.md` says so (step 6). Converting old plans is out of scope.

### This plan file
- Step 0 copies it into the repo as `docs/plans/tetera-icm.md`. From then on, tick and commit that copy, so it lives in the shelf it creates. The `plan-` prefix is dropped, as for every plan here.
- **From step 3 on, regenerate the index after every tick.** Ticking a box in this file changes its counts in `docs/plans/_index.md`. So after `execute` ticks a step, it runs `scripts/plan-index.sh` and stages `docs/plans/_index.md` in the same commit. Otherwise the stale-index check from step 7 turns CI red.

### Baseline: origin/main at `1a488d2` (2026-12-05)
- The CPA/SearXNG removal is already on `origin/main`.
- `docs/` still has the 21 old `plan-*`/`design-*` files, the `plan-tiered-routing/` folder, `task-tracker.md` and `orchestration.md`.

### Uncommitted local state: leave it alone
- `git status` shows ` D .claude/skills/ponytail/SKILL.md` and `?? .openchamber/`. Neither belongs to this plan.
- Never run `git add -A`, `git add .` or `git commit -a`. Stage only the files a step names.

### Rejected alternatives (do not drift back)
- **Moving code folders** (`crates/`, `services/`, `scripts/`, `tests/`): `Dockerfile`, `ci.yml`, `services/admin/build.rs` and the OpenAPI tests hard-code those paths.
- **Moving `docs/adr|openapi|reference|style|releases`:** code reads those paths (`Dockerfile:47`, `services/*/tests/openapi.rs`, `services/admin/src/reference.rs`).
- **Grouping ADRs into subfolders, or merging pairs like 0010 and 0051:** 0010 is the rule ADR and 0051 the component ADR (the ADR 0001 kinds), and code cites the numbers.
- **The icm-architect skill's `scripts/index.py`:** it doesn't count steps, has no `--check` mode, and doesn't recurse into `tiered-routing/`. A small repo script fits better.
- **The icm-architect skill's `scripts/links.py`:** `scripts/check-docs.sh` already checks every link.
- **Keeping `task-tracker.md` hand-edited:** it duplicates the boxes and goes stale (its last update is 2026-11-25).
- **Archiving more than `refactor` and `admin-redesign`:** not agreed.

### Conventions
- **Commits:** Conventional Commits, `type(scope): subject`, lower case, ≤ 72 characters. Scopes are listed at `CONTRIBUTING.md:124`; the body says why. Each step names its exact subject: `execute` uses it.
- **Moves:** use `git mv` for every move, so history follows the files.
- **Branch and push:** `agent/plans-icm` from `origin/main`. Push once at the end. Never force-push: if history has to change, push a new branch `agent/plans-icm-2`. Never push to `main`, never merge, never touch `.github/`.

### PR (for `execute`'s Finish)
- The token cannot edit a PR after it is created, so create it with the body: `/home/openchamber/.local/bin/gh pr create --base main --draft --title "docs(docs): plans as a record library in docs/plans" --body-file /tmp/opencode/pr-tetera-icm.md`, not `--fill`.
- Step 9 writes the body file.
- Read CI through @logs. A docs-only PR runs `lint`, `dependencies` and `secrets`, and skips the rest.

## File map (used by steps 1–3)

| Old | New | status: |
| --- | --- | --- |
| `docs/plan-audit-viewer.md` | `docs/plans/audit-viewer.md` | in-progress |
| `docs/plan-canaries.md` | `docs/plans/canaries.md` | done |
| `docs/plan-container-hardening.md` | `docs/plans/container-hardening.md` | proposed |
| `docs/plan-pii-redaction.md` | `docs/plans/pii-redaction.md` | done |
| `docs/plan-post-v1.md` | `docs/plans/post-v1.md` | proposed |
| `docs/plan-priorities.md` | `docs/plans/priorities.md` | accepted |
| `docs/plan-release-branches.md` | `docs/plans/release-branches.md` | proposed |
| `docs/plan-single-image.md` | `docs/plans/single-image.md` | proposed |
| `docs/plan-standards.md` | `docs/plans/standards.md` | in-progress |
| `docs/plan-refactor.md` | `docs/plans/_archive/refactor.md` | done |
| `docs/plan-admin-redesign.md` | `docs/plans/_archive/admin-redesign.md` | done |
| `docs/plan-tiered-routing.md` | `docs/plans/tiered-routing/plan.md` | in-progress |
| `docs/design-tiered-routing.md` | `docs/plans/tiered-routing/design.md` | reference |
| `docs/plan-tiered-routing/risks.md` | `docs/plans/tiered-routing/risks.md` | reference |
| `docs/plan-tiered-routing/phase-0-docs.md` | `docs/plans/tiered-routing/phase-0-docs.md` | in-progress |
| `docs/plan-tiered-routing/phase-1-records.md` | `docs/plans/tiered-routing/phase-1-records.md` | proposed |
| `docs/plan-tiered-routing/phase-2-shadow.md` | `docs/plans/tiered-routing/phase-2-shadow.md` | proposed |
| `docs/plan-tiered-routing/phase-3-auto.md` | `docs/plans/tiered-routing/phase-3-auto.md` | proposed |
| `docs/plan-tiered-routing/phase-4-egress-proxy.md` | `docs/plans/tiered-routing/phase-4-egress-proxy.md` | done |
| `docs/plan-tiered-routing/phase-5a-mcp-gateway.md` | `docs/plans/tiered-routing/phase-5a-mcp-gateway.md` | in-progress |
| `docs/plan-tiered-routing/phase-5b-research-judge.md` | `docs/plans/tiered-routing/phase-5b-research-judge.md` | in-progress |
| `docs/plan-tiered-routing/phase-6-agents.md` | `docs/plans/tiered-routing/phase-6-agents.md` | proposed |
| `docs/plan-tiered-routing/phase-8-admin-ui.md` | `docs/plans/tiered-routing/phase-8-admin-ui.md` | in-progress |
| `docs/plan-tiered-routing/phase-9-executor.md` | `docs/plans/tiered-routing/phase-9-executor.md` | proposed |
| `docs/plan-tiered-routing/phase-10-script-library.md` | `docs/plans/tiered-routing/phase-10-script-library.md` | proposed |

- **Lifecycle:** `proposed → accepted → in-progress → done`. `reference` marks a file with no steps that a plan cites.
- **Unknown files:** if `ls docs/plan-*.md docs/plan-tiered-routing/` shows a file not in this table, stop (see Escalate in step 1).

## Steps

- [x] 0. Branch from origin/main and bring this plan into the repo
  Files:
    - Create: `docs/plans/tetera-icm.md` (copy of `/home/openchamber/.opencode/plan/plan-tetera-icm.md`)
  Change: run `git fetch origin && git switch -c agent/plans-icm origin/main`. The uncommitted ` D .claude/skills/ponytail/SKILL.md` carries over; leave it unstaged. Then `mkdir -p docs/plans` and copy the plan file there. From now on, tick boxes and commit in `docs/plans/tetera-icm.md` only. The copy keeps its `status: in-progress` frontmatter.
  Commit: `docs(docs): add the plan for docs/plans`.
  Done when: `git branch --show-current` prints `agent/plans-icm`, `git log -1 origin/main --format=%h` is the branch's parent, and `scripts/check-docs.sh` exits 0.
  Risk: `.claude/skills/ponytail/SKILL.md` gets staged by accident.
  Escalate if: `origin/main` doesn't contain `docs/plan-standards.md` and `docs/orchestration.md`; that means someone already moved things.

- [x] 1. Move the plan files (no ADR edits)
  Files:
    - Move: every row of the File map, with `git mv`. Create `docs/plans/_archive/` and `docs/plans/tiered-routing/`; `docs/plan-tiered-routing/` ends empty and disappears.
    - Modify: every tracked `*.md` outside `docs/adr/` and outside `docs/plans/tetera-icm.md` whose links or repo paths name a moved file. That covers:
      - the moved files themselves;
      - `docs/task-tracker.md` and `docs/orchestration.md` (both deleted later, but they must stay valid until then);
      - `docs/reference/admin-ui/page-layouts.md:49` and `docs/reference/audit/model-calls.md:13,17`;
      - anything else `git grep` finds.
  Change: rewrite the links with a throwaway script, `/tmp/opencode/relink.py`, which is never committed.
  - **Inputs:** for each tracked `.md` file F, take its old path `oldF` and its new path `newF` (from the map, or unchanged if F didn't move).
  - **Markdown links:** rewrite every link `](target)` whose target is relative, meaning not `http…` and not starting with `#`:
    1. Resolve `target`, without its `#anchor`, against `dirname(oldF)`.
    2. Map the result through the File map.
    3. Write `relpath(mapped, dirname(newF))`, plus the anchor.
  - **Plain repo paths:** replace `docs/plan-x.md`, `docs/plan-tiered-routing/…` and `docs/design-tiered-routing.md` with their new paths, whether in backticks or plain text.
  - **One special case:** in `docs/plans/priorities.md` (~line 73), the grep example becomes `grep -rn '\*\*AV2.1\*\*' docs/plans/`.
  - **Skip:** files under `docs/adr/`, and the pinned `https://github.com/.../504481bc.../docs/plan-v1.md` URLs.
  Commit: `docs(docs): move the plans into docs/plans`.
  Done when: `git grep -nE 'docs/plan-|plan-tiered-routing/|design-tiered-routing' -- ':!docs/adr' ':!docs/plans/tetera-icm.md'` prints nothing. `scripts/check-docs.sh` reports broken links **only** in `docs/adr/` files 0010, 0014, 0019, 0051, 0052, 0054, 0055 and 0059. That is expected: step 2 fixes them.
  Risk: a link in a moved file that pointed into its own old directory ends up at the wrong depth. Resolving first and then relativizing handles this, and check-docs catches anything missed.
  Escalate if: check-docs reports a broken link outside `docs/adr/`, or a plan file exists that is not in the File map.

- [x] 2. Fix plan links in the ADRs (editorial)
  Files:
    - Modify: `docs/adr/0010-auditor.md:65`, `docs/adr/0014-model-gateway-and-providers.md:45`, `docs/adr/0019-post-v1-order-and-tools.md:53`, `docs/adr/0051-auditor.md:101,103,104`, `docs/adr/0052-tetera-audit-crate.md:55`, `docs/adr/0054-model-gateway.md:82,83`, `docs/adr/0055-alerter.md:86`, `docs/adr/0059-external-cpa-searxng.md:27`.
  Change: run `/tmp/opencode/relink.py` on `docs/adr/*.md`.
  - Only link targets change: `../plan-x.md` becomes `../plans/x.md`, and `../plan-refactor.md` becomes `../plans/_archive/refactor.md`.
  - Link text stays as it is, even when it reads `plan-canaries.md`.
  - Add no Amendments line (ADR 0001 rule 17).
  - Leave the `plan-v1.md` GitHub URLs alone.
  Commit: `docs(adr): editorial: plan links moved to docs/plans`. The body says this is a moved-path edit under ADR 0001 rule 17, and that the docs check is red after step 1 and green from this commit.
  Done when: `scripts/check-docs.sh` exits 0, and `git show --stat HEAD` lists only those 8 ADR files.
  Risk: none beyond step 1.
  Escalate if: any ADR line needs more than a path change to resolve.

- [x] 3. Add status frontmatter and the generated index
  Files:
    - Modify: every file in the File map. Add YAML frontmatter as the very first lines: `---`, `status: <value from the map>`, `---`. Keep the existing prose `Status:` line unchanged.
    - Create: `scripts/plan-index.sh`
    - Create: `docs/plans/_index.md` (generated)
  Change: write `scripts/plan-index.sh` in the style of `scripts/check-docs.sh`: POSIX `sh`, `cd "$(dirname "$0")/.." || exit 2`, an inline `python3 - "$@" <<'PY'`, and a header comment saying what it does and how to use it.
  - **Which files.** It reads every `docs/plans/**/*.md` except `_index.md` and `CONTEXT.md`.
  - **Status.** It comes from the frontmatter's `status:` line.
    - Valid values are `proposed`, `accepted`, `in-progress`, `done` and `reference`. Any other value exits 1 with `<path>: invalid status <value>`.
    - A file with no frontmatter or no `status:` is listed as `proposed`. That covers new plan-doc files.
  - **Title.** It is the first line that starts with `# `.
  - **Counts.** `done` counts lines matching `^- \[x\] (\*\*|\d+\. )`, and `open` counts lines matching `^- \[ \] (\*\*|\d+\. )`. These are the old bold-ID steps and the new plan-doc numbered steps. Plain checkboxes such as the 3 open questions at the end of `admin-redesign.md` don't count.
  - **Output.** It writes `docs/plans/_index.md` with:
    1. `# Plans index`;
    2. one line saying the file is generated by `scripts/plan-index.sh`, must not be edited by hand, and that a step is done when its box is ticked in its plan file;
    3. the table `| Plan | Status | Done | Open | Total |`, one row per file sorted by path, with the Plan cell a relative link `[title](path)`;
    4. a final `**Total**` row.
  - **`--check` mode.** It writes nothing. It compares the generated text with the file on disk, and if they differ exits 1 with `docs/plans/_index.md is out of date: run scripts/plan-index.sh`.
  Commit: `docs(docs): status per plan and a generated plans index`.
  Done when: `scripts/plan-index.sh && scripts/plan-index.sh --check` exits 0. Index rows (done/open) read: `standards.md` 18/43, `_archive/refactor.md` 37/0, `audit-viewer.md` 4/5, `tiered-routing/phase-5a-mcp-gateway.md` 41/1, `_archive/admin-redesign.md` 0/0. The `tetera-icm.md` row shows 10 steps in total, with steps 0–2 ticked. `scripts/check-docs.sh` exits 0.
  Risk: none known. check-docs only parses links, anchors and the ADR index, so a leading `---` block shouldn't upset it.
  Escalate if: check-docs fails because of the frontmatter, or the counts differ from those above.

- [x] 4. Replace task-tracker.md with the index
  Files:
    - Delete: `docs/task-tracker.md` (`git rm`)
    - Modify: line 3 of each plan in the File map (the `Previous / Next / Tracker` line). Replace the `Tracker:` link to `task-tracker.md` with `Index: [_index.md](_index.md)`; in `tiered-routing/` and `_archive/`, use `../_index.md`.
    - Modify: `docs/plans/priorities.md` (~line 36): change "Each carries a `Previous / Next / Tracker` line… (the task-tracker link) lists every step" to `Previous / Next / Index` and `[_index.md](_index.md) counts every step`.
    - Modify: `docs/plans/standards.md`, section "Open owner decisions", bullet **Task tracker**. Replace it with `- **Task tracker.** Decided 2026-12-05: removed; [_index.md](_index.md) is generated from the plans.`
  Change: as listed. Then run `scripts/plan-index.sh` to regenerate the index.
  Commit: `docs(docs): replace the task tracker with the generated index`.
  Done when: `git grep -n 'task-tracker' -- ':!docs/plans/tetera-icm.md'` prints nothing, and `scripts/plan-index.sh --check && scripts/check-docs.sh` exits 0.
  Risk: none.
  Escalate if: a file that isn't Markdown names `task-tracker`.

- [x] 5. Delete orchestration.md, keeping two sections in CONTRIBUTING.md
  Files:
    - Delete: `docs/orchestration.md` (`git rm`). Copy the two sections below out of it first.
    - Modify: `CONTRIBUTING.md`:
      - Under `## Before you open a pull request` (~line 172), add a subsection `### Checks by change` holding the "Touches | Run" table from `orchestration.md` `## Checks`, copied word for word. Add one line above it: `CI runs all of these; locally, run what your machine has.` Leave out the `/tmp/check.log` tail instruction.
      - Under `## Conventions`, add one bullet `**Compatibility.**` with the four bullets of `orchestration.md` `## Compatibility rules` as sub-bullets.
      - At line 115, cut `: Graphify first, then grep and line ranges, as [Reading the code](docs/orchestration.md#reading-the-code) says`, so the sentence ends `read only the code they change.`
    - Modify: `AGENTS.md` line 3. Delete the sentence `Plans with numbered steps run as [docs/orchestration.md](docs/orchestration.md) says.` Step 6 adds the new pointer.
    - Modify: the plans that cite orchestration:
      - `docs/plans/priorities.md`:
        - In the ~line 65 "Not plans, so outside the order" sentence, drop the orchestration half and repoint the design link to `tiered-routing/design.md`, if step 1 hasn't already.
        - In "How to run" (~lines 69–71), delete the orchestration sentence and the quoted session prompt. Keep the paragraph after them.
      - `docs/plans/tiered-routing/plan.md`, "How to run": delete the first sentence and the quoted prompt. Keep "This plan adds to the shared rules:" and its list, retitled "Rules for this plan:".
      - `docs/plans/standards.md`:
        - Line 5: delete `Runs as [orchestration.md](orchestration.md) says.`
        - Line 37: replace `See [orchestration.md](orchestration.md) for the mapping.` with `` `worker` is @general (`lite/worker`), `fast` is `lite/fast`, `deep` is the `/review` command (`lite/deep`). ``
      - `docs/plans/_archive/refactor.md` line 5: delete `Runs as [orchestration.md](orchestration.md) says.`
  Change: as listed. Leave the word "orchestrator" elsewhere in plan bodies alone: those plans are historical records.
  Commit: `docs(docs): remove orchestration.md`. The body says the owner retired that workflow, and that the checks table and the compatibility rules moved to CONTRIBUTING.md.
  Done when: `git grep -n 'orchestration\.md' -- ':!docs/plans/tetera-icm.md'` prints nothing, `scripts/check-docs.sh` exits 0, and `wc -l < AGENTS.md` prints ≤ 60.
  Risk: every agent reads `AGENTS.md`, so change only line 3.
  Escalate if: a file that isn't Markdown names `orchestration.md`.

- [ ] 6. Add the plans contract and route to it
  Files:
    - Create: `docs/plans/CONTEXT.md`
    - Modify: `CONTRIBUTING.md` Layout table, row `docs/` (~line 24): add `plans/ (plans; status in frontmatter, index generated)` after `adr/ (decisions)`.
    - Modify: `AGENTS.md` line 3: append the sentence `Plans live in [docs/plans/](docs/plans/CONTEXT.md).`
  Change: write `docs/plans/CONTEXT.md` in under 45 lines, with these sections:
  - `# Plans`: one line saying this folder holds work plans, one record per plan.
  - `## A plan`:
    - A plan is one file, or a folder with `plan.md` plus phase files (example: `tiered-routing/`).
    - It starts with frontmatter `status:`; the lifecycle is `proposed → accepted → in-progress → done`, plus `reference` for a cited file with no steps.
    - Steps are checkbox lines, either `- [ ] **ID** \`subject\`` (older plans) or `- [ ] N. Title` with Files, Change and Done when (plans written by the `plan` agent with the `plan-doc` skill).
    - A step is ticked `[x]` in the commit that finishes it.
  - `## Running a plan`:
    - The `plan` agent writes a new plan here with the `plan-doc` skill.
    - The `execute` agent runs it step by step through @general.
    - `execute` only runs the `N. Title` format; an older plan has to be rewritten with `plan-doc` first.
    - Tests run on GitHub CI; locally, `scripts/check-docs.sh`.
  - `## Status`:
    - The frontmatter is the only status. A plan with no `status:` counts as `proposed`; add the frontmatter when it is accepted.
    - `_index.md` is generated by `scripts/plan-index.sh`; never edit it by hand.
    - `scripts/check-docs.sh` fails when the index is stale (from step 7).
  - `## Finished plans`: set `status: done`. Move the plan to `_archive/` with `git mv` once no live plan depends on it, fix its links, and regenerate the index.
  - `## Rules`: a plan never overrides `AGENTS.md`, an ADR or the API contract. A decision a plan needs goes into an ADR.
  Commit: `docs(docs): add the plans contract`.
  Done when: `scripts/plan-index.sh --check && scripts/check-docs.sh` exits 0, and `wc -l < AGENTS.md` prints ≤ 60.
  Risk: none; `plan-index.sh` already skips `CONTEXT.md` (step 3).
  Escalate if: none expected.

- [ ] 7. Fail the docs check on a stale index
  Files:
    - Modify: `scripts/check-docs.sh`. After `scripts/check-reference.sh || exit 1` (line 14), add `scripts/plan-index.sh --check || exit 1` with a one-line comment. Add `#   6. docs/plans/_index.md is current (scripts/plan-index.sh --check).` to the header list, after item 5.
  Change: as listed. Do not touch `.github/workflows/`: CI already runs `scripts/check-docs.sh`.
  Commit: `ci(docs): check that the plans index is current`.
  Done when: `scripts/check-docs.sh` exits 0. Negative test: change one `- [x] **` to `- [ ] **` in `docs/plans/canaries.md` without regenerating; `scripts/check-docs.sh` then exits 1 with the out-of-date message. Revert with `git checkout -- docs/plans/canaries.md`.
  Risk: none.
  Escalate if: the check passes while the index is stale.

- [ ] 8. Propose the ADR 0033 amendment
  Files:
    - Modify: `docs/adr/0033-repository-layout.md`.
      - Line 26 becomes `docs/                       adr/, openapi/, style/, plans/`, keeping the column alignment.
      - Under `## Amendments` (line 44), append: `- 2026-12-05 (proposed, not yet accepted by the owner): docs/ adds plans/, where plans live with a status line each and a generated index; the record shape is in [docs/plans/CONTEXT.md](../plans/CONTEXT.md).`
  Change: as listed. Do not change `docs/adr/README.md`: the ADR stays Accepted, and the amendment line itself says "proposed", as in ADR 0014.
  Commit: `docs(adr): amend 0033: docs/plans for plans`.
  Done when: `scripts/check-docs.sh` exits 0.
  Risk: the owner may reject it. It is the last ADR commit, so dropping it leaves the rest intact.
  Escalate if: check-docs's ADR checks (the README status match, the Amendments section) fail.

- [ ] 9. Write the PR body
  Files:
    - Create: `/tmp/opencode/pr-tetera-icm.md` (outside the repo, not committed)
  Change: fill the sections of `.github/pull_request_template.md` (all checkboxes unticked unless stated):
  - **What and why:** plans are now a record library in `docs/plans/` with a generated index; `task-tracker.md` and `orchestration.md` are removed (the owner retired that workflow); ADR 0033 has a proposed amendment that needs the owner's acceptance. Link `docs/plans/tetera-icm.md`.
  - **Verified:** `scripts/check-docs.sh` locally. Leave `npm test`, `scripts/smoke.sh` and `scripts/check-isolation.sh` unticked, with "CI only (no toolbox, no cargo or docker here)".
  - **Not verified:** consumers outside the repo that cite old paths (saved prompts, the Graphify index, other open branches and PRs).
  - **Contract and boundaries:** tick "No change to an API, a migration…".
  - **Notes for the reviewer:** tick "Written or changed with an AI agent (OpenChamber `execute` and `general`)". Add: "Rebase-merge; each commit stands alone except steps 1 and 2 (the move and the ADR link fix), which are only green together."
  Commit: none (tick this step with the next commit, or in a final `docs(docs): tick the last plan step` commit).
  Done when: `test -s /tmp/opencode/pr-tetera-icm.md` and the file contains `## What and why` and `docs/plans/tetera-icm.md`.
  Risk: none.
  Escalate if: none expected.

## Out of scope
- **Code, build and CI files:** anything under `crates/`, `services/`, `clients/`, `tests/`, `deploy/` or `.github/` (workflows, template, CODEOWNERS), and `compose*.yaml`, `Dockerfile`, `package.json`.
- **ADRs:** anything in `docs/adr/` beyond the step 2 link targets and the step 8 amendment. No renumbering, merging, rewording or new ADR, and no change to `docs/adr/README.md`.
- **Other docs:** `docs/openapi/`, `docs/reference/` (except the 2 link lines in step 1), `docs/style/`, `docs/releases/`, `docs/architecture.md`, `docs/wire-contract.md` and `docs/guide.md`.
- **Plan bodies:** no rewording beyond the listed navigation, status and orchestration lines, no re-ticking of boxes, and no archiving beyond `refactor` and `admin-redesign`. Converting old plans to the plan-doc format is left for later.
- **ADR URLs:** the pinned GitHub URLs to `docs/plan-v1.md`.
- **Uncommitted local state:** the ` D .claude/skills/ponytail/SKILL.md` deletion and the untracked `.openchamber/` folder. `AGENTS.md:20` and `CONTRIBUTING.md:115` still name the repo's ponytail skill; whether it stays in the repo is a separate owner decision.
- **Running tests locally:** cargo, npm, smoke or isolation. They run on CI only.
- **The OpenChamber config:** the agents and skills in `~/.config/opencode/`.
