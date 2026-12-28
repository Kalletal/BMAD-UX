---
epic: epic-flux-conversation-sans-sessions
date: 2026-12-29
verdict: accepted-with-open-items
criteria: declared
headless: false
---

# Rétrospective — epic-flux-conversation-sans-sessions

## Epic summary

Epic « Flux conversation sans panneau Sessions » (initiative `initiative-engine-text-chat`, reopened
2026-12-28 — documented in the epic folder's `.memlog.md`). Criteria are declared: Requirements
REQ-01..REQ-10, invariants INV-1, INV-2, INV-4, INV-5, and a `Done when` section in
[epic-flux-conversation-sans-sessions.md](epic-flux-conversation-sans-sessions.md).

Tickets (`tickets.py status`, 3/3 `done`, `pending_tickets` empty; build order = row order):

| Ref | Title | Status | Covers |
|---|---|---|---|
| 3.1 | Rail nu, invitation chez soi | done | REQ-01, REQ-02, REQ-03, REQ-09 |
| 3.2 | Nouvelle conversation dans la fenêtre agent | done | REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-10 |
| 3.3 | Contrats E06 alignés sur le flux validé | done | (documentation alignment; see plan) |

No ticket remains at `built`; none unfinished. All three stories are `refined: true`.

Plan baselines and diff ranges (each `baseline_revision` verified on `HEAD`'s history with
`git merge-base --is-ancestor`; measured with `git_evidence.py`, JSON in
`_bmad-output/.tmp-build/retro-e13-s{1,2,3}.json`):

| Ticket | Baseline | Range | Commits | Notes |
|---|---|---|---|---|
| 3.1 | `1b15681` | `1b15681..0e5c9bd` | 8 | Includes the S2 ticket refinement (`3dab21b`) and cast seeding churn (Quinn/Rita/Leo added, removed, reverted, re-seeded per Gilles' decisions); code commit `d15934a`. |
| 3.2 | `0e5c9bd` | `0e5c9bd..acdf8c1` | 5 | Code commit `ce4d437` (`bmad-ui/src/chat.rs`, `main.rs`, `bmad-engine/src/lib.rs`); also the `+` glyph and budget-error fixes. |
| 3.3 | `acdf8c1` | `acdf8c1..HEAD` | 2 | Docs only: `EXPERIENCE.md` re-fold (`bd8835b`) + closure (`d689b1a`). Range cut at `HEAD` = last epic commit (inferred, nothing after it). |

`tickets.py trace`: **clean** — declared REQ-01..REQ-10, no uncovered IDs, no dangling covers,
no invariant gaps, no declared OKRs (none declared), all 3 plan links present, no missing context.

Evidence inventory:

- **Read in full:** epic file; all 3 story files; all 3 plans (frozen intent, I/O matrix,
  review triage, verification, plan change logs); `tickets.py status` + `trace`.
- **Present, not yet read in Phase 1:** companions — validated comp
  `_bmad-output/prototypes/bmad-studio-native/mockups/cockpit-flux-conversation.html`,
  `EXPERIENCE.md` (re-folded by S3), `DESIGN.md`. To be used in Phase 2 as source of truth.
- **Evidence folders present:** `_bmad-output/evidence-rail-nu/`, `_bmad-output/evidence-nouvelle-conversation/`,
  `_bmad-output/evidence-cast-gilles/` (DEMO #22 captures, INV-1 journals). To be sampled in Phase 2.
- **Missing:** session logs for the three builds (none in the tree) — process-lesson analysis
  is therefore narrowed to plans' Change Logs and memlog; previous epic
  `epic-gate-capacite-modele` has no retrospective file to check follow-through against.
- **Going-in concerns:** asked before Phase 1; Gilles did not answer — no weighting applied.

## Findings

Diff-scope review narrowing: S1 received a full `thorough` review during its build
(plan Review Triage Log, 28 lines, patches P1–P8, live DEMO #22); S2 was implemented by the
orchestrator (Bionic session model unreachable at build time) with unit tests and live captures.
No separate epic-level `bmad-review` pass with independent sessions was run for this retro; the
cross-ticket checks below were done inline over the two code ranges. Recorded as a narrowing,
not as a clean bill.

### Aggregate views

- **Architecture delta — clean.** S1 deleted 968 lines of `rail.rs` (panel + inline selector) and
  added seat-state/popover logic in `dashboard.rs` (+494/−35); S2 added the reset flow in
  `chat.rs` (+416/−34) and `main.rs` (+340, mostly the `tests_nouvelle_conversation` module).
  No new module dependency or layering change; `pont.rs` intentionally untouched by S2.
- **Duplication — none found.** The invite popover (S1) and the header reset button (S2) are
  distinct surfaces with distinct contracts; no reimplemented helper across tickets.
- **Size growth — watch, not a god-class verdict.** `bmad-ui/src/main.rs` is now 5,498 lines and
  `chat.rs` 2,984; both were already large before the epic and each ticket added a bounded,
  test-covered block. Flagged for future sizing discipline, not as an epic defect.
- **Pattern divergence — one stale comment.** `bmad-ui/src/pont.rs:131` still attributes the
  rescan flag to the removed Sessions panel. Pre-existing, already tracked in
  `deferred-work.md:105` (S1 triage line 26). Disposition: defer (already tracked).
- **Spec reconciliation — clean on trace.** `tickets.py trace` is clean (REQ-01..10, INV-1/2/4/5,
  all plan links). Two residual notes, both historical-accurate doc comments
  (`chat.rs:225,440`, `dashboard.rs:2121`, `main.rs:718` — "retiré par la story …"): accurate
  provenance, not divergence.

### Cross-ticket boundary findings

- **F1 (defer, tracked): rescan nuance.** The dashboard roster rescans on `_bmad-output` tree
  snapshots and end-of-turn, not on the Catalog pump for `.agents/skills` alone — an agent
  installed mid-run does not refresh the invite pool until the next tree event. Pre-existing
  (E14, same 4 rescan sites at baseline `e48b47f`), caught only by live DEMO #22
  (`deferred-work.md:108`). Disposition: defer, already tracked.
- **F2 (accept as-is): S1 range contains cast-seeding churn.** `1b15681..0e5c9bd` includes the
  Quinn/Rita/Leo add/remove/revert/re-seed commits driven by Gilles' decisions during the S1
  build (9 seated by default, 3 invite-only). Noise in the range, not a defect; the seeding
  rule is now recorded in the S1 plan's Change Log.
- **F3 (accept as-is): INV-4 guard verified in code.** Ledger deletion
  (`bmad-ui/src/main.rs:978`) refuses empty, separator-bearing, or `..` `session_id`s before any
  `remove_file` — deletion is confined to the current conversation's ledger, as REQ-10 requires.

## Behavior verification

Exercised live on 2026-12-29 against `./target/debug/bmad-ui` (window `BMAStudio`):

- Dashboard renders with **no Sessions button** in the rail (icons only) and the round table
  shows 9 agents with « + Inviter un agent · 9/12 » — S1 entry points confirmed.
- Clicking the Clio tile opens the agent window with the header button
  « + Nouvelle conversation » — S2 entry point confirmed. Input via the persistent helper
  (`/tmp/cu.sh`) worked this run; no portal refusal occurred.
- `cargo test -p bmad-ui -p bmad-engine -p bmad-core`: **331 passed, 0 failed** at HEAD.

Build-time live evidence relied on additionally: `evidence-rail-nu/` (DEMO #22) and
`evidence-nouvelle-conversation/` (9 captures: virgin chat, draft, band, Annuler, Échap, Effacer).
The full Effacer flow (ledger deletion + fresh session) was not re-executed live in this run —
its proof is the S2 capture set plus the unit tests above.

## Previous-retro follow-through

No previous retrospective exists (`epic-gate-capacite-modele` has no
`*-retrospective.md`). Nothing to check; recorded as a gap, not as a failure.

## Action items

1. **Owner: next build touching `pont.rs`** — fix the stale `pont.rs:131` comment (F / deferred-work.md:105).
   Proposed remediation only; not applied by this retro.
2. **Owner: Sofia (bmad-agent-po) / next rescan-touching story** — decide the Catalog-pump rescan
   wiring for the invite pool (F1 / deferred-work.md:108). Proposed, not applied.
3. **Owner: Gilles** — approve or drop the ADR candidate below.

## Decision records

One candidate passes the test (hard to reverse, surprising without context, real trade-off,
no existing ADR records it): the decision that **conversations are disposable scaffolding and
generated files are the source of truth** — hence no Sessions panel, and « Nouvelle conversation »
deletes only the current ledger (governed by REQ-04..REQ-10, INV-4; S2 plan, commit `ce4d437`).
**Proposed only — not written.** Awaiting Gilles' approval; if approved, write
`docs/decisions/adr-conversations-disponibles-fichiers-source-de-verite.md`.

## Acceptance verdict

**accepted-with-open-items** (criteria declared). All 3 tickets are `done`
(`pending_tickets` empty); `tickets.py trace` is clean (REQ-01..REQ-10, INV-1/2/4/5);
331 tests pass; the two entry points were exercised live. Two findings remain deferred and
tracked in `deferred-work.md` (stale comment, rescan nuance) — neither blocks a criterion.

## Open questions

- Should the rescan nuance (F1) become a dedicated story, or ride on the next `pont.rs`-touching
  story? Material only for mid-run agent installs; Gilles decides.