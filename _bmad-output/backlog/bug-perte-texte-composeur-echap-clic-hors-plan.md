---
title: "Perte du texte composeur à travers une séquence Échap + clic hors panneau"
ticket: 8
status: done
---

# Perte du texte composeur — triage 2026-12-28 : NON REPRODUCTIBLE sur le build courant

## Contexte

Finding S5-F10 de la démo pilote E08 S5 (2026-12-23, captures `16`/`16b` de
`_bmad-output/evidence-e08-s5-pilote/`) : le texte composé était perdu à travers
Échap + clic hors panneau, la stack revenant au catalogue avec le texte disparu.
Le ticket demandait de trancher « préserver le brouillon vs confirmer explicitement »
(décision produit au raffinage) ; le sweep du 2026-12-26 avait disposé « defer (ergonomie P2) ».

Ce ticket est traité dans le lot « tous les bugs du backlog » (mandat Gilles, mode
pré-approbation des plans). Première étape du protocole de lot : **dépistage empirique avant
correctif** — la leçon du triage (bugs 9/12/17 « ouverts » au board mais déjà fixés) impose
de vérifier le comportement réel du build courant avant d'écrire du code.

## Méthode du dépistage (2026-12-28)

1. **Lecture de code** — cycle de vie de l'état du composeur :
   - `EtatChat.composer` vit dans `bmad-ui/src/chat.rs` ; le seul effacement hors tests est
     `envoyer()` (chat.rs:1541) — l'envoi délibéré vide le composeur (BUG-02 satisfait par
     construction, inchangé depuis E06).
   - `BmaStudioApp.chat: Option<EtatChat>` (main.rs:685) n'est remis à `None` QU'au switch de
     racine (main.rs:1095). Les fermetures de couche — Échap (`pop_couche`, pile E03 gelée),
     ✕ (`gestes.fermer` → `pop_couche`), clic backdrop (`rail.rs`, `clic_backdrop && n > 0` →
     `pop_couche`) — ne font que popper la pile ; l'état chat survit.
   - Toute réouverture (clic carte agent table ronde — chemin partagé `ouvrir_discussion_agent`
     depuis 931fe63 ; sélecteur Sessions → roster) passe par `ouvrir_discussion_agent` qui ne
     crée l'état que si `chat.is_none()` (garde « CONTINUE E06/E09 » : un panneau déjà ouvert
     continue la conversation sans le recréer).
2. **Reproduction runtime** — build courant (`target/debug/bmad-ui`, HEAD du jour), harness
   isolé `XDG_CONFIG_HOME` scratchpad + `projet.toml` + roster « Sonde de test », pilotage
   computer-use-linux (recette AGENTS.md : captures pont `screenshot_file_path`, clavier pont,
   clics helper `/tmp/cu.sh`). Séquence fidèle au ticket : Sessions → « ＋ Nouvelle
   conversation » → roster → chat ouvert → saisie composeur (sans envoi) → **Échap** → **clic
   hors panneau** (stack revenue au dashboard) → réouverture.

## Résultat — les deux voies de réouverture conservent le brouillon

| Capture (dossier preuve) | État |
| --- | --- |
| `b08-05-saisi.png` | composeur = « brouillon bug 8 a conserver », « Envoyer » actif (AVANT) |
| `b08-06-apres-sequence.png` | Échap + clic hors panneau : stack vide, dashboard |
| `b08-07-reouverture.png` | réouverture par la carte agent : **texte conservé** |
| `b08-08-voie-selector.png` | réouverture par Sessions → sélecteur → roster : **texte conservé** |

La perte décrite au finding S5-F10 ne se reproduit plus. Attribution historique NON
ré-établie (le README de preuve E08 S5 ne pinnait pas le commit binaire ; à l'époque de la
démo la garde `if chat.is_none()` existait déjà — la mécanique exacte de la perte d'alors
reste non reconstituée, consignée ici plutôt que devinée). Ce qui est constaté : le build
courant satisfait BUG-01 par l'architecture existante (état à vie de racine + sémantique
CONTINUE), sans correctif de ce cycle.

## Évaluation des critères d'acceptation

- **BUG-01 — Brouillon conservé :** SATISFAIT (dépistage empirique, deux voies, captures avant/après).
- **BUG-02 — Vidage délibéré inchangé :** SATISFAIT (aucun code touché ; `envoyer()` seul
  efface — chat.rs:1541, inchangé depuis E06 S1).
- **BUG-03 — Non-régression pile E03 :** SATISFAIT (aucun code touché ; la séquence runtime a
  exercé Échap deux fois — pop du chat puis de la pile — comportement E03 intact).
- **BUG-04 — Preuve :** SATISFAIT (captures avant/après consignées dans
  `_bmad-output/evidence-bug8-constat-non-reproductible/` ; vérification visuelle/fonctionnelle
  du rendu réel via computer-use-linux conformément à AGENTS.md — app lancée, gestes
  observables, captures horodatées 2026-12-28).

## Finding résiduel (différé, hors AC)

Le **focus** du composeur n'est pas restauré à la réouverture par carte agent (`b08-07` :
composeur sans anneau accent ; à l'ouverture première, `focus_composer: true` est posé par
`EtatChat::nouveau`). La voie sélecteur (`b08-08`) rend le focus. Le ticket ne pinne que le
TEXTE (BUG-01) ; le focus n'est pas un critère. Consigné en finding différé plutôt que corrigé
en silence : restaurer le focus à toute réouverture = changement de comportement hors AC
(décision produit si un jour demandée).

## Disposition

Ticket clos **done** le 2026-12-28 — correctif existant (sémantique CONTINUE E06/E09 + état à
vie de racine), aucun code de ce cycle. Preuve : dossier
`_bmad-output/evidence-bug8-constat-non-reproductible/`. Finding focus résiduel différé ci-dessus.