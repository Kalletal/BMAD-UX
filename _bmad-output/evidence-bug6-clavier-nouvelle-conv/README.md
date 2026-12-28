# Preuve runtime — ticket 6 : saisie clavier « ＋ Nouvelle conversation »

Build courant (binaire `target/debug/bmad-ui` daté 2026-12-28 10:02, postérieur aux sources
rail.rs/main.rs) lancé sur le harness `XDG_CONFIG_HOME=…/e11-runtime/xdg`, fenêtre BMAStudio.
Vérification visuelle obligatoire AGENTS.md (widget rendu) — captures png via pont
`screenshot_file_path`, clavier via pont (`press_key`/`type_text`).

Chorégraphie (2026-12-28, ~10:07–10:09) :

1. `b06-check-state.png` — état initial : panneau Sessions ouvert, aucun anneau (focus clavier
   relâché par une session précédente) — point de départ honnête du log.
2. `b06-probe-tab.png` — 1 Tab : anneau 2 px accent sur `Rail(0)` (première icône) → le cycle
   Tab vit, la position initiale était bien « aucun focus ».
3. `b06-01-anneau.png` — 7 Tabs suivants (total 8 = 7 stops rail + bouton) : anneau 2 px accent
   (`FOCUS_RING_W`, idiom rail/chat) autour de « ＋ Nouvelle conversation » — le contrat du
   ticket 6 (stop `BoutonNouvelleConversation` peint dans `peindre_panneau_sessions`).
4. `b06-02-activation.png` — `Entrée` sur le focusé : activation EXPlicite (même idiom que les
   boutons de décision, aucun raccourci global) → sélecteur roster ouvert ; l'anneau est relâché
   à la disparition du stop (`set_nouvelle_active(false)`, idiom `set_approbation_attendue`).
5. `b06-03-roster-clavier.png` — `ArrowDown` + `Entrée` sur le roster : navigation clavier du
   roster inchangée (BUG-03, contrat ↑↓/Entrée de `rail.rs`), chat « Sonde de test — sonde E11 »
   ouvert composeur focusé → chaîne clavier bout en bout.

Suite de tests attestée après correctifs de revue (2026-12-28) : `cargo test -p bmad-ui` =
**301 passed / 0 failed** ; `cargo build` = **0 warning** (arbre patché : garde composeur +
deux commentaires — aucun changement de rendu, la preuve runtime ci-dessus reste valide).

Instance d'app tuée par PID (2720608, environnement harness vérifié via `/proc/<pid>/environ`) ;
aucun motif auto-matchant.