# Preuve — bug composer chat qui déborde de son cadre

Capture fournie par Gilles le 2026-12-22 (session Bionic BMAD-UX), signalant le défaut
constaté dans le composer du chat (E06-REQ-01, contrat « Composer multi-ligne »).

- `01-composer-deborde-signale-gilles.png` — texte long non interrompu (« aaaa… ») qui
  s'enveloppe sur 3 lignes : la bordure accent (pill) n'encadre que la ligne 1 ; les lignes
  2–3 se peignent sous le cadre, en collision avec le hint « Échap referme · clic hors panneau ».

Ticket associé : `_bmad-output/backlog/bug-composer-chat-deborde-de-son-cadre.md`.