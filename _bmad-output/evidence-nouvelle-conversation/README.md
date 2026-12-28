# Preuve visuelle — story 3.2 « Nouvelle conversation dans la fenêtre agent »

Vérification live 2026-12-28 (build `cargo build`, app gardée ouverte, captures via
computer-use-linux helper `/tmp/cu.sh` — pont Bionic en échec `Invalid URL` sur screenshot,
helper stdio natif utilisé comme dans la recette E12 S3).

- `01-dashboard.png` — dashboard, table ronde.
- `02-chat-vierge.png` — clic Winston : fenêtre vierge, bouton « ＋ Nouvelle conversation »
  entre la caption tokens (absente, 0 token) et le ✕, salutation canned + cartes.
- `03-deja-vierge.png` — clic bouton sur fil vierge : signal FAINT « Conversation déjà
  vierge — rien à effacer. Le fichier ne naît qu'au premier envoi. » au-dessus du composer
  (REQ-06). Aucun ledger créé par le clic.
- `04-brouillon.png` — brouillon tapé dans le composer (signal toujours visible, brouillon intact).
- `05-apres-envoi.png` — envoi : bulle utilisateur, erreur budget (serveur local), ledger
  `20261228-233158-5c79.jsonl` créé au premier envoi (REQ-10).
- `06-bandeau.png` — clic bouton sur fil non vide en `Repos` : bandeau Effacer/Annuler sous
  l'en-tête, fil intact, tokens + ✕ visibles (REQ-04).
- `07-annuler.png` — Annuler : bandeau refermé, fil intact, ledger toujours présent (352 o).
- `08-echap.png` — réouverture puis Échap : bandeau refermé, couche Chat toujours ouverte
  (pile non dépilée), ledger intact (INV-5).
- `09-apres-effacer.png` — Effacer confirmé : session vierge (salutation canned, cartes,
  ligne d'honnêteté pré-premier-message, aucun compteur de tokens, aucune pulsation) ;
  le seul `.jsonl` de la conversation a disparu du disque, les 26 autres ledgers intacts
  (REQ-05, REQ-08, INV-2, INV-4).

Non vérifié visuellement : suffixe brouillon du bandeau (composer vidé par l'envoi avant la
capture du bandeau — couvert par le test unitaire `wordings_bandeau_effacement` et le
test de reset qui purge le brouillon) ; journal moteur INV-1 (couvert par
`effacer_confirme_reset_vierge_et_une_seule_ouverture` : seule commande `OuvrirSession`).