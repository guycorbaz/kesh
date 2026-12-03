# Story 79-2-nom-des-sauvegardes : Le nom de la sauvegarde complète porte la société, la date et l'heure (#1847)

Status: drafted (2026-12-03 ; validation à venir, à partir de la P1)

## Story

En tant qu'**administrateur** qui tient plusieurs installations ou sauvegarde plusieurs fois par jour,
je veux que **le fichier téléchargé dise de quelle société il vient et à quelle heure il a été pris**,
afin qu'aucun téléchargement n'en renomme ou n'en écrase un autre.

- Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847) (P3, `enhancement` ; proposition retenue par le Project Lead le 2026-12-02). **Epic 79**, release qui suit la v0.23.1 (numéro provisoire).
- **Aucune migration**, aucun changement de contrat (le nom vit dans `Content-Disposition`), aucune clé i18n.

## Format

`kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, par exemple `kesh-installation-exemple-sa-2026-12-02-1530.keshbackup`.

- **`<société>`** : `crate::util::slugify(&company.name, "installation")` (`crates/kesh-api/src/util.rs:39`) : minuscules, diacritiques retirés, tout hors `[a-z0-9-]` devenu `-`, tirets fusionnés, coupé à 20 caractères sans tiret final, repli `installation` si le résultat est vide. Même jeton que `kesh-export-<société>-…zip` (`exports.rs:125`, repli `company`), donc DRY et même comportement ; un nom tout en caractères non latins rend le repli. Longueur maximale du nom : 18 + 20 + 1 + 10 + 1 + 4 + 11 = 65 caractères.
- **Date et heure** : celles de Zurich, tirées d'**un seul instant** `state.horloge.maintenant()` : `kesh_core::horloge::heure_suisse(instant)` (`crates/kesh-core/src/horloge.rs:75`), formats `%Y-%m-%d` et `%H%M`. Deux appels séparés (date puis heure) peuvent tomber de part et d'autre de minuit : interdit.
- **En-tête** : toujours par `build_content_disposition` (`admin.rs:103`).

## Constat, vérifié au code de `origin/main` (fb291efc2)

- `crates/kesh-api/src/routes/admin.rs:97-102` : `format!("kesh-installation-{}.keshbackup", state.horloge.aujourd_hui().format("%Y-%m-%d"))`. Le handler `full_export` (l. 60) reçoit `current_user` ; la société se lit par `kesh_db::repositories::companies::find_by_id(&state.pool, current_user.company_id)` (même appel que `exports.rs:50-51`). Un nom introuvable ou une société absente : repli `installation`, jamais un échec du téléchargement (l'archive est déjà construite).
- `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1425-1442` (`ac4_les_noms_de_fichiers_la_nuit_du_nouvel_an`) : attend `filename="kesh-installation-2026-01-01.keshbackup"` ; l'instant fixé `NUIT_DU_NOUVEL_AN` = `2025-12-31T23:30:00Z` (l. 49) est 00 h 30 à Zurich : le nom attendu devient `kesh-installation-<société>-2026-01-01-0030.keshbackup`, et la société de ce montage se lit dans `monter` (à lire à l'étape 0).
- **Les autres noms de sauvegarde** ne changent pas, choix motivé : ce sont des noms de **serveur**, triés par nom pour la rétention et reconnus par expression régulière : `auto/kesh-auto-<AAAAMMJJTHHMMSSmmm>Z.keshbackup` (`auto_backup.rs:627-629`, motif l. 70), `pre-upgrade/kesh-pre-upgrade-<horodatage>Z-<de>-to-<vers>.keshbackup` (`pre_upgrade_backup.rs:340-348`, motif l. 69) et `kesh-pre-import-…` (`admin.rs:723`, `auto_backup.rs:76`). Y insérer la société casserait le tri chronologique, la purge et la détection de l'existant. Le téléchargement d'une sauvegarde automatique sert son nom tel quel (`backup_schedule.rs:290`).
- **L'import n'impose aucun nom** : un ancien `kesh-installation-AAAA-MM-JJ.keshbackup` reste importable (à prouver par un test, AC-4).
- **Le frontend** lit le nom dans `Content-Disposition` (`frontend/src/lib/features/admin-backup/`) ; `admin-backup.api.test.ts` n'emploie que des littéraux et n'est pas touché par le format du serveur (un cas avec le nouveau format s'y ajoute, AC-5). Aucun E2E Playwright n'attend le nom (`grep kesh-installation frontend/tests` vide).

## Critères d'acceptation

- **AC-1** — Le nom suit le format ci-dessus ; `<société>` = `slugify(nom, "installation")`.
- **AC-2** — La date et l'heure sont celles de Zurich d'un même instant : à `2025-12-31T23:30:00Z`, le nom porte `2026-01-01-0030`.
- **AC-3** — Deux exports d'une même minute portent le même nom (limite assumée du format HHMM, écrite au manuel : le navigateur les distingue par « (1) ») ; deux exports de minutes différentes portent deux noms différents.
- **AC-4** — Un fichier nommé à l'ancien format `kesh-installation-AAAA-MM-JJ.keshbackup` s'importe encore (test existant de l'import, rejoué sous ce nom).
- **AC-5** — Le frontend extrait correctement le nom au nouveau format, y compris la variante `filename*=UTF-8''…` (cas ajouté à `admin-backup.api.test.ts`).
- **AC-6** — Manuel d'administration (`docs/manual/fr/admin-manual.tex:2505`, et DE, IT, EN) : la phrase actuelle « Le navigateur télécharge un fichier `kesh-installation-AAAA-MM-JJ.keshbackup` » devient, en **25 mots au plus, sans « depuis la version X »** : « Le navigateur télécharge `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup` : le nom de la société, puis la date et l'heure de Zurich. » (16 mots, à recompter sur le fichier). Le prompt de chaque passe nomme le manuel, PDF compris et aplati.

## Tests, à écrire en rouge d'abord

1. **Unitaire** (`admin.rs` ou `util.rs`, fonction pure extraite `nom_de_la_sauvegarde_complete(societe: &str, instant: DateTime<Utc>) -> String`, DRY) : société ordinaire ; accents (`Müller & Fils SA` → `muller-fils-sa`) ; nom vide, tout en espaces et tout non latin (→ repli `installation`) ; nom de plus de 20 caractères (coupé, sans tiret final) ; instant d'hiver (UTC+1) et d'été (UTC+2) ; passage de minuit de Zurich (AC-2).
2. **E2E Rust** : `jour_suisse_nuit_e2e.rs:1438` réécrit pour le nom complet ; rouge d'abord, car l'ancien nom est encore produit.
3. **Test de route** (`admin_full_export_e2e.rs`) : l'en-tête `Content-Disposition` porte le nom attendu pour une société de démonstration, et le jeton `filename*` s'accorde.
4. **Import** : AC-4.
5. **Vitest** : AC-5.

## Mutations à jouer

- M1 : retirer le slug (nom brut) : le test à accents rouge.
- M2 : retirer le repli : le test du nom vide rouge.
- M3 : lire la date en UTC (`.date_naive()` de l'instant) : le test de minuit rouge (`2025-12-31-2330`).
- M4 : deux appels d'horloge pour date et heure : non détectable par test ; **couvert par revue** et par la fonction pure à un seul instant (écrite au Dev Agent Record).
- M5 : `%H:%M` au lieu de `%H%M` : le test du nom rouge (deux-points interdits dans un nom de fichier sous Windows).
- M6 : omettre `build_content_disposition` : le test de route (`filename*`) rouge.

## Manuel, API, captures, notes de version

- **Manuel** : AC-6. **`docs/api-external.md`** : à relire ; si la page décrit le nom du fichier de `GET /admin/full-export`, la mettre à jour (le contrat d'en-tête ne change pas).
- **Captures** : aucun contrôle visible ne change ; une capture du nom téléchargé dans le navigateur (dossier de téléchargements) peut accompagner la revue, `kesh-gate-logs/`.
- **Notes de version** : « La sauvegarde complète se télécharge sous un nom qui porte la société, la date et l'heure de Zurich. »

## Hors périmètre

Les noms de `auto/`, `pre-upgrade/` et `pre-import` (voir plus haut) ; le nom des exports globaux, des rapports et du journal d'audit.
