# Prompt — validation P2 ciblée de la fiche `96-7-export-droits` (#1982, P1)

Tu relis, **en lecture seule**, **la seule remédiation** de la validation P1 de la fiche de story `96-7-export-droits` de Kesh (comptabilité suisse ; Rust/Axum, SvelteKit). La story réserve `GET /api/v1/exports/global.zip` aux rôles Comptable et Administrateur. La P1 (Opus, tête `eed88bfc0`) a rendu 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW ; la remédiation est le commit qui suit `eed88bfc0` sur la branche `story/96-7-export-droits` (`git diff eed88bfc0..HEAD -- _bmad-output`).

- **Modèle : Haiku. Contexte frais. Passe ciblée, une seule lentille** : *ce que cette remédiation écrit est-il vrai au code, et cohérent dans toute la fiche ?* Tu ne rejuges ni la voie retenue, ni la variante A, ni la Q1 (**ouverte, à Guy** : ne la tranche pas). Langue du rapport : français. Donne à ta lecture le diff unique aplati ci-dessus ; cite chaque ligne lue.
- Worktree : `kesh-96-7`. Fiche : `_bmad-output/implementation-artifacts/96-7-export-droits.md`.

## Interdits

Tu n'écris **aucun fichier** hors de ton rapport. Tu ne lances **ni** `cargo`, **ni** `npm` / `npx`, **ni** `make`, **ni** aucun `scripts/*` (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh`, `scripts/mem-guard.sh`), **ni** `docker`, **ni** `git commit`, `checkout`, `stash`, `restore`, `reset`, `push`, **ni** `gh` en écriture, **ni** `sed -i`, `tee`, `>` ou `>>` vers un fichier du dépôt. Rien sous `~/kesh/`. Permis : `git log|show|diff|grep`, `grep -nF`, `sed -n`, `cat`.

Rapport : `kesh-gate-logs/e96/96-7/validation-p2-ciblee.md` (le seul fichier que tu écris).

## Ce que la remédiation écrit (à vérifier un point après l'autre)

1. **Section B** : `les_deux_registres_sont_disjoints_et_connus` est bien à `exports/global.rs:735-747` et `TABLES_EXPORTEES` y reste intact ; les deux `debug_assert_eq!` sont à `:567-572`, le `csv_count` à `:587` ; l'expression `len - usize::from(!avec_journal)` est correcte pour les trois ; les cinq « restes à écrire » sont complets.
2. **Inventaire du journal** : `grouped_settlements.rs:1685` et `journal_entries.rs:1565` sont des lectures de production qui ne rendent **aucune ligne** d'audit (relis la fonction appelante : que sort-elle ?) ; `kesh-seed/src/lib.rs:618` ; la ligne « tous sous `#[cfg(test)]` » (`bootstrap.rs`, `accounts`, `invoices`, `products`, `installation_settings`, `contacts`, `bank_profiles`, `backup.rs:1688`) : pour chaque fichier, la première ligne `#[cfg(test)]` précède-t-elle bien la lecture ? AC 5 bornée à `kesh-api/src`.
3. **`imported_supplier_invoices`** : `lib.rs:838-844` est bien dans `comptable_routes` (avant son `route_layer(require_comptable_role)`) ; la table figure à `exports/global.rs:154`.
4. **Sauvegarde complète** : `kesh-db/src/backup.rs` (`referenced_files`, `ReferencedFile`) contient bien les documents fournisseurs et les PDF figés ; les textes d'écran FR, DE, IT, EN de T4 le disent juste, se correspondent (même sens aux quatre locales), et ne contiennent ni « Kesh n'en garde aucune » ni « Réservé au… ».
5. **`data-testid`** : `nav-link-export` se déduit de `navTestid` (`+layout.svelte:296-310`) pour `href = /export` ; plus aucun `nav-link-export-global` dans la fiche (`grep -nF`).
6. **M3** (« après `emit_global_export_audit` ») : l'ordre réel de `routes/exports.rs` (refus, audit, construction) rend M3 distincte de M2 et testable.
7. **`ApiKeyOperationForbidden`** : variant (`errors.rs:284`), code `API_KEY_OPERATION_FORBIDDEN` (`errors.rs:3001`), sites cités (`paypal_downloads.rs:178`, `stripe_downloads.rs:199`) ; **aucune occurrence résiduelle** de `ensure_not_pat` ou `API_KEY_MANAGEMENT_FORBIDDEN` dans la fiche, sauf pour décrire le journal d'audit (grep du symptôme sur toute la fiche, valeurs et formulations).
8. **Sites documentaires ajoutés** : `docs/api-external.md` §9 (`:1703`, `:1711`) et §10 (`:1741`), `docs/user-guide/fr/getting-started.md:96`, `docs/manual/fr/chapitres/utilisateur/faq-et-depannage-utilisateur.tex:65` existent et disent ce que la fiche prétend ; le paragraphe « seconde arrivée » ne décrit que ce cas (77-13, PR #1983 ; 80-1a sur `exports-de-souverainete.tex` et `api-external.md`).
9. **Cohérence** : l'en-tête, Q1, les notes de version, le Change Log et le fichier d'epic disent tous que la variante A est développée, que la B demande un complément et une nouvelle passe, et que le développement attend Guy ; aucun mot-clé de fermeture dans la fiche.

## Rapport

Pour chaque finding : `V2-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), constat avec la ligne lue citée, conséquence, remède. Pour tout CRITICAL ou HIGH qui affirme une absence ou un anti-pattern, la commande `grep -nF` et sa sortie. En fin : décompte recompté ; **axes exercés** et **axes non exercés** avec raison (un « 0 finding » sans cette liste ne compte pas comme passe) ; ce que tu n'as pas pu lire. Hors lentille (valeurs 175/162/60 des registres, voie retenue, manuels hors sites ci-dessus) : **non exercé**, à déclarer comme tel.
