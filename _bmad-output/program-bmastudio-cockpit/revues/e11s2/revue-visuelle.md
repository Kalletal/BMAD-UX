# Revue visuelle — E11 S2 « Réglages : knobs de compactage persistés + état compacté »

Date : 2026-12-24 (Europe/Paris). App : `./target/debug/bmad-ui` (workspace racine), fenêtre
« BMAStudio » 1280×800 puis 1280×980. MCP : computer-use-linux (backend portal RemoteDesktop).
Plan évalué : `tickets/epic-compactage-contexte/tickets/story-reglages-parametres-de-compactage-persistes-et-etat-compacte-plan.md`.

## Captures (dossier `revues/e11s2/`)

- `e11s2-review-01-defauts-contrat.png` — Réglages → Serveur d'inférence, colonne défilée en bout :
  section « COMPACTAGE DU CONTEXTE » avec intro figée (MUTED 10.5), budget « 16 384 » (séparateurs
  de milliers), seuil « 93,75 » (virgule), méthode « Hybride » (sélecteur chevron), interrupteur
  « Activé ». Rien ne touche la bordure ; la colonne défile (ScrollArea scopée), le chat est intact.
- `e11s2-review-03-persistance-knobs.png` — après REDÉMARRAGE de l'app : mêmes valeurs relues du
  fichier `~/.config/bma-studio/config.toml` (`seuil_compactage = 93.75`,
  `methode_compactage = hybride`, `compactage_automatique = 1`, `budget_calibre = 16384`) →
  persistance boot→écran confirmée (16 384 / 93,75 / Hybride visibles).
- `e11s2-review-05-reprise-synthese.png` — Sessions → reprise d'un ledger synthétique
  (tour 1 `compactage{methode:"resume"}`, tour 2 `delestage_seul`) : ligne FAINT 10.5 au mot figé
  (`W_RESUME_NOTE`, « Historique résumé pour tenir dans le budget — le modèle voit un résumé ;
  tout reste au ledger. ») AU-DESSUS de la bulle assistant du tour 1, AUCUNE ligne au tour 2.
  Ledger synthétique supprimé après la revue.

## Actions fonctionnelles vérifiées en direct

1. Clic icône Réglages (rail) → fenêtre flottante ouverte, onglet « Serveur d'inférence » actif.
2. Défilement de la colonne gauche (molette via portal) → section atteinte ; le panneau droit et
   le chat ne défilent pas avec elle.
3. Édition du budget : clic champ, saisie « 0 », Entrée → clamp SILENCIEUX vers « 1 »
   (`valider_budget` : ≤ 0 clampé à 1, jamais de boîte rouge) ; puis « 16384 » + Entrée →
   affichage « 16 384 » (séparateurs) et écriture disque immédiate du knob.
4. Interrupteur « COMPACTAGE AUTOMATIQUE » : clic → « Éteint » (switch gris), re-clic → « Activé »
   (switch bleu). Les deux états observés en direct dans la première instance (captures inline de
   la session de revue ; l'état « Éteint » n'a pas été sauvegardé en fichier).
5. Sélecteur « MÉTHODE DE COMPACTAGE » : popup avec EXACTEMENT deux valeurs (« Délestage seul »,
   « Hybride »), « Hybride » sélectionné.
6. Réouverture après redémarrage → valeurs persistées (capture 03). `Configurer` renvoyée à chaque
   édition sans aucun appel modèle (INV-1) : couvert par tests (`e11_s2_knobs_configurer_effectifs_sans_redemarrage`)
   et par l'absence de réseau dans l'UI.

## Consignations exigées par le plan

- **Suffixe LIVE « · compacté » (événement `Compactage` en plein tour)** : NON vérifié en direct —
  exigerait un tour réel avec modèle (surface indisponible). Couvert par les tests purs de
  `bmad-ui/src/chat.rs` (`compactage_suffixe_par_methode_et_note_par_tour`,
  `une_note_par_tour_repetitions_au_ledger_seulement`, `suffixe_retire_au_tour_suivant`,
  `inv2_aucun_residuel_sans_evenement`) et par `bmad-engine` (émission verbatim de l'événement).
- **Note FAINT au relire** : vérifiée en direct (capture 05), pas seulement en test.

## Écarts / observations datées

- **Obs. 2026-12-24** — La molette via le portal RemoteDesktop est intermittente : le scroll ne
  porte que si le pointeur repose sur la colonne défilante ; sinon l'événement est ignoré.
  Comportement de l'environnement de test, pas de l'app (le ScrollArea répond normalement à la
  molette sous wayland natif).
- **Obs. 2026-12-24** — Après un clic sur l'interrupteur automatisme, la colonne a été observée
  revenir en haut du défilement (deux fois, première instance). Probablement un reset d'offset du
  ScrollArea lors du renvoi `Configurer`/re-render ; cosmétique, hors périmètre de correction de
  la slice, consigné ici comme finding.
- **Obs. 2026-12-24** — `Ctrl+A` (sélectionner tout) ne fonctionne pas dans les champs texte via
  le chord portal de l'environnement de test ; contourné par Backspace. Limitation harness, pas app.
- La scrollbar overlay 8 px : style posé par `peindre_panneau` et restauré avant retour (chat non
  affecté, tests verts) ; la capture n'a pas figé le scrollbar (overlay éphémère egui, fondu après
  interaction) — absence de preuve visuelle directe, compensée par l'inspection du code et le
  rendu global de la colonne.

## Verdict

Revue visuelle et fonctionnelle COMPLÈTE pour tout ce qui est vérifiable sans modèle réel ;
les deux points non vérifiables en direct (suffixe live, scrollbar éphémère) sont consignés avec
leur couverture par tests purs, conformément à AGENTS.md.