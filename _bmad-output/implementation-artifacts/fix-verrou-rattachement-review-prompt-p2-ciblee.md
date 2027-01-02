# fix-verrou-rattachement — revue de code, P2 (passe ciblée, Opus, contexte frais)

Une seule lentille : **la remédiation de la passe 1**, soit le commit « Remédiation de la revue de code, passe 1 » et celui qui ajoute ce prompt (`git log --oneline -4`, puis `git show` de chacun). Fiche : `_bmad-output/implementation-artifacts/fix-verrou-rattachement.md`, branche `local/fix-verrou`, arbre `<worktree>`. Rapport remédié : `$GATE_LOGS/verrou/revue-code-p1.md`. Lis d'abord `CLAUDE.md` (Review Iteration Rule).

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh`, ni redirection ; jamais de kill par motif. La branche porte un lot de sécurité non public : rien n'en sort.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **M1, promesse** : les notes de version, le manuel et le guide limitent-ils la protection à *Rattacher à une écriture* (`…/link-entry`) ? Reste-t-il une phrase qui la promet aussi pour le rattachement proposé par la revue puis accepté ? L'angle mort de la fiche dit-il ce que fait `counterparty_ledgers` (`provider_accept.rs`) ?
2. **M2, `409 OPTIMISTIC_LOCK_CONFLICT`** : manuel (R4722), tableau du guide, index des codes et commentaire de `post_link_entry` contre `link_entry_once` et les étapes 4.2 et 4.4 de `link_entry_in_tx`.
3. **LOW 1 à 3 et 5** : commentaires de `link_entry_in_tx` et de `refuse_if_posted_by_provider`, en-tête de `reconciliation_link_entry_e2e.rs`, « quelques secondes » du manuel (`LOCK_TIMEOUT_SECS`).
4. **LOW 4** : `rattachement_refuse_si_l_autre_compte_est_occupe` prouve-t-il ce qu'il annonce, et sa mutation est-elle la bonne ? Peut-il verdir sans le correctif, ou rougir sur une machine chargée ?
5. **Manuel**, `docs/manual/` : chaque règle visible y est-elle ? Le PDF du dépôt n'est pas régénéré avant la release : aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), il ne porte pas la phrase neuve, ce qui est attendu.
6. **Fusion de `local/reunion-033`** : effet sur le reste de la branche.
7. **Propagation** : ancien texte encore présent (code, guide, manuel, fiche) ? Un constat est-il né du correctif précédent (recyclage) ?

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW, avec fichier:ligne et extrait ; toute absence ou présence affirmée s'appuie sur une sortie `grep -nF` copiée. Rapport : `$GATE_LOGS/verrou/revue-code-p2.md` (bilan chiffré, axes exercés et non exercés, constats). Un « 0 constat » sans la liste des axes ne compte pas. Réponse finale : bilan en cinq lignes.
