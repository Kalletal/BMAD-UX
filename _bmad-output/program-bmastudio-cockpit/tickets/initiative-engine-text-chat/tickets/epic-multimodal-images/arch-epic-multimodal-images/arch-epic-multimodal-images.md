---
title: "Arch-epic — Le modèle voit les images jointes au fil"
template: arch-epic
label: "Epic Technical Design"
version: 1.1.0
category: delivery
description: "Epic tech design against live code: story contracts, schemas, migrations and state flows."
agents: [bmad-agent-architect]
status: draft
created: "2026-12-29"
updated: "2026-12-29"
sources:
  - ../epic-multimodal-images.md
  - ../tickets/initiative-engine-text-chat/tickets/epic-chat-streaming-fenetre/arch-epic-chat-moteur-texte/arch-epic-chat-moteur-texte.md
  - ../../../../deferred-work.md
---

# Arch-epic — Le modèle voit les images jointes au fil

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine)
- [Codebase grounding](#codebase-grounding)
- [Story seam contracts](#story-seam-contracts)
- [Data schema and migrations](#data-schema-and-migrations)
- [Component and state flows](#component-and-state-flows)
- [AI and probabilistic boundaries](#ai-and-probabilistic-boundaries)
- [Invariants and decisions](#invariants-and-decisions)
- [Stack](#stack)
- [Spine impact and deferred](#spine-impact-and-deferred)
- [Open questions](#open-questions)

## Context and inherited spine

Epic [epic-multimodal-images](../epic-multimodal-images.md) (id 4, initiative
`initiative-engine-text-chat`), images seules — vidéo hors périmètre. Réouvre l'AD-8
« Multimodal différé au-delà de P3 » de l'arch-epic moteur texte, dont la condition
« modèle vision servi côté LM Studio » est vérifiée le 2026-12-29 : le seul modèle chargé,
`muse-glimmer-1.5`, déclare `image: true` (probe `/v1/models` sur l'endpoint Tailscale).

Binding invariants inherited: INV-1 (un seul writer du ledger), INV-2 (jamais de faux vert),
INV-4 (suppression confinée au ledger courant). Binding parent decisions: AD-2 (runtime
tokio current-thread du moteur), AD-5 (handle de session), AD-8 (trajectoire parts, images
par référence). No parent `arch-spine` exists for this initiative; the paradigm is inherited
from the E06 arch-epic, read-only.

## Codebase grounding

- `bmad-core/src/wire.rs:21` — `MessageWire { role: String, content: String, … }` : le wire
  OpenAI-compatible est texte seul. Toute image exige un `content` en parts.
- `bmad-engine/src/lib.rs:848,1502` — l'historique et le system prompt sont construits en
  `MessageWire` texte ; `bmad-engine/src/lib.rs:2234+` — tests sur ce même wire.
- `bmad-engine/src/gate.rs` — `tour_unique` (ligne 274), `reponse_probe_conforme`,
  `needles_presents` : probes texte/outils uniquement ; aucun probe vision.
- Ledger : envelope `{"v":1,…}` (arch-epic E06, ligne 109) ; migration v2 déjà tracée
  (ligne 130) : `contenu` en parts `[{type:"text"},{type:"image",ref}]`, images stockées par
  référence sous `_bmad-output/chat/`, jamais inline.
- `bmad-ui` composer : accepte `text/plain` seul ; collage/dépôt d'image → ligne muted
  honnête du contrat E06 (jamais de dot rouge). La surface vision est à dessiner par Sally
  après ce document.

## Story seam contracts

- **Wire parts (shared by every story).** `MessageWire.content` becomes either a plain
  string (text-only, unchanged serialization) or an array of parts
  `[{ "type": "text", "text": "…" }, { "type": "image_url", "image_url": { "url": "data:…" } }]`
  per the OpenAI-compatible vision shape. Text-only messages serialize byte-identically to
  today — no regression for the text path.
- **Ledger v2 parts.** A `message` line carries `contenu` as a parts array when an image is
  attached; the image itself lives at `_bmad-output/chat/<session-id>/<ref>` and the line
  stores only the reference. Readers (UI relecture) resolve the reference from disk.
- **Vision proof gate.** `gate.rs` gains a vision probe: one image with a known subject,
  pass = the reply names the subject (needle check, same idiom as `needles_presents`).
  Verdicts record `vision: bool` alongside the existing conformance verdict; a model with
  `vision: false` is never offered image attachment in the UI (INV-2).
- No `contract.yaml`: no external or sibling-epic API is introduced; seams are internal.

## Data schema and migrations

- Ledger `v:1 → v:2` : `message.contenu` accepts a parts array; `v:1` lines (string
  `contenu`) remain readable — migration is additive, no rewrite of existing ledgers.
- Image files: `_bmad-output/chat/<session-id>/<ref>` (ref = content hash, [ASSUMPTION:
  hash-based ref — Winston proposes, Gilles confirms at refinement]). Never inline in the
  JSONL, never in git.
- Retention: none in this epic (INV-3 filesystem = DB, as P3). Deleting a conversation
  (INV-4) deletes its ledger and its image directory together — the only deletion path.

## Component and state flows

1. UI (composer) attaches an image → `bmad-engine` copies it under
   `_bmad-output/chat/<session-id>/` and builds a parts message.
2. Engine sends the parts message through the existing streaming client (epic 1) — no new
   client, no new transport.
3. Model replies; the ledger records the user message as parts (reference only) and the
   assistant reply as text.
4. Relecture reloads parts and resolves image references from disk; a missing reference
   renders the honest muted line, never a broken chip.

Failure paths: gate `vision: false` → attach control disabled with the honest line;
image copy failure → the turn does not start (no partial ledger line); model error mid-turn
→ existing `turn_error` path, image reference already recorded.

## AI and probabilistic boundaries

- Deterministic: wire serialization, image storage, ledger writing, gate needle checks.
- Probabilistic: the vision model itself. Capability is proven by the gate probe, never
  assumed from `capabilities.image` metadata — metadata is a claim, the probe is evidence.
- Budget: image tokens count against the existing per-tier context budget; an attachment
  that pushes the prompt over budget is refused before send (same budget rule as text).
- Fallback: if the configured model lacks vision proof, the app behaves exactly as today
  (text-only, muted line on image paste). No silent downgrade of a sent image.

## Invariants and decisions

### AD-37 — Parts wire, text serialization unchanged — [ADOPTED]
- **Binds:** `bmad-core/src/wire.rs`, story seam contracts.
- **Prevents:** breaking every existing text test and ledger by changing the wire shape.
- **Rule:** `MessageWire.content` is a string for text-only messages and a parts array only
  when an image is attached.
- **Why:** the text path is proven; only the image path is new.

### AD-38 — Vision proven by gate, never by metadata — [ADOPTED]
- **Binds:** `bmad-engine/src/gate.rs`, INV-2.
- **Prevents:** a model advertising `image: true` but unable to see receiving user images.
- **Rule:** the UI offers attachment only when the gate verdict records `vision: true`.
- **Why:** the gate exists to prove before trusting; metadata is self-reported.

### AD-39 — Images by reference, never inline — [ADOPTED]
- **Binds:** ledger v2, INV-1, INV-4.
- **Prevents:** multi-megabyte JSONL lines and orphaned blobs on conversation deletion.
- **Rule:** image bytes live under `_bmad-output/chat/<session-id>/`; the ledger stores the
  reference only; conversation deletion removes ledger and image directory together.
- **Why:** inherited from AD-8's v2 trajectory.

### AD-41 — Rich composer, paste reads images — [ADOPTED]
- **Binds:** `bmad-ui` composer, `bmad-engine` paste path, UX contract (Sally, 2026-12-29).
- **Prevents:** a plain `TextEdit` silently dropping pasted images (today's `W_COLLAGE_MUTE`
  detection, `chat.rs:935-945`) and a Wayland clipboard that never delivers image bytes.
- **Rule:** the composer becomes a rich text+image editor (inline thumbnails at the caret);
  Ctrl+V inserts text natively and images at the caret when vision is proven. Image bytes are
  read via arboard with the `wayland-data-control` feature promoted; when the clipboard
  delivers no image, the honest muted line fires exactly as today.
- **Why:** Gilles, 2026-12-29 — insertion inline in the prompt, Bionic-style; validated comp.

### AD-40 — Images only in this epic — [ADOPTED]
- **Binds:** epic scope.
- **Prevents:** video durations, frame extraction and budget work with no proven image path.
- **Rule:** video attachment stays refused with the honest muted line until a future epic.
- **Why:** Gilles, 2026-12-29 — images first (AD-8).

## Stack

No new dependency. The OpenAI-compatible vision shape (`image_url` parts) rides on the
existing reqwest/SSE client; image handling stays in std + existing crates.

## Spine impact and deferred

No parent `arch-spine` to update. Deferred to `bmad-build` at story time: file/task lists,
exact image format/size limits (open question below), and the composer surface (Sally).

## Open questions

- Image formats and size limit accepted by the composer? (Winston proposes PNG/JPEG,
  bounded size — Gilles confirms.)
- Data-URL inline to the model vs. file upload? The OpenAI-compatible shape used here is
  data-URL; file upload is not offered by the local endpoint. (Winston, at refinement.)
- Composer surface: chips and thumbnails in bubbles? (Sally, after this document settles.)