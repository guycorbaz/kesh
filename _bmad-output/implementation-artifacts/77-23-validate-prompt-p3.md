# Prompt de la passe de validation P3 (ciblée) — fiche 77-23

Passe **ciblée**, **modèle Haiku** (la P2 était Sonnet : deux passes ciblées de suite changent de modèle), **contexte frais**, **une lentille** : le commit de la dernière remédiation (la P2), plus les lignes que la P2 n'a pas relues. Donne-toi un diff unique aplati : `git diff fe7a56f03..HEAD -- _bmad-output/implementation-artifacts/77-23-*.md`.

## Mission

Lentille : *chaque affirmation de ce commit et de ces lignes est-elle vraie au code, et le texte garde-t-il sa cohérence ?* Lis d'abord `CLAUDE.md` (§ *La passe ciblée*, § *Haiku-specific guardrails*) et `docs/manual/guide-de-redaction.md`. **Rien ne se réécrit** : aucun `.tex`, aucun code.

## Axes (déclare chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **C2, variante simple** (`77-23-admin-monitoring-conformite.md`, ligne C2) : le Comptable et l'Administrateur modifient ou suppriment une écriture (`crates/kesh-api/src/lib.rs:692-694`) et dévalident une facture (Comptable+, `lib.rs:794` et `:885`) ? Les limites sont-elles bien dites aux chapitres `ecritures-comptables.tex:75-130` et `facturation.tex:1147-1180` ? Une borne recopiée reste-t-elle dans la fiche ou l'inventaire (C04, C05, C11) ?
2. **« Hors données de démonstration »** (C5, F02) : `crates/kesh-seed/src/lib.rs:426` désigne-t-il bien les comptes de TVA, et lui seul ?
3. **Lignes non relues par la P2** : ouvre les fichiers et lignes cités à l'inventaire pour F09, F10, F14, F20, F22, F23, F26, F27, F29 et pour C03, C15, C19, C23, C30, M33 ; la preuve dit-elle ce qu'on lui fait dire ? Pour un finding qui affirme une absence ou une présence, `grep -nF` d'abord.
4. **Propagation** : greper `C2`, `suppression`, `dévalidation`, `bornes` sur `77-23-*` : une phrase contredit-elle la variante simple ?
5. **Change Log** : l'entrée de la P2 dit-elle la vérité (chapitres relus, aucune limite manquante) ?

## Interdits

Aucun `.tex`, code, PDF modifié. Ni `cargo`, `npm`, `make`, `docker`, ni `scripts/prepare-release.sh`, ni script qui écrit ; aucune écriture GitHub ; pas de sous-agent ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `python3 -I scripts/langage-clair.py`.

## Rendu

Findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec fichier et ligne, preuve citée, correction proposée ; le **compte C/H/M/L** ; la **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
