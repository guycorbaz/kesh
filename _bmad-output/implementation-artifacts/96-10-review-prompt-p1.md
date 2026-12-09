# Prompt — revue de code P1 de la story 96-10 (#1880 : la fiche d'une facture fournisseur déjà dans un lot « Créé »), Opus, passe complète

Tu relis la story **96-10** de Kesh (comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5 runes), release visée v0.26.0, Epic 96.
Kesh tient les livres réels de son Project Lead : un défaut qui touche aux paiements est grave. **Aucune migration.** La story ajoute le
champ additif `openPaymentBatch { id, requestedExecutionDate } | null` à la vue de la facture fournisseur (le lot `generated`, « Créé »,
dont une ligne non libérée engage la facture) ; la fiche remplace alors le formulaire « Payer » par un avis qui nomme le lot et sa date
et y mène, pour tous les rôles. **Le refus du serveur (`POST …/pay` → `409 ILLEGAL_STATE_TRANSITION`) ne change pas.**

Worktree `/home/gcorbaz/devel/kesh-96-10`, branche `story/96-10-payer-facture-en-lot`, partie de `epic/96-corrections-p2` (fiche
rédigée à `db823393a`). Diff à relire, **aplati** : `git -C /home/gcorbaz/devel/kesh-96-10 diff db823393a <dernier commit de code>` (le
dernier commit de code est celui qui précède les commits « fiche » de fin ; vérifie par `git log --stat`). Langue du rapport : français.
Modèle : **Opus**, contexte frais.

Lis d'abord la fiche `_bmad-output/implementation-artifacts/96-10-payer-facture-en-lot.md` en entier (AC 1 à 7, tâches, Dev Agent Record,
Change Log), puis recoupe le Dev Agent Record avec les journaux hors dépôt (lecture seule)
`/home/gcorbaz/devel/kesh-gate-logs/s96-10/` : `db-tests.log`, `api-tests.log`, `mut-front.log`, `mut-rust.log`, `clippy.log`,
`front.log`, `guards.log`, `e2e-*.log`, scripts `mut-*.sh`, `e2e-*.sh`. **Captures** (thème clair, base jetable `kesh_e2e_96_10`, données
factices) : `/home/gcorbaz/devel/kesh-gate-logs/s96-10/captures/` — `21-avis-administrateur.png`, `22-avis-consultation.png`,
`23-formulaire-apres-annulation.png`, `24-avis-allemand.png`. **Regarde-les** si ton outil lit les images et dis ce que tu y vois. ⚠️ Au moment de la rédaction de ce prompt, l'E2E et les captures sont **en file** (journaux `e2e-fr.log`, `e2e-de.log`, drapeau `e2e.fin`) : si un fichier manque, déclare-le axe non exercé, n'en suppose rien.

## Ce que tu vérifies (axes)

1. **Serveur** — `in_generated_batch` (`crates/kesh-db/src/repositories/supplier_invoices.rs`) : rend désormais `(pb.id, pb.requested_execution_date)`,
   reçoit `company_id`, `ORDER BY pb.id LIMIT 1` ; ses **trois appelants** (garde de `pay`, dernier rang de `supplier_invoice_cancel_blocker`,
   `get_settlement_view_in_tx`) : le refus de `pay` et le motif d'annulation sont-ils inchangés ? le littéral `OPEN_BATCH_LINE_SQL` reste-t-il écrit une
   seule fois (`payment_batch_predicates_inventory`) ? la lecture reste-t-elle **non verrouillante** (`services_rollout`, inventaire de `services/mod.rs`) ?
   Cherche tout autre appelant (`grep -nF "in_generated_batch"`).
2. **API** — `OpenPaymentBatchResponse`, `from_parts` (`None`), `from_view` ; les neuf gestes passent par `from_view` ; `docs/api-external.md`
   (champ, sémantique `null`, « indicatif ») ; test du refus 409.
3. **Écran** — `+page.svelte` : l'avis remplace le formulaire seulement pour `status === 'open' && openPaymentBatch` ; lien `/payment-batches/{id}` ;
   date par `formatSwissDate` ; `payError` vidé dans `reloadAfterRefusal` (reachabilité réelle : dis si le cas est observable) ; aucun état où le
   bouton disparaît sans avis ; rôles (Consultation).
4. **Quatre langues** — `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` : clés `supplier-invoices-pay-in-batch` et `…-link`, paramètres
   `{ $batch }`, `{ $date }`, phrase finale (« Si la banque l'a exécuté, confirmez le lot. »), « Zahlungsstapel Nr. » en allemand ; repli du code
   identique au français ; compteurs `sitesTotal` (4282) et `CLES_RELEVEES` (530) recomptés depuis la source.
5. **Manuel et guide de l'API** (`docs/api-external.md`, contre le code) — `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, § *Régler une facture fournisseur* : le paragraphe
   « Facture déjà dans un lot de paiement « Créé » » dit-il tout ce que fait le code (lot « Créé », fichier téléchargé ou non — la 96-9, branche `story/96-9-lot-factures-deja-en-lot`, dit la même chose à la liste des lots —, date, lien, tous les rôles, annuler le lot jamais téléchargé,
   libération par un administrateur, confirmer si la banque a exécuté, refus API) ? Respecte-t-il `docs/manual/guide-de-redaction.md`
   ( : phrases ≤ 25 mots, paragraphe ≤ 5 phrases, glossaire) ? **Lis aussi les PDF** (`docs/manual/fr/user-manual.pdf`,
   aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : ils ne sont **pas régénérés** par la story (aucun PDF commité) ; dis si une
   phrase du PDF courant promet autre chose que le code.
6. **Tests et mutations** — les tests rouges d'abord ont-ils bien été écrits avant le correctif (`git log`) ? Les quatre mutations de l'AC 6 (a, b, c, d)
   ont fait rougir : relis `mut-front.log`, `mut-rust.log`. **Inventorie les sites qui ne résolvent pas** : toute construction de `SupplierInvoiceResponse`
   ou de `SupplierInvoiceSettlementView`, tout mock TypeScript de `SupplierInvoiceResponse` sans le champ (`grep -rnF "heldByConfirmedBatchId"`).
7. **Spec E2E** — `frontend/tests/e2e/payment-batches.spec.ts`, bloc « Facture dans un lot « Créé » » : prouve-t-elle ce qu'elle prétend ?

## Interdits absolus

- **Lecture seule.** N'écris aucun fichier hormis ton rapport `/home/gcorbaz/devel/kesh-gate-logs/s96-10/review-p1-opus.md`. Aucune redirection
  (`>`, `>>`, `tee`) ailleurs, aucun fichier temporaire.
- Aucun `rm`, `pkill`, `killall`, `kill`. Aucun `git` qui écrit (`checkout`, `commit`, `push`, `stash`, `reset`, `merge`, `rebase`).
- Aucun interpréteur ni script qui écrit ou compile : ni `python3`, `perl`, `node`/`npm`/`npx`, `bash -c`, `jq` ; ni **`scripts/prepare-release.sh`**,
  `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/recette-montee.sh`, `scripts/mem-guard.sh` ni aucun script du dépôt ou de `kesh-gate-logs` (ils se
  **lisent**) ; ni `make`, `latexmk`, `cargo`, `docker`, `mariadb`, `sqlx`, `curl`, `playwright`, `vitest`.
- Aucune lecture sous `~/kesh/`, `~/kesh-test/`, ni du NAS ; aucune donnée réelle.

## Rapport

Findings classés CRITICAL / HIGH / MEDIUM / LOW, chacun avec fichier:ligne et un `grep -nF` copié qui l'établit (tout finding qui affirme une
absence ou un anti-pattern se prouve). Termine par **la liste des axes exercés et des axes non exercés** (un « 0 finding » sans cette liste ne compte pas
comme passe), puis ce que montrent les quatre captures. Si une prémisse de la fiche est fausse au code, dis-le.
