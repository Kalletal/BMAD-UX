# Corpus fixtures — install BMad réelle reproduite dans le repo

Slice E02-REQ-02 (story 2.1, épic epic-premier-skill-disque), copié le 2026-12-17.

- **Source :** `.agents/skills/` de ce dépôt à la revision `244029c6de4220021ab5e45eded45192d4f29b59`.
  Copie intégrale (`cp -a`, vérifiée identique octet pour octet via `diff -rq`) : ce dossier est
  un miroir d'un « projet ouvert » BMad — les slices parser/catalogue doivent le pointer comme
  racine de projet et lire ces fichiers directement du disque (INV-3 : le filesystem est la base,
  jamais de store interne).
- **Effectif épinglé :** 31 skills au premier niveau (liste figée dans `tests/corpus_fixtures.rs`).
- **Attention scans futurs :** un second `SKILL.md` existe en profondeur, sous
  `.agents/skills/bmad-toolsmith/shapes/plain-skill/assets/sample-skill/` — c'est un asset modèle de
  bmad-toolsmith, pas un skill installé. Tout scan de catalogue doit compter au premier niveau
  uniquement (sinon le corpus compte 32 et le vrai disque aussi).

Recopie interdite dans un store applicatif : ce dossier sert aux tests ; l'app (REQ-05) lit le vrai
`.agents/skills/` du projet ouvert.
