# Story 111.6 : sauvegarde automatique — un champ vidé ne devient plus 0 (#1813)

Status: done

*Epic 111 (corrections de la v0.28.0), story 111-6 ; issue [#1813](https://github.com/guycorbaz/kesh/issues/1813) (**P3** au kickoff). **Sans migration, sans changement du contrat de l'API.** Fiche rédigée le 2026-12-20 (Sonnet 5.5) ; **code lu sur `kesh-rel0280`**. Modèle : `integerOf` des rappels (story 71-1b, #1761).*

## Prémisse vérifiée au code — deux écarts avec l'issue

1. **Le fichier a changé de dossier** : `frontend/src/lib/features/admin-backup/AutoBackupSection.svelte` (et non `features/settings/`). Les lignes de l'issue tiennent : `Number(intervalHours)` / `Number(retentionCount)` en `:101-102` (`formUnchanged`) et `:180-181` (`save`).
2. **Seule la rétention est concernée.** La fréquence est un `<select>` (`:346-356`, options 6, 12, 24, 168 par `BACKUP_INTERVAL_HOURS`) : elle ne peut pas être vidée. La rétention est un `<input type="number" min={RETENTION_MIN} max={RETENTION_MAX} bind:value={retentionCount}>` (`:359-366`) ; Svelte 5 lie un champ vidé à `null`, et `Number(null)` vaut `0` (doc de `lib/shared/utils/number-input.ts:1-8`). **La mécanique de l'issue est exacte pour la rétention.**

## Ce que fait aujourd'hui le serveur d'un 0 (gravité)

- `PUT /api/v1/admin/backup-schedule` (`crates/kesh-api/src/routes/backup_schedule.rs:115-152`) : `BackupScheduleSettings::is_valid()` exige une fréquence dans `[6, 12, 24, 168]` et une rétention dans `RETENTION_MIN..=RETENTION_MAX` = **1..=60** (`crates/kesh-db/src/repositories/backup_schedule.rs:28-35`, `:121-122`). Un 0 est **refusé en 400 `VALIDATION_ERROR`**, « rien d'écrit, aucun audit » (doc de la route, `:127-131`), message `admin-backup-schedule-error-out-of-domain` : « Réglage de sauvegarde hors domaine : fréquence 6, 12, 24 ou 168 heures, de 1 à 60 sauvegardes conservées. » La base le refuse aussi (contraintes `chk_kesh_backup_schedule_retention`, test `repositories/backup_schedule.rs:358-362`).
- **Conséquence : aucun effacement, aucune écriture.** La rétention 0 n'atteint jamais la purge. L'écran affiche déjà `saveError` (`:195-198`, `auto-backup-save-error`) avec le message du serveur. **La prémisse « sans message » est donc fausse à la lettre** : il y a un message, mais il est générique (il nomme tout le domaine, pas le champ vidé) et écrit dans la langue de l'installation. **Gravité : P3 maintenu, voire cosmétique** (un aller-retour réseau et un message peu précis, rien d'altéré). Pas de P1/P2.
- Écart voisin de même nature : une saisie décimale (`1.5`) part en JSON non entier vers un `i32` ; elle est refusée par le serveur avec un message de désérialisation, non par le message ci-dessus (non exécuté ici, `cargo` interdit : à constater au test d'intégration, voir T1).

## Critères d'acceptation

1. **AC1** : rétention **vidée** (`null` : le champ est un `<input type="number">`, lié à un nombre) ou **non entière** (`1.5`) ⇒ **aucun appel** à `saveBackupSchedule`, message sous le champ, `data-testid="auto-backup-retention-error"`, `role="alert"`, le champ en `aria-invalid` ; l'avis disparaît à la saisie suivante.
2. **AC2** : `0` saisi **explicitement** reste un entier lisible par `integerOf` (doc `number-input.ts:20-23`, ligne `:22`) : il part au serveur, qui le refuse (400, message du serveur déjà affiché) — **le client ne double pas la borne 1..60** (variante la plus simple : le serveur est l'autorité du domaine, comportement actuel conservé). Voir Question 1.
3. **AC3** : une saisie valide (`12`) s'enregistre comme aujourd'hui (`retentionCount: 12`, `version` de `formBase`) : test existant `AutoBackupSection.test.ts:155-170` inchangé.
4. **AC4 (non-régression)** : `formUnchanged` ne change pas de comportement (`Number(null)` = 0, jamais égal à une base de 1 à 60 : un champ vidé est déjà « modifié » et `applyState` ne l'écrase pas, comportement E-6 conservé) ; seule la forme change, une seule lecture du champ par `integerOf`.
5. **AC5** : la fréquence garde `Number(intervalHours)` (sélecteur, jamais vide) — **aucun changement** ; ne pas la passer par `integerOf`.
6. **AC6 (clé neuve)** : `admin-backup-auto-retention-error` dans les **quatre** `messages.ftl` (voisine de `admin-backup-auto-retention`, `fr-CH:2692`), texte proposé : « Le nombre de sauvegardes conservées doit être un nombre entier. » ; `sitesTotal` (`i18n-keys.test.ts`) recompté **par la garde**.
7. **AC7 (serveur inchangé)** : aucun fichier Rust.

## Tâches

- [ ] **T0** — Relire `:97-104`, `:171-203`, `:359-366` à la tête de la branche d'epic rebasée.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #1813`), dans `admin-backup/AutoBackupSection.test.ts` (patron `:150-170`, `fireEvent.input(…, { target: { value: '' } })`), **chaque test nomme sa mutation** : (a) vidé (`null`) ⇒ `saveBackupSchedule` non appelé + `auto-backup-retention-error` visible (**M1** : remettre `Number(retentionCount)` à `save` → rouge) ; (b) `1.5` ⇒ même refus (**M2** : `Number()` encore → rouge) ; (c) puis `12` ⇒ appel et avis disparu ; (c') après l'avis, une saisie **sans sauvegarder** (`fireEvent.input` à `12`) fait disparaître l'avis — mutation : retirer la remise à zéro dans `oninput` (seul le reset en tête de `save()` resterait) → rouge (c') ; (d) **vidé puis relecture d'état** (`reread` après « Sauvegarder maintenant ») ⇒ le champ reste vide, non écrasé (pas de mutation : `Number(null)` = 0 ≠ 7 reste « modifié », le cas ne distingue pas le défaut du correctif ; il garde AC4 en non-régression) ; (e) `0` explicite ⇒ appel part (AC2). **Cas que l'écran ne peut pas produire** (relu : `number-input.ts:9-11`, champ lié à un nombre) : « espaces seuls » (un champ numérique les rend vides, donc `null`) et `1e1` (lié à `10`, donc entier valide qui part au serveur) ; **aucun test ne les passe en chaîne** à `integerOf` comme si l'écran les produisait. Un cas Playwright **n'est pas ajouté** : `tests/e2e/backup-schedule.spec.ts:150-162` couvre la saisie valide, et le refus est un test de composant (angle mort assumé : aucune preuve navigateur du message).
- [ ] **T2 — Le code** (`AutoBackupSection.svelte` et quatre `.ftl`) : `import { integerOf } from '$lib/shared/utils/number-input'` ; `retentionCount` typé `NumberInputValue` ; `save()` : `const retention = integerOf(retentionCount)` ; si `null` → `retentionError = i18nMsg(…)` et `return` avant `saving = true` ; sinon `retentionCount: retention`. `formUnchanged` : `integerOf(retentionCount) === formBase.retentionCount`. Avis rendu sous l'`<input>` (`:359-366`), `aria-describedby`. L'avis se remet à zéro : `retentionError = ''` à chaque saisie dans le champ (`oninput`) et en tête de `save()` (AC1, testé par T1(c)).
- [ ] **T3 — Propagation** : `grep -rn "Number(" frontend/src --include=*.svelte` sur les champs `type="number"` liés par `bind:value` (le symptôme de #1761) ; `grep -rn "integerOf" frontend/src` : sites actuels `routes/(app)/settings/dunning/+page.svelte:268,344`. **Tout autre champ numérique lu par `Number(…)` se note au Dev Agent Record** ; un défaut réel sort en issue (hors périmètre, une issue par problème).
- [ ] **T4 — Recette visuelle** (hors dépôt, `kesh-gate-logs/e111/111-6/`, thème clair, base jetable) : le champ vidé avec son message ; le champ valide.
- [ ] **T5 — Manuel** : voir ci-dessous.
- [ ] **T6 — Gates** : ciblé (`npm run check`, `npx vitest run src/lib/features/admin-backup src/lib/shared`, `lint-i18n-ownership`) ; complet au push, E2E complet au dernier commit de code.

## Question pour Guy

1. **Doubler la borne 1..60 côté écran ?** Recommandation : **non** (le serveur la dit déjà ; seule la saisie *vide ou illisible* est traitée, ce que demande l'issue). Variante plus complète si Guy la veut : refuser aussi 0 et plus de 60 avec le même message, en lisant `RETENTION_MIN`/`RETENTION_MAX` déjà importés (`:39-40`).

## Manuel (T5)

`docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, `\paragraph{Fréquence et rétention.}` (`:935`, qui dit déjà « de 1 à 60 ») : une phrase, **une fois** : un champ de nombre de sauvegardes vidé ou qui n'est pas un nombre entier est refusé par l'écran, rien n'est enregistré ; hors de 1 à 60, c'est le serveur qui refuse. Le chapitre n'a pas de puces `\keshregles` (grep = 0) : phrase de paragraphe + marqueur `% R<n>` (relever le plus haut sur toutes les refs). Contrôle : PDF aplati, « conservées ».

## Version, modules

Aucune migration ; contrat inchangé ; release `c`. **Modules** : un seul (`features/admin-backup`). Les catalogues ne comptent pas.

## Notes de version

Sauvegarde automatique : un nombre de sauvegardes conservées laissé vide ou non entier est désormais refusé par l'écran, avec un message qui nomme le champ, au lieu d'être lu comme 0 puis refusé par le serveur.

- **2026-12-21 — Passe P3 ciblée (Haiku) sur f70acb1e4, remédiée par l'orchestrateur.** 1 LOW (V3-111-6-1) : doc de `integerOf` recalée ; hors lentille : remise à zéro de l'avis ajoutée à T2. Aucun finding réfuté ; prémisses relues au code. Passe ciblée suivante (Sonnet) à suivre.

- **2026-12-21 — Passe P4 ciblée (Sonnet) sur 8ba5d35d0 : 0/0/0/3 (+1 de forme).** LOW de texte corrigés par l'orchestrateur, vérifiés par grep, sans passe de plus : V4-111-6-1 (test (c') et mutation de la remise à zéro à la saisie). **Validation terminée** pour cette fiche (P1 Opus, P2 Sonnet, P3 ciblée Haiku, P4 ciblée Sonnet). Statut : ready-for-dev.

- **2026-12-21 — Revue P2 ciblée (Sonnet) sur 496020b15..668cf4ce7 : 0/0/0/1.** R2-1 écrit comme angle mort assumé, sans code (cas rare sans effet sur les données, règle « les cas rares s'écrivent ») : un refus d'écran efface aussi le bandeau de conflit 409 alors que la version de base reste périmée ; le prochain enregistrement valide rend de nouveau 409 et le bandeau revient. **Boucle de revue close** (P1 Opus, P2 ciblée Sonnet).

- **2026-12-21 — Clôture.** Gate complet sur le serveur d'exécution (run `111-6`, tête finale 7b8a93202) : gate-ci 9 560 verts, 0 échec, 37 ignorés ; frontend 10 339 tests verts ; E2E : 7 échecs, exactement ceux de KF-029 (#97). Story `done`.

## Dev Agent Record / File List / Change Log

### Dev Agent Record (2026-12-21, Sonnet 5.5)

- **Étape 0** : sans objet (branche partie de `epic/111-corrections-bugs` à ecf86f92b). Lignes relues à la tête : `AutoBackupSection.svelte` `Number(retentionCount)` en `formUnchanged` et `save`, `<input type="number" bind:value>` ; `number-input.ts` `integerOf` : conformes à la fiche.
- **Test rouge** commité d'abord : (a), (b), (c), (c') rouges ; (d), (e) verts d'emblée (non-régression, comme prévu).
- **Correctif** : `integerOf` à `save()` (retour avant `saving = true`) et à `formUnchanged` ; `retentionError` remis à zéro à `oninput` et en tête de `save()` ; avis `auto-backup-retention-error` (`role="alert"`, `aria-invalid`, `aria-describedby`) ; clé `admin-backup-auto-retention-error` dans les quatre `messages.ftl` ; `sitesTotal` 5564 vers 5565 (recompté par la garde). Fréquence inchangée (AC5). Aucun Rust.
- **Mutations jouées** : M1 (`Number(retentionCount)` à save, avis désactivé) : (a), (b), (c), (c') rouges. Remise à zéro de `oninput` retirée : seul (c') rouge. Code restauré, `touch`, 38/38 verts. M2 est couverte par (b) (même mutation que M1, la saisie 1.5 échoue aussi).
- **Manuel** : phrase au paragraphe *Fréquence et rétention*, marqueur `% R1776` (plus haut relevé : R1774). `.tex` seulement. Contrôle du PDF aplati non fait (PDF non régénérés, règle des fichiers communs).
- **T3 (propagation)** : le grep `Number(` ne voit pas les champs `type="number"` liés tels quels (revue P1, R1-1). Inventaire des sites non résolus, chacun tracé en issue : règle d'affectation, priorité vidée à la modification ignorée en silence (#2198, P2) ; profil d'import bancaire, en-tête et index de colonnes vidés (#2199, P3) ; réglages de TVA, année vidée (`putYear(null)`) (#2200). Résolus au code : `audit-log/+page.svelte:73` (garde `Number.isInteger(n) && n > 0`), `settings/dunning` (`integerOf`), `settings/vat-rates`, sélecteurs (`journal-entries` `onPageSizeChange`).
- **Ce qui a tourné** : `npx vitest run src/lib/features/admin-backup src/lib/shared` vert (65 fichiers, 896 tests) ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS. Pas de gate complet ni d'E2E (réservés à l'orchestrateur). Aucun E2E ajouté (fiche).
- **Recette visuelle (T4) faite** (thème clair, base jetable `kesh_111_6`, preset `with-company`, backend compilé sur le second disque) : `/home/gcorbaz/devel/kesh-gate-logs/s111-6/avant-apres.html` ; captures « avant » prises en servant l'arbre d'origine (ecf86f92b) : champ vidé, 1.5, saisie suivante. Avant : message générique du serveur en bandeau (« hors domaine… ») ; après : avis sous le champ nommant le champ, disparu à la saisie de 12. Remarque : l'avis élargit la ligne du formulaire et la décale un peu (rien de bloquant). Processus arrêtés par PID, base supprimée.

### File List
- `frontend/src/lib/features/admin-backup/AutoBackupSection.svelte`, `AutoBackupSection.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`


- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW (V1-111-6-1) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `AutoBackupSection.svelte:359-366` (`type="number"` `bind:value`) et `number-input.ts:9-11` (valeur liée = nombre ou `null`) : `1e1` est lié à `10`, « espaces seuls » est vide. Corrigé : AC1 réduit aux cas atteignables (vidé, `1.5`), les deux cas inatteignables écrits comme tels, T1(a) précisé.
- **2026-12-21 — Passe P2 (Sonnet), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (V2-111-6-1) ; sur l'epic : 0/0/1/8. **Aucun finding réfuté.** Prémisses relues au code : `AutoBackupSection.svelte:101-102` (`Number(retentionCount)` dans `formUnchanged`). Corrigé : AC4 requalifié en non-régression, M3 retirée.
- **2026-12-21 — Revue P1 (Opus) : 0/0/1/4, remédiée.** R1-1 (MEDIUM) traité hors code : puce T3 réécrite, trois sites tracés (#2198, #2199, #2200). R1-2 : `saveError` et `conflict` remis à zéro avant le retour du refus d'écran, test (f). R1-3 et R1-4 : l'avis sort du `<label>`, `<p>` sous la rangée, `aria-describedby` conservé. R1-5 : assertions `aria-describedby`/`id`/hors-label dans (a), bandeau serveur dans (e). M2 n'est pas une mutation distincte de M1 : (b) s'ajoute à M1. Mutations jouées : retrait de la remise à zéro avant la garde, (f) seul rouge ; retrait de `aria-describedby`, (a) seul rouge ; `{#if saveError}` désactivé, (e), (f) et le test 400 existant rouges ; code restauré, `touch`. Ce qui a tourné : `npx vitest run src/lib/features/admin-backup src/lib/shared` vert (65 fichiers, 897 tests) ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; captures « après » 0 à 5 reprises sur `kesh_111_6` (supprimée), port 3466, thème clair, processus arrêté par PID. Pas de gate complet ni d'E2E.
