---
tracker_id: ""
type: epic
title: "Bootstrap BMad à la création : un projet neuf naît vivant depuis le panneau (E15)"
parent: ""   # epic autonome — coupé hors programme sur décision AD-26 (Gilles 2026-12-27)
covers: []   # pas de CAP-N/INIT parent — périmètre AD-26 hors slicing v2.0.0
okrs: []     # pas d'OKR en source (programme) ; les Done when tiennent lieu de cibles vérifiables
invariants: ["INV-1", "INV-2", "INV-3"]
sources:
  - _bmad-output/program-bmastudio-cockpit/decision-record-bootstrap-projet-neuf/decision-record-bootstrap-projet-neuf.md   # AD-26 [ACCEPTED] Gilles 2026-12-27 — Q1 toujours la dernière release stable, Q2 téléchargement direct vérifié, Q3 périmètre minimal ; flux synchrone tranché le 2026-12-27
  - _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md   # section « Panneau projet — ouvrir / clôturer » → « Installation à la création » (contrat des quatre états, validé Gilles 2026-12-27)
  - _bmad-output/backlog/story-ouvrir-creer-cloturer-un-projet.md   # story backlog 16 (built) — REQ-15/16/17/19 : contrat existant que ce epic fait évoluer
  - _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md   # INV-1/2/3 verbatim, Boundaries (non-goal « écriture hors racine projet »), Done when INIT-01..06
  - _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md   # Annexe A — whitelist moteur statique (AD-12/13)
companions:
  - _bmad-output/epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md   # design d'epic — AD-36 (prévol « dossier non vide ») + contrats des stories
  - _bmad-output/prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html   # copy figée de la fenêtre de confirmation (validée Gilles 2026-12-27)
after: []
refined: true   # Requirements dérivés du contrat clos AD-26 + EXPERIENCE.md — zéro question bloquante (Décision 2026-12-27, Notes)
risk: medium   # réseau à la création (nouveau touchpoint) + écriture dans le root — mais atomique, périmètre minimal, aucun droit d'exécution ajouté
---

# Bootstrap BMad à la création d'un projet neuf (E15)

## Description

Quand Gilles clique « Créer le projet ici », l'app installe BMad elle-même :
téléchargement de la dernière release stable de [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD),
vérification, pose atomique du périmètre minimal (skills, runtime `_bmad/`, verrou version + date),
puis le panneau se referme et le tableau de bord s'affiche — le catalogue s'illumine via le watcher
existant. Si le dossier choisi n'est pas vide et ne porte pas de projet BMAD, une simple fenêtre de
confirmation (copy figée, bouton OK unique) précède l'installation — la seule surface ajoutée au-delà
des quatre états (AD-36, décision Gilles 2026-12-27). Le flux est synchrone et minimal
(décision Gilles 2026-12-27) : les quatre états (occupé, succès, échec, bord) réutilisent des
idiomes déjà implémentés — rien de neuf à l'écran hors cette fenêtre.
Source : AD-26, qui étend le périmètre hors du slicing v2.0.0 du programme.

## Outcome

Gilles crée un projet neuf depuis le panneau et il naît vivant — catalogue illuminé sans manipulation
manuelle — sans rien installer sur son PC et sans qu'aucun nouvel écran n'apparaisse.

## OKRs

Pas d'OKR en source (comme le programme). Les `Done when` ci-dessous tiennent lieu de cibles
vérifiables ; mesure du débit/amont hors périmètre (cf. INIT-06 différé).

## Invariants

Repris verbatim du programme ([program-bmastudio-cockpit.md](../program-bmastudio-cockpit/program-bmastudio-cockpit.md), section Invariants) :

- **INV-1 — Zéro token involontaire :** un téléchargement ne consomme aucun jeton ; aucune requête modèle n'est déclenchée par la création.
- **INV-2 — Jamais de faux vert :** occupé = preuve d'opération en cours ; échec = erreur typée + Réessayer ; jamais d'arbre à moitié posé sans signe.
- **INV-3 — Le filesystem est la base de données :** l'arbre posé est lu directement par le parser et le watcher — jamais recopié dans un store interne.

## Requirements

- **E15-REQ-01 — Téléchargement + vérification :** WHEN « Créer le projet ici » est cliqué, l'app shall télécharger la dernière release stable de BMAD-METHOD et vérifier l'intégrité de l'archive avant toute pose.
- **E15-REQ-02 — Pose atomique minimale :** WHEN la vérification réussit, l'app shall poser les skills dans `.agents/skills/`, le runtime `_bmad/` et un verrou (version + date) par temporaire puis déplacement.
- **E15-REQ-03 — État occupé :** WHILE l'installation tourne, le panneau shall afficher l'état occupé existant sur le bouton (accent pulsé, désactivé, « Installation… »), panneau intact.
- **E15-REQ-04 — Succès → tableau de bord vivant :** WHEN l'installation réussit, l'app shall refermer le panneau et afficher le tableau de bord — le catalogue s'illumine via le watcher (E02-REQ-05 satisfait).
- **E15-REQ-05 — Échec typé + relance :** IF le téléchargement échoue ou l'archive est corrompue, THEN le panneau shall afficher une ligne d'erreur typée + « Réessayer », panneau intact (INV-2) ; « Réessayer » relance l'installation.
- **E15-REQ-06 — Reprise sans installation :** WHEN « Ouvrir ce dossier » est cliqué, l'app shall charger le dossier tel quelle et n'installer rien (contrats REQ-18/19 inchangés).
- **E15-REQ-07 — Relance honnête :** IF l'app redémarre après une installation interrompue, THEN l'app shall appliquer la garde existante (root mémorisé sans skills → erreur E02-REQ-05) — jamais de faux vert.
- **E15-REQ-08 — Whitelist statique :** WHEN BMad est installé, l'app shall laisser la whitelist Annexe A inchangée — aucune extension des droits d'exécution moteur (AD-12/13).
- **E15-REQ-09 — Consommation de l'intention :** WHEN l'installation réussit, la mémoire shall ne plus porter l'intention `projet_nouveau` (le projet n'attend plus son arbre).
- **E15-REQ-10 — Prévol « dossier non vide » :** WHEN « Créer le projet ici » est cliqué, l'app shall inspecter le dossier avant toute écriture : refus, confirmation ou direct (AD-36).
- **E15-REQ-11 — Fenêtre de confirmation (copy figée) :** WHEN la fenêtre s'affiche, l'app shall reprendre la copy validée du comp : bouton OK unique, Entrée confirme, Échap-✕ annule sans rien écrire (AD-36).

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1 — « Créer le projet ici » installe BMAD de bout en bout** | Clic → prévol (refus / confirmation à copy figée / direct) → installation → tableau de bord vivant | E15-REQ-01, E15-REQ-02, E15-REQ-03, E15-REQ-04, E15-REQ-09, E15-REQ-10, E15-REQ-11 | INV-1, INV-2, INV-3 | — |
| **S2 — Échec typé et relance honnête** | Domaines d'échec : réseau coupé, archive corrompue, interruption + relance, reprise | E15-REQ-05, E15-REQ-06, E15-REQ-07, E15-REQ-08 | INV-2, INV-3 | — |

## Done when

- [ ] Un projet créé depuis le panneau dans un dossier vide → catalogue E02 vivant avec les skills installés ; verrou présent (version + date) — INV-3.
- [ ] États d'échec démontrés : réseau coupé / archive corrompue → erreur typée + « Réessayer » ; la relance réussit — INV-2.
- [ ] Redémarrage après installation interrompue → garde honnête existante, aucun faux vert — INV-2.
- [ ] Reprise « Ouvrir ce dossier » inchangée : non-régression REQ-18/19 verte.
- [ ] Prévol démontré : projet BMAD présent → refus typé `EmplacementOccupe` ; dossier non vide sans projet → fenêtre de confirmation (copy figée du comp, Échap = rien d'écrit) ; dossier vide → direct — captures AGENTS.md.
- [ ] Revue visuelle AGENTS.md : captures avant/après de la création consignées au plan des tickets.

## Boundaries

- Non-goal : le chemin reprise (« Ouvrir ce dossier ») — contrat REQ-18/19 inchangé, aucune installation.
- Non-goal : révision de la whitelist Annexe A — installer BMAD n'ajoute aucun droit d'exécution (AD-12/13 statiques).
- Non-goal : écran ou surface nouvelle au-delà de la fenêtre de confirmation AD-36 — les quatre états d'installation réutilisent les idiomes existants (décision Gilles 2026-12-27) ; la fenêtre « dossier non vide » (E15-REQ-11) est la seule surface ajoutée (AD-36).
- Non-goal : choix de version épinglée ou multi-versions (Q1 : toujours la dernière release stable — décision Gilles 2026-12-27).
- Touch point: GitHub (`bmad-code-org/BMAD-METHOD`, `releases/latest`) — téléchargement sortant à la création ; owner : epic-bootstrap-projet-neuf.
- Touch point: non-goal programme « écriture hors racine projet » — l'installation n'écrit que dans le root (précédent mkdir REQ-15 étendu à la pose complète).

## References

- [decision — _bmad-output/program-bmastudio-cockpit/decision-record-bootstrap-projet-neuf/decision-record-bootstrap-projet-neuf.md, section Decision]
- [contract — _bmad-output/prototypes/bmad-studio-native/EXPERIENCE.md, section « Panneau projet — ouvrir / clôturer » → « Installation à la création »]
- [story — _bmad-output/backlog/story-ouvrir-creer-cloturer-un-projet.md, REQ-15..19 (contrat existant)]
- [parent — _bmad-output/program-bmastudio-cockpit/program-bmastudio-cockpit.md, sections Invariants + Boundaries]
- [design — _bmad-output/solution-design-bmastudio-cockpit/solution-design-bmastudio-cockpit.md, Annexe A (whitelist moteur)]
- [design — _bmad-output/epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md, AD-36 (prévol « dossier non vide ») + matrice de tests cas A/B/C]
- [design — _bmad-output/prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html, copy figée de la fenêtre de confirmation (validée Gilles 2026-12-27)]

## Notes

- Decision: 2026-12-27 — structure : epic autonome à la racine des sorties (une capacité = un epic ; le programme range des initiatives, toutes closes ou différées) ; numéro E15 (E01–E14 pris — la note « P6 prendra E14+ » datait d'avant l'attribution de E14 à l'accueil) ; pointeur daté ajouté aux Notes du programme. Validé dans le draft de découpe.
- Decision: 2026-12-27 — découpe en deux stories approuvée par Gilles : chemin heureux (S1) et domaine d'échec (S2) — domaines de vérification séparés, même lane de code (`panneau_projet.rs` + module cœur neuf), ordre S1 → S2.
- Decision: 2026-12-27 — flux synchrone validé par Gilles (question ouverte AD-26 tranchée) : le panneau reste jusqu'à la fin, puis le tableau de bord s'affiche ; rien de neuf à l'écran.
- Decision: 2026-12-27 — pas de `prd-epic` : contrat clos (AD-26 accepted + EXPERIENCE.md « Installation à la création » validé), enjeux hobby ; Requirements dérivés par dérivation directe du contrat, zéro question bloquante.
- Decision: 2026-12-27 — design d'epic écrit par Winston : [arch-epic-bootstrap-projet-neuf](arch-epic-bootstrap-projet-neuf/arch-epic-bootstrap-projet-neuf.md). Les trois Assumptions déléguées ci-dessous sont tranchées : verrou minimal `_bmad/bmad.lock.toml` write-only (AD-32) ; atomicité = staging `<root>/.bmad-telechargement/` + renommages ordonnés `_bmad` → `.agents` → verrou (AD-31) ; consommation `projet_nouveau` par réécriture `false` (AD-33) ; bord relance = garde E02-REQ-05 existante, aucune surface nouvelle (AD-34). FIXE aussi : mécanisme téléchargement/vérification honnête (AD-27/28/29 — pas de checksum amont publié, vérifié v7.3.0), mapping payload canonique (AD-30), matrice de tests à seams injectables. AD-27…AD-36 : les quatre délégués `[ADOPTED]`, le reste `[PROPOSÉ]` — validation Gilles attendue. Deux questions ouvertes nommées au doc : curation des modules ; lecture « dossier non vide ».
- Decision: 2026-12-27 — curation des modules tranchée par Gilles (option A, après recherche sur les modules de l'écosystème : Game Dev Studio/TEA/BMad Loop vivent dans des repos séparés, hors tarball v7.3.0) : E15 pose les 5 bundles du repo principal (30 skills) ; modules externes hors périmètre **par source, pas par choix**. AD-30 passe `[ADOPTED]` ; open question 1 close au design d'epic. Reste en attente : validation Gilles des AD `[PROPOSÉ]` (AD-27/28/29/35/36) + lecture « dossier non vide » (open question 2).
- Decision: 2026-12-27 — validation Gilles : les 5 AD `[PROPOSÉ]` passent `[ADOPTED]` (AD-27 transport rustls + bornes ; AD-28 source `releases/latest` ; AD-29 intégrité honnête — aucun checksum amont publié ; AD-35 thread worker idiome ping, pas d'annuler ; AD-36 prévol « dossier non vide »). AD-36 amendé selon la sémantique de Gilles : dossier non vide contenant un projet BMAD en cours (verrou `_bmad/bmad.lock.toml` OU `.agents/skills/`) → refus typé ; dossier non vide sans projet → fenêtre de confirmation simple, un bouton OK (sur OK le payload se pose à l'intérieur ; Échap/✕ annule) ; dossier vide → direct. Open question 2 close au design d'epic. Intégration Game Dev Studio → deferred-work du programme. Tous les AD-27…AD-36 sont `[ADOPTED]` — design complet, S1 peut partir en `bmad-build`.
- Decision: 2026-12-27 — Sally (run UX) : comp de la fenêtre de confirmation AD-36 cas B — [modal-confirmation-dossier-non-vide.html](../prototypes/bmad-studio-native/mockups/modal-confirmation-dossier-non-vide.html) (deux variantes : rien à remplacer / payload `.agents/` + `_bmad/` nommé ; bouton OK accent unique, Entrée confirme / Échap-✕ annule ; sur OK → état Occupé contracté). EXPERIENCE.md synchronisé (paragraphe « Prévol dossier non vide » + référence comp) ; note Spine du design d'epic marquée faite. Copy des textes = proposition Sally, validation Gilles bienvenue.
- Decision: 2026-12-27 — Gilles valide la copy des deux variantes de la fenêtre de confirmation (AD-36 cas B) au comp modal-confirmation-dossier-non-vide.html — libellés figés ; le build les reprend tels quels. Passe Sofia nécessaire : le prévol n'existe dans aucun ticket aujourd'hui (S1 est borné « dossier vide ») — E15-REQ-10 à créer + matrice de couverture + lignes de vérification.
- Decision: 2026-12-27 — passe Sofia (go Gilles) faite : E15-REQ-10 (gate prévol : refus `EmplacementOccupe` / fenêtre / direct) + E15-REQ-10b (fenêtre : copy figée, OK unique, Entrée/Échap-✕, annuler = rien d'écrit) ajoutés et mappés à la story 1 — le prévol est la première étape du flux « Créer le projet ici » (Seam 3 du design d'epic), un gate atomique ne se scinde pas entre deux stories ; la story 2 garde le domaine d'échec installation. Comp + arch-epic ajoutés en companions ; Description et Boundaries alignées (la fenêtre est la seule surface ajoutée au-delà des quatre états).
- Decision: 2026-12-27 — renommage avant commit : E15-REQ-10b → E15-REQ-11 (identifiants à suffixe invisibles au parseur de trace ; la fenêtre devient une requirement sœur trackée dans covers/matrice, comme les autres).
- Assumption: format du fichier de verrou — miroir de `skills-lock.json` v2 (commit + hash par skill) ou enregistrement minimal (version + date) ; propriétaire Winston, au design d'epic (arch-epic).
- Assumption: détail de l'atomicité (temporaire + déplacement) et traitement exact du bord « installation interrompue » ; propriétaire Winston, au design d'epic — la garde existante E02-REQ-05 fait défaut.
- Assumption: sémantique exacte de la consommation `projet_nouveau` (E15-REQ-09) ; propriétaire Winston, au design d'epic.