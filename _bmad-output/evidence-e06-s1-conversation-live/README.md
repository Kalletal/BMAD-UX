# Preuves visuelles — E06 S1 « Une conversation live, annulable à tout moment »

Revue visuelle et fonctionnelle obligatoire (AGENTS.md 2026-12-17), menée le 2026-12-21 via MCP
`computer-use-linux` sur l'app réelle (`cargo run` / `./target/debug/bmad-ui`), Linux (GNOME
Wayland) 1920×1200.

| Capture | Preuve |
|---|---|
| ~~`00-boot.png`~~ | Boot propre, catalogue intact, watcher actif — aucun appel réseau au boot (INV-1). **Fichier absent du dossier** (capturé en revue mais non sauvegardé ; le constat vit dans le plan, Implementation Notes). |
| `01-sessions-placeholder.png` | Panneau Sessions honnête E04 intact (« — hors ligne ») + bouton « ＋ Nouvelle conversation ». |
| `02-sessions-selecteur-entree.png` | Corps Sessions + entrée du sélecteur. |
| `03-selecteur-roster.png` | Sélecteur inline : roster P3 en direct — 9 agents, avatars hue FNV-1a, name (800) + title ; Clio surlignée. |
| `04-chat-k0-ouverture.png` | K0 à l'ouverture — AVANT correctif F1 (fil hors panneau ; conservée como preuve du finding). |
| `05-chat-k0-corrige.png` | K0 corrigé : salutation canned + cartes dans le panneau. |
| `06-chat-k0-cartes.png` | K0 final : 3 cartes dont « ▶ Lancer ton skill habituel » (skill Winston sur disque — carte conditionnelle honnête). |
| `07-composer-saisie.png` | Composer : saisie, focus ring accent, bouton Envoyer activé. |
| `08-tour-streaming.png` | Tour réel LM Studio terminé : bulle IA, arc d'honnêteté → « session en cours · suivie dans Sessions », micro-caption « 241 tok » (= usage serveur, AD-6). |
| `09…12` | Tours longs réels (story, épopée) — thread scroll ancré (stick_to_bottom), markdown brut (preview = P4). |
| `13-apres-arret.png` | Séquence d'arrêt : état après commande d'arrêt en plein flux. |
| `14-apres-clic-arret.png` | Séquence d'arrêt : après clic « ■ Arrêter » pendant le streaming. |
| `15-arret-milieu-flux.png` | Serveur coupé en pleine réponse (arrêt milieu de flux). |
| `16…18` | Réponses du modèle sur sollicitations répétitives — refus honnêtes du modèle, flux nominal. |
| `19-stub-streaming-arreter.png` | **K2 en plein flux** (stub SSE local lent) : bulle utilisateur à droite + bulle qui grossit « mot0…mot5 » + caret + bouton bleu « ■ Arrêter » + « 10 tok ». |
| `20-apres-arret-stub.png` | **Annulation acquittée** : partiel conservé (règle d'or) + ligne FAINT « Réponse interrompue à ta demande. » + composer actif. Ledger : `message{partiel:true}` + `turn_abort` ; TCP fermé côté serveur. |
| `21-esc-ferme-chat-sessions-restent.png` | Esc : chat refermé, Sessions restent (pile chat d'abord puis Sessions). |
| `22-bloc-vide-sans-modele.png` | Bloc vide re-évalué (modele vide) : wording contractuel + « Ouvrir les Réglages » + composer désactivé. |
| `23-reglages-empiles-dessus-chat.png` | « Ouvrir les Réglages » empile la vraie fenêtre Réglages au-dessus du chat. |
| `24-chat-avant-collage.png` | Follow-up presse-papiers : composer vide avant collage, Envoyer grisé. |
| `24b`/`24c-composer-nettoye.png` | Nettoyage du composer entre les deux collages. |
| `25-collage-texte.png` | Collage TEXTE vérifié : texte riche multi-lignes inséré TEL QUEL (sauts de ligne + tab conservés, richi stripé), AUCUN envoi (INV-1). Détail + finding F6 (X11 vs Wayland) dans le plan, Implementation Notes. |
| `26-collage-image-INACCESSIBLE-portal-chord.png` | Collage IMAGE hors d'atteinte dans cet environnement (chord `Ctrl+V` du portal MCP non délivré — dit explicitement dans le plan, jamais en silence). |
| `e06-test-image.png` | **Actif de test, pas une capture** : PNG 64×64 alimenté au presse-papiers pour la tentative de collage image (asset de la vérification, orphelin du tableau ci-dessus par nature). |
| `27-boot-patche.png` | Revue post-patch (2026-12-21, build corrigé) : boot propre après le lot de correctifs — catalogue + watcher actifs, rendu intact. |
| `28-sessions-placeholder-patche.png` | Panneau Sessions post-patch, ouvert par navigation clavier (Tab×N + Enter sur le rail) : placeholder E04 intact, bouton « ＋ Nouvelle conversation », backdrop, pied contractuel — rendu intact. |

**Revue post-patch (2026-12-21, seconde passe AGENTS.md) — périmètre hors d'atteinte, dit explicitement.**
L'input MCP s'est dégradée EN PLEINE session (famille du finding F5 / portal) : route `click` =
erreur `Invalid URL` sur toutes ses variantes ; route `drag` renvoyée `ok` mais frames
**pixel-identiques** (aucun hover, aucun clic) ; molette et clavier fonctionnaient d'abord (anneau
de focus visible, couche Sessions ouverte au Tab/Enter), puis plus AUCUN événement n'atteignait
l'app (frames identiques y compris après `Escape`). Conséquence : sélecteur → Winston → chat →
tour réel LM Studio → « ■ Arrêter » **non jouables en live dans cette session** — le compteur
completion et « Arrêt en cours… jusqu'à l'acquit » restent couverts par les harnais headless
(`peindre_chat_routage_des_gestes`, tests engine) et par l'inspection, pas par cette passe.
Aucune régression de rendu constatée sur ce qui était observable (boot, Sessions).

Fermeture de la fenêtre (✕) avec session ouverte → `session_end{raison:"app_exit"}` écrit au ledger
AVANT l'arrêt (acceptation E06-REQ-02, vérifié par `cat _bmad-output/chat/*.jsonl`).

Findings F1–F6 : consigné dans le plan (Implementation Notes, section revue visuelle + follow-up
presse-papiers). `timeout_s` remis à 30 après la démo (résidu E05 = 1) ; config restaurée sur
LM Studio réel.