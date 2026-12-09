# Prompt — passe ciblée P2 de la story 96-10 (#1880), Sonnet, une seule lentille

Tu relis, en contexte frais, **le seul commit de remédiation** de la revue P1 (Opus, `73af4a76a`, 0 CRITICAL / 0 HIGH / 0 MEDIUM / 6 LOW) de la
story **96-10** de Kesh (Rust/Axum, SvelteKit 5), worktree `/home/gcorbaz/devel/kesh-96-10`, branche `story/96-10-payer-facture-en-lot`.
Diff : `git -C /home/gcorbaz/devel/kesh-96-10 diff 73af4a76a HEAD -- . ':!_bmad-output'` (aplati ; les fiches se lisent à part). Rapport en français.
Fiche : `_bmad-output/implementation-artifacts/96-10-payer-facture-en-lot.md` (Change Log, Dev Agent Record). Journaux (lecture seule) :
`/home/gcorbaz/devel/kesh-gate-logs/s96-10/` (`front2.log`, `mut-l3.log`, `textes2.log`, `e2e-fr.log`, `e2e-de.log`, `captures/`).

## Lentille unique : chaque correctif L1 à L6 fait-il ce que le Change Log dit, sans rien casser ?

1. **L1** `crates/kesh-i18n/locales/de-CH/messages.ftl` (clé `supplier-invoices-cancel-blocked-in-payment-batch`) : « Zahlungsstapel » sur cette seule ligne ; aucune autre ligne touchée.
2. **L2** `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte` : `role="status"` sur l'avis ; assertion au test Vitest.
3. **L3** `supplier-open-batch-page.test.ts` : le nouveau test suit-il le chemin atteignable (refus, avis, lot annulé ailleurs, document joint refusé, formulaire rouvert sans ancien refus) et prouve-t-il la ligne `payError = ''` de `reloadAfterRefusal` (`mut-l3.log` : rouge sans elle) ?
4. **L4** manuel `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, § *Régler une facture fournisseur* : le paragraphe dit-il vrai au code (`guard_not_in_generated_batch` dans `crates/kesh-db/src/repositories/supplier_invoices.rs` ne refuse que `pb.status = 'generated'` non libéré) ? Respecte-t-il `docs/manual/guide-de-redaction.md` (phrase ≤ 25 mots, paragraphe ≤ 5 phrases) ? **Lis aussi les PDF** (`docs/manual/fr/user-manual.pdf`, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : non régénérés, dis si une phrase du PDF courant contredit le code.
5. **L5** `docs/api-external.md` : « depuis la v0.26.0 », comme la 96-9 (`grep -nF "v0.26.0" docs/api-external.md`).
6. **L6** Dev Agent Record exact sur `textes_coherents` (tourné avant la remédiation ; relance en file, `textes2.log`).
Greper le symptôme : « Zahlungslauf » restant dans les clés qui parlent d'un lot, ailleurs que la ligne 3309, est hors périmètre (le dire seulement).

## Interdits absolus

Lecture seule : aucun fichier écrit hormis `/home/gcorbaz/devel/kesh-gate-logs/s96-10/review-p2-sonnet.md`. Aucun `rm`, `kill`, `pkill`, `killall` ; aucun `git` qui écrit ;
ni `python3`, `perl`, `node`/`npm`/`npx`, `bash -c`, `jq`, `make`, `latexmk`, `cargo`, `docker`, `mariadb`, `sqlx`, `curl`, `playwright`, `vitest` ; ni
**`scripts/prepare-release.sh`**, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/recette-montee.sh`, `scripts/mem-guard.sh`, `scripts/langage-clair.py` ni aucun script mutant. Rien sous `~/kesh/`.

## Rapport

Findings CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et un `grep -nF` qui l'établit. Termine par la liste des **axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe).
