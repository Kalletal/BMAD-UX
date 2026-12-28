---
title: 'Le parser de config strippe les guillemets — URL chargée invalide, round-trip Réglages réparé'
type: bugfix
ticket: '5'
created: '2026-12-28'
status: built
baseline_revision: '6c459df1fa5aaf2ccb5c2bf8af07d85ed9f84e71'
route: oneshot
route_source: auto
risk: low
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - _bmad-output/backlog/bug-parser-config-guillemets-url-invalide.md
  - bmad-ui/src/reglages.rs
  - _bmad-output/evidence-e08-s4-approbation/README.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** BUG-01, BUG-02, BUG-03, BUG-04 — AC EARS du ticket backlog 5 (le ticket ne porte ni `covers` REQ/CAP/FR, ni `invariants` INV-N, ni OKR ; ses AC font foi).

**Problem:** Le parser plat de `~/.config/bma-studio/config.toml` lit les valeurs littéralement : une config écrite avec guillemets (idiome TOML — le fichier porte l'extension `.toml`) charge `url = "http://…"` guillemets compris → URL invalide → « LM Studio semble éteint » sans aucune connexion TCP, et l'édition du champ URL en Réglages persiste la valeur corrompue (round-trip cassé, finding F4 revue visuelle E08 S4). Vérifié à l'investigation : le serializer n'a JAMAIS quoté les valeurs (`git show 5fab0f6` → HEAD : écriture brute) — l'asymétrie réelle est « fichier écrit à la main quoté vs parser littéral » (triage 2026-12-26 ; test E13 S2 `url_searxng_aller_retour` : identité brute→brut déjà pincée, ce bug = « correctif séparé »).

**Approach:** Strip défensif au parse d'UNE paire de guillemets identiques environnants (`"…"` ou `'…'`), appliqué uniformément aux valeurs scalaires après trim — même pattern que `memoire_projet::strip_guillemets` (precedEstablished 2026-12-27, même format plat, même esprit EDGE_CORRUPT_FILE). L'écriture reste brute (jamais citée). Test de régression round-trip qui échoue sans le correctif.

**AC (verbatim du ticket) :**
- BUG-01 — WHEN une config écrite entre guillemets est chargée, THEN la valeur lue shall être identique à la valeur écrite, sans guillemets littéraux.
- BUG-02 — WHEN Gilles édite le champ URL en Réglages et recharge l'app, THEN la valeur persistée shall être strictement identique à la valeur saisie.
- BUG-03 — WHEN la suite de tests tourne, THEN un test round-trip (écriture → relecture) shall échouer sans le correctif et passer avec.
- BUG-04 — WHEN une config existante non quotée est chargée, THEN le comportement livré shall rester inchangé.

</frozen-after-approval>

## Implementation Notes

Route oneshot : correctif borné (~15 lignes de code + tests, un seul fichier `bmad-ui/src/reglages.rs`, precedent direct `memoire_projet::strip_guillemets`), risque low (config réelle de Gilles mesurée 2026-12-28 : non quotée → strip no-op sur son fichier actuel), revue thorough de toute façon pincée par l'invocation.

Observation consignée HORS périmètre ticket (context du ticket = `reglages.rs` uniquement) : `bmad-engine/src/gate.rs::lire_config_plate` lit le même `config.toml` en LECTURE seule (binaire gate-capacité) sans strip — même famille de bug côté engine. Pas de scope creep : follow-up proposé à Gilles en rapport final (ticket backlog dédié si voulu).

2026-12-28 — implémentation : `strip_guillemets` ajouté dans `reglages.rs` (identique à `memoire_projet::strip_guillemets`, duplication volontaire documentée), appliqué uniformément dans `parser` après trim avant le match ; doc du parser mise à jour. Strip UNIFORME (pas seulement les clés string) : `timeout_s = "45"` → 45, `searxng = "1"` →true — mêmes domaines de repli ensuite (0 toujours refusé). Les lignes `mcp_serveur = {json}` ne sont jamais touchées (valeur commençant par `{` → no-op). Limite acceptée et documentée au helper : une valeur elle-même enveloppée des mêmes guillemets est indissociable d'une chaîne quotée en format plat (alternative rejetée : citation à l'écriture + escaping = changement du contrat documenté `config.toml`, precedent memoire_projet « l'écriture n'quote JAMAIS » + identité brute→brut pincée E13 S2).

Preuve BUG-03 exécutée : strip retiré temporairement → exactement les 3 nouveaux tests ÉCHOUENT (290 existants verts) ; fix restauré → 293/0 vert, 0 warning.

2026-12-28 — patches de revue thorough (4 lenses Bionic indépendantes, voir Review Triage Log) : newlines de fin (plan + README preuves), commande Verification `|| true`, doc périmée `memoire_projet.rs` réécrite (clause guillemets fausse depuis ce correctif), couverture tests ajoutée (guillemets mixés, garde BUG-04 complète `parse(serialiser(défaut)).est_defaut()`, test `mcp_serveur_json_intouché_par_strip`) → 294/0 vert. Defers consignés à `deferred-work.md` : limites TOML du format plat (commentaires en ligne, échappements internes) + lecteur frère `gate.rs::lire_config_plate`.

Artefacts UX lus avant fix (règle repo `regle-mockups-desc-reference-tous-tickets`) : EXPERIENCE.md l.23 (surface Réglages = fenêtre flottante, onglets Serveur d'inférence/Serveurs MCP, bandeau regfloat.png) — le comp et EXPERIENCE.md sont SILENCIEUX sur le chargement d'une config quotée (détail parser, pas de surface visuelle dédiée) ; le trou se conforme aux AC du ticket + precedent memoire_projet, rien n'est inventé. Aucun mockup HTML Réglages n'existe dans `prototypes/bmad-studio-native/mockups/`.

## Plan Change Log

## Review Triage Log

2026-12-28 — thorough, 4 lenses en sessions Bionic indépendantes (blind-hunter N=5→9 findings ; edge-case-hunter 2 ; verification-gap 1 ; intent-alignment descriptif). Diff : `_bmad-output/.tmp-build/bug5-review-change.diff` (16,7 ko).

- BH-F1 captures preuves absentes du diff — **false** : captures sur disque (01→04, `_bmad-output/evidence-bug-parser-guillemets/`), committées avec la slice ; le diff ne portait que le README (`git add -N` sur les fichiers texte).
- BH-F2 newlines de fin manquantes (plan + README) — **low → patch** : causé par ce changement ; corrigé (`sed '$a\'`).
- BH-F3 sections plan vides / status in-progress / lenses_ran [] — **false** : step-oneshot les remplit au finalize ; la lens avait lu le plan en cours de revue (cette entrée EST le remplissage).
- BH-F4 guillemets mixés non testés — **low → patch** : assert ajouté dans `strip_guillemets_limites_defensives` (`"x'` → littéral).
- BH-F5 no-op `mcp_serveur` seulement prose — **low → patch** : nouveau test `mcp_serveur_json_intouché_par_strip`.
- BH-F6 commentaires en ligne après valeur quotée — **false** non-régression (format plat jamais supporté les commentaires en ligne ; identique avant/après ; un strip qui les attraperait corromprait les URLs fragment `#`) → defer (groupe C avec F7).
- BH-F7 échappements internes non traités — **false** non-régression (famille format plat préexistante) → defer (même cause racine que F6).
- BH-F8 `grep -c` sort 1 sur compteur nul — **low → patch** : ligne Verification du plan corrigée (`|| true`, expected `0`).
- BH-F9 garde BUG-04 complète absente — **low → patch** : assert ajouté (`parse(serialiser(défaut)).est_defaut()`).
- EC-E1 pas de re-trim après strip — **false** : un re-trim briserait la sémantique string à espaces internes pincée (`cle_api = " sk "` → `" sk "`, chaîne TOML + test pincé) ; scalaires typés quotés avec espaces internes retombent sur le défaut EXACTEMENT comme avant le changement (design EDGE_CORRUPT_FILE, pas de régression).
- EC-E2 guillemets non-ASCII («», smart) non strippés — **false** : pas des délimiteurs de chaîne TOML (TOML = `"`/`'` seulement) → hors famille du ticket ; contrat ASCII documenté par les exemples ; precedent `memoire_projet` identique.
- VG-V1 doc module `memoire_projet.rs` périmée (« cite les valeurs / ne strippe pas ») — **low → patch** : clauses rendues fausses par ce changement ; commentaire réécrit (note historique conservée) ; la décision de conception tient sur sa troisième raison (`enregistrer()` réécrirait `config.toml` sans le champ root).
- IA-1 surface BUG-02 (Réglages + redémarrage) prouvée narrativement, pas exercée par le diff — **false** actionnable : preuve live (captures 02→04 + grep disque) ; idiome de test du repo = fonctionnel (pas de harnais egui UI).
- IA-2 lecteur frère `gate.rs::lire_config_plate` (R1b) — **defer** : entrée `deferred-work.md` (follow-up déjà consigné au plan).
- IA-3 lecture identité R3 / IA-4 strip uniforme R2b vs R2a — **false** sans action : lectures cohérentes, le diff suit la wording Approach de l'intent.

Groupes : A (BH-F2+F8+VG-V1) patch hygiène/docs ; B (BH-F4+F5+F9) patch tests ; C (BH-F6+F7) defer limites format plat ; D (IA-2) defer gate.rs. False : BH-F1, BH-F3, EC-E1, EC-E2, IA-1, IA-3, IA-4.

## Verification

**Commands:**
- `cargo test -p bmad-ui` -- expected: 0 failed, dont les nouveaux tests de régression guillemets (échoueraient sans le correctif) et les tests existants de round-trip (`aller_retour_persistance`, `url_searxng_aller_retour`, `serveurs_mcp_persistance_aller_retour`) toujours verts (BUG-04).
- `cargo build -p bmad-ui 2>&1 | grep -c "^warning" || true` -- expected: `0` (discipline zéro-warning du repo ; le `|| true` neutralise le code de sortie 1 de `grep -c` sur compteur nul).

**Manual checks:**
- Revue visuelle AGENTS.md : lancer l'app avec un `XDG_CONFIG_HOME` isolé contenant une config QUOTÉE (`url = "http://127.0.0.1:1234/v1"`) → ouvrir Réglages → le champ URL affiche la valeur SANS guillemets ; captures avant/après dans `_bmad-output/evidence-bug-parser-guillemets/`. Config non quotée identique en contrôle (BUG-04 live).
