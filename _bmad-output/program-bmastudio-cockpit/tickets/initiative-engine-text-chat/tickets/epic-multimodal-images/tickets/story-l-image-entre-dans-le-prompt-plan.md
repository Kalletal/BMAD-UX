---
title: "L'image entre dans le prompt"
type: feature
ticket: '2'
created: '2026-12-29'
status: built
baseline_revision: 'd0762e7'
route: full
route_source: auto
risk: high
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context:
  - bmad-core/src/wire.rs
  - bmad-core/src/ledger.rs
  - bmad-engine/src/lib.rs
  - bmad-ui/src/chat.rs
  - bmad-ui/src/main.rs
  - bmad-ui/src/rail.rs
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-multimodal-images/arch-epic-multimodal-images/arch-epic-multimodal-images.md
  - _bmad-output/program-bmastudio-cockpit/tickets/initiative-engine-text-chat/tickets/epic-multimodal-images/ux-epic-multimodal-images/ux-epic-multimodal-images.md
  - _bmad-output/prototypes/bmad-studio-native/mockups/chat-image-attachment.html
  - _bmad-output/prototypes/bmad-studio/DESIGN.md
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-03, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, INV-1, INV-2, INV-4

**Problem:** Le composer est un `TextEdit` texte seul : coller ou joindre une image est impossible, le wire et le ledger v1 ne portent que des chaînes, et l'image ne peut ni partir au modèle ni être relue depuis le ledger.

**Approach:** Remplacer le composer par un éditeur riche à segments (texte + vignettes inline 32×32 à la position du curseur, ordre d'insertion = ordre des parts), brancher les parts sur `MessageWire` (texte seul byte-identique), stocker les images par référence sous `_bmad-output/chat/<session-id>/` au ledger v2 (moteur seul writer), relire les références au disque avec ligne muted honnête si absente, et refuser avant envoi au budget, la vidéo et l'absence de preuve de vision.

## Boundaries & Constraints

**Always:** INV-1 — seul `bmad-engine` écrit le ledger et copie les images ; l'UI ne fait que proposer un envoi. INV-2 — sans verdict `vision: true` pour le modèle courant, aucune insertion (bouton désactivé, ligne muted E06 sur tentative). INV-4 — la suppression d'une conversation retire ledger ET dossier d'images ensemble, confinée au `session_id` courant. REQ-03 — un message sans image se sérialise exactement comme aujourd'hui (wire et ledger). Panneau chat inchangé (720 × min(600, 84vh), radius 14, pas de face-pop) ; croissance vers le haut jusqu'à 6 lignes ≈ 150 px puis scroll interne.

**Never:** pas de vidéo (AD-40, ligne muted « Les vidéos ne passent pas encore… »), pas de génération d'images, pas d'insertion sans preuve de vision, pas de base64 inline dans le ledger, pas de modification du chemin texte seul (streaming, annulation, compactage), pas de nouvel client réseau, pas de décision de vision depuis `capabilities.image`.

**Décisions (Gilles, 2026-12-29) :** (1) formats PNG + JPEG + WebP, cap 16 MiB par image ; (2) coût budget fixe de 1024 tokens par image (avant facteur de sécurité), compté dans `est_message` et dans le refus UI avant envoi ; (3) bouton joindre via `rfd 0.17.2` (dialogue natif de fichier) + collage Ctrl+V ; (4) référence d'image `<sha256-hex>.<ext>` sous `_bmad-output/chat/<session-id>/` (crate `sha2` promue dans `bmad-engine`) ; (5) la ligne muted presse-papiers ne s'affiche que si le collage n'a produit ni texte ni image — un collage texte ou image réussi reste silencieux, jamais de vignette factice.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01 | Insertion à la position du curseur | Vision prouvée, bouton joindre ou collage | Vignette inline 32×32 insérée au curseur, flux conservé | Sans preuve : bouton désactivé, ligne muted E06 |
| REQ-02 | Ordre conservé | Deux images à des positions différentes | Bulle et ledger relisent dans l'ordre d'insertion | — |
| REQ-03 | Texte seul | Message sans image | Sérialisation wire et ledger byte-identique à aujourd'hui | — |
| REQ-05 | Stockage par référence | Envoi avec image | Fichier sous `_bmad-output/chat/<session-id>/<ref>`, ligne ledger en parts avec référence seule, jamais inline | Échec de copie : le tour ne démarre pas, aucune ligne partielle |
| REQ-06 | Relecture par référence | Ouverture d'une conversation au ledger v2 | Vignettes relues depuis le disque, max 240 px haut, max-width 78 % | Référence absente : ligne muted « Image jointe perdue — la conversation reste lisible. », jamais de vignette cassée |
| REQ-07 | Budget dépassé | Images + texte au-dessus du budget du tier | Envoi refusé avant départ, flux conservé, ligne muted budget (wording UX) | Jamais d'envoi tronqué |
| REQ-08 | Vidéo | Vidéo collée ou déposée | Ligne muted « Les vidéos ne passent pas encore — colle ton texte, ou décris ce que tu voulais montrer. » | Aucune vignette factice |
| REQ-09 | Suppression conjointe | Confirmation d'effacement | Ledger et dossier d'images du `session_id` courant disparaissent ensemble | Erreur autre que NotFound : avortement honnête |
| REQ-10 | Collage texte et image | Ctrl+V avec texte + image, vision prouvée | Texte inséré nativement et image au curseur | Presse-papiers sans image : pas de vignette factice ; collage non textuel avéré sans image insérée : ligne muted |
| INV-2 | Sans preuve | Tentative d'insertion, verdict absent / `vision: false` | Insertion refusée, ligne muted E06 | — |

</frozen-after-approval>

## Code Map

- `bmad-core/src/wire.rs:20-50` — `MessageWire.content: String`, constructeurs `user`/`assistant`/`assistant_outils`/`tool_result` ; test garde `requete_tour_sans_tools_byte_identique_e06` (:466-486). Devenir `ContenuWire` untagged (string ou parts `[{type:"text"},{type:"image_url",{url:"data:…"}}]`) + `user_parts()` ; helper d'extraction du texte pour les lectures `.content` existantes.
- `bmad-core/src/ledger.rs:17,42` — `VERSION: u8 = 1`, `Details::Message.contenu: String` ; `lire_lignes`/`relire_fil` (:331+) parsers défensifs sur `serde_json::Value`. Ledger v2 : `contenu` string OU parts `[{type:"text"},{type:"image",ref}]`, ligne image en `v: 2` ; `relire_fil` expose texte + références d'images.
- `bmad-engine/src/lib.rs:920-1019` — `preparer_envoi` : naissance du handle, `MessageWire::user`, écriture `Details::Message` ; `:828` `charger_historique` (reconstruction depuis lignes `message`) ; `:106,158` `EngineCommand::Envoyer { texte: Option<String> }` ; `:1073` `est_message` / `:1646` refus budget `CauseEchec::ErreurFlux{code:"budget"}` ; `:52` `BUDGET_TOKENS = 16_384`. Images : copie sous `_bmad-output/chat/<session-id>/` AVANT le tour, refus si copie échoue.
- `bmad-engine/src/gate.rs:349,713-729` — précédent parts via `serde_json::Value` + `tour_unique_json` (data-URL) ; ne pas toucher le probe vision de la 4.1.
- `bmad-ui/src/chat.rs:284` `EtatChat.composer: String` ; `:916` `peindre_chat(..., vision_prouvee)` ; `:1688` `peindre_composer` (seul site `TextEdit`, :1757, `Id::new("chat_composer")`, Enter :1729-1751, `envoyer()` :1842) ; `:56` `W_COLLAGE_MUTE`, garde `collage_a_surveiller()` :912 ; `:657-690` `hauteur_composer`/`lignes_vues` ; `:1306` `peindre_fil`, `:1383` `peindre_bulle`, `:443` `appliquer_relecture` (dead_code, aucun producteur vivant).
- `bmad-ui/src/main.rs:970-1033` — `chemin_ledger_conversation` / `effacer_ledger_courant` / `effacer_conversation_confirmee` (suppression actuelle : fichier seul) ; `:2356` calcul `vision_prouvee` filtré sur le modèle courant ; `GestesChat` → `EngineCommand::Envoyer`.
- `bmad-ui/src/rail.rs:1154-1190` — unpack `chat_args` → `peindre_chat`.
- `bmad-ui/Cargo.toml:12-17,30` — `eframe 0.31` (wgpu/x11/wayland, pas de `wayland-data-control`), `image 0.25` png/jpeg déjà promue ; aucun crate de dialogue de fichier. Précédent vignette : `bmad-ui/src/documents_view.rs` (`charger_apercu_image`, cap 16 MiB, sniff magic-bytes).
- `bmad-ui/src/reglages.rs:1503` — `vision_prouvee(Option<&Verdict>)` (4.1, réutiliser tel quel).

## Tasks & Acceptance

**Execution:**
- [x] `bmad-core/src/wire.rs` — `ContenuWire` untagged (string = texte seul, parts = image) + `user_parts()` + extraction de texte ; tests byte-identiques texte seul et forme parts. — AD-37, REQ-03.
- [x] `bmad-core/src/ledger.rs` — `contenu` string ou parts par référence, `v: 2` sur les lignes image, `relire_fil` avec références ; tests v1 relu, v2 parts, ligne corrompue écartée. — REQ-05/06.
- [x] `bmad-engine/src/lib.rs` — `Envoyer` accepte des parts (texte + images en ordre) ; copie des images sous `_bmad-output/chat/<session-id>/<ref>` avant envoi (échec = tour non démarré) ; `charger_historique` reconstruit les parts ; coût image dans `est_message` ; tests intégration (ordre, référence, copie échouée). — REQ-01/02/05/07, INV-1.
- [x] `bmad-ui/src/chat.rs` — modèle de document à segments + éditeur riche remplaçant `TextEdit` (vignettes 32×32, Backspace juste après, ✕ au survol, Entrée/Maj+Entrée inchangés, croissance 6 lignes puis scroll, bouton joindre à gauche, désactivé pendant streaming et sans preuve) ; collage image via presse-papiers, dépôt de fichiers, refus vidéo ; envoi image-seule autorisé ; bulle utilisateur avec vignettes inline. — REQ-01/02/08/10, UX.
- [x] `bmad-ui/src/chat.rs` + `bmad-ui/src/main.rs` + `bmad-ui/src/rail.rs` — budget avant envoi (ligne muted UX, flux conservé) ; relecture par référence (vignette ou ligne muted) ; suppression conjointe ledger + dossier d'images. — REQ-06/07/09.
- [x] `bmad-ui/Cargo.toml` (+ `bmad-engine/Cargo.toml` si hash) — lecture d'image au presse-papiers (`wayland-data-control`) et dialogue de fichier pour le bouton joindre, selon les décisions Open Questions. — AD-41.
- [ ] Tests — couvrir la matrice I/O : ordre d'insertion, texte seul inchangé, budget, vidéo, référence absente, suppression conjointe, collage sans image.

**Acceptance Criteria:**
- REQ-01: WHEN vision prouvée et bouton ou collage, the system shall insérer la vignette à la position du curseur.
- REQ-02: WHEN deux images insérées à des positions différentes, the system shall les transmettre, les bullever et les relire dans l'ordre d'insertion.
- REQ-03: WHEN un message sans image est envoyé, the system shall le sérialiser byte-identiquement à aujourd'hui (wire et ledger).
- REQ-05: WHEN une image est envoyée, the system shall la stocker par référence sous `_bmad-output/chat/` et jamais inline au ledger.
- REQ-06: WHEN une référence d'image est absente à la relecture, the system shall afficher la ligne muted et jamais une vignette cassée.
- REQ-07: WHEN les images feraient dépasser le budget du tier, the system shall refuser l'envoi avant départ avec la ligne muted budget.
- REQ-08: WHEN une vidéo est collée ou déposée, the system shall afficher la ligne muted vidéo.
- REQ-09: WHEN la conversation est supprimée, the system shall retirer le ledger et son dossier d'images ensemble.
- REQ-10: WHEN Ctrl+V porte texte et image avec vision prouvée, the system shall insérer le texte nativement et l'image au curseur.
- INV-2: WHEN la vision n'est pas prouvée, the system shall désactiver l'insertion et afficher la ligne muted E06 sur tentative.

## Implementation Notes

- Vérification visuelle reprise (2026-12-29, à la demande de Gilles) : helper stdio `/tmp/cu.sh` — lancement, siège Clio, ouverture du chat, saisie texte (« Salut » entré, bouton Envoyer actif) prouvés en captures. La première passe a trouvé 3 défauts réels, corrigés ici : (1) bouton joindre invisible — glyphe emoji en tofu ET dessin recouvert par le remplissage du champ ; (2) son `interact` recouvert par l'allocation du champ (clic mort) ; (3) focus demandé sur l'`Id` mort `chat_composer` alors que les segments portent `chat_composer_seg` — le premier segment reprend l'`Id` `chat_composer`. Après correctif : bouton visible (icône au trait, `_bmad-output/evidence-4.2-image-prompt/02-chat-composer-bouton-visible.png`) et clic sans preuve de vision → ligne muted E06 affichée (`03-bouton-sans-preuve-ligne-muted.png`, INV-2 prouvé en live). Insertion avec preuve NON prouvée en live : aucun serveur modèle sur `localhost:1234` — un verdict `vision: true` fabriqué serait un faux vert (INV-2) ; il reste un run du gate contre un modèle vision vivant.
- Audit matrice step-03 (2026-12-29) : `cargo test --workspace` vert (16 suites). Noyau wire/ledger/moteur vérifié au diff. Écarts à traiter en revue : (1) `appliquer_relecture` marque toutes les images relues `images_perdues` — jamais de vignette depuis le disque (REQ-06 partiel) ; (2) curseur au niveau segment, pas caractère (REQ-01 partiel) ; (3) `retirer_image_precedente` mort — Backspace non câblé ; (4) pas de test suppression conjointe ni de test UI budget/vidéo ; (5) warnings : `envoyer` mort, `charger_historique` mort, `rounding` déprécié, hint `W_ATTENTE_ACCORD` perdu. Vérification visuelle de l'implémenteur : app lancée, fenêtre confirmée, capture impossible via le pont Bionic (« Invalid URL », déclaré) — à refaire par la revue via helper stdio.

## Plan Change Log

## Review Triage Log

Passe 1 (thorough, 2026-12-29) — 4 lenses, 39 findings : high 2, medium 14, low 15, false 8. Tous les survivants routent en `patch` (aucun intent_gap, aucun bad_plan : les écarts sont des omissions de l'implémentation, pas des trous d'intent). Correctifs envoyés à la session d'implémentation `c8db0cfa/688f883c`.

| Verdict | Finding (lens) | Route / evidence |
|---|---|---|
| high | `joindre_fichier` insère un WebM sniffo `video/webm` comme image (edge, vérifié : `est_video` jamais appelé là) | patch — refuser via `W_VIDEO` après sniff |
| high | `appliquer_relecture` marque toutes les images relues perdues, jamais de vignette disque (edge claim, verification-gap, intent) | patch — charger depuis `_bmad-output/chat/<session>/<ref>`, perdues = absentes seulement, + test |
| medium | `charger_historique_racine` : parts assistant rendus `user_parts`, image absente fait disparaître le message (edge, vérifié) | patch — préserver le rôle, garder les parts texte, + test disque |
| medium | Pas de dépôt de fichiers (`dropped_files` absent) malgré REQ-08/task (edge claim, intent) | patch — gérer `dropped_files` : image → insertion, vidéo → `W_VIDEO` |
| medium | Cap 16 MiB absent côté moteur ; `copier_images` accepte tout (blind) | patch — refuser > 16 MiB dans `copier_images` + test borne |
| medium | Traversée de chemin via `session_id`/`ref` dans `copier_images`/`charger_historique_racine` (blind, edge) | patch — validation nom de fichier simple, comme le garde ledger |
| medium | `reference_image` fait confiance au MIME déclaré (blind) | patch — sniff magic-bytes dans `copier_images`, rejet si incohérent |
| medium | `copier_images` laisse des fichiers orphelins en cas d'échec partiel (blind, edge) | patch — retirer les refs écrites en cas d'Err |
| medium | `TourErreur{code:"image_copie"}` avec `tour: 1` codé en dur (edge) | patch — tour courant + 1 |
| medium | Noms de texture constants `vignette`/`bulle_image` : dernière image écrasée pour toutes (edge) | patch — nom unique par hash du contenu |
| medium | `inserer_image` sur segment Image append à la fin (edge) | patch — insérer après le segment curseur quel qu'il soit |
| medium | Backspace après image non câblé, `retirer_image_precedente` mort (edge, audit) | patch — câbler Backspace sur le dernier segment image |
| medium | Refus budget UI non testé au geste (verification-gap, pre-verified) | patch — test harness `peindre_composer` au-dessus du budget |
| medium | Ordre de deux images interleavées non testé (verification-gap, pre-verified) | patch — test `parts_des_segments` + envoi moteur |
| medium | Suppression conjointe non testée (verification-gap, pre-verified) | patch — test dossier images présent/absent + autre session intacte |
| medium | Aucun test d'envoi parts complet (deux tours, historique) (blind, intent) | patch — test intégration `Envoyer` avec parts |
| low | `encode_base64` sans test des longueurs mod 3 (blind) | patch — test vecteurs 0/1/2/3/4 octets |
| low | `joindre_fichier` lit tout le fichier avant le cap (edge) | patch — vérifier la taille via métadonnées avant lecture |
| low | `charger_historique_racine` : extension inconnue → `image/png` par défaut (edge) | patch — extension explicite, sinon part ignorée |
| low | Parts inconnus silencieusement droppés au rechargement (blind) | patch — même garde que ci-dessus (rôle + texte conservés) |
| low | `envoyer` mort, `charger_historique` mort, `rounding` déprécié, hint `W_ATTENTE_ACCORD` perdu (audit) | patch — supprimer les morts, `corner_radius`, restaurer le hint attente |
| low | Curseur au niveau segment, pas caractère (intent, audit) | patch — insertion après segment focusé (limite acceptée, à signaler à Gilles) |
| low | `est_message`/`estimation` UI sans facteur de sécurité (blind) | patch — documenter l'écart ; le gate moteur reste l'arbitre final |
| false | Image seule perdue car `texte.is_some()` (blind) | rejeté — `envoyer_segments` pose `texte: Some("")`, branche parts prise |
| false | `texte: None` + images perdrait les parts (edge) | rejeté — injoignable : retry envoie `parts: Vec::new()`, UI toujours `Some` |
| false | Suppression inchangée, dossier orphelin (blind) | rejeté — `remove_dir_all` ajouté dans `effacer_ledger_courant` |
| false | Pas de test « pas de base64 au ledger » (blind) | rejeté — `ledger_v2_parts_par_reference_et_v1_relu` asserte `!json.contains("base64")` |
| false | Vidéo au presse-papiers indétectable (edge) | rejeté — le presse-papiers image ne livre que des images ; vidéo par dialogue/dépôt gardée |
| false | Budget `None`/0 envoie sans refus (edge) | rejeté — `chat_args` passe toujours `Some(budget_effectif)` |
| false | `envoyer_segments` texte non trimmé (edge) | rejeté — `segments_vides` garde le texte seul ; `Some("")` + images est le chemin image-seule voulu |
| false | Clipboard WebP/GIF animé, re-encodage > cap (blind) | rejeté — `get_image` rasterise ; `from_raw` échoue proprement ; cap vérifié après encodage |
| false | Gate vision non testé au niveau UI (intent) | rejeté — garde booléenne déjà testée en 4.1 ; la surface bouton est couverte par la preuve visuelle |

## Design Notes

- **Segments, pas `TextEdit` augmenté** : egui ne porte pas d'éléments inline dans `TextEdit`. Le document devient `Vec<Segment>` (`Texte(String)` / `Image(ImageJointe)`) avec curseur `(segment, offset)` ; chaque segment texte est rendu comme un champ éditable et chaque image comme une vignette 32×32 dans le même flux — l'ordre du vecteur EST l'ordre des parts, sans mapping secondaire.
- **Wire untagged** : `#[serde(untagged)]` sur `ContenuWire` garde la string brute pour le texte seul (le test byte-identique de `wire.rs:466` est la garde) ; les parts n'apparaissent qu'avec une image.
- **Ledger v2 additif** : seules les lignes `message` avec image portent `v: 2` et un `contenu` parts ; les lignes v1 restent relues telles quelles par les parsers défensifs existants. Les lecteurs restent en `serde_json::Value` — aucun rewrite de ledger historique.
- **Budget avant envoi côté UI + estimation moteur** : l'UI refuse avant `GestesChat.envoyer` avec le wording UX ; le moteur compte le coût image dans `est_message` pour que le gate de compactage voie la même charge. Le coût par image est une décision Open Question.
- **Collage** : le texte reste natif egui ; l'image est lue séparément au presse-papiers et insérée au curseur. La garde muted existante ne s'arme que si le collage est avéré non textuel sans image insérée — jamais sur un collage texte réussi.

## Verification

**Commands:**
- `cargo test -p bmad-core` -- expected: wire byte-identique texte seul, ledger v1/v2, relecture par référence.
- `cargo test -p bmad-engine` -- expected: envoi parts, copie par référence, ordre, budget, copie échouée sans ligne partielle ; suite gate inchangée.
- `cargo test -p bmad-ui` -- expected: segments, insertion au curseur, budget, vidéo, suppression conjointe, relecture absente.
- `cargo test --workspace` -- expected: suite complète verte.
- `cargo run --manifest-path Cargo.toml` + vérification visuelle computer-use-linux (AGENTS.md) -- expected: flux texte + vignettes inline, insertion au curseur, bouton désactivé sans preuve, ligne muted budget/vidéo, captures avant/après consignées dans `_bmad-output/`.
