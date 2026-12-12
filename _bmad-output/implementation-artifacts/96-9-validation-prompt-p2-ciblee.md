# Prompt — validation P2 ciblée de la fiche `96-9-lot-factures-deja-en-lot` (#1879)

Tu relis, **en lecture seule**, la seule remédiation de la validation P1 de la fiche `_bmad-output/implementation-artifacts/96-9-lot-factures-deja-en-lot.md` (Kesh, comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5), release v0.26.0 : le commit qui suit la tête `2d66bad7d` (`git diff 2d66bad7d..HEAD`, un diff unique aplati).

- **Modèle : Haiku. Contexte frais. Passe ciblée, une seule lentille : cohérence de la remédiation avec le code et entre les sites de la fiche.** Langue : français.
- Remédiation relue : « Déjà dans un lot créé » possible dans la même fenêtre (D5, AC 6, T1, T5) ; noms `openPaymentBatchId` (liste) et `openPaymentBatch { id, requestedExecutionDate }` (fiche, 96-10) ; tableau D3 (cinq cas de lot annulé ou à ligne libérée) ; mock `i18nMsg` à interpoler ; lien sur toute la phrase ; allemand « Bereits im Zahlungsstapel Nr. … » ; cinq modules ; Q1 tranchée « non ».
- À vérifier : (a) chaque ligne du tableau D3 contre `crates/kesh-db/src/repositories/payment_batches.rs` (`cancel_batch`, `release_items`, `cancel_generated_in_tx`, déclarations `payments_rejected` et `debit_on_statement`, `OPEN_BATCH_LINE_SQL`) ; (b) `grep -nF` de `inGeneratedBatch` sur la fiche, l'epic 96 et `sprint-status.yaml` : aucun reste ; (c) l'E2E `frontend/tests/e2e/payment-batches.spec.ts:285-302` fait bien ce que la fiche dit ; (d) le manuel (`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, l. 655-661 et 835-838, **PDF compris**, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la phrase gardée reste vraie.

## Interdits

Aucun fichier écrit hors de ton rapport. Ni `cargo`, `npm`/`npx`, `make`, aucun `scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`), ni `docker`, `mariadb`, `sqlx`, ni `git commit|checkout|stash|restore|reset|push|worktree`, ni `gh` en écriture, ni `sed -i`, `tee`, `>` vers un fichier du dépôt. Permis : `git log|show|diff`, `grep -nF`, `sed -n`, `cat`.

Rapport : `kesh-gate-logs/96-9/validation-p2.md` (hors dépôt). Pour chaque finding : sévérité, preuve (`chemin:ligne`, extrait), remède minimal ; tout CRITICAL ou HIGH affirmant une absence se prouve par `grep -nF`. **Termine par la liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
