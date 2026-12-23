# Evidence — E09 S3 « Démo concurrence : Gilles lance deux sessions de front, annule l'une »

**Story** : `tickets/initiative-tool-loop-flows/tickets/epic-gestionnaire-sessions-annulation/tickets/story-demo-concurrence-gilles-lance-deux-sessions-de-front-annule.md` (E09-REQ-13, INV-1/2/3)
**Plan** : `…-annule-plan.md` — route `full`, review `thorough`, baseline `c8fe592f9e58d22a7ca48ee797db26a168c18bee`
**Run** : run principal 2026-12-23 23:11 → 2026-12-24 00:25 (Europe/Paris) ; la tentative 1 (17:2x) est un résidu de handoff archivé dans `premiere-tentative-racine-vide/`. Zéro code ; zéro changement de config (`config-avant.toml` == `config-apres.toml`).
**Instance dédiée** : pid 315154, `target/debug/bmad-ui /home/gilles/Documents/ProjetsAI/BMAD-UX`, fenêtre 785694249 (origine écran (353,216), 1280×800). SIGTERM propre 00:25:1x après toutes les captures. L'instance de Gilles n'a jamais été pilotée par MCP (elle a subi indirectement le bug racine-vide en t1, fermée avant le run — F-DEMO-01).
**Modèle réel** : `qwen4-35b-a3b` @ `http://100.122.213.77:1234/v1` (`tools:true` vérifié).
**Mandat** : option A approuvée par Gilles (« je suis ta recommandation » : prompts prose seule au moment de l'annulation, aucun changement de config, aucun code), puis « Non, je veux que ce soit entièrement autonome. » — chorégraphie et replis à moi ; l'acceptation finale (`built`) lui revient seul.

## Voie MCP (règles établies empiriquement ce soir, finding F-DEMO-03)

- `click` cassé (« Invalid URL ») → **drag à distance nulle = clic effectif**.
- Clavier portail effectif ; `type_text` refuse U+003C/U+003E et exige un clic composeur explicite (focus fenêtre ≠ focus champ, F-DEMO-06).
- Un geste juste après un autre geste est avalé ~50 % ; **fiable après une capture screenshot** → chaque geste porte `screenshot_after`/`screenshot_file_path` comme ancrage du suivant.
- Round-trip agent ≈ 4–20 s/appel (screenshot inclus) sur t14–t18 ; ≈ 12–20 s/geste sur t4a–t9 (F-DEMO-04) — les deux fourchettes coexistent selon la charge serveur et la taille des frappes ; c'est cette latence qui fait échouer la danse croisée (F-DEMO-04/-10).
- `gnome-screenshot` inutilisable (Shell GNOME absent, fallback X11 cassé en Wayland) → la capture MCP est l'unique voie.

## Déroulé des tentatives (résumé ; détail daté au Plan Change Log)

| # | Heure | Scénario | Issue |
|---|-------|----------|-------|
| 1 | 17:2x | racine vide au lancement sans argv[1] | F-DEMO-01 ; archive `premiere-tentative-racine-vide/` |
| 2–3 | 23:1x | INV-1 (boot+nav), gate budget | F-DEMO-02 ; captures 00–07+09 racine ; `tentative2-gate-budget/` |
| 4a–4b | 23:11–23:31 | B refuse le récap V6 (garde-fou honnêteté, F-DEMO-07) puis cède ; fenêtres 44–77 s < distance danse 70–160 s | manquées (F-DEMO-04) ; `08b`, `08c` |
| 5 | 23:32–23:37 | A d'abord (77 s max), B 8 énoncés (52 s) | manquées |
| 6–8 | 23:38–23:41 | annulation SOLO, clic au 2ᵉ/3ᵉ appel | fenêtres 43/21/12 s < latence clic 15–20 s ; **aucun `turn_abort`** |
| 9 | 23:42 | bloc groupé, composeur non cliqué | F-DEMO-06 ; no-op |
| 23:45 | — | options (i)/(iii) remises à Gilles | **remplacées** par le mandat « entièrement autonome » (rectification au Change Log ; option (ii) non approuvée) |
| 10–12 | 23:47–00:0x | chorégraphie B→A→clic (danse dense, ancrages captures) | fenêtres manquées à chaque fois ; `09-cross`/`10-cross`, `cross2`, `cross3` |
| 13 | avant 00:07 | Relier pendant un tour | **bug relink mid-stream** : panneau en Repos, Envoyer désactivé, pas de « ■ Arrêter » (F-DEMO-09, `09-cross4`) → chorégraphie repensée (A idle au relink) |
| 14 | 00:07–00:08 | B-12 énoncés puis A-14 v2, clic Arrêter à +2 s | **cross au niveau ledger** : A `turn_abort` 00:08:26 pendant que B streame ; B `turn_done` 00:08:31 (12 021 tok) après l'abort, aucun abort côté B. `texte_recu: 0` → pas de partiel → **pas de K3a à l'écran** (capture `10-cross5` : composer Repos, fil intact) |
| 15 | 00:14–00:16 | + capture de contrôle du partiel avant clic | A-way refus court 10 s (1 688 tok) achevé avant le contrôle ; B-16 = 32 s avec `prompt: 2157` → **compactage a supprimé l'historique ancré** (F-DEMO-11) ; double manqué ; **pas de clic « ■ Arrêter » en t15** (tour achevé avant le contrôle du partiel — aucune capture `10-cross6` n'a jamais existé, finding E1 de la revue step-04 corrigé ici) |
| 16 | 00:18–00:21 | voie 2 (checklist trace par énoncé) proposée par le modèle lui-même | fenêtres 34 s (B) / 32 s (A) < Δ choré 91 s ; clics après turn_done ; aucun abort |
| 17 | 00:22 | renvoi verbatim du prompt A | fatigue : fenêtre 14 s (2 563 tok) ; clic trop tard (captures `09-cross8`/`10-cross8` : bouton présent puis tour achevé) |
| 18 | 00:23–00:24 | nouvelle formulation extra-long + double file de clics | fenêtre 20 s (3 557 tok) ; les deux clics hors fenêtre ; **arrêt des essais live** (cap dépassé, rapport honnête) |
| fin | 00:24–00:25 | danse finale : B intact, dots post-annulation ; SIGTERM ; relecture ledgers | `11-b-intact.png`, `12-dots-apres-annulation.png`, `relecture-ledgers.txt` |

## Captures

- Racine (tentatives 1–3) : `00-boot.png`, `01-sessions-inv1.png`, `02-documents-inv1.png`, `03-message-prose-a-saisi.png`, `04-tour-prose-a-streaming.png`, `05-dots-a-prose-pulse.png`, `06-reprise-b-chat.png`, `07-message-prose-b-saisi.png`, `09-avant-arret-a.png`, `route-verification.png`, `inv1-listings.txt`, `chat-avant-demo.txt`, `harnais-build.txt`, `harnais-test.txt`.
- `tentative4/` (chemins relatifs à ce dossier) : `08b`, `08c` (dots ACCENT ×2 + dot rail pulsé, INV-2) ; `09-cross`→`10-cross5` (série avant/après t10–t14) ; `09-cross6` (t15 — **pas de `10-cross6`** : aucun clic « ■ Arrêter » en t15) ; `09-cross7`/`10-cross7` (t16) ; `09-cross8`/`10-cross8` (t17) ; `09-cross9`/`10-cross9` (t18) ; `11-b-intact.png` (fil B intact post-run) ; `12-dots-apres-annulation.png` (deux dots ACCENT post-annulation, AD-5) ; `tmp-15-01b-roster-hd.png` (roster lisible : dots A/B ACCENT, autres verts/FAINT) ; `relecture-ledgers.txt` ; `manifest-cloture.txt` (sha256 de clôture) ; prompts `prompt-t15-a/b`, `prompt-t16-a/b`, `prompt-t18-a` (+ anciens `prompt-a/b-e09s3.txt`).
- `tentative4/essais-intermediaires/` (37 fichiers, archivés à la clôture step-04) : intermédiaires t3/t5 (`tmp-anchor*`, `tmp-verify-sessions-t3*`, captures 23:33–23:34) + intermédiaires t10–t18 (`tmp-15-*` sauf roster-hd, `tmp-16-*`, `tmp-17-*`, `tmp-18-*`, `tmp-19-01-rail`) + `tmp-b-send-cross5.png` (envoi B de t14) + `tmp-check-0012.png`.
- `premiere-tentative-racine-vide/`, `tentative2-gate-budget/` : archives t1–t3.

## Prouvé live (avec preuve)

- **INV-1** : listings boot + navigation inchangés (`inv1-listings.txt`, t2/t3) ; zéro ligne modèle au boot.
- **INV-2 / dots multiples sur preuve** : `08c` et `tmp-15-01b-roster-hd.png` — un dot ACCENT par ligne vivante (A ad72, B 838a), dots verts (terminées) / FAINT (non clôturées) ailleurs ; dot rail pulsé + badge.
- **Annulation acquittée au niveau moteur** : t14 — `turn_abort` (texte_recu: 0) 00:08:26 sur A, pendant que B streame ; composer de A rendu actif (phase Repos) ; mécanique K3a/partiel couverte par code+tests (`chat.rs` `annulation_partiel_conserve`, `lib.rs` `acquitter_annulation`) mais **pas capturée à l'écran** (voir ci-dessous).
- **L'autre continue** : t14–t16 — trois `turn_done` de B après l'abort de A (00:08:31, 00:15:23, 00:19:31), fil et ledger B intacts, aucun `turn_abort` côté B ; `11-b-intact.png`.
- **Badge/roster en plein stream** : comptes de lignes qui montent pendant un tour (B 20→22→24→26 messages, t4a).
- **Relier à zéro appel moteur** : relink panneau sans ligne ledger (t4a–t18) ; bug relink mid-stream isolé (F-DEMO-09).
- **INV-3 / cloisonnement** : `relecture-ledgers.txt` — deux fichiers JSONL distincts, `v:1` partout, 12 couples tool_call/tool_result côté B (histoire E08-S5), `turn_abort` uniquement côté A.
- **Dots post-annulation** : `12-dots-apres-annulation.png` — les deux dots restent ACCENT après l'annulation (AD-5 : l'annulation acquitte un tour, pas une session ; handle encore ouverte, INV-2).

## Non prouvé à l'écran (honnêtement)

- **K3a « Réponse interrompue à ta demande. » + partiel préservé sur l'annulée, dans le même geste que « l'autre streame »** : aucun `turn_abort` avec `texte_recu > 0` n'a atterri en 18 tentatives. Causes racines datées (F-DEMO-04/-10/-11) : fenêtres de tours modèle 10–77 s **et décroissantes avec la fatigue de répétition** (23:16–23:41 : 38–77 s ; 00:14–00:24 : 10–34 s) contre un round-trip de clic de 10–25 s ; Δ chorégraphie croisée 55–102 s contre des fenêtres B ≤ 62 s ; bug relink mid-stream interdisant l'ordre inversé ; aucun raccourci clavier d'annulation. La mécanique reste couverte par la suite testée existante (S1/S2) — ce dossier est une preuve live, il ne fabrique rien.
- **Astuce V9 au survol** : non atteignable en pointeur MCP (limite consignée, précédent S2/F-DEMO-08) ; dots + badge prouvés à la place.
- **K0** : absente en tentative 2 (F-DEMO-08).

## Observations datées additions (post-run)

- **Compactage ↔ fenêtre** (F-DEMO-11) : plus le prompt neuf est long et plus le ledger grossit, moins l'historique ancré est conservé (`prompt` mesuré : 10 197 tok en t14 → 2 157 en t15 → 7 071 en t16 → 8 071 en t17 → 10 373 en t18) ; le modèle, privé de source, refuse (« préambule honnêteté ») et ses fenêtres s'effondrent. Corrélation observée, pas une loi.
- **Fatigue de répétition** : renvoi verbatim → réponse courte assumée par le modèle (« votre message est un renvoi verbatim… rien n'a changé », t17).
- **SIGTERM sur handles idles** : aucune ligne `session_end` écrite après l'arrêt de l'instance 315154 ; la trace `session_end raison app_exit` de B porte ts 17:30:45 (arrêt précédent, instance 183469). Observation, pas une déviation actée : le « relâchement propre » du contrat (13) ne couvre pas forcément SIGTERM.
- **Garde-fou d'honnêteté = comportement, pas défaut** (F-DEMO-07) : refus étiquetés « confirmation de l'opérateur, non vérifié par lecture » ; voie 2 (checklist trace par énoncé) acceptée et développée quand offered par le modèle lui-même.

## Rien de fabriqué

Chaque capture citée existe sur disque ; chaque ligne de ledger citée provient des fichiers `_bmad-output/chat/20261223-231220-ad72.jsonl` (A, 51 lignes) et `20261223-143341-838a.jsonl` (B, 89 lignes) ; les ts cités sont ceux des lignes ; les ts d'envoi de chaque prompt sont ceux des lignes user du Change Log. Les tentatives manquées sont consignées comme telles. À la clôture : `tentative4/manifest-cloture.txt` fixe le sha256 de chaque fichier d'évidence (commande reproductible en en-tête du manifeste). Commande zéro-code reproductible : `git diff c8fe592f9e58d22a7ca48ee797db26a168c18bee -- . ':(exclude)_bmad-output'` = 0 ligne.