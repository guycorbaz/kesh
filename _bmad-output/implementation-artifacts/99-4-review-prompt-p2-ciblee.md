# Prompt de la revue de code P2 ciblée — story 99-4 (#1984)

Passe **ciblée**, une lentille, **modèle Sonnet** (la P1 était Opus), **contexte frais**, sur **le seul commit de la remédiation** de la P1
(0/0/1/7) : `51a3a92d8` (`git show 51a3a92d8`). La remédiation ne touche que des tests, un doc-comment, `docs/api-external.md`, le manuel et
la fiche : **aucun code de production** — vérifie-le d'abord (`git show --stat 51a3a92d8`) et signale toute ligne de production changée.
La liste des findings de la P1 est au Change Log et au Dev Agent Record de
`_bmad-output/implementation-artifacts/99-4-factures-clients-filtre-paiement.md`.

## Lentille : la remédiation tient-elle ce qu'elle annonce, sans rien casser ?

1. **M1, 768 px** : les six captures `/home/gcorbaz/devel/kesh-gate-logs/s99-4/*09-768px.png` ont-elles 768 de large (`file`) ? Ouvre-en au
   moins deux (fr et de, après) : le contrôle *Paiement* est-il visible, sans libellé coupé ? Le nouvel E2E de l'AC14 dans
   `frontend/tests/e2e/invoices-paiement.spec.ts` fixe-t-il vraiment 768 px, avec une sonde positive, et prouve-t-il « aucun libellé coupé »
   (comment le mesure-t-il ?) ? Le défaut préexistant (largeur minimale de 1280 px à 768 px) est ouvert en issue #2036 : la fiche le dit-elle
   sans le présenter comme réglé ?
2. **L1, L2** : le test Consultation (`list_invoices_payment_filter_is_readable_by_consultation`) utilise-t-il vraiment le rôle Consultation
   et `paymentStatus=overdue` ? Le Vitest « Suivant garde le paiement » rougirait-il si la page oubliait `paymentStatus` en changeant de page ?
3. **L3** : le décompte de M1 corrigé (4 des 5 tests) est-il juste au fichier ?
4. **L4, L5, L7** : `docs/api-external.md` (corps texte brut, sans renvoi à `paused`) contre le code de l'extracteur ; doc-comment de
   `lister` ; R514 qui dit les deux sens, en langage clair (25 mots au plus par phrase).
5. **L6** : `avant-apres.html` montre les captures it-CH.

## Interdits

Lecture seule : ni `git commit`, `add`, `merge`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree`, ni `sed -i`, redirection,
fichier temporaire, `python3`, `cargo`, `npm`, `npx`, `vitest`, `playwright`, `docker`, `make`, `curl`, `scripts/prepare-release.sh` ni autre
script mutant. Aucune écriture GitHub (`gh` en lecture seule). Aucun sous-agent.

## Livrable

Décompte **C / H / M / L**, chaque finding avec sévérité, fichier, ligne, extrait cité et correctif proposé ; puis les axes **exercés** et
**non exercés**. Un « 0 finding » sans cette liste ne compte pas. Un CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF`.
