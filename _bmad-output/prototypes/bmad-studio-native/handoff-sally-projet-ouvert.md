# Handoff Sally — « Ouvrir / Clôturer un projet » (modal d'ouverture + root mémorisé)

**Statut : note provisoire de coaching produit (John, 2026-12-17).** Source vivante de la vérité : la future story n°2
de `epic-premier-skill-disque` (Sofia l'écrira après validations de Gilles — lignes Decision datées dans le ticket).
Cette note sert uniquement à amorcer le travail UX sans attendre cette écriture.

## Le trou produit

E02-REQ-05 (« Skill affiché depuis le vrai disque », livré côté plan) répond « root du projet ouvert » par un
**argument CLI optionnel sinon cwd** — suffisant pour un build de dev, pas une expérience utilisateur : aucune
façon de choisir ou mémoriser le projet dans l'interface. Gilles ne veut jamais quitter l'app pour paramétrer ses projets.

## Décisions verrouillées par Gilles (session 2026-12-17, coaching John)

1. **Projet unique** à la fois — pas de multi-projets.
2. **Tout dossier vaut comme root**, y compris vide : zéro validation « install BMad obligatoire ». Les agents créeront l'arborescence du projet dans ce dossier plus tard (chantier séparé, hors périmètre). Un dossier sans `.agents/skills/` affiche le cas d'erreur déjà spécifié en E02-REQ-05 : message visible dans la zone contenu, fenêtre intacte.
3. **Modal bloquant au démarrage** si aucun root n'est mémorisé ; sinon réouverture directe sur le dernier root mémorisé (persisté entre lancements).
4. **Bouton « Clôturer le projet »** en cours de session : ré-ouvre le modal ; pas de fermeture de l'app, pas de perte du contexte avant nouvelle confirmation.
5. **Navigateur de dossiers construit dans egui** (« maison »), pas de dialog natif OS — intégration au cockpit.

## Encore ouvert (ne pas inventer ces états)

- Réponses de Gilles en attente (demandées par Sofia, 2026-12-17) :
  a. Fermer/annuler le modal au **tout premier lancement** autorisé ou non ?
  b. « Clôturer le projet » efface-t-il la mémoire du root pour le prochain lancement ?
  c. Forme exacte demandée par Gilles pour le navigateur et le bouton (sinon Sally conçoit).
- Open question architecture (Winston) : où vit le fichier de conf persisté (~/.config vs dans le repo), face au non-goal programme « écriture hors racine projet ».

## Artefacts existants à respecter

- Tokens visuels : `_bmad-output/prototypes/bmad-studio/DESIGN.md`
- Système UX natif : `EXPERIENCE.md` (ce dossier) + contrats gelés `handoff-winston-v2.md`
- Contrats fonctionnels du périmètre voisin : `epic-premier-skill-disque.md` et story n°1 (catalogue), sous `_bmad-output/program-bmastudio-cockpit/tickets/initiative-first-live-skill/tickets/`
- idiomes déjà validés réutilisables dans le modal : titlebar app-drawn, scrollbar overlay 8 px, tooltip custom, panneau face-pop

## Ce que Sally devrait produire (proposition)

Le layout et les états du **modal d'ouverture** (navigateur de dossiers egui : arborescence ou colonne ? chemin,
dossiers vides, cas « dossier choisi sans `.agents/skills/` ») et du **bouton « Clôturer le projet »** + son état
dans la chrome validée. Rien de tout cela n'existe aujourd'hui dans DESIGN.md ni EXPERIENCE.md — sans cette conception,
le builder devinera.

## Résolutions UX (Sally, 2026-12-18)

Comp interactif : [mockups/modal-ouverture-projet.html](mockups/modal-ouverture-projet.html) — deux modes simulés (premier lancement bloquant / Clôturer), navigateur-monter-into cliquable sur arborescence factice.

Déclarations Gilles (2026-12-18, répondant aux points « encore ouvert » a/b et à la forme c) :

- **a. Premier lancement : modal strictement bloquant**, sans ✕ ni échapappement interne — rien n'est utilisable sans projet ouvert ; seule sortie = bouton fenêtre de la titlebar (quitte l'app).
- **b. « Clôturer » efface immédiatement la mémoire du root** (« clôturer ça veut dire clôturer, on ne revient plus ») : prochain lancement repassera par le modal bloquant. Dans la session courante, annuler le panneau laisse travailler sur le projet déjà chargé sans perte de contexte avant nouvelle confirmation (décision 4 inchangée).
- **c. Forme conçue par Sally** : navigateur-**monter-into**, une seule liste + breadcrumb cliquable (pas d'arborescence complète ni de « récents » — projet unique) ; lignes 36 px idiome catalogue, dossier vide sélectionnable sans détour ; déclencheur unique = **chip projet dans la titlebar** (ouvrir OU clôturer, jamais deux contrôles) ; validation d'un root sans `.agents/skills/` → le modal se referme et c'est la cockpit qui affiche l'erreur E02-REQ-05 — pas de double garde.

**v2 — arbitrages Gilles du 2026-12-18** :

- **Zéro titre dans le panneau** (« Pourquoi mettre un titre ? ») : le breadcrumb est la première ligne ; en mode Clôturer seul un discret ✕/Échap apparaît.
- **Création de répertoires dans le navigateur** : « + Nouveau dossier » épinglé en tête de liste, création en ligne (Entrée crée / Échap annule), collision et droits refusés en ligne d'erreur typée visible. ⚠️ À soumettre à Winston : mkdir = écriture disque, potentially hors racine projet (au regard du non-goal programme « écriture hors racine »).
- **Pied de panneau, deux actions sur le dossier choisi** : « Créer le projet ici » est l'**accent bleu**, geste principal (arbitrage Gilles v3 du 2026-12-18 — inverser les couleurs) ; « Ouvrir ce dossier » est secondaire fantôme et charge la racine telle quelle. « Créer » marque l'intention arborescence-à-établir pour les agents (chantier séparé décision 2 ; cas « mettre à jour / ajouter des fonctionnalités à un ancien projet »).

- **Bouton « Clôturer le projet » rétabli explicitement** (revue comp de Gilles 2026-12-18) : bouton libellé dans la titlebar, visible en session seulement, hover teinte rouge-foncé destructif ; le chip projet redevient une information muette (nom du projet courant), jamais un contrôle caché. Au premier lancement : ni chip ni bouton — rien à clôturer.
- **Visibilité au repos renforcée** (demande Gilles 2026-12-18 « plus visible ») : bouton rempli fond P2, liseré `--faint`, libellé semibold + icône sortie ; le rouge-foncé destructif reste réservé au survol.
- **Création de répertoire = vrai bouton** (demande Gilles 2026-12-18) : « ＋ Nouveau dossier » est un bouton dans la fine barre d'outils sous le breadcrumb — pas une ligne de liste déguisée ; clic → champ en tête de liste, Entrée crée / Échap annule, collision ou droits refusés en ligne d'erreur typée.

- **Variante arborescence ajoutée au comp pour évaluation** (demande Gilles 2026-12-18 : « faire une arborescence pour que je voie ce que ça donne ») : sélecteur Liste ›/ Arborescence en bout de barre d'outils. En arborescence : triangles ▸/▾, indentation par profondeur, clic sur un nom = **sélectionne** le root (pas de navigation), fichiers dessinés gris pour juger la densité ; « Nouveau dossier » crée dans la sélection et déplie ses ancêtres.
- **Représentation moderne de l'arborescence** (demande Gilles 2026-12-18 « quelque chose de plus moderne ») : chevrons SVG fins pivotant au dépliage, guides d'indentation 1 px par niveau, pastilles arrondies hover/sélection (fond accent translucide), icônes dossier/archives en trait (même famille que la chip titlebar), lignes compactes 32 px — tout traçable en egui.

**Verdict Gilles 2026-12-18 : « C'est bon, je valide »** — arborescence moderne retenue, liste-monter-into retirée du comp (le sélecteur de variantes a été supprimé ; le comp ne montre plus qu'une forme canonique).

## Réponses aux deux questions archi — portées par Gilles le 2026-12-19

- **Emplacement de la conf persistée : `~/.config`** — la mémoire du root vit hors du repo ; le cockpit n'écrit jamais dans le projet ouvert pour son propre fonctionnement (cohérent avec le non-goal « écriture hors racine projet »).
- **mkdir : oui, sans risque** — création de répertoire uniquement et à la demande explicite de l'utilisateur (bouton « ＋ Nouveau dossier », nom validé) ; aucune autre écriture silencieuse. Les erreurs typées déjà contractées (collision de nom, droits refusés) couvrent les cas limites.

Statut : **comp validé** ; contrat durci dans [`EXPERIENCE.md`](EXPERIENCE.md), section « Panneau projet — ouvrir / clôturer » (+ ligne IA et remplacement de la ligne « Premier lancement », qui disait « Aucun projet BMAD détecté ici » — caduc depuis « tout dossier vaut root »). Questions archi réglées par Gilles 2026-12-19 (Winston appose son visa architecture quand il passe, non bloquant). Reste pour Sofia : écrire la story n°2 de `epic-premier-skill-disque` sur ce contrat.