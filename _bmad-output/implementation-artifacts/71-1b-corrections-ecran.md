# Story 71-1b : Corrections d'écran — délai de rappel borné, champs vidés, motif de l'assistant (#949, #1761, #1223)

Status: done (close le 2026-12-01 ; revue P1 Opus 0/0/1/4 remédiée → P2 ciblée Haiku 0/0/0/2 ; gate complet idefix vert sur la tête finale a02ad9868, run 20261201-082757 : test-fast, gate-ci et front verts, E2E 595 + les sept KF-029 seuls)

<!-- Fille de `71-1-correction.md` (découpée le 2026-11-30 : six modules ; redécoupée le 2026-12-01 : sept modules, signal de splitting déclaré au Project Lead, décision de l'orchestrateur). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-1b-corrections-ecran`. Sœurs : `71-1a-delai-smtp.md`, `71-1c-textes-octets-date.md` (#1769, #1789). Les Validations P1 et P2 de la mère (H2, M1, L1 à L3) sont remédiées ici ou en 71-1c ; leur texte intégral reste dans la fiche mère. -->

## Story

En tant qu'**Administrateur qui règle les rappels**,
je veux **qu'un délai absurde ou un champ vidé ne fasse ni paniquer le calcul ni enregistrer 0, et que le manuel dise ce que fait l'assistant**,
afin de **ne plus voir un rappel arriver trop tôt sans l'avoir voulu**.

- Issues : [#949](https://github.com/guycorbaz/kesh/issues/949), [#1761](https://github.com/guycorbaz/kesh/issues/1761), [#1223](https://github.com/guycorbaz/kesh/issues/1223) (**P3**, #1223 réduite).
- **Aucune migration, aucun changement de contrat de l'API** (un refus de plus sur une valeur déraisonnable n'en est pas un), **aucune règle comptable**.
- Modules touchés : **cinq** (`kesh-api`, `kesh-db`, frontend `dunning`, frontend `vat-rates` — ré-export —, frontend `shared/utils` ; L3 de la P4 : deux domaines, sous le seuil « plus de cinq ») ; la documentation ne compte pas. **Découpage (règle de splitting)** : la fiche portait sept modules et aucune dérogation fondée (les issues ne créent ni cycle de dépendances ni fusion intestable) ; #1769 et #1789 (P4, textes et date) sont sorties en `71-1c-textes-octets-date.md`.

## Verdict au code (`0865ab9f7`, `main`)

| Issue | Réelle sur `main` ? | Règle métier, migration, API cachées ? | Décision |
|---|---|---|---|
| **#949** | **Oui.** `kesh-db/src/repositories/dunning_eligibility.rs:130` (`row.due_date + Duration::days((grace + delay_of(1)) as i64)`) et `:136` (`jour_suisse(…) + Duration::days(delay_of(nl) as i64)`) : `chrono` panique à l'addition d'une `NaiveDate` hors plage ; `grace + delay_of(1)` est en outre une somme `i32` qui déborde. `validate_delay` (`routes/dunning_levels.rs:67-74`) ne refuse que `< 0` ; `company_dunning_settings.rs:69-73` de même pour la grâce. | Non, sous réserve de **D1**. | **Gardée**, bornes à la saisie **et** garde au calcul (les lignes déjà en base ne se re-valident pas). |
| **#1761** | **Oui**, chemin de l'issue faux : l'écran est `frontend/src/routes/(app)/settings/dunning/+page.svelte`. `:128` `Number(fDelay)` et `:189` `Number(graceInput)`. **Prémisse corrigée (H2 de la P2)** : `<Input type="number" bind:value>` (`:310`, `:236`) rend, avec Svelte 5, un **nombre** ou `null` si le champ est vidé, jamais une chaîne ; le 0 vient de `Number(null)`, non de `Number('')`. | Non : le texte d'erreur existe (`dunning-form-error-delay` `:130`, `dunning-grace-error` `:191`) ; aucune clé neuve. | **Gardée**, remède par la conversion de `decimalOf`. |
| **#1223** | **Oui**, mais motif effet de #710 (refus `AppError::Validation` en français en dur) : `onboarding.rs:1312-1316` le dit ; le manuel écrit la limite pour les **coordonnées** (`user-manual.tex:234`) mais non pour l'**échec de la mise en place** (`:246`). La traduction demande de choisir la langue source : décision de produit, doublon de #710. | Non pour la moitié documentaire. | **Gardée, réduite** à la demi-phrase au manuel d'utilisation **français** (`docs/manual/{de,en,it}/` ne portent qu'un `README.md`). L'issue **ne se ferme pas** à la fusion (`Refs`, jamais `Closes`) ; le Project Lead tranche (Q2). |

## Décisions

- **D1 — #949 : borne haute technique de 1 825 jours (5 ans), délai de niveau et période de grâce ; garde au calcul.** Décision du Project Lead du 2026-11-30 (Q1 de la mère, tranchée). `DELAY_MAX_DAYS = 1825` (`pub(crate)` dans `routes/dunning_levels.rs`, réemployée par `routes/company_dunning_settings.rs`) ; refus `Validation` en français, comme les messages voisins (#710). Au calcul, **`chrono::Duration::try_days`** (L5 de la P3 : `Duration::days` panique hors plage de `TimeDelta` pour un `i64` extrême), une somme en `i64`, puis `NaiveDate::checked_add_signed` : une ligne déjà en base au-delà de la borne ne panique plus, **sa facture n'est simplement jamais éligible** (`None` à l'une ou l'autre étape). Avec la borne, `grace + delay ≤ 3 650` : aucun débordement. Le manuel précise qu'il s'agit d'un **plafond technique, et non d'un délai légal de prescription**.
  - **L3 (P2)** : aucun contrôle local de la borne dans l'écran : un 1 826 saisi rend le `400` du serveur, dont le message est en français pour toute locale (#710), comme les messages voisins. Écrit ici comme limite connue ; le message existant de l'écran (« entier positif ») ne dirait pas la vérité sur une borne haute, et une clé neuve est hors périmètre.
- **D2 — #1761 : refus, non conservation de la valeur précédente (H2 de la P2).** La valeur liée est un `string | number | null | undefined` (le `RateInput` de la 64-1, `vat-rates.validate.ts`, dont l'en-tête `:5-7` dit que `.trim()` sur la valeur liée levait une `TypeError`). **DRY** : la conversion de `decimalOf` (`vat-rates.validate.ts:21-26`) est extraite dans `frontend/src/lib/shared/utils/` (nouvel utilitaire) et réutilisée ; **L2 (P4) : le type `RateInput` part avec elle**, sous un nom neutre (`NumberInputValue`), et `vat-rates.validate.ts` le ré-exporte sous son nom actuel (`export type { NumberInputValue as RateInput }`), pour que `validateRateInput` et ses appelants ne changent pas ; pour le délai et la grâce : un champ vidé (`null`, `undefined` ou `''` après `decimalOf`) est refusé avec le message existant ; l'enregistrement ne part pas. `0` saisi explicitement reste accepté (le délai nul est légitime). Pas de `.trim()` direct sur la valeur liée.
  - **L1 (P3) : les appelants de `decimalOf`.** `vat-rates.validate.ts` **ré-exporte** `decimalOf` (`export { decimalOf } from '$lib/shared/utils/…'`) et l'importe pour `validateRateInput` (`:30`) : les appelants `vat-rates/+page.svelte:26,168,205` et `vat-rates.validate.test.ts:5` gardent leur import inchangé, comportement identique.
  - **L2 (P3) : typage.** `fDelay` (`:39`) et `graceInput` sont aujourd'hui des `$state('10')`/`$state('5')` chaînes, réaffectées par `String(...)` (`:98,110,116,199`) : ils sont typés `string | number | null` comme `RateInput` ; les réaffectations par `String(...)` restent valides (sous-type), et `svelte-check` reste vert (contrôlé à `npm run check`).
- **D3 — #1223 : moitié documentaire seulement.** Phrase ajoutée à `docs/manual/fr/user-manual.tex`, à la puce « si la mise en place échoue » (`:246`) : « le motif peut être rédigé en français quelle que soit la langue de l'interface (\#710) », sur le modèle de `:234`. Aucun PDF commité. **Consigne pour le corps de la PR (L1 de la P2)** : `Closes` pour #949 et #1761 ; **`Refs #1223`, jamais `Closes`** (la PR est un squash : le mot-clé n'est écrit que dans le titre ou le corps de la PR).

## Critères d'acceptation

1. **#949 — saisie.** `POST`/`PUT /api/v1/dunning-levels` avec `delayDays = 1826` rend `400 VALIDATION_ERROR` ; `1825` passe ; `PUT /api/v1/company/dunning-settings` avec `gracePeriodDays = 1826` rend `400`, `1825` passe.
2. **#949 — calcul.** Avec en base un niveau à `delay_days = 2_000_000_000` (inséré par le dépôt, hors route) et une grâce `2_000_000_000`, le calcul d'éligibilité **ne panique pas** et ne rend pas la facture éligible ; une configuration saine rend le même résultat qu'avant (tests existants de `dunning_eligibility.rs` inchangés et verts).
3. **#949 — manuel.** Le **manuel d'administration** (`docs/manual/fr/admin-manual.tex`, section « Rappels débiteurs (réglages) », `:1601-1617`) doit dire, à la puce **Délai** (`:1610`) et à la **Période de grâce** (`:1615-1617`), que chacun va jusqu'à 1 825 jours (5 ans), **plafond technique et non délai légal de prescription**, et qu'un champ vidé est refusé (M1 de la P4) ; `user-manual.tex:2114` ne fait que renvoyer à l'administrateur et reste sans phrase. Contrôle : `grep -n "1\\\\,825\|1825\|1 825" docs/manual/fr/admin-manual.tex` en trouve aux deux sites.
4. **#1761 — champs vidés.** Sur `/settings/dunning`, vider « Délai » puis enregistrer affiche `dunning-form-error-delay` dans le bloc d'erreur commun du formulaire (`dunning-form-error`, `+page.svelte:130` ; L1 de la P4) et **n'appelle pas** `createDunningLevel`/`updateDunningLevel` ; vider « Grâce » affiche `dunning-grace-error` et n'appelle pas `updateDunningSettings`. Le test couvre **les deux valeurs de champ vidé, `null` et `''`** (L2 de la P3 : un test de seule saisie valide ne tue pas la mutation « retirer la garde »). `0` saisi explicitement reste accepté ; **une valeur valide saisie après coup s'enregistre sans `TypeError`** (valide, vide, puis valide). La clause « espaces seuls » est sans objet (L2 de la P2).
5. **#1223 — manuel.** `user-manual.tex` porte la phrase de D3 à `:246` ; `grep -c '\\#710'` y trouve une occurrence de plus. Aucun manuel de, en, it.
6. **Aucune régression** : pas de clé i18n neuve (le compteur `sitesTotal` de `i18n-keys.test.ts` ne bouge pas) ; les tests des taux de TVA restent verts après l'extraction de `decimalOf` ; aucune migration ; aucun PDF commité.

## Tâches

- [ ] **T1 — #949, bornes et garde** (AC 1-3).
  - [ ] `routes/dunning_levels.rs:67-74` `validate_delay` : borne haute `DELAY_MAX_DAYS = 1825` et message ; `routes/company_dunning_settings.rs:69-73` : idem pour la grâce.
  - [ ] `kesh-db/src/repositories/dunning_eligibility.rs:130` et `:136` : somme en `i64`, `Duration::try_days` puis `checked_add_signed` ; `None` → non éligible (`false`), commentaire qui dit pourquoi. `grep -n "Duration::days" crates/kesh-db/src/repositories/dunning_eligibility.rs` : zéro site nu à la fin.
  - [ ] Manuel d'administration, `admin-manual.tex:1610` et `:1617` (AC 3).
- [ ] **T2 — #1761, champs vidés** (AC 4) : extraire `decimalOf` vers `shared/utils/` avec ré-export (D2, L1) ; `settings/dunning/+page.svelte:128` et `:189` ; types de `fDelay` et `graceInput` (D2, L2) ; test Vitest (`dunning-page.test.ts`, voisin de `:222-231`).
- [ ] **T3 — #1223, manuel** (AC 5) : phrase de D3 ; l'issue reste ouverte.
- [ ] **T4 — propagation** : grep du symptôme sur tout le dépôt, valeur et non formulation : `\b1825\b`, `Number(` appliqué à une valeur liée d'un `<Input type="number">` (autres écrans : relevé en issue, jamais corrigé ici).

## Tests (récapitulatif)

| AC | Test | Fichier |
|---|---|---|
| 1 | `delayDays` 1825 / 1826 ; `gracePeriodDays` 1825 / 1826 | `crates/kesh-api/tests/dunning_config_e2e.rs` |
| 2 | niveau et grâce à 2 000 000 000 en base : pas de panique, facture non éligible ; une facture saine reste éligible | `crates/kesh-db/tests/dunning_eligibility.rs` |
| 4 | « Délai » vidé et « Grâce » vidée (`null` **et** `''`) : erreur, aucun appel ; `0` accepté ; saisie valide après coup sans `TypeError` | `frontend/src/routes/(app)/settings/dunning/dunning-page.test.ts` |

Mutations à faire tuer : retirer `try_days`/`checked_add_signed` (test 2 doit paniquer) ; revenir à `Number(…)` sans garde (test 4).

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e71-1b/`)

Contrôle visible touché : `/settings/dunning` (champ vidé : erreur sous le champ, délai puis grâce ; refus de 1 826 par le serveur). Une capture par état, en `fr-CH`.

## Gates et exécution

- **Entre deux passes** : gate ciblé (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(dunning_config_e2e) | binary(dunning_eligibility)'`, Vitest des fichiers touchés). **Gate complet** au dernier commit de code (obligatoire : `kesh-db` touché), E2E complet une fois à la revue.

## Fichiers

`crates/kesh-api/src/routes/{dunning_levels,company_dunning_settings}.rs` ; `crates/kesh-db/src/repositories/dunning_eligibility.rs` ; `frontend/src/routes/(app)/settings/dunning/+page.svelte` ; `frontend/src/lib/shared/utils/` (utilitaire `decimalOf`) ; `frontend/src/lib/features/vat-rates/vat-rates.validate.ts` (ré-export) ; `docs/manual/fr/admin-manual.tex` (AC 3) ; `docs/manual/fr/user-manual.tex` (AC 5) ; tests ci-dessus.

## Questions pour le Project Lead

- **Q2 (D3)** : #1223 reste ouverte après cette story (le motif reste en français, sous #710) : la fermer en renvoyant à #710, ou la laisser ?
- **Signal de splitting (déclaré)** : la fiche portait sept modules ; découpée en 71-1b (quatre) et 71-1c (trois). La borne de six stories de l'Epic 71 est à contrôler : une fille de plus (71-1c).

## Notes de version (v0.22.1 ou la release du 2026-12-04)

- **Correction.** Un délai de rappel ou une période de grâce au-delà de 1 825 jours (5 ans, plafond technique et non délai légal de prescription) est refusé ; un champ de ces réglages vidé n'est plus enregistré comme 0.
- **Texte.** Le manuel signale que le motif d'échec de l'assistant peut rester en français.

## Validation P3 (Sonnet 5.5, contexte frais ; passe complète) — 2026-11-30

Décompte : **0 CRITICAL / 0 HIGH / 1 MEDIUM / 5 LOW**. Axes exercés (au code `0865ab9f7`) : #949 (`dunning_eligibility.rs:130,136`, `dunning_levels.rs:67-74`, `company_dunning_settings.rs:69-73`, tous les `Duration::days` des sites de relance), #1761 (`dunning/+page.svelte:39,69,98,110,116,128,189,236,310`, `vat-rates.validate.ts:5-26`, appelants de `decimalOf`), #1769 (quatre `messages.ftl` `:653`/`:659`, `invoice-number-format.ts:305-312`, tests existants), #1789 (`settings/+page.svelte:1138-1163`, `swiss-date.ts:67`), #1223 (`user-manual.tex:234,246`), consigne `Refs #1223`, modules, tests, manuel FR (texte et PDF aplati). Non exercés : exécution des tests et mutations (interdit), recette visuelle, manuels de/en/it (inexistants, déjà noté).

Confirmé : `Duration::days` n'a que ces deux sites en relance ; la borne de 1 825 j. fait `grace + delay ≤ 3 650` (pas de débordement `i32`) et la fiche la dit « plafond technique, non délai légal » (D1, AC 3 ; le manuel ne parle pas de la grâce : la condition de l'AC 3 est juste, et l'écriture va à `user-manual.tex:2114`) ; « octets » est déjà le mot du message voisin `invoices-format-error-too-long` (`:654`, de « Bytes », en « bytes ») ; `formatSwissDate` lit bien `AAAA-MM-JJ` ; `Refs #1223` est posé (D3) ; la seconde apparition de `booksLockedThrough` (`:1161`) n'affiche rien.

- **M1 — la dérogation à la règle de splitting n'est pas fondée, et le compte est faux.** (a) La règle n'admet de dérogation que si le découpage crée des cycles de dépendances ou des fusions intestables ; « cinq issues indépendantes, sans code partagé » est l'argument **pour** découper. (b) Le compte omet `features/vat-rates` (`vat-rates.validate.ts`, production modifiée par l'extraction de `decimalOf`) et l'utilitaire partagé : **sept** modules, pas six (kesh-api, kesh-db, kesh-i18n, dunning, settings, invoices, vat-rates/shared). **Sortir #1789 seule** (module `settings`) ramène à six par ce compte exact, à cinq seulement par celui de la fiche : insuffisant. **Proposition concrète** : 71-1b = #949 + #1761 + #1223 (kesh-api, kesh-db, dunning, vat-rates/shared : **quatre** modules, aucun mélange d'urgence) ; nouvelle 71-1c = #1769 + #1789 (P4, textes et date : kesh-i18n, invoices, settings : **trois** modules, aucun code partagé). La borne de six stories de l'épic 71 est à contrôler par le Project Lead (une fille de plus). Supprimer Q3 et la section « Dérogation » au profit du découpage, ou, si le Project Lead tient à une seule story, la reformuler comme demande de décision sans prétendre la règle satisfaite.
- **L1** — extraction de `decimalOf` : les appelants à reprendre ne sont pas nommés. Il y a `vat-rates/+page.svelte:26,168,205` (import depuis `vat-rates.validate`), `vat-rates.validate.test.ts:5` et `validateRateInput` (`:30`). Soit `vat-rates.validate.ts` ré-exporte `decimalOf`, soit les trois sites changent d'import ; écrire lequel, ainsi que l'emplacement du nouvel utilitaire (`shared/utils/`).
- **L2** — T2 : `fDelay` et `graceInput` sont des `$state('10')`/`$state('5')` chaînes, réaffectés par `String(...)` (`:98,110,116,199`) ; il faut les typer `string | number | null` comme `RateInput` et dire que ces réaffectations restent valides, sinon `svelte-check` rougit. Le test doit couvrir le cas `null` (champ vidé) **et** `''` ; un test de seule saisie valide ne tue pas la mutation « retirer la garde ».
- **L3** — AC 6 : `grep -rn "caractères (max"` ne trouve que fr et it ; de (`Zeichen … (max.`) et en (`-character number (max`) lui échappent, donc un « rien trouvé » ne prouve pas les quatre locales. Greper la clé `rendered-too-long` dans les quatre catalogues.
- **L4** — tests de #1769 : aucun test existant ne cite ce message (`invoice-number-format.test.ts` ne contient que « caractères non autorisés ») ; la ligne « (existant) » et la clause « un test existant … est mis à jour » sont sans objet. Écrire un test neuf (message produit par `validate…` pour un format dont le pire cas dépasse `MAX_RENDERED_LEN`, contenant « octets »), y compris le repli quand le catalogue ne répond pas.
- **L5** — T1 : préférer `chrono::Duration::try_days` à `Duration::days` pour la durée elle-même (qui panique hors plage de `TimeDelta` pour un `i64` extrême), puis `checked_add_signed` ; avec la borne en saisie le risque est nul, mais la garde de la ligne déjà en base n'est complète qu'ainsi.

Verdict : M1 à décider par le Project Lead (découpage en 71-1b/71-1c proposé) ; L1-L5 remédiés dans la fiche.

## Validation P4 (Opus 5.5, contexte frais ; passe complète) — 2026-11-30

Décompte : **0 CRITICAL / 0 HIGH / 1 MEDIUM / 4 LOW**. Axes exercés (au code de la branche, `main` `0865ab9f7` fusionné) : remédiation `4a7ef1bf1` ; #949 (`dunning_eligibility.rs:125-140`, seuls `Duration::` du fichier à `:130`, `:136` ; `dunning_levels.rs:67-75`, `:105`, `:155` ; `company_dunning_settings.rs:66-73` ; autres lecteurs de `delay_days`/`grace_period_days`, `csv_tables.rs:989-1032` sans calcul) ; `try_days` (chrono 0.4.45 au `Cargo.lock`, `TimeDelta::try_days` disponible) ; #1761 (`settings/dunning/+page.svelte:39,41,69,98,110,116,126-131,186-191,199,236,310` ; `dunning-page.test.ts:58-59`, `:222-231`) ; `decimalOf` (`vat-rates.validate.ts:1-30` ; appelants `vat-rates/+page.svelte:26,168,205`, `vat-rates.validate.test.ts:5,20` : tous repris par le ré-export) ; typage des `$state` ; modules ; #1223 (`user-manual.tex:234`, `:246`, `grep -c '\\#710'` = 4) ; manuels FR, dont `admin-manual.tex:1601-1617`, et PDF aplati par `pdftotext` (conforme au source à `:246`). Non exercés : exécution des tests et mutations (interdit), recette visuelle, manuels de/en/it (inexistants).

Confirmé : `try_days` est juste (sans effet pour des `i32` sommés en `i64`, mais complète la garde) ; le ré-export couvre les trois appelants et le test ; `string | number | null` admet les réaffectations par `String(...)` ; le compte des modules reste sous le seuil.

- **M1 — l'AC 3 vise le mauvais manuel, sur une prémisse fausse.** « le manuel ne parle pas de la grâce » est faux : le **manuel d'administration** a la section des réglages, `admin-manual.tex:1601` (« Rappels débiteurs (réglages) »), qui décrit le **Délai** (`:1610`) et la **Période de grâce** (`:1615-1617`). `user-manual.tex:2114` ne fait que renvoyer à l'administrateur. La borne de 1 825 jours (délai **et** grâce, plafond technique et non délai de prescription) et le refus d'un champ vidé s'écrivent donc à `admin-manual.tex:1610` et `:1617` ; l'AC 3, T1 et le grep sont à réécrire en conséquence (`user-manual.tex:2114` peut rester sans phrase).
- **L1** — AC 4 : « affiche `dunning-form-error-delay` **sous le champ** » ; le refus du délai s'affiche dans le bloc commun `dunning-form-error` (`+page.svelte:130`, `dunning-page.test.ts:59`, `blocCommun`), non sous le champ ; seule la grâce a son message propre.
- **L2** — l'extraction emporte aussi le type : `decimalOf(value: RateInput)` ; dire si `RateInput` part dans l'utilitaire (sous un nom neutre, ré-exporté par `vat-rates.validate.ts`) ou reste.
- **L3** — modules : `features/vat-rates` (production modifiée par le ré-export) et `shared/utils` sont deux domaines : cinq modules, non quatre ; sans conséquence (le seuil est « plus de cinq »).
- **L4** — la section « Validation P3 » a été condensée par la remédiation (`git show 4a7ef1bf1`) : axes et findings détaillés effacés de l'entrée d'une passe passée, contraire à « Recompter n'est pas réécrire l'historique » ; le texte reste dans `git log -p` : le dire par une annotation datée.

Verdict : remédier M1 (manuel d'administration), corriger les LOW dans le même lot, puis passe suivante ; la remédiation ne touche que la fiche et le manuel visé : une passe ciblée suffit.

## Validation P5 (Haiku 5.5, contexte frais ; passe ciblée sur le commit `76f2a9764`) — 2026-11-30

Lentille unique : la remédiation P4 (`76f2a9764`), contrôlée contre le code de `main` (`0865ab9f7`). Aucun symbole de cette story n'existe encore dans le code, attendu : la story est `drafted`.

Décompte : **0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW**. Axes exercés : M1 (AC 3, T1, D1, sites du manuel et du code), section « Validation P3 » comparée à `8e497ec5c` (`diff` du bloc entier : identique), cohérence AC/tâches/Fichiers. Non exercés : exécution des tests et mutations (interdit), recette visuelle, manuels de/en/it (inexistants).

Contrôles `grep -nF` (sorties) :
- `"admin-manual.tex"`, sites `:1610` (puce « Délai ») et `:1617` (« La période de grâce… ») : les deux lignes existent.
- `"1825"`, `"1 825"`, `"825"` sur `docs/manual/fr/admin-manual.tex` : aucune occurrence.
- `"DELAY_MAX_DAYS"` et `"try_days"` sur `crates/` : aucune occurrence (attendu, à créer).
- `diff` de la section « Validation P3 » (bloc entier, jusqu'à la section suivante) entre la fiche et `git show 8e497ec5c:` : aucune différence.

Constats :
- **L1 (M1 de la P4, « dit »)** : la remédiation écrit que le manuel d'administration « dit » déjà que chaque valeur va jusqu'à 1 825 jours et qu'un champ vidé est refusé. Faux aujourd'hui : aucune occurrence de `825` dans le manuel. Les sites `:1610` et `:1617` sont justes et la cible est bien AC 3 et T1 (« doit dire » ; le grep de l'AC 3 échoue tant que la story n'est pas faite). Lire « doit dire » à la place de « dit ».
- **L2 (Fichiers)** : AC 3, T1 et la section M1 de la P4 placent la phrase dans `admin-manual.tex`, mais la liste « Fichiers » ne nomme que `docs/manual/fr/user-manual.tex`. Ajouter `docs/manual/fr/admin-manual.tex` (le partage des fichiers se déclare au kickoff, `CLAUDE.md`, § Fusions et fichiers communs).

Vérifié, sans écart : M1 de la P4 (`:1610` et `:1617` existent ; AC 3, T1 et le grep de l'AC 3 désignent le manuel d'administration, et non plus le manuel utilisateur `:2114`) ; la Décision D1 (1 825 jours, `try_days`, `checked_add_signed`) reste cohérente avec AC 2 et T1 ; aucune contradiction AC/tâches nouvelle.

## Dev Agent Record / Change Log

### Change Log

- 2026-11-30 — Validation P2 (Opus) : 0/2/3/4, remédiée ; découpage (six modules). H2 (`null` lié par Svelte, conversion de `decimalOf`), M1 (décompte du frontend retiré : ASCII seulement, texte « octets » gardé), L1 (consigne `Refs #1223`), L2 (espaces seuls retirés), L3 (borne écrite comme limite connue) traités ici ; #949 borné à 1 825 jours (décision du Project Lead du 2026-11-30). Le reste est dans `71-1a-delai-smtp.md`. Prochaine : validation P3 (contexte frais, modèle différent).
- 2026-12-01 — Validation P3 (Sonnet) : 0/0/1/5, remédiée (M1 découpage, L1 à L5 ; voir la section ci-dessus). Prochaine : passe ciblée sur les remèdes.
- 2026-12-01 — Découpage (sept modules) : #1769 et #1789 sortent en `71-1c-textes-octets-date.md` ; la dérogation et Q3 sont supprimées ; 71-1b garde #949, #1761, #1223 (quatre modules).
- 2026-12-01 — Validation P4 (Opus) : remédiée (0/0/1/4 ; M1 manuel d'administration `:1610`, `:1617` ; L1 bloc d'erreur commun ; L2 `RateInput` déplacé sous `NumberInputValue` et ré-exporté ; L3 cinq modules ; L4 section « Validation P3 » rétablie dans son texte d'origine, repris de `git show 8e497ec5c`, la condensation de `4a7ef1bf1` annulée).
- 2026-12-01 — Validation P5 (Haiku, ciblée) : 0/0/0/2, LOW corrigés à l'étape 0 du développement (AC 3 : « dit » devient « doit dire » ; Fichiers : `admin-manual.tex` ajouté). Prémisses relues au code avant d'écrire : `dunning_eligibility.rs:130,136` (seuls `Duration::days`), `validate_delay` (`< 0` seul), `company_dunning_settings.rs:69-73`, `vat-rates.validate.ts:5-26`, `+page.svelte:39,69,128,189`, `admin-manual.tex:1610,1617`, `user-manual.tex:246` : toutes conformes à la fiche.
- 2026-12-01 — Revue P1 (Opus) : 0/0/1/4, remédiée (M1 doc-comments de `plus_jours` et `list_reminder_candidates` séparées ; L1 test `delais_absurdes…` : éligibilité au niveau 2 en configuration saine ; L2 manuel d'administration : valeur déjà en base au-delà de 1825 ; L3 « 1825 » sans espace, comme le message du serveur ; L4 `integerOf` ne lit que les chiffres décimaux, `0x10`, `1e3`, `1.0` refusés, test ajouté) ; gate ciblé vert, gate complet sur idefix à venir.

### Dev Agent Record

Agent : Sonnet 5.5 (`bmad-dev-story`). Base : `origin/epic/71-corrections-0204` (déjà à jour). Worktree `kesh-71-1b-corrections-ecran`, bases `kesh_719` et `kesh_e2e_719`, port 3719.

**Réalisé**
- **T1 (#949)** : `DELAY_MAX_DAYS = 1825` (`routes/dunning_levels.rs`, `pub(crate)`), refus `Validation` au délai (POST et PUT) et à la grâce (`routes/company_dunning_settings.rs`) ; `kesh-db/src/repositories/dunning_eligibility.rs` : fonction `plus_jours` (`Duration::try_days` puis `checked_add_signed`, somme en `i64`), `None` = facture non éligible ; `grep -n "Duration::days"` : zéro site nu. Manuel d'administration : phrase à `admin-manual.tex:1610` (délai) et `:1617` (grâce), plafond technique et non délai de prescription, champ vidé refusé.
- **T2 (#1761)** : `frontend/src/lib/shared/utils/number-input.ts` (`NumberInputValue`, `decimalOf`, `integerOf`) ; `vat-rates.validate.ts` le réexporte (`decimalOf`, type `RateInput`) : appelants inchangés ; `settings/dunning/+page.svelte` : `fDelay` et `graceInput` typés `NumberInputValue`, lecture par `integerOf` (un champ vidé est refusé avec le message existant ; `0` saisi reste accepté).
- **T3 (#1223)** : phrase à `user-manual.tex:246` ; `grep -c '\\#710'` passe de 4 à 5. Aucun PDF commité, aucun manuel de/en/it.
- **T4 (propagation)** : `\b1825\b` : seuls les sites de la story. `Number(` sur la valeur liée d'un `<Input type="number">` : **`AutoBackupSection.svelte:101-102,180-181`** (`Number(intervalHours)`, `Number(retentionCount)`) suit le même motif ; relevé pour une issue, non corrigé ici (autre module, règle de la fiche).

**Tests** : `dunning_config_e2e` (`delay_days_bounded_to_1825`, `grace_period_bounded_to_1825`), `dunning_eligibility` (`delais_absurdes_en_base_ne_paniquent_pas`), `dunning-page.test.ts` (5 tests : délai vidé en création et en modification, grâce vidée, 0 accepté, valide-vide-valide), `number-input.test.ts` (`null`, `undefined`, `''`, espaces).

**Mutations** (journal `kesh-gate-logs/e71/71-1b/mutations.log`, script `mutations.sh`, rejouées une fois : le premier passage est invalide, disque plein de la station, `No space left on device`) :
- A, `plus_jours` sans garde (retrait de `try_days`/`checked_add_signed`) : `delais_absurdes_en_base_ne_paniquent_pas` panique à `dunning_eligibility.rs:64`, 1 échec sur 8 tests joués (tué) ;
- B, retour à `Number(…)` sans garde dans la page : 4 échecs sur `dunning-page.test.ts` (tués) ; fichiers restaurés par `git checkout` puis `touch`, `git status` vide.

**Gates**
- Ciblé Rust : `nextest -E 'binary(dunning_config_e2e) | binary(dunning_eligibility)'` : 15 sur 15.
- Ciblé frontend : 4 fichiers, 75 tests verts.
- Frontend complet : `npm run check` 0 erreur (30 avertissements, aucun dans les fichiers touchés), `lint-i18n-ownership` PASS, `test:unit` 347 fichiers, 6 101 tests verts, `npm run build` réussi. `sitesTotal` inchangé (aucune clé i18n).

**Recette visuelle** (`kesh-gate-logs/e71/71-1b/captures/`, thème clair, `fr-CH`, base jetable `kesh_719`, preset `with-company`) : `01-etat-initial`, `02-delai-vide-refuse` (erreur dans le bloc commun), `03-delai-1826-refus-serveur`, `04-grace-videe-refusee`, `05-grace-1826-refus-serveur` (« La période de grâce ne peut dépasser 1825 jours. », en français, #710), `06-grace-1825-acceptee`.

**Écart déclaré** : le délai et la grâce au-delà de 1 825 jours rendent le message du serveur, sans contrôle local (L3 de la P2, limite connue).
- 2026-12-01 — Revue P2 ciblée (Haiku) : 0/0/0/2, boucle terminée. LOW de texte consignés : `integerOf` refuse `1e21` (sans effet, le serveur refuse aussi) ; une valeur hors plage de chrono rendrait la facture jamais rappelée, sans message (valeur impossible par l'API). Gate complet idefix sur la tête finale `a02ad9868` (run `20261201-082757`) : test-fast, gate-ci et front verts, E2E 595 + les sept KF-029 seuls. **Story close.**
