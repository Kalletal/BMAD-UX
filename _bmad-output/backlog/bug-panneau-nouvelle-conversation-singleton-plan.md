---
title: "Panneau « nouvelle conversation » singleton : choisir un autre agent au roster rouvre le panneau ouvert sans échanger l'agent"
type: bugfix
ticket: '14'
created: '2026-12-28'
status: built
baseline_revision: '13b3fc7'
route: oneshot
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - bmad-ui/src/main.rs
  - bmad-ui/src/chat.rs
---

## Intent

**Traces:** finding E11-S3-F1 (démo hitl 2026-12-25, `evidence-e11-s3-survie-compactage/finding-r1-mary-singleton.png`) ;
décision produit Gilles 2026-12-28 **révisée le même jour (v2, cotation littérale)** :
« il ne devrait pas être possible d'ouvrir plusieurs agents en [même temps]. Cela représente des
risques de croisement de commit, de plus, il y a un processus de création : cadrage ->
planification -> solution -> implémentation -> QA -> Rétro, et il doit être respecté pour chaque
fonctionnalité mise en place. Donc on les implémente une par une. sans paralléliser.
Quand la fenêtre d'un agent A est ouverte, elle doit être fermé avant de pouvoir en ouvrir un
agent B, et si un commentaire est présent dans la fenêtre de chat de l'agent A, au moment de sa
fermeture, il est sauvegarder temporairement dans sa propre fenêtre de chat dans le cas ou
l'utilisateur y revienne plus tard et qu'il ne le perde pas. »

**Problem:** tant qu'un panneau de chat existe (`chat` = Some), choisir un autre agent au roster
(ou une carte de la table ronde) rouvre le panneau existant SANS échanger l'agent : la garde
`if chat.is_none()` de `ouvrir_discussion_agent` (main.rs:800) échoue silencieusement. Deux voies
rendues en démo (Sofia surlignée → panneau Mary).

**Approach (v2):** UN seul agent à la fois — aucun chat tenu en mémoire en parallèle (le « croisement
» interdit par la décision). Choisir un autre agent B alors que la fenêtre de A est ouverte
FERME A (son commentaire non envoyé est sauvegardé dans la mémoire temporaire `brouillons:
HashMap<String, String>`, par code d'agent) puis ouvre B (conversation neuve, clé moteur unique
`principale`/`principale-2`/… pour ne jamais appendre sur le ledger d'un ancien handle vivant).
Y revenir plus tard (roster, ou ligne du ledger) préremplit le composeur avec le brouillon
sauvegardé, CONSOMMÉ à la restauration. La sémantique CONTINUE E06 (même agent = amené au premier
plan, sans recréation, composeur intact) est conservée. À la fermeture manuelle (✕/Échap) le
state survit (E06 Conservatif) : le composeur garde son texte ; seule une reconstruction (remplacement
d'agent, Relier/Reprendre depuis le ledger, changement de racine) passe par la mémoire des
brouillons.

**Decision (trou UX consigné):** les artefacts (`EXPERIENCE.md` epic E06, mockups) sont SILENCIEUX
sur (a) le changement d'agent panneau ouvert et (b) la persistance des brouillons. Trou tracé ici ;
la décision produit 2026-12-28 RÉVISÉE (v2, citation ci-dessus) fait foi — rien n'est deviné en
silence. Note v1 → v2 : la première lecture (« le brouillon reste en place dans le chat de A »)
avait conduit à un design « gare complète du chat par agent » ; la révision interdit les chats
en parallèle — le design v1 (chats garés avec handles moteurs vivants) est ABANDONNÉ avant commit.

**Boundaries & contraintes:**
- mémoire TEMPORAIRE uniquement (RAM, jamais disque) — « enregistrée dans une mémoire temporaire » ;
  effacée au changement de racine (comme `chat`).
- clé moteur par conversation neuve : `SESSION_CLE` si libre, sinon dérivée unique
  (`principale-2`…) — le moteur traite `session` comme clé opaque (bmad-engine lib.rs:134, 595-620) ;
  réutiliser « principale » pour la cible en casant A ferait appendre le premier envoi de B au
  ledger de A.
- chemin partagé UNIQUE (`ouvrir_discussion_agent`) : roster ET table ronde (source de vérité
  E14-REQ-02 / demande Gilles 2026-12-28) — zéro comportement parallèle.
- hors périmètre : navigation ↑↓ du roster (BUG-03), relink mi-tour (bug 13), reprise de ligne
  morte (`decision_clic_ligne`), persistance disque des brouillons.

## I/O & Edge-Case Matrix

| Entrée | État | Sortie attendue |
|---|---|---|
| agent == agent affiché | panneau ouvert | CONTINUE E06 : premier plan, fil + composeur intacts, aucune commande moteur |
| agent différent, fenêtre ouverte | commentaire non envoyé dans A | A fermée, brouillon sauvegardé ; B neuf avec clé unique ; OuvrirSession{clé B} |
| agent différent, fenêtre ouverte | composeur vide dans A | A fermée, aucun brouillon périmé laissé ; B neuf avec clé unique |
| agent ouvert reconstruit (roster neuf, Relier/Reprendre) | brouillon en mémoire | composeur prérempli du brouillon, CONSOMMÉ à la restauration |
| aucun panneau | — | conversation neuve ; première clé = SESSION_CLE, puis principale-2… |
| changement de racine | brouillons/ compteur non vides | vidés avec `chat` (mémoire de l'ANCIEN root) |

## Implementation Notes

- `main.rs` : champs `brouillons: HashMap<String, String>` + `compteur_cles: usize` (init `new()`,
  vidés au reset racine) ; déstructuration étendue ; `ouvrir_discussion_agent` ferme puis ouvre
  selon la matrice ; helpers `fermer_garder_brouillon`, `restaurer_brouillon` (consommé),
  `cle_conversation_index` ; restauration branchée sur `Relier` et `Reprendre` (reconstruction
  depuis le ledger) ; call sites table ronde + roster.
- Tests purs : `un_agent_a_la_fois_brouillon_sauvegarde_a_la_fermeture` (clés uniques, sauvegarde,
  restauration consommée, CONTINUE E06) ; `cle_conversation_index_en_ordre` ;
  `fermer_sans_commentaire_efface_le_brouillon_perime`.

## Plan Change Log

- 2026-12-28 — plan rédigé sous le mode pré-approbation du lot « tous les bugs du backlog » ;
  décision produit Gilles 2026-12-28 reçue AVANT plan (brouillon par agent, mémoire temporaire).
- 2026-12-28 — RÉVISION v2 de la décision produit Gilles (un seul agent à la fois, pas de chats en
  parallèle ; fermeture de A avant ouverture de B ; brouillon sauvegardé à la fermeture). Le design
  v1 « gare complète du chat » est abandonné AVANT commit ; réécriture v2 (brouillons + clés
  uniques), plan et tests suivis.
- 2026-12-28 — REVUE QUICK (session indépendante `a363674f`) : quatre findings triés (voir Review
  Triage Log). Patch appliqué : `remplacer_fenetre` branché sur `ouvrir_discussion_agent`, `Relier`
  et `Reprendre` + test ; docs clés alignées (chat.rs ×2, main.rs ×1). Pas de loopback (ni
  intent_gap ni bad_plan) ; `review_loop_iteration` reste 0.
- 2026-12-28 — TRAÇAGE (règle AGENTS.md, silence sur surface applicative → consigné, jamais deviné
  ni omis) : au remplacement de la fenêtre (roster, Relier/Reprendre), le handle moteur de l'agent
  sorti N'EST PAS annulé — un tour en cours se termine dans SON ledger ; aucun croisement grâce aux
  clés uniques ; l'invariant « un seul agent à la fois » se lit au niveau FENÊTRES (décision produit
  v2), la vivacité moteur restante reste un affichage honnête de Sessions (AD-5). Choix délibéré,
  pas un oubli.
- 2026-12-28 — CONFIRMATION produit Gilles (après revue runtime, réponse à la question d'
  interprétation) : la v2 livrée est signée, PAS de blocage strict « fermer A à la main avant
  d'ouvrir B ». Justification citée : « dès le clic hors de la fenêtre celle-ci est fermée
  automatiquement » (backdrop documenté) et, via les boutons latéraux, « on ne peut pas déplacer
  les fenêtres et celles-ci s'ouvre toujours l'une sur l'autre — on ne peut donc pas en ouvrir 2
  en même temps ». Aucun ajustement de code nécessaire : la garantie est structurelle (champ
  `chat` unique + `pousser_si_absent` anti-doublon + backdrop) et non géométrique.

## Review Triage Log

Revue quick par session Bionic indépendante `c8db0cfa/a363674f` (lens `quick`, inspection seule).

- **Finding 1 — Relier/Reprendre détruisaient le texte non envoyé de la fenêtre ouverte sans passer
  par les brouillons** (main.rs, bras `DecisionClicLigne::Relier` / `Reprendre` : `*chat =
  Some(etat_chat)` écrasait l'`EtatChat` ouvert sans `fermer_garder_brouillon`). Verdict `medium` —
  vérifié : perte réelle du composeur sur ces deux voies ; la citation v2 (« au moment de sa
  fermeture, il est sauvegardé temporairement ») et l'Approach (« reconstruction … passe par la
  mémoire des brouillons ») le demandent ; seul le restore était câblé. Route `patch` — appliqué :
  helper `remplacer_fenetre` (take + `fermer_garder_brouillon`) branché sur `ouvrir_discussion_agent`,
  `Relier` et `Reprendre` + test `remplacer_fenetre_sauvegarde_le_brouillon`. Pas `bad_plan` :
  l'intention figée est complète (décision v2 + Approach), le trou est côté implémentation des deux
  bras ; re-dériver ne changerait rien au figé.
- **Finding 2 — la session moteur de A survit en parallèle** (handle non annulé au remplacement ;
  dot « vivante » dans Sessions pendant que B est ouvert). Verdict `false` — le mauvais résultat
  décrit (croisement de ledger, deux fenêtres) n'arrive pas : clés uniques par conversation neuve
  (`cle_conversation_index`) → croisement impossible ; la durée de vie du handle jusqu'à `Quitter`
  est un contrat moteur PRÉEXISTANT (AD-5) que ce diff ne touche pas ; le dot Sessions peint une
  vivacité moteur honnête, pas un parallélisme de fenêtres. Le choix est pourtant consigné au Plan
  Change Log (règle AGENTS.md : silence sur surface → tracé, jamais implicite) — aucun changement
  de code.
- **Finding 3 — docs de contrat obsolètes** (chat.rs `SESSION_CLE` + `EtatChat::nouveau`, bloc doc
  au-dessus de `ouvrir_discussion_agent` dans main.rs : « une NOUVELLE conversation porte la clé
  SESSION_CLE »). Verdict `low` — vérifié : les trois commentaires affirment la sémantique pré-v2,
  contredits par `cle_conversation_index` quelques lignes plus bas ; tort réel pour un développeur
  sur exactement le comportement que le ticket change. Route `patch` — appliqué : les trois docs
  alignées sur les clés uniques en ordre (correction directe, aucune surface ajoutée).
- **Finding 4 — claims de vérification non confirmer par inspection** (build/tests + contenu des
  captures). Verdict `false` — aucun défaut de code n'est allégué ; c'est la limite du mandat
  inspection-only du lens, pas un finding sur le changement. Vérification faite côté build :
  `cargo test -p bmad-ui` = 305 passed / 0 failed sur l'arbre patché ; `cargo build` 0 warning ;
  captures runtime + chorégraphie dans `_bmad-output/evidence-bug14-brouillon-gare/`.

## Verification

- `cargo test -p bmad-ui` vert ; `cargo build` 0 warning. Ré-attesté APRÈS patch de revue :
  **305 passed / 0 failed** (dont `remplacer_fenetre_sauvegarde_le_brouillon`) ; rebuild forcé
  (`touch` des deux fichiers) = 0 warning.
- Preuve runtime (AGENTS.md, widget rendu) : harness à DEUX agents sur disque ; panneau A ouvert +
  brouillon tapé (capture) ; choix de B au roster → panneau échange (capture) ; retour à A via
  roster → brouillon en place (capture). Captures dans `_bmad-output/evidence-bug14-brouillon-gare/`.
- Revue quick par session indépendante, triage dans le log ci-dessus (session `c8db0cfa/a363674f`).
- Captures v2 : `b14-01-brouillon-a.png`, `b14-02-echanges-b.png`, `b14-03-brouillon-a-retour.png`
  (+ `b14-10`/`b14-11` navigation) ; chorégraphie, coordonnées, PID 2747582 et harness dans le
  `README.md` du dossier de preuves.
