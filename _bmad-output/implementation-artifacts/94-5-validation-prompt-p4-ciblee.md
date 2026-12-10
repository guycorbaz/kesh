# Prompt : validation P4 de la fiche 94-5 (crates, dette et gardes), passe ciblée

Passe ciblée, contexte frais, en français, **une seule lentille**, sur la seule remédiation de la P3 : le commit « 94-5 : validation P3 remédiée… » sur `epic/94-nettoyage-issues-simples` (`git log --oneline -3`), c'est-à-dire `git show <ce commit> -- _bmad-output/implementation-artifacts/94-5-crates-dette-et-gardes.md`. Modèle : Sonnet (la P3 était Haiku) ; un diff unique aplati. Rapport de la P3 : `kesh-gate-logs/e94/94-5/validation-P3.md` si présent (à lire **après** ta lecture du diff).

## La lentille

**Chaque ligne citée et chaque affirmation ajoutées par la remédiation sont-elles vraies au code ?** Une sortie `grep -nF` ou `sed -n` citée pour chacune :

1. D4 : `sources_kesh_api()` (`textes_coherents.rs:1266-1280`) rend-elle le texte brut, et la garde (`:1446`) ne retire-t-elle pas les commentaires aujourd'hui ? Le nom `InvoiceNotPdfReady` hors `errors.rs`, hors modules de test et hors lignes dont le premier contenu est `//` figure-t-il **exactement** à `invoice_email.rs:1126` et `invoice_pdf_service.rs:1081` (relever par `grep -rn "InvoiceNotPdfReady" crates/kesh-api/src`, vérifier que les autres lignes sont soit dans un `#[cfg(test)] mod`, soit des commentaires) ? Existe-t-il un commentaire en fin de ligne de code portant le nom, hors des tests (angle mort) ? L'AC-4 dit-il toujours deux ?
2. `credit_notes.rs` : `ids` à `:568`, `sites` à `:684`, contrôle des archivés `:684-726`, `revenue_ids` `:564-567` ?
3. Chaque `#[cfg(test)]` de D9 est-il bien à la ligne citée (`lib.rs:31`, `pre_upgrade_backup.rs:431`, `kesh-core/src/exchange_rates/parse.rs:735`, `kesh-core/src/bank_imports/manual.rs:814`, `qr_decode.rs:23`, `bootstrap.rs:47`, `config.rs:1660`, `jwt.rs:83` et `:171`, `invoice_email.rs:1074` et `:1080`, `kesh-db/src/post_restore.rs:823` et `:874`, `kesh-qrbill/src/texte.rs:110` et `:120`, `kesh-qrbill/src/pdf.rs:1348`) ?
4. Les quatre autres lignes corrigées : `email_test.rs:113` (`fn rejet_du_corps`), `bank_accounts.rs:1009` (`fn ensure_open_in_tx`), `kesh-api/src/routes/journal_entries.rs:577` (`let aujourd_hui = state.horloge.aujourd_hui();`), `docs/api-external.md:1782` (`INVOICE_NOT_PDF_READY`). Reste-t-il dans la fiche une occurrence de l'ancienne valeur (`grep -nF` de `journal_entries.rs:579`, `1761-1764`, `email_test.rs:105`, `:1007`, `lib.rs:32`) ?
5. Le Change Log dit-il vrai (aucun finding écarté, liste des lignes concordantes) ?

Les autres axes (le remède lui-même, les décisions des passes précédentes, les traductions, le texte arrêté par Guy) : **non exercés ici**, à déclarer comme tels.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `mariadb`, `sed -i`, ni script du dépôt (`scripts/prepare-release.sh`, `scripts/langage-clair.py` et tout script mutant compris). Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée. Les **deux** premiers axes de la P2 (D4 et D9) sont ceux d'un premier recyclage : la sévérité se déplace vers ce qu'on vient d'écrire.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non exercés (liste exigée : un « 0 finding » sans elle ne compte pas).
