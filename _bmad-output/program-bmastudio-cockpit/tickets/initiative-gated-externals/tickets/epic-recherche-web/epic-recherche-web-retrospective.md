---
epic: epic-recherche-web
date: 2026-12-26
verdict: accepted-with-open-items
criteria: declared
headless: true
---

# Rétrospective — epic-recherche-web (E13)

## Epic summary

Epic `epic-recherche-web` (initiative `gated-externals`), 3 tickets, tous `done` au board
(`tickets.py status` : counts 3/3, `pending_tickets` vide) :

| # | Ticket | Status | Risk | Covers | Plan |
|---|--------|--------|------|--------|------|
| 2.1 | Client SearXNG sans clé (web_search + fetch_url, zéro émission hors switch) | done | medium | E13-REQ-01/02/03 | `story-client-searxng-…-plan.md` (baseline `03df0e3`, commits `187a995`→`ae0307e`) |
| 2.2 | Switch Recherche web au bandeau commun, éteint par défaut | done | low | E13-REQ-01 | `story-switch-recherche-web-…-plan.md` (baseline `ae0307e`, commits `105a4cc`/`43fdb5e`→`c639921`) |
| 2.3 | Test hitl : recherche derrière activation explicite, zéro émise quand éteint | done (hitl) | low | E13-REQ-01/02/04 | `story-test-hitl-…-plan.md` (baseline `c639921`, commit `dd10f81`) |

`tickets.py trace` : les REQ E13-REQ-01/02/03/04 sont recouvertes par les champs `covers` des trois
tickets ; INV-1/2/3 portées par les stories S2/S3 ; pas d'OKR mesuré propre à l'epic (gate P6
distinct). Aucune ticket `built` non appelée done.

Inventaire d'evidence disponible : trois plans avec Review Triage Log complets (37 + 15 + 13
findings) ; `evidence-e13-s2-switch-web/` (8 captures + zooms, wording pincé au pixel, persistance
relu) ; `evidence-e13-s3-recherche-web/` (24 captures, README daté 23:46→23:56, ledger relu +
sha256, readiness curl 200/20 résultats, sonde sortant shell, recette run) ; ledger intégral
`_bmad-output/chat/20261226-234849-abac.jsonl` (arbres de run) ; commits listés ci-dessus.
MANQUANT : log d'accès SearXNG (off par défaut — finding R4) ; logs de session des tours de démo
(le ledger fait foi) ; preuve live du chemin heureux `fetch_url` externe (bloqué par l'environnement
— finding R2, remplacé par boucle locale).

## Findings

Groupe « vue agrégée » (transversal aux trois stories) puis par lente. Chaque finding porte sa
source ; dispositions : fix now / defer / accept.

- **R1 — anchoring modèle sur son propre récit « pas d'outil web »** (S3 finding F1, README
  `evidence-e13-s3-recherche-web/README.md`, capture `12-liste-outils-probe.png`) : qwen4-35b-a3b
  persiste à déclarer aucun outil web en phase ON alors que les specs sont exposées ; levier =
  instruction explicite. Contrat app intact (gate niveau 1 prouvé). Disposition : **defer** →
  action item AI-R1 (prompting/garde-fou produit, candidat ticket backlog).
- **R2 — sortant HTTPS externe bloqué côté process app dans cet environnement** (S3 F2, sonde
  `sonde-sortant-shell-2026-12-26.txt` : curl shell 200 sans proxy ; reqwest « error sending
  request » trois tours ; fetcher prouvé en boucle locale tour 7) : panne d'environnement, pas du
  contrat code ; échec typé honnête, jamais muet. Disposition : **defer** → AI-R2 (spike divergence
  reqwest/curl ou instrumentation).
- **R3 — cause `transport_searxng` portée aussi par `fetch_url` vers cible non-SearXNG** (S3 F3 ;
  mapping `bmad-engine/src/searxng.rs:99`) : le nom ment légèrement sur la cible ; vocabulaire S1
  trié assumé. Disposition : **defer** → sweep (renommage/variante dédiée), AI-R3.
- **R4 — access log SearXNG off ⇒ preuve « zéro émission » live = ledger + refus honnête seulement**
  (S3 F4 + bloc « Preuve zéro émission » README, reformulation post-triage EC1) : le refus typé
  `recherche_desactivee` (niveau 2) n'est pas exercé live tant que le gate niveau 1 tient ; ancrage
  code = tests S1. Disposition : **accept** (méthode documentée) + AI-R4 (instrumenter si une run
  future exige la preuve réseau live).
- **R5 — surface du champ URL SearXNG différée à décision Gilles** (S2 plan frontmatter `deferred:`
  + décision tracée Implementation Notes ; story : « la surface URL ne suit que sur décision ») :
  follow-up trivial si reprise (persistance/miroir/identité pincent déjà `url_searxng`).
  Disposition : **defer** (décision humaine) → question ouverte OQ-1.
- **R6 — risques S1 nommés non re-vérifiés** (S1 Auto Run Result, `followup_review_recommended: true` :
  tir réel du timeout 15 s épinglé constante-seule ; tir du plafond 4 MiB épinglé unité-seule) :
  disposition : **defer** (tracés, candidats tests lents/bornés au sweep).
- **R7 — premier clic avalé par le backdrop juste après fermeture d'une couche** (S3 README section
  « Probes intermédiaires », captures `04`/`08`/`19` octet-identiques aux vues précédentes ; même
  phénomène noté en E12 S3 finding d'ergonomie P1.6) : l'utilisateur voit un no-op après un geste
  légitime. Disposition : **defer** → AI-R7 (bug backlog ergonomie, triage Sofia).
- **R8 — écart de clic switch à la bordure de la pilule** (S2 revue visuelle, note plan S2) : le
  hit-area du toggle commence après la bordure gauche ; re-recadrage pixel nécessaire. Disposition :
  **accept** (ergonomie mineure, captée par la revue visuelle ; candidat fusion R7 au sweep).

Par lente (résumés avec sources — le détail complet vit dans les Review Triage Log des plans) :
S1 `35d0018e`-équivalent session `1f22a7cb` etc. — 37 findings (0 high / 9 medium / 15 low /
13 false), 8 groupes patch renvoyés au même sous-agent, re-vérif 449/0 (`187a995`) ; S2 — 15
findings (0/0/8/7), patches G1-G4 soi-même, 450/0 (`c639921`) ; S3 — 13 findings (0/0/7/6),
patches narrative G1-G5, verification-gap clean. Aucune lente n'a produit de finding high/medium
sur S2/S3 ; les medium S1 étaient tous patchés avant commit.

## Behavior verification

Exercé bout en bout live (S3, 2026-12-26) : instance SearXNG réelle dédiée (readiness 200/20),
modèle réel qwen4-35b-a3b tool-capable ; phases OFF zéro émission (zéro `tool_call` ledger + refus
honnête modèle) ; geste switch Activé → web_search réel marqué `externe: true` /
`source: searxng/web_search` au ledger ; dialogue V8 taint observé live avec les DEUX issues
(`refus_utilisateur` puis approbation exécutée) ; fetch_url chemin heureux prouvé sur boucle locale
(17811 octets, marqué externe) ; OFF-2 zéro émission ; persistance redémarrage prouvée en S2
(re-launch → switch relu Activé). NON exercé : fetch externe heureux (R2 environnement), diversité
des moteurs SearXNG (seule une partie répond), chemin « appel sortant alors que switch éteint »
(R4 — impossible par construction niveau 1).

## Previous-retro follow-through

Rétro précédente : `epic-mcp-stdio-retrospective.md` (E12).
- **AI-1 (gardes VG-1..VG-5, rétro E12)** : LANDU en E13 S1 task 0 — source : plan S1
  Implementation Notes (montage task 0 approuvé) + `bmad-engine/tests/integration.rs` (gardes VG
  l.5545+). Suivi : OK.
- **AI-2 (contrôles de vie MCP : pill push, `tuer_borne` timeout, purge marques pid)** : NON landu
  en E13 — hors périmètre de cet epic (code cycle de vie MCP non touché par S1-S3). Reste ouvert,
  backlog sweep. Suivi : ouvert, tracé ici.

## Action items

- **AI-R1** — garde-fou/prompting contre l'anchoring modèle sur outils exposés (R1). Owner : Amelia
  (dev) — ticket backlog proposé, non écrit (headless).
- **AI-R2** — spike : divergence reqwest (app) vs curl (shell) sur sortant HTTPS dans cet
  environnement ; instrumentation si besoin (R2). Owner : Amelia — proposé.
- **AI-R3** — renommage/variante dédiée de la cause transport pour cibles non-SearXNG (R3).
  Owner : Amelia — sweep proposé.
- **AI-R4** — instrumenter la preuve zéro émission pour runs futures (access log SearXNG ou compteur
  stub) (R4). Owner : Amelia — proposé.
- **AI-R7** — bug backlog ergonomie « premier clic avalé après fermeture de couche » + hit-area
  toggle (R7+R8 fusion candidate). Owner : Sofia (triage) — proposé.
- Leçon de process : la recette input MCP AGENTS.md (captures `screenshot_file_path`, clics helper,
  backdrop) a encore protégé la run ; les probes octet-identiques doivent être labellisées
  honnêtement dès la capture (leçon R7/S3).

## Decision records

Proposées (headless — aucune écriture sans approbation humaine ; restent des propositions tracées ici) :
- **DR-R1** — « démo hitl agent-menée sur instance dédiée sous mandat global » : l'agent pose les
  gestes « de Gilles » (switch, recherche, décisions V8) sur instance dédiée jamais celle de
  Gilles, evidence datée captures+ledger. Proposée comme record (réutilisable pour futures hitl).
- **DR-R2** — « formulation exacte de la preuve zéro émission » (R4/EC1) : preuves live = ledger +
  refus honnête ; refus typé niveau 2 pincé par tests ; silence log ≠ preuve. Proposée comme record.
Aucune écrite dans l'arbre ce run (règle Phase 5).

## Acceptance verdict

**accepted-with-open-items** — critères déclarés (epic file : Requirements E13-REQ-01/02/04 +
Done when 6/6 cochées avec références de preuve, section Clôture du fichier epic). Evidence :
triage logs S1-S3 (aucun finding high ouvert), revue visuelle S2 au terme (captures dans le plan,
Done when case 5), preuve hitl S3 au terme (Done when cases 1-4), zéro émission reformulé
honnêtement (case 1 + R4), zéro télémétrie (case 6, S1 + S3). `pending_tickets` vide ⇒ verdict
machine autorisé. Open items nommés : R1, R2, R3, R5, R6 (+ R7 ergonomie). Pas de rejet : aucun
critère échoué, aucun finding bloquant ouvert.

## Open questions

- **OQ-1** — Gilles prend-il la surface inline du champ URL SearXNG en Réglages ? (follow-up trivial
  si oui : rendu + tests ; persistance/miroir/identité existent.)
- **OQ-2** — le blocage sortant externe côté process app (R2) est-il propre à cette machine/session ?
  Change la preuve future du fetcher externe live.
- **OQ-3** — l'anchoring modèle (R1) mérite-t-il un garde-fou produit (re-vérification de la liste
  d'outils au tour) ou reste-t-il une note de prompting ?

## Assumptions

- Référence epic résolue par folder explicite via `tickets.py status` (headless, mandat global
  Gilles 2026-12-26 « enchaîne… ne me pose aucune question »).
- `pending_tickets` vide (3/3 done) — aucun ticket accepté « par-dessus ».
- Verdict machine rendu sans décision humaine (mandat) ; les items proposés (AI-R1..R7, DR-R1/R2)
  restent des propositions, non appliquées ni écrites comme records.
- Rétro précédente identifiée au folder sibling `epic-mcp-stdio` (E12) ; AI-2 y marqué ouvert (hors
  périmètre E13).
- Les findings S1 medium listés au triage S1 sont fixés (commit `187a995`) et donc clos ; seuls les
  defer/accept survivent comme open items.