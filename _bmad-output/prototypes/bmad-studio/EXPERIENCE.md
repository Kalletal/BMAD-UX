---
name: BMAStudio
status: draft-for-review
sources:
  - index.html                      # interactive prototype — composition reference; this spine wins on conflict
  - ../DESIGN.md                    # visual identity tokens & rules
  - benchmarks/bmad-method-ui, bmad-viewer, BMAD-GUI, BMAD UI (lorenzogm)   # features borrowed deliberately
updated: 2026-12-15
---

# BMAStudio — Experience Spine

Fullscreen single-window desktop app (target: Rust). One project workspace open at a time; the cockpit reads what already exists on disk. **The filesystem is the database**: `_bmad/`, `.agents/skills/` and `_bmad-output/**` are parsed directly, watched live, never copied into an internal store. Zero-token principle borrowed from bmad-viewer: browsing or launching anything must not consume agent tokens — only explicit invocations do.

## Information Architecture

| Surface | Reached from | Purpose |
|---|---|---|
| Dashboard | App open (default view) | Phase ribbon, next-action hero + sprint pair, team band (round table), epics dock |
| Skills & Workflows | Sidebar / palette filter chips | Catalog of installed skills, filterable by category **and module** |
| Agents | Sidebar / click any agent surface | Full roster; opens the agent profile popup |
| Sprint · Epics | Sidebar | Kanban (todo → in progress → review → done) from `sprint-status.yaml` |
| Sessions | Sidebar (live badge = running count) | Running sessions + history — the agent↔skill bridge log |
| Documents | Sidebar | Artifact tree + markdown preview (future: TOC, preview/editor click split) |
| Command palette | `Ctrl+K`, topbar search button, phase ribbon | Fuzzy typos-tolerant search over skills/agents; Enter copies command |

Popups stack **one level deep**: agent profile → chat is a *replace*, not an overlay on overlay (opening chat closes the profile). Esc always closes the topmost layer: palette > chat/profile.

## Voice and Tone

French UI, warm and concise — a colleague at the table, not an IDE status bar.

| Do | Don't |
|---|---|
| "Bonsoir, Gilles 👋 · 2 agents en cours de travail" | "Dashboard: system status overview." |
| "▶ Continuer la story" (verb-first action labels) | "Submit" / "OK" |
| "Aucun skill ne correspond — essayez « revue »…" | Empty screen with a shrug icon only. |
| "⚡ En cours", "● Dispo", "○ Absent·e" on every agent surface | Ambiguous busy/idle wording that changes per view. |

## Component Patterns (behavioral)

Visual specs live in `DESIGN.md.Components`. Behavior is the contract:

| Surface element | Click / Hover behavior |
|---|---|
| Round-table card, tile, roster row, session row | **Opens the agent profile popup** (face-pop). Never invokes an agent directly — misclicks must be harmless. |
| Profile popup → "💬 Parler à X" | Closes profile, opens chat pop-up with that agent's identity colors. Explicit invocation only lives behind this button. |
| Chat option cards | Click sends the choice as a user message; typing indicator (~2s stub / real stream later); reply confirms which skill launches and where its session will appear (Sessions view + tile pulse). |
| Round-table ⇄ epics dock | Hover tab → slide-open panel, table glides left 185px; mouse-leave → close & recenter. Touch builds: tap-to-pin/unpin instead of hover. |
| Phase ribbon segment | Opens palette pre-filtered to that phase's skills/agents query. Green ✓ = completed phases from artifacts on disk. |
| Sidebar module items | Click toggles module filter and jumps to Skills view; selected module highlighted; re-click clears. One chip in the catalog chips row shows "⚙ module ✕" to clear. |
| Layout selector (Rangée / Table ronde / Éventail) | Persisted choice (localStorage → app config). Epics dock exists **only** in round mode; other layouts show epics inline below. |
| Sidebar toggle button / `Ctrl+B` | Slides sidebar away (300ms slide curve), content recenters, chevron flips ‹ ›, state persists. |

## State Patterns

| State | Treatment |
|---|---|
| App cold load | Phases and hero render from artifacts instantly; agent statuses show "—/offline" until watcher confirms (never fake green). |
| No `_bmad/` folder detected | Dedicated welcome surface: "Aucun projet BMAD détecté ici." + button to open a project root. The cockpit is useless without it — do not render an empty shell. |
| Skills catalog no match | Headline + hint with one concrete example query; module chip auto-suggested clear. |
| All agents away/idle | Round table still renders; hub shows "Sprint X % · rien en cours"; hero switches primary action to the state-machine's next logical step (e.g., Planifier le sprint). |
| Session running | Tile presence dot pulses accent + nav badge count updates live from watcher events. |
| File changed on disk (watcher) | Silent recompute + smooth re-render, no toast spam; exception: if the *current* story or next-action changes under the user, one subtle toast explains why the hero card changed. |
| Watcher dead / parse error | Topbar status dot turns amber-red with tooltip "Watcher inactif — données du {timestamp}". Stale data beats no data, but must be visible. |

## Interaction Primitives

- **Keyboard-first**: `Ctrl+K` palette (global), `Ctrl+B` sidebar, `Esc` close topmost layer, `↑↓/Enter` palette navigation. Future: `g d/s/a/p/x` jump-to-view à la Drift — reserve the namespace now.
- **Hover is a preview, never an only path**: hover-revealed buttons (Parler / Skill habituel) always have an equivalent inside the popup; touch/tablet builds must promote them to persistent.
- **Every command leaves as text**: launching from palette/profile copies the exact CLI/string the agent expects *and* can execute it — user picks their terminal workflow (bmad-method-ui pattern).

## Horizons (deliberately out of v1)

Analytics (models, cost/quality per story), shareable stakeholder links, multi-project workspaces, chat streaming UI beyond the stub, document library TOC. Each gets room in the sidebar/nav before it steals dashboard real estate — the current layout intentionally leaves that space empty.