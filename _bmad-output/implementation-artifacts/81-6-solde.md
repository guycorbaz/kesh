# Story 81-6 : Solde de l'Epic 81

Status: done

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-6-solde`,
créée pour la fiche, puis mise à jour le 2026-12-05 après la fusion de 81-1b, 81-2b, 81-3, 81-4a, 81-4b et 81-5b dans
l'epic (la branche porte cette fusion) ; **le développement ne commence qu'après la fusion de 81-1c, 81-1d et 81-5a dans
l'epic, et après une nouvelle fusion de l'epic dans cette branche** (T0). **Ordre de l'epic** : 81-1c, 81-1d, 81-5a, puis
**81-6, qui passe en dernier**. **Issue** : aucune (le `closes` éventuel est porté par la PR de l'epic). **Migration** : non.
**Dépend de** : toutes les stories de l'epic, 81-1c, 81-1d et 81-5a comprises (voir § *Recouvrements*). **Plafond** : 4 issues de dette (fichier d'epic, § *Story de solde*) :
quatre points, un par issue de dette, plafond tenu.

**Modules touchés** : `kesh-core` (`vat_codes.rs`), `kesh-api` (module `routes/`, test `textes_coherents.rs`),
`frontend` (écran des codes, assistant partagé), `kesh-i18n` (famille de clés), documentation (`docs/`).
**Fichiers communs non déclarés au kickoff de l'epic** : `routes/mcp_keys.rs`, `routes/mcp_prompts.rs`,
`routes/mod.rs`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md` et les lignes `123-125` de
`docs/migrations-idempotence-audit.md` (renommage) ; un conflit avec un autre epic se résout en gardant les deux côtés.
Aucune migration, aucune route. Le refus du chiffre 200 (AC-1) touche des routes que l'epic crée et qu'aucune
release n'a publiées : ce n'est pas un changement de contrat d'une version publiée.

## Story

En tant que **mainteneur**, je veux **solder la dette que les stories de l'Epic 81 ont laissée** (un chiffre de
formulaire admis à tort, deux doublons de code, un nom d'epic incohérent), afin de **livrer l'epic sans reliquat
évitable** et de ne pas reporter ces points d'epic en epic.

**Ce que cette story ne fait pas** : aucune fonction nouvelle ; aucune des issues du § *Hors périmètre* ; aucun
changement de comportement des routes (point 3 : même code, même message d'erreur).

## Contexte

Quatre points de dette, nés de revues de l'epic. L'existant est établi au code de **l'epic fusionné le 2026-12-05**
(81-1a à 81-1b, 81-2a/b, 81-3, 81-4a/b, 81-5b ; `76018b2f5`). **81-1c, 81-1d et 81-5a ne sont pas dans ce code** : elles
déplacent des lignes et touchent des fichiers de cette fiche (§ *Recouvrements*) ; T0 relit chaque ligne citée sur
l'epic qui les porte.

### Recouvrements avec 81-1c, 81-1d et 81-5a (lus aux fiches, 2026-12-05)

- **81-1c** (serveur, jeu suisse de vingt-sept codes, chiffres datés, `valider_code` revu) **ne retire pas le 200** :
  elle ajoute 235 à `sale` (catégorie exigée), vide `form_boxes()` d'`acquisition` (chiffre dérivé, refus neuf
  `FormBoxDerived`), exige une catégorie pour 415, et redéfinit `CHIFFRES_COUVERTS` comme les quatorze chiffres **fixes**
  du jeu (sans 200 ; elle n'en parle pas). Les chiffres datés (302, 303, 312, 313, 342, 343, 382, 383) sont **dérivés**,
  jamais dans `form_boxes()`. **Le refus du 200 sur une vente reste donc entier ici** (AC-1), la liste `sale` devenant
  `[205, 220, 221, 225, 230, 235, 280]`. 81-1c touche en revanche les mêmes fichiers : `vat_codes.rs` (liste, table de
  `valider_code`, `CHIFFRES_COUVERTS`, tests), `vat-codes.rules.ts` (règles `sale` 235, `acquisition` sans chiffre,
  `correction` 415), `vat-codes-labels.ts` (`vat-codes-box-235` ajoutée, `-383` retirée : la famille garde quinze clés
  avant cette story, **quatorze** après), `i18n-keys.test.ts`, G31 (lecture de `chiffre_facultatif`), `vat_codes_e2e.rs`
  et `routes/vat_codes.rs`.
- **81-1c, exception de désactivation** (`ne_fait_que_desactiver`, AC-10 de 81-1c) : un `PUT` au corps égal au code lu,
  `active` à `false`, n'est plus revalidé. **La limite de l'AC-4 de cette fiche change** : un code de chiffre 200 posé
  par l'API pendant le développement et **employé** pourra être **désactivé** ; il reste non modifiable ni réactivable.
  81-1c ordonne aussi le `PUT` « lecture puis règle » : un `PUT` hors forme sur un code absent rend `404`, sur une
  version périmée `409`, et seul un code lu rend `400 formBox` (AC-1, test du `PUT`).
- **81-1d** (sélecteur de code) **ne crée aucun libellé de méthode** (`vat-method-` absente de sa fiche) et ne touche ni
  `methodLabel` ni `VAT_CODE_METHOD_LABELS` ; elle réécrit les trois `<select>` d'équivalence du dialogue
  (`VatCodeDialog.svelte:428-448`), donc déplace les lignes des emplois de `methodLabel` (`:395`, `:427`) et de
  `VatCodeDialog.test.ts` (`:142`, `:255-258`). Elle ajoute des fonctions `…Label`/`…Text` candidates à la garde
  `i18n-libelle-en-dur.test.ts`, et en retire une (`optionText`, `VatCodeDialog.svelte:183`, remplacée par
  `optionsDuSelecteur`) : `CANDIDATES_ATTENDUES` (204 sur l'epic, `:571`) se recompte à T0, jamais d'un chiffre
  recopié.
- **81-5a** (formulaire d'écriture codée) emploie `codeLabel` (`vat-codes-labels.ts:85`) sans la recopier ; elle n'a ni
  200 ni libellé de méthode ni `begin`/`commit`. Son seul effet ici : lignes de `i18n-keys.test.ts`, `sitesTotal`
  et `docs/` (nouvelles occurrences de nom d'epic à rechercher, point 4).
- **81-4b, 81-5b** (fusionnées) : aucun site neuf employant les copies de `begin`/`commit` (recompte au § *Point 3*), aucun
  200, aucune méthode ; 81-4b a décalé `routes/vat_codes.rs` (copies en `:412`/`:420`).
### Existant, lu au code

**Point 1 — le chiffre 200.**
- `crates/kesh-core/src/accounting/vat_codes.rs:67-75` (lu sur l'epic) : `VatCodeKind::form_boxes()` admet `200` pour `sale`
  (`:69`, `&[200, 205, 220, 221, 225, 230, 280]`). `valider_code` (`:298`) refuse tout chiffre hors de cette liste
  (`FormBoxNotAllowed`) ; la table de commentaire de `valider_code` (`:290`) et le test
  `vente_sans_taux_interdit_la_categorie` (`:639`, boucle sur `[200, 220, …]`) citent 200. **81-1c y ajoute 235 et
  retouche le tableau et les tests, sans retirer 200** (§ *Recouvrements*).
- `:507-509` : `CHIFFRES_COUVERTS` omet déjà 200 (« total que le rapport calcule ») ; le jeu suisse ne le porte pas.
- Conception § 3.1 : le chiffre 200 est un **total calculé** du décompte (somme des bases des codes `sale` et
  `outside` comptés au chiffre d'affaires), qu'aucune ligne ne porte ; `droit-tva.md` § 9.2 le nomme « total des
  contre-prestations » (`totalConsideration`). ⚠️ **La conception § 1.1 cite pourtant 200 parmi les valeurs de
  `form_box`** : les deux paragraphes se contredisent ; la fiche suit § 3.1, et l'écart est écrit en question produit
  (Q-6-1, **tranchée par l'orchestrateur le 2026-12-05** : la proposition est suivie, § 3.1 gouverne le calcul), comme l'avaient déjà fait C-1-27 (jeu suisse « sans 200 ») et C-1b-1 (200 non proposé à l'écran).
- Écran (epic) : `frontend/src/lib/features/vat-codes/vat-codes.rules.ts:32` (`{ kind: 'sale', formBox:
  200, … }`) et `:54` (`CHIFFRES_NON_PROPOSES = [200]`, **seule valeur**), lue par `proposedFormBoxes` (`:78-86`,
  branche `|| r.formBox === current` de `:82` ; la valeur courante hors tableau est ajoutée par `:84`, indépendamment
  de la liste) ; en-têtes qui citent 200 : `vat-codes.rules.ts:4` (« 200 compris ») et `:49-53`,
  `vat-codes-labels.ts:7-8` (« 200 compris »), et l'en-tête `vat-codes.rules.ts:10-12` et le commentaire de
  `proposedFormBoxes` (`:75-76`), qui nomment `CHIFFRES_NON_PROPOSES` ; `vat-codes-labels.ts:41` (`200: ['200', 'Total des
  contre-prestations']`) ; tests `vat-codes.rules.test.ts:18-27` et `:48` (`isFormBoxAllowed('sale', 200)` vrai),
  `vat-codes-labels.test.ts:47-57` (« quinze chiffres, 200 compris » ; `toHaveLength(15)`), `VatCodeDialog.test.ts:142` et `:255-258`
  (« valeur courante : 200 posé par l'API reste montré »). Le contrôle du client (`vat-codes.validate.ts:83`,
  `isFormBoxAllowed`) refusera de lui-même un 200 courant une fois la règle retirée.
- Gardes miroir (`crates/kesh-api/tests/textes_coherents.rs`, epic ; lignes de l'epic fusionné, à relire à T0 après
  81-1c) : G31 égale `VAT_CODE_RULES` et `CHIFFRES_NON_PROPOSES` à `form_boxes()` (`OUVERTURE_DES_REGLES` `:4920`,
  `OUVERTURE_NON_PROPOSES` `:4921`, auto-tests d'extracteur `:4982` et suivantes, dont la liste `[200]` de `:5017` et
  `:5033`) ; `liste_sur_une_ligne` (`:2872`, partagée) **refuse une liste vide** (auto-test `:5040`) ; G32 (`:4912` et
  suivantes) égale les tables de libellés aux ensembles fermés, dont les chiffres de `form_boxes()` — la clé
  `vat-codes-box-200` existe dans les quatre catalogues. **81-1c y touche aussi** (G31 lit `chiffre_facultatif`, G32 suit
  235 et 383). **Leurs lignes de présentation** (tableau d'en-tête de
  `textes_coherents.rs`, `:36` pour G31 — « chiffres non proposés admis par le serveur » — et `:37` pour G32 —
  « (`vat-codes-labels.ts`) ») sont à suivre. **Garde de comptage** : `i18n-keys.test.ts` (epic) porte la
  liste attendue de la famille `vat-codes-box-` avec `'200'` (`:1582-1585`), les commentaires `:1493` et `:1517-1520`
  (« 200 compris » en `:1520`) ; le cardinal de la famille (`:1670`) est lu de la table, il suit de lui-même.
- Manuel (epic) : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:617` dit « le chiffre 200, total des
  contre-prestations que le décompte calcule, n'est pas proposé » (lignes `:616-618`, à relire à T0).

**Point 2 — libellés des méthodes, traduits deux fois.**
- Écran des réglages : `frontend/src/lib/features/vat-settings/vat-settings-labels.ts:84-93` (`methodLabel`, clés
  `vat-settings-method-effective|net-tax-rate|flat-rate`, catalogue `fr-CH/messages.ftl:5016-5018`) ; emploi
  `VatSettingsScreen.svelte:38` (import), `:141`, `:460`, `:546`. Écran des codes (epic) : emploi
  `VatCodeDialog.svelte:36`, `:395`, `:427` et `routes/(app)/settings/vat-codes/+page.svelte:37` (import), `:266`
  (lignes du dialogue décalées par 81-1d, à relire).
- Écran des codes (epic) : `vat-codes-labels.ts:66-69` (`methodLabel`, table `VAT_CODE_METHOD_LABELS`, clés
  `vat-codes-method-…`, catalogue `fr-CH/messages.ftl:5049-5051` ; réglages `:5143-5145`). **Les textes divergent** : « Taux forfaitaires » (codes) contre
  « Taux forfaitaire » (réglages) en français ; en allemand, italien et anglais, la TDFN diverge aussi
  (`Saldosteuersätze` / `Saldosteuersatz (SSS)`, `Aliquote saldo` / `Aliquota saldo (ASA)`, `Net tax rates` /
  `Net tax rate`), comme le taux forfaitaire (pluriel contre singulier).
- Gardes : `i18n-keys.test.ts` (déclarations de famille `'vat-codes-method-'` aux lignes `1581`, `1669`, `1770` de l'epic ; la
  famille `vat-settings-method-` n'y a pas de garde propre) ; G32 (`textes_coherents.rs:5205-5214`, table des
  méthodes).
  ⚠️ **Une seconde garde compte ces fonctions** : `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
  (`CANDIDATES_ATTENDUES = 204` sur l'epic, `:571` ; elle relève les
  fonctions dont le nom finit en `Label`, `Text` ou `Display`, et ses commentaires `:555` et `:561`
  citent les deux `methodLabel` ; 81-1c, 81-1d et 81-5a peuvent ajouter des candidates : recompter à T0).
- Patron : `frontend/src/lib/shared/utils/vat-category-label.ts` (81-1b, sur l'epic), hors de `lib/features/` parce que
  `lint-i18n-ownership.js` n'admet, dans un dossier de feature à tiret, que les clés qui portent son nom.

**Point 3 — `begin`/`commit` recopiés.** Quatre copies identiques de deux fonctions de transaction (message
d'erreur `begin tx: …` / `commit tx: …`, `AppError::Internal`) : `routes/mcp_prompts.rs:427-441`,
`routes/mcp_keys.rs:228-242`, `routes/vat_settings.rs:416-430`, `routes/vat_codes.rs:412-426` (81-1a, décalée de sept
lignes par 81-4b ; relu sur l'epic le 2026-12-05). Seules les
signatures diffèrent par la qualification des types (`sqlx::Transaction<'static, sqlx::MySql>` ou imports ;
`commit` prend `Transaction<'_, MySql>` dans les deux routes TVA). Les autres sites ouvrent ou valident une
transaction **en ligne**, sans fonction : `grep -rnF 'AppError::Internal(format!("begin tx: {e}"))'
crates/kesh-api/src` en rend 29, dont **25 hors des quatre copies, au message identique** (`dunning_levels.rs`
×3, `invoice_pdf_service.rs:242`, `api_keys.rs` ×2, `dunning_reminders.rs` ×2, `invoice_email.rs:555`, `vat.rs`
×3 — de la Story 11-1 —, `projects.rs` ×3, `mcp_server_settings.rs:238`, `company_dunning_settings.rs:62`,
`mcp_envois.rs:233`, `bank_accounts.rs` ×7 : **onze fichiers**), et 22 pour `commit tx: {e}` — **dont les quatre
copies**, soit 18 hors copies, dans dix fichiers — ; d'autres portent un message différent
(`setup.rs:169`, « setup begin tx ») ou une autre conversion. **Recompté le 2026-12-05 sur l'epic fusionné** (`grep -rnF` des deux messages) : 29 `begin tx` (quatre copies comprises)
et 22 `commit tx`, **inchangés** : 81-4b, 81-5b et la fusion n'ont ajouté aucun site en ligne ni employé les copies ailleurs
(`begin(&state)`/`commit(tx)` : `mcp_keys` 6, `mcp_prompts` 10, `vat_codes` 9, `vat_settings` 10 emplois). 81-1c réécrit le
`PUT` de `routes/vat_codes.rs` et peut y ajouter un emploi de la copie locale (sans effet sur cette story) ; T0 recompte.
Ces sites **pourraient** passer à l'utilitaire sans
changement de message ; ils restent **hors périmètre** parce qu'ils ne sont pas une dette de l'epic (code
antérieur ; onze fichiers, dont un seul, `routes/vat.rs`, est touché par l'epic — par 81-2a, sans que ses trois sites
`begin tx` bougent) et que le plafond est atteint : le reste se trace (AC-11).

**Point 4 — nom de l'epic.** Recompté le 2026-12-05 sur l'epic fusionné
(`grep -rniE 'epic tva-?1|tva1-[0-9]' docs README.md website`) : **`docs/api-external.md` n'en porte plus** (la reprise de
l'epic l'a renommé : 40 « Epic 81 », aucune « Epic TVA-1 ») ; restent
`docs/migrations-idempotence-audit.md` (2 « Epic TVA-1 », `tva1-1a`, `tva1-3`, `tva1-4a`, lignes `123-125`) et
`docs/MULTI-TENANT-SCOPING-PATTERNS.md` (`tva1-1a` ×3, `tva1-3` ×1, lignes `334`, `342`, `345`, `346`). Le **manuel** n'en
porte aucune : `docs/manual/fr/chapitres/administration/securite.tex:70` dit « depuis la version qui les introduit » et
« livrée avec la version qui les introduit » (numéro de version à poser à la release, AC-11 point 7), non
« Epic TVA-1 ». **81-1c, 81-1d et 81-5a écrivent dans `docs/`** (ligne d'audit de la migration de juridiction,
`api-external.md`, manuel) : leurs fiches doivent déjà dire « Epic 81 » / « Story 81-N » ; T0 recompte sur tout `docs/`,
manuel compris, et traite ce que leurs fusions auraient rapporté. Les commentaires de code, les en-têtes de
migration (P8 : un fichier appliqué ne se modifie pas, pas même un commentaire), les catalogues (commentaires) et
les tests citent aussi `tva1-…` : **historique laissé tel quel**.

## Acceptance Criteria

### Point 1 — le chiffre 200

**AC-1 — Le serveur refuse 200.** *(Non repris par 81-1c : elle laisse le 200 dans la
liste de `sale`.)* `VatCodeKind::form_boxes()` de `sale` perd 200 : après 81-1c, `[205, 220, 221, 225, 230, 235, 280]` ;
`valider_code` refuse un code `sale` de chiffre 200 par `FormBoxNotAllowed` (`400`, même code d'erreur et même
message que tout chiffre non admis). Le commentaire de `form_boxes()`, la table de `valider_code`, les tests
(boucles sur `[220, 221, …]` sans 200 ; test neuf : 200 refusé, avec et sans catégorie ; test neuf : la réunion
des `form_boxes()` des cinq genres égale `CHIFFRES_COUVERTS` — les quatorze chiffres **fixes** que 81-1c a redéfinis,
`acquisition` n'apportant plus de chiffre —, ce qui lie les deux listes une fois 200 retiré ; **si 81-1c a déjà écrit un
test de même sens, il est étendu, non doublé**) et le test d'API `vat_codes_e2e.rs` (`POST` d'un code de chiffre 200,
et `PUT` qui porte un code **existant** à 200 : `400 VALIDATION_ERROR` nommant `formBox` ; avec l'ordre « lecture puis
règle » de 81-1c, un code absent rendrait `404` et une version périmée `409`) suivent. Le jeu suisse n'est pas touché.

**AC-2 — L'écran n'a plus à cacher 200.** `VAT_CODE_RULES` perd la ligne du 200. `CHIFFRES_NON_PROPOSES` n'a que
200 pour valeur, et `liste_sur_une_ligne` refuse une liste vide : la constante **disparaît**, avec son commentaire
(`:49-53`), la branche `|| r.formBox === current` de `proposedFormBoxes` (`:82`, la valeur courante restant ajoutée
par `:84`), ses tests, son contrôle dans G31 et la constante `OUVERTURE_NON_PROPOSES` ; les auto-tests de
l'extracteur qui lisent `OUVERTURE_NON_PROPOSES` (`:5015-5021` le témoin vert à `[200]`, `:5030-5050` les quatre
témoins rouges — absente, plusieurs lignes, vide, élément illisible ; dans `g31_l_extracteur_des_regles_et_des_listes`,
`:4980`) éprouvent `liste_sur_une_ligne` sur `OUVERTURE_PART_DEDUCTIBLE` (ou une ouverture fictive) : le témoin vert
disparaît (celui de `:5022-5028` reste), les quatre témoins rouges sont gardés. (Si T0 trouve une autre valeur ajoutée par une story fusionnée, la liste
garde son rôle et perd seulement le 200.) La table de libellés des chiffres perd 200 et la clé `vat-codes-box-200`
des quatre catalogues, **et la liste attendue de la famille `vat-codes-box-` de `i18n-keys.test.ts`
(`:1582-1585`) perd `'200'`** (quatorze clés : 205, 220, 221, 225, 230, 235, 280, 400, 405, 410, 415, 420, 900, 910
une fois 81-1c fusionnée, qui y ajoute 235 et retire 383), avec ses commentaires (`:1493`, `:1517-1520`) ; le test des tables
(`vat-codes-labels.test.ts:47-58`) attend quatorze chiffres, sans 200. Les lignes de présentation de G31 et de G32
(tableau d'en-tête de `textes_coherents.rs`, `:36-37`) et l'en-tête `vat-codes.rules.ts:10-12` suivent. Les en-têtes qui disent « 200 compris » (`vat-codes.rules.ts:4`, `vat-codes-labels.ts:7-8`,
commentaires de G31 et de G32) sont corrigés. La « valeur courante hors tableau » reste montrée par le dialogue
(comportement existant : un chiffre posé par l'API s'affiche, son libellé retombe sur le chiffre seul) : le test
« valeur courante : 200 » devient « valeur courante : un chiffre hors tableau », sur un autre chiffre fictif, et
le commentaire `VatCodeDialog.test.ts:142` (« 200 n'est pas proposé ») est retiré ;
`isFormBoxAllowed('sale', 200)` devient faux (`vat-codes.rules.test.ts:48`). Les règles de 81-1c (`sale` 235,
`acquisition` sans chiffre, `correction` 415) et la lecture de `chiffre_facultatif` par G31 **restent telles quelles** :
cette story n'en retire que le 200. Le manuel
(`rapports-comptables.tex:616-618`) ne dit plus « n'est pas proposé » mais que le chiffre 200, total que le décompte
calcule, n'est pas un chiffre de code (`.tex` seul).

**AC-3 — Les gardes suivent, sans perdre leur sens.** G31 et G32 sont adaptées : les ensembles de chiffres
attendus sont ceux de `form_boxes()` sans 200 ; une sonde négative (le 200 rajouté à `form_boxes()` ou à l'écran
fait rougir la garde) est jouée une fois à la main et déclarée au Change Log. `sitesTotal` de `i18n-keys.test.ts`
est **recompté depuis la source**, non fusionné.

**AC-4 — Les données existantes.** L'Epic 81 n'étant pas publié (aucune installation ne porte de code de chiffre
200 posé par l'écran, qui ne le proposait pas), **aucune migration** ni aucune reprise. Un code de chiffre 200 posé
par l'API pendant le développement reste lisible (liste, export, sauvegarde et import d'installation, qui ne
passent pas par `valider_code`) ; sa modification est refusée tant que le chiffre n'est pas changé, **sauf sa
désactivation** (exception de 81-1c, ci-dessous, qui vaut pour tout code, employé ou non). ⚠️ **Limite
écrite, réduite par 81-1c** : un tel code **employé** ne peut plus être ni modifié (son chiffre est figé,
`VAT_CODE_IN_USE`, et le garder est refusé, `400 formBox`), ni réactivé, ni supprimé (`409`) ; **il peut en revanche être
désactivé** : l'exception de désactivation de 81-1c (`ne_fait_que_desactiver`, corps égal au code lu, `active` à `false`)
ne revalide pas les règles, 200 compris. Un test de `vat_codes_e2e.rs` le tient (code posé par SQL à 200 **et employé** au sens de la liste close
`EMPLOIS` de `repositories/vat_codes.rs` — équivalent d'un autre code, ligne d'écriture ou code par défaut d'un compte :
`PUT` de désactivation → `200`, même `PUT` qui change le libellé → `400`) ; **si le test de désactivation de 81-1c (code
posé hors des règles, acquisition à 383) se paramètre sur le code posé, il est étendu au 200, non doublé** (DRY), **à
condition que son code soit employé** (sa fiche ne le dit pas : T0 le lit) — sinon le cas du 200 employé s'y ajoute, car
c'est lui seul qui montre que le gel des codes employés ne bloque pas la désactivation ; aucune installation n'en porte, la limite reste au
Change Log et à la note de l'API. Choix C-6-1. Une note de l'API (`docs/api-external.md`, rubrique des codes TVA) dit les chiffres admis par
genre, 200 absent, avec la raison (total calculé) ; 81-1c (son AC-16) écrit dans la même rubrique `form_box` « chiffre du
décompte suisse », `FormBoxDerived` et l'exception de désactivation : la note **complète** ce paragraphe, sans le
redire.

### Point 2 — libellés des méthodes

**AC-5 — Une famille partagée.** `frontend/src/lib/shared/utils/vat-method-label.ts` exporte `vatMethodLabel(method:
string): string` (clé `vat-method-<méthode en tirets>` — `effective`, `net-tax-rate`, `flat-rate` —, repli
français, méthode brute si inconnue) et la table `VAT_METHOD_LABELS`, sur le patron de `vat-category-label.ts`
(en-tête sur la place hors `lib/features/`). `VAT_METHOD_LABELS` suit la **forme imposée** des tables lues par
l'extracteur de G32 (`libelles_d_une_table`) : `export const VAT_METHOD_LABELS: Record<string, [string, string]> = {`,
une entrée par ligne `clé: ['suffixe', 'repli'],`, aucun commentaire dans le bloc, écrite dans l'en-tête du fichier.
Les `methodLabel` de `vat-settings-labels.ts` et de `vat-codes-labels.ts` (avec `VAT_CODE_METHOD_LABELS`)
sont supprimés ; leurs appelants (`VatSettingsScreen.svelte`, écran des codes, tests) emploient l'assistant. Les
clés `vat-settings-method-*` et `vat-codes-method-*` sont supprimées des quatre catalogues et la famille
`vat-method-` ajoutée aux quatre (trois clés chacune).

**AC-6 — Gardes recomptées.** `i18n-keys.test.ts` : les déclarations des familles `vat-codes-method-` sont
remplacées par `vat-method-` (clés attendues, cardinal `Object.keys(VAT_METHOD_LABELS).length`, fichier propriétaire
`lib/shared/utils/vat-method-label.ts`) ; **81-1d ne crée aucune clé `vat-method-`** (pas de collision de famille) ;
`sitesTotal` recompté ; le commentaire de `vat-codes-labels.ts:13-15`
(familles exportées) suit, ainsi que son en-tête (`:5-8`, qui range `VatMethod::ALL` parmi les tables de ce fichier)
et les commentaires de `i18n-keys.test.ts` qui nomment `vat-codes-method-` (`:1493`, `:1517`, et les déclarations
`:1581`, `:1669`, `:1770` de l'epic ; le décompte des familles est inchangé, une famille en remplaçant une). `CANDIDATES_ATTENDUES` de `i18n-libelle-en-dur.test.ts` est **recompté par la garde, après 81-1c, 81-1d et 81-5a**
(204 sur l'epic d'aujourd'hui ; deux `methodLabel` retirés, `vatMethodLabel` ajouté), avec sa ligne d'historique datée et `conforme`/`ecartee`
relevés. **G32 est généralisée, non recopiée (DRY)** : chaque table qu'elle lit porte son fichier ; la table des
méthodes passe de `vat-codes-labels.ts` (`vat-codes-method-`) à `lib/shared/utils/vat-method-label.ts`
(`VAT_METHOD_LABELS`, famille `vat-method-`), égalée à `VatMethod::ALL` et à ses clés des quatre catalogues ; son
commentaire le dit. Le `data-testid` des cases à cocher du dialogue (`vat-codes-method-<m>`) ne change pas (ce n'est
pas une clé). Les tests de `methodLabel` de `vat-codes-labels.test.ts` (`:21`, `:31-35`, `:53-56`) passent à un test
de l'assistant ; l'import `VatMethod` de `vat-settings-labels.ts` (`:21`), s'il n'a plus d'emploi, est retiré ; les imports de
`VAT_CODE_METHOD_LABELS` (`i18n-keys.test.ts:31`, `vat-codes-labels.test.ts:18`) et de `methodLabel`
(`vat-codes-labels.test.ts:21`) deviennent ceux de `VAT_METHOD_LABELS` et de `vatMethodLabel`. L'exemple de l'auto-test
de l'extracteur de G32 (`textes_coherents.rs:5153-5155`) n'emploie le nom `VAT_CODE_METHOD_LABELS` que comme table
fictive : il peut le garder.

**AC-7 — Le texte retenu.** Les libellés sont ceux des réglages : « Méthode effective », « Taux de la dette
fiscale nette (TDFN) », « Taux forfaitaire » (singulier : nom de la méthode), dans les quatre langues — les
textes `vat-settings-method-*` de chaque catalogue, TDFN comprise (`Saldosteuersatz (SSS)`, `Aliquota saldo (ASA)`,
`Net tax rate`) ; les divergences de l'écran des codes (pluriels) disparaissent, **repli français de `VAT_METHOD_LABELS` compris** : la
table reprend `Taux forfaitaire` (singulier), non le repli `Taux forfaitaires` de l'ancienne table
(`vat-codes-labels.ts:36`). Choix C-6-2. Aucun test, Vitest ou E2E, ne lit le libellé
pluriel (recherche au 2026-12-05 : `vat-codes.spec.ts` et `VatCodeDialog.test.ts` ne lisent que des `data-testid`) ;
les captures hors dépôt (T7) montrent le singulier.

### Point 3 — transaction

**AC-8 — Un utilitaire.** Un module `crates/kesh-api/src/routes/tx.rs` (`pub(crate) mod tx` dans `routes/mod.rs`)
porte `begin(state: &AppState) -> Result<Transaction<'static, MySql>, AppError>` et `commit(tx: Transaction<'_,
MySql>) -> Result<(), AppError>`, **messages d'erreur identiques** (`begin tx: …`, `commit tx: …`,
`AppError::Internal`), documentés (`///`). Les quatre routes (`mcp_prompts`, `mcp_keys`, `vat_settings`,
`vat_codes`) l'emploient et perdent leurs copies ; elles importent les fonctions (`use super::tx::{begin, commit};`),
non le module : les sites d'appel (`begin(&state)`, `commit(tx)`) restent tels quels (ceux que 81-1c, 81-1d ou 81-5a
auraient ajoutés dans les quatre routes compris : T0 recompte), et le module `tx` ne se
confond pas avec la variable locale du même nom. Aucun test de comportement ne change. Les deux fonctions
construisent leur erreur par une fonction pure du module (`fn interne(etape: &str, e: sqlx::Error) -> AppError`,
`format!("{etape} tx: {e}")`), et un test unitaire, sans base, vérifie sur `sqlx::Error::PoolClosed` les deux
messages exacts `begin tx: …` et `commit tx: …` en variante `AppError::Internal` (choix C-6-5) ; `AppError` ne
dérive pas `PartialEq` (`errors.rs:180`, `Debug` et `Error` seuls) : le test lit la variante par `matches!`
(`AppError::Internal(m)`) et compare `m` à `format!("begin tx: {}", sqlx::Error::PoolClosed)`, non l'erreur entière.

**AC-9 — Rien d'autre ne bouge.** Les sites en ligne (liste de l'existant, 25 au message identique et les autres)
ne sont pas touchés ; leur passage à l'utilitaire est tracé (AC-11). `cargo fmt`, `clippy -D warnings` verts ; les suites `mcp_*_e2e`, `vat_settings_e2e` passent sans modification de
test ; `vat_codes_e2e` n'est modifiée que par les cas neufs de l'AC-1 (un refus de 200 au `POST` et au `PUT`) et de
l'AC-4 (désactivation d'un code employé de chiffre 200, ou extension au 200 du test de désactivation de 81-1c) et passe
au reste sans changement.

### Point 4 — nom de l'epic

**AC-10 — Un seul nom.** Dans **tout `docs/`** — `docs/migrations-idempotence-audit.md` (lignes `123-125`),
`docs/MULTI-TENANT-SCOPING-PATTERNS.md` (lignes `334`, `342`, `345`, `346`), `docs/api-external.md` **seulement si
T0 y relève encore une occurrence** (aucune sur l'epic du 2026-12-05, la reprise de l'epic l'ayant renommé), et le
manuel si T0 y relève une occurrence (aucune ; `.tex` seul, aucun PDF), plus tout site que T0 relève, y compris dans les
ajouts de 81-1c, 81-1d et 81-5a : « Epic TVA-1 » devient « Epic 81 » (« depuis la release de
l'Epic 81 »), `tva1-N[x]` devient « Story 81-N[x] ». Le numéro de version des nouveautés (`docs/` et
manuel) n'est **pas** posé (il se pose à la release). Aucune migration, aucun commentaire de code, aucun catalogue
n'est modifié (P8 et historique). Contrôle : `grep -rnEi "epic tva-?1|tva1-[0-9]" docs README.md website` ne rend
rien ; les tests qui lisent ces fichiers (garde de l'audit
d'idempotence, compteurs) restent verts.

### Traçage

**AC-11 — Issues du hors-périmètre.** Les points ci-dessous s'ouvrent en issues (ou sont demandés à
l'orchestrateur, l'agent n'ayant pas d'accès GitHub), numéros au Change Log ; **ils ne comptent pas dans le plafond
de 4** (ils ne sont pas absorbés) :
1. paramètres de requête inconnus ignorés en silence (routes TVA) ;
2. séparateurs `_` acceptés dans les montants ;
3. fenêtre de course du gel des champs structurants d'un code ;
4. course d'un changement de réglage TVA ;
5. Q-3-3 (changement d'`org_type` d'une société avec une année en taux forfaitaire) ;
6. Q-3-4 (collectivités publiques et fondations non modélisées) ;
7. numéro de version des nouveautés de `docs/api-external.md` et du manuel (« depuis la version qui les
   introduit », `securite.tex:70` sur 81-1b ; à la release, non une issue si la release le fait) ;
8. renommage de la constante `ABSENCES_ADMISES_EPIC_37` (`kesh-db::backup`), qui porte depuis 81-1a les tables de
   l'Epic 81 aussi — laissé « à une story de dette » par C-1-7, non absorbé (plafond atteint) ; 81-1c (AC-15) y inscrit encore les colonnes
   de juridiction, ce qui renforce l'issue sans l'élargir ;
9. DRY : les 25 sites en ligne au message `begin tx: {e}` (et les 18 `commit tx: {e}` hors des quatre copies) de
   `kesh-api` passent à `routes::tx` (technical-debt, P4 ; sans changement de message).

Ne s'ouvre pas : le rouge de `dates_bornes_e2e::q_taux_tva_date` (entrée 9 de la liste des issues à ouvrir de
l'epic), corrigé dans l'epic par `a9a40544b`. Les issues P3/P4 peu coûteuses des modules touchés (fichier d'epic,
§ *Issues peu coûteuses*) n'ont pas été déclarées au kickoff : la solde n'en absorbe que si le mainteneur en
transmet la liste, dans le plafond.

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [x] **T0 — Étape 0** : vérifier que **81-1c, 81-1d et 81-5a** (avec 81-1b, 81-2b, 81-4a, 81-4b et 81-5b, déjà
  fusionnées) sont fusionnées dans `epic/tva-1-codes` (sinon, ne pas commencer et le signaler), puis fusionner l'epic dans
  `story/tva1-6-solde` ; sur ce code, **relire chaque ligne citée** — **à relire en priorité** : `vat_codes.rs`
  (`form_boxes()`, `valider_code`, `CHIFFRES_COUVERTS`, tests), `vat-codes.rules.ts`, `vat-codes-labels.ts` (235 et 383,
  `codeDescription`), `i18n-keys.test.ts` (liste `vat-codes-box-`, `sitesTotal`, déclarations des familles),
  `textes_coherents.rs` (G31 et `chiffre_facultatif`, G32, `OUVERTURE_NON_PROPOSES`, tableau d'en-tête `:36-37`),
  `VatCodeDialog.svelte` et son test (sélecteurs de 81-1d), `routes/vat_codes.rs` (`PUT` réécrit par 81-1c, copies de
  `begin`/`commit`), `i18n-libelle-en-dur.test.ts` (`CANDIDATES_ATTENDUES`), `rapports-comptables.tex` ; relever les
  `form_box`, méthodes et `begin`/`commit` ajoutés par 81-1c, 81-1d et 81-5a (un site neuf employant les copies, ou `200`,
  entre dans la tâche ; les textes que 81-1c écrit sur `form_box` — doc de `form_boxes()`, de `VatCodeRules`, de l'entité
  `kesh-db/src/entities/vat_code.rs`, `docs/api-external.md` — perdent le 200 s'ils le citent, **l'en-tête de sa migration
  `20261205000001` restant tel quel**, P8 ; la phrase « la liste fermée des chiffres (200 à 910) » de son AC-4, là où elle
  est écrite en doc ou en `docs/`, devient « 205 à 910 ») ; contrôler que 81-1c n'a pas retiré le 200 elle-même (si oui, AC-1 se réduit aux tests et à la
  note d'API) ; recompter les occurrences du point 4 ; écart déclaré au Change Log, ligne lue citée.
- [x] **T1 — Point 1, serveur** (AC-1, AC-4) : tests rouges (200 refusé, boucles), puis `vat_codes.rs`, test d'API,
  note d'API.
- [x] **T2 — Point 1, écran et gardes** (AC-2, AC-3) : tests Vitest rouges, puis règles, libellés, catalogues,
  G31/G32 ; sonde négative à la main.
- [x] **T3 — Point 2** (AC-5 à AC-7) : tests de l'assistant, puis assistant, remplacement des appelants, catalogues
  ×4, gardes (`i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`, G32 généralisée), `sitesTotal` et
  `CANDIDATES_ATTENDUES` recomptés.
- [x] **T4 — Point 3** (AC-8, AC-9) : test du module, puis `routes/tx.rs` et les quatre routes.
- [x] **T5 — Point 4** (AC-10) : remplacements par l'outil d'édition ; contrôle par `grep`.
- [x] **T6 — Traçage** (AC-11).
- [x] **T7 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-core` et `kesh-api`),
  gate frontend, E2E partiel des specs des codes TVA et des réglages TVA ; ne déclarer que ce qui a tourné, avec
  ses chiffres. Captures : les libellés des méthodes aux deux écrans (contrôle visible modifié).

## Dev Notes

- **Pièges.** (1) `lint-i18n-ownership.js` : la famille `vat-method-` ne peut vivre que dans un fichier hors d'un
  dossier de feature à tiret. (2) Un test Rust lit `vat-settings-labels.ts` (G28) et `vat-codes-labels.ts` (G32)
  par un extracteur de forme imposée : retirer `methodLabel` ne doit pas casser la forme des tables qui restent
  (une entrée par ligne, aucun commentaire dans le bloc). (3) `sitesTotal` et `CANDIDATES_ATTENDUES` se
  recomptent, ne se fusionnent pas.
  (4) Retirer 200 de `form_boxes()` change le résultat de `FormBoxNotAllowed` pour ce chiffre : le message du
  refus nomme le chiffre et le genre, il reste juste. (5) Une garde qui cite 200 en dur (liste d'attendus)
  rougit : c'est voulu, la corriger plutôt que l'assouplir ; les auto-tests d'extracteur qui emploient 200 comme
  simple littéral (`textes_coherents.rs:4982`, `:4987` pour l'extracteur des règles, `:5153`, `:5163` pour celui
  de G32) peuvent le garder ; ceux de `liste_sur_une_ligne` sur `OUVERTURE_NON_PROPOSES` (`:5015-5050`) changent
  d'ouverture (AC-2).
- **Documentation.** Manuel utilisateur (écran des codes) : il cite le chiffre 200 (`rapports-comptables.tex:616-618`,
  AC-2 ; 81-1c et 81-1d réécrivent la section *Codes TVA* : relire à T0) ; vérifier qu'il ne cite pas « Taux forfaitaires » ; manuel d'administration : aucune occurrence de « Epic TVA-1 »
  sur 81-1b (`securite.tex:70` dit « la version qui les introduit », AC-11 point 7), T0 recompte (AC-10) ;
  `.tex` seul, aucun PDF. Pas de `CHANGELOG.md`.
- **À relire au T0, après 81-1c, 81-1d et 81-5a** : toutes les lignes de § *Existant* (celles de l'epic du 2026-12-05
  sont lues ; 81-1c déplace `vat_codes.rs`, `routes/vat_codes.rs`, `vat-codes.rules.ts`, `vat-codes-labels.ts`, G31, G32
  et `i18n-keys.test.ts`, 81-1d déplace `VatCodeDialog.svelte` et son test, 81-5a et 81-1c ajoutent des lignes au
  `docs/`). Les trois compteurs de garde (`sitesTotal`, `CANDIDATES_ATTENDUES`, cardinal des familles) se recomptent,
  ne se reprennent pas des valeurs de cette fiche.
- **Revue.** Passe sur le périmètre complet (quatre points, modules distincts mais corrections mécaniques) ;
  prompt versionné à côté de la fiche si une passe ciblée est jouée.

## Notes de version

- **Codes TVA** : le chiffre 200 du formulaire (total des contre-prestations) n'est pas un chiffre de code : c'est un
  total que le décompte calcule. API (routes neuves de cette release) : `POST` et `PUT /vat-codes` refusent ce chiffre
  en `400`. *(À l'usage de l'assembleur : ces écrans et ces routes sont neufs à cette release, la note n'annonce donc
  aucun retrait ; elle ne s'écrit qu'avec la rubrique des codes TVA.)*
- *(Aucune note pour l'utilisateur sur les libellés des méthodes : les deux écrans sont neufs à cette release.)*

## Questions produit

- **Q-6-1** *(tranchée par l'orchestrateur le 2026-12-05 : la proposition est suivie, le § 3.1 gouvernant le calcul ; le 200 est retiré des chiffres admis, la correction du § 1.1 reste à faire au mainteneur)* — La conception se contredit sur le chiffre 200 : § 1.1 le cite parmi les valeurs de `form_box`, § 3.1
  le définit comme un total calculé des autres codes. *Proposition suivie* : § 3.1 (200 n'est le chiffre d'aucun
  code), dans la ligne de C-1-27 et de C-1b-1 ; la conception § 1.1 est à corriger au mainteneur. Réversible (une
  ligne de `form_boxes()`).

## Choix pour le registre (C-6-k, à reporter par union dans `epic-81-choix-autonomes.md`)

- **C-6-1** — Retrait du 200 sans migration ni reprise : l'epic n'est pas publié et l'écran ne proposait pas ce
  chiffre. Alternative : migration qui efface ou réécrit les lignes de 200 (écartée : aucune base publiée n'en
  porte ; une migration pour un cas hypothétique ajoute du risque P7/P8). Réversible (une ligne de `form_boxes()`).
- **C-6-2** — Libellé de méthode : « Taux forfaitaire » (singulier) partout, texte des réglages (dans chaque langue,
  TDFN comprise). Alternative : le
  pluriel des codes ; écartée, la méthode porte un nom. Réversible (textes).
- **C-6-3** — `routes/tx.rs` ne couvre que les quatre routes à copies de fonctions (dette de l'epic) ; les sites
  en ligne restent, y compris les 25 au message identique, qui pourraient passer à l'utilitaire sans changement de
  message : ils sont antérieurs à l'epic, dans onze fichiers dont un seul (`vat.rs`) est touché par l'epic, et le plafond est atteint ; leur
  passage est tracé en issue (AC-11, point 9). Alternative : tout unifier (écartée : hors dette de l'epic, au-delà du
  plafond). *(Motif corrigé en validation P1 : la fiche disait les messages différents, et un tel changement
  observable ; 25 sites portent le même message. Recompté en validation P2 : onze fichiers, non treize, dont `vat.rs`
  que l'epic touche ; 18 `commit tx` hors des quatre copies, non 22.)* Réversible.
- **C-6-4** — Le nom « Epic 81 » s'applique à tout `docs/` : `docs/MULTI-TENANT-SCOPING-PATTERNS.md` et le manuel
  aussi (même défaut que les deux fichiers nommés). Réversible. *(Annoté en validation P3 : le manuel de 81-1b ne
  porte aucune occurrence — `securite.tex:70` dit « la version qui les introduit » ; la règle reste, pour ce que T0
  relèverait.)*
- **C-6-5** — Le test de `routes/tx.rs` passe par une fonction pure de construction de l'erreur, éprouvée sur
  `sqlx::Error::PoolClosed`, sans base. Alternative : un pool fermé dans un `#[sqlx::test]` (écartée : exige une
  base pour éprouver un `format!`, et ne couvre pas `commit`). Réversible.

- **C-6-6** — Trois choix de structure sans effet sur le comportement : (a) `CHIFFRES_NON_PROPOSES` disparaît avec
  le 200, sa seule valeur, au lieu de rester vide (`liste_sur_une_ligne` refuse une liste vide) ; (b) la table des
  méthodes vit dans `lib/shared/utils/vat-method-label.ts`, sur le patron de `vat-category-label.ts` ; (c) G32 lit
  chaque table dans son fichier, au lieu d'une seconde garde de même forme. Alternatives : (a) une liste vide tolérée
  (écartée : affaiblit l'extracteur partagé) ; (b) laisser la table aux codes et la faire importer par les réglages
  (écartée : la famille de clés ne peut pas vivre dans un dossier de feature à tiret, et un écran importerait l'autre) ;
  (c) deux gardes (écartée : DRY). Réversible.

- **C-6-7** *(mise à jour du 2026-12-05)* — Ordre et recouvrements : 81-6 passe en dernier (après 81-1c, 81-1d, 81-5a). Le
  refus du 200 reste ici (81-1c ne le retire pas) ; la limite de l'AC-4 est réduite (désactivation d'un code de 200
  employé admise par l'exception de 81-1c) ; `docs/api-external.md` est déjà renommé par la reprise de l'epic, AC-10 ne
  porte plus que sur l'audit d'idempotence et `MULTI-TENANT-SCOPING-PATTERNS.md`. Alternative : retirer le 200 dans 81-1c
  (écartée : 81-1c est validée, la modifier relancerait sa validation). Réversible (fiche).

## Dev Agent Record

### Agent Model Used

L'agent de développement de l'epic (mode non interactif).

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/tva1/tva16/` : `vitest-rouge.log` (rouge Vitest),
`rouge-rust.log` (rouge nextest), `vitest-vert-1.log`, `vitest-vert-2.log` (vert Vitest ciblé), `fmt.log`, `clippy.log`,
`cible-1.log` (nextest ciblé), `sonde-ecran.log`, `sonde-serveur.log` (sondes négatives de l'AC-3), `final.log` (nextest
complète), `final/front-*.log` (gate frontend), `e2e-final/` (E2E partiel). Captures : `kesh-gate-logs/epic-tva/tva1/
81-6/captures/`.

### Completion Notes List

- **Tests d'abord, rouges constatés.** Vitest ciblé (`vitest-rouge.log`) : **6 échecs** sur 175 (règles sans 200 et
  constante disparue, `isFormBoxAllowed('sale', 200)` faux, ordre des chiffres proposés, table des chiffres sans 200,
  aucun `methodLabel` à l'écran des codes, famille `vat-method-` aux catalogues), et le fichier de l'assistant
  introuvable. nextest filtré (`rouge-rust.log`) : **5 échecs sur 5** pour la raison attendue — `vente_200_refusee`
  (`Ok(())` au lieu de `FormBoxNotAllowed`), `form_boxes_reunis_egalent_chiffres_couverts` (200 en trop),
  `les_messages_sont_ceux_des_copies` (`todo!()`), `le_chiffre_200_est_refuse` (`201` au lieu de `400`),
  `un_code_200_employe_se_desactive` (libellé changé accepté, `200` au lieu de `400` ; code bien employé, `inUse` vrai).
- **Point 1 (AC-1 à AC-4).** `form_boxes()` de `sale` : `[205, 220, 221, 225, 230, 235, 280]` ; doc (« 205 à 910 », 200
  total calculé), table de `valider_code`, boucle du test corrigées ; deux tests neufs (aucun test de même sens n'existait :
  T0). API : `le_chiffre_200_est_refuse` (`POST` avec et sans catégorie, `PUT` d'un code existant, `400` nommant
  `formBox`, aucun audit de création ni de modification de plus), `un_code_200_employe_se_desactive` (code posé par SQL,
  employé par une équivalence posée par l'API : libellé changé `400`, désactivation `200`, réactivation `400`, suppression
  `409 VAT_CODE_IN_USE`). Écran : ligne du 200, `CHIFFRES_NON_PROPOSES` et sa branche retirées, libellé du 200 et clé
  `vat-codes-box-200` ×4 retirés ; G31 (contrôle des non proposés et `OUVERTURE_NON_PROPOSES` retirés, témoins rouges de
  `liste_sur_une_ligne` éprouvés sur `OUVERTURE_PART_DEDUCTIBLE`, témoin vert de `PART_DEDUCTIBLE` gardé) et G32 suivent.
  **Sondes négatives (AC-3), jouées à la main puis défaites** : (A) la ligne `{ kind: 'sale', formBox: 200, … }` rajoutée à
  `VAT_CODE_RULES` seule → G31 rouge (« règles de l'écran inconnues du serveur : [("sale", Some(200), "forbidden")] »,
  `sonde-ecran.log`) ; (B) 200 rajouté à `form_boxes()` seul → G31 rouge (« règles du serveur absentes de l'écran ») et G32
  rouge (« vat-codes-box- : valeur du serveur sans libellé 200 »), `sonde-serveur.log`. Manuel (`.tex`) et
  `docs/api-external.md` (chiffres admis par genre, 200 absent et pourquoi, sort d'un code de 200 posé hors des règles).
- **Point 2 (AC-5 à AC-7).** `lib/shared/utils/vat-method-label.ts` (`VAT_METHOD_LABELS`, `vatMethodLabel`, forme
  imposée de G32), test `vat-method-label.test.ts` ; les deux `methodLabel` et `VAT_CODE_METHOD_LABELS` retirés,
  appelants (`VatCodeDialog.svelte` ×3, page des codes ×1, `VatSettingsScreen.svelte` ×3) passés à l'assistant ; import
  `VatMethod` de `vat-settings-labels.ts` retiré. Catalogues ×4 : `vat-settings-method-*` renommées `vat-method-*`
  (textes des réglages, singulier, TDFN « (SSS) »/« (ASA) »), `vat-codes-method-*` retirées ; un test lit les quatre
  catalogues. G32 généralisée : chaque table porte son fichier. Gardes recomptées **par les gardes** : `sitesTotal`
  **4430 → 4427** (« expected 4427 to be 4430 »), `CANDIDATES_ATTENDUES` **204 → 203**, `conforme` **182 → 181**,
  `ecartee` 22 (« expected 203 to be 204 ») ; `sitesGabarit` 17 et le nombre de familles (15) inchangés ;
  `ANGLE_MORT_LIBELLE_DE_CODE` `:86 → :72` et `ANGLE_MORT_DESCRIPTION_DE_CODE` `:104 → :90` (lignes décalées par le
  retrait, non citées par la fiche). E2E : deux assertions neuves (C-6-12).
- **Point 3 (AC-8, AC-9).** `routes/tx.rs` (`pub(crate) mod tx`), `begin`/`commit` documentées, erreur construite par
  `interne` ; test unitaire sur `sqlx::Error::PoolClosed` par `matches!`. Les quatre copies retirées, `use
  super::tx::{begin, commit};` ; sites d'appel inchangés ; `grep -rnF` après : 25 `begin tx: {e}` et 18 `commit tx: {e}`
  en ligne (les quatre copies en moins), les messages des deux fonctions venant de `format!("{etape} tx: {e}")`. Aucun
  test de `mcp_*_e2e` ni de `vat_settings_e2e` modifié.
- **Point 4 (AC-10).** `docs/migrations-idempotence-audit.md:123-125` et `MULTI-TENANT-SCOPING-PATTERNS.md:334`, `:342`,
  `:345`, `:346` ; `grep -rnEi "epic tva-?1|tva1-[0-9]" docs README.md website` ne rend rien. Aucune migration, aucun
  commentaire de code ni catalogue touché à ce titre.
- **Gates réellement exécutés.** `cargo fmt --all -- --check` vert (après deux reformatages de `vat_codes_e2e.rs` à
  l'outil d'édition) ; `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy.log`) ; nextest ciblé
  (`kesh-core`, tests unitaires de `kesh-api`, `vat_codes_e2e`, `textes_coherents`, `vat_settings_e2e`, `mcp_*`,
  `dates_bornes_e2e`) **1960 passés sur 1960**, 5 ignorés (`cible-1.log`). **Au dernier commit de code (`2f77f5165`)** :
  nextest **complète**, profil ci, **7733 passés sur 7733**, 20 ignorés, 7 lents (`final.log`, 1369 s) ; gate frontend
  (`front.sh 6 final`) : `check` 0 erreur (31 avertissements, tous dans des fichiers que la story ne touche pas),
  `lint-i18n-ownership` vert, `test:unit` **414 fichiers, 7274 tests passés**, `build` vert ; E2E partiel
  (`vat-codes.spec.ts`, `vat-settings.spec.ts`) : premier passage (`e2e-final/`) **1 échec** — l'assertion neuve lisait le
  libellé du taux forfaitaire sur la ligne `TVA`, qui ne porte que la méthode effective (défaut du test, non du code) ;
  corrigée sur `EXPORT` (trois méthodes) au commit `70cf28df9`, qui ne touche que cette spec ; second passage
  (`e2e-final-2/`) **10 passés sur 10**. nextest et gate frontend n'ont pas été rejoués après `70cf28df9` (aucun fichier
  Rust ni de test unitaire touché). Captures (thème clair) : `01-liste-des-codes.png` (colonne *Méthodes*, « Taux
  forfaitaire » au singulier) et `81-6-reglages-methode.png` (méthode de l'année, TDFN).
- **Écarts à la fiche.** (1) 81-5a n'est pas fusionnée dans l'epic au début du développement (C-6-8) : `sitesTotal`,
  `CANDIDATES_ATTENDUES` et les catalogues se recompteront à sa fusion. (2) Les commentaires d'historique de
  `i18n-keys.test.ts` (« 200 compris », famille `vat-codes-method-` de la tva1-1b) sont annotés, non réécrits (C-6-11).
  (3) Deux lignes épinglées de `i18n-keys.test.ts` (`ANGLE_MORT_…`), non citées par la fiche, suivent le retrait.
  (4) Le cas « code de 200 employé » est un test dédié, le test de 81-1c portant un code non employé (C-6-10).
- **Traçage (AC-11)** : neuf textes d'issue proposés au rapport final (l'agent n'a pas d'accès GitHub) ; aucun n'entre
  dans le plafond de quatre.

### File List

- `crates/kesh-core/src/accounting/vat_codes.rs` (modifié)
- `crates/kesh-api/src/routes/tx.rs` (neuf)
- `crates/kesh-api/src/routes/mod.rs`, `mcp_keys.rs`, `mcp_prompts.rs`, `vat_codes.rs`, `vat_settings.rs` (modifiés)
- `crates/kesh-api/tests/vat_codes_e2e.rs`, `crates/kesh-api/tests/textes_coherents.rs` (modifiés)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (modifiés)
- `frontend/src/lib/shared/utils/vat-method-label.ts`, `vat-method-label.test.ts` (neufs)
- `frontend/src/lib/features/vat-codes/vat-codes.rules.ts`, `vat-codes.rules.test.ts`, `vat-codes-labels.ts`,
  `vat-codes-labels.test.ts`, `VatCodeDialog.svelte`, `VatCodeDialog.test.ts` (modifiés)
- `frontend/src/lib/features/vat-settings/vat-settings-labels.ts`, `vat-settings-labels.test.ts`,
  `VatSettingsScreen.svelte` (modifiés)
- `frontend/src/routes/(app)/settings/vat-codes/+page.svelte` (modifié)
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts` (modifiés)
- `frontend/tests/e2e/vat-codes.spec.ts`, `vat-settings.spec.ts` (modifiés)
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `docs/migrations-idempotence-audit.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md` (modifiés)
- `_bmad-output/implementation-artifacts/81-6-solde.md`, `epic-81-choix-autonomes.md`, `sprint-status.yaml` (modifiés)

## Change Log

- 2026-12-05 — Fiche écrite (statut `drafted`), existant établi au code de la branche de l'epic (81-1a, 81-2a,
  81-3, main v0.24.1) et, pour le point 1 et la moitié du point 2, de la branche de 81-1b ; validation à lancer.
- 2026-12-05 — **Validation P1** (passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 8 MEDIUM, 10 LOW**, tous
  remédiés dans la fiche. MEDIUM : (M1) point 3, motif faux — 25 sites en ligne portent le message identique
  `begin tx: {e}` ; motif corrigé (hors dette de l'epic, plafond atteint), passage tracé (AC-11 point 9), C-6-3
  annoté ; (M2) `availableFormBoxes` n'existe pas (`proposedFormBoxes`, `vat-codes.rules.ts:78-86`) ; inventaire
  complété (`:48` du test, auto-tests d'extracteur de G31 sur `OUVERTURE_NON_PROPOSES`, liste vide refusée par
  `liste_sur_une_ligne`) et AC-2 tranchée : la constante disparaît ; (M3) garde `i18n-libelle-en-dur.test.ts`
  (`CANDIDATES_ATTENDUES`) omise : AC-6, T3, pièges ; (M4) manuel : `rapports-comptables.tex:604-606` cite le 200,
  `securite.tex:70` porte « Epic TVA-1 » (81-1b) : AC-2, AC-10 étendue à tout `docs/` ; (M5) conception § 1.1
  contredit § 3.1 sur le 200 : question produit Q-6-1 ; (M6) dette C-1-7 (`ABSENCES_ADMISES_EPIC_37`, « laissé à une
  story de dette ») ni absorbée ni tracée : AC-11 point 8 ; (M7) la branche part de l'epic sans 81-1b (les fichiers
  de l'écran des codes n'y sont pas) et T0 ne fusionnait pas l'epic : en-tête et T0 ; (M8) DRY : une garde « de même
  forme » que G32 devient G32 généralisée (fichier par table). LOW : référence d'AC (AC-3 → AC-1) et contrat d'API
  (routes non publiées) ; emploi `:460` de `methodLabel` et appelants de l'écran des codes ; limite d'un code 200
  employé (ni modifiable, ni désactivable) écrite à AC-4 ; test de `routes/tx.rs` décidé (fonction pure, C-6-5) ;
  source du « total calculé » (§ 3.1, non `droit-tva.md`) ; en-têtes « 200 compris » listés ; forme imposée de
  `VAT_METHOD_LABELS` ; rouge `q_taux_tva_date` déjà corrigé (`a9a40544b`) et issues peu coûteuses ; test liant
  `form_boxes()` et `CHIFFRES_COUVERTS` ; littéraux 200 des auto-tests d'extracteur admis. Registre : C-6-5, Q-6-1,
  annotation de C-6-3 et C-6-4. Rapport hors dépôt (`81-6-validate-p1.md`). Une passe P2 est requise (MEDIUM rendus).
- 2026-12-05 — **Validation P2** (passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW**, tous
  remédiés dans la fiche. MEDIUM : (M1) `i18n-keys.test.ts` porte la liste attendue de la famille `vat-codes-box-`
  avec `'200'` (`:1573-1575`, commentaires `:1484` et `:1511` sur la branche 81-1b), absente de l'AC-2 : le retrait du
  200 faisait rougir la garde — inventaire de la remédiation P1-M2 incomplet ; (M2) motif du hors-périmètre du point 3
  (remédiation P1-M1) : « treize fichiers que l'epic ne touche pas » faux — onze fichiers, dont `routes/vat.rs`, que
  l'epic modifie (81-2a, sans toucher ses trois sites), et « 22 `commit tx` » comptait les quatre copies (18 hors
  copies, dix fichiers) : existant, AC-11 point 9 et C-6-3 recomptés ; (M3) AC-9 (« `vat_codes_e2e` sans
  modification de test ») contredisait l'AC-1 (cas neufs dans ce fichier) : précisé. LOW : lignes de présentation de G31 et
  G32 (`textes_coherents.rs:36-37`) et en-têtes `vat-codes.rules.ts:10-12`, `:75-76` ; `toHaveLength(15)` du test des
  tables ; import `VatMethod` de `vat-settings-labels.ts` devenu inutile et tests de `methodLabel` à déplacer ; importer
  `begin`/`commit` (non le module `tx`, homonyme de la variable locale) ; aucun test ne lit le libellé pluriel ; notes
  de version qui annonçaient un « retrait » sur des écrans neufs ; fichiers communs non déclarés au kickoff ; Q-6-1
  tranchée par l'orchestrateur (proposition suivie, § 3.1). Les MEDIUM M1 et M2 viennent des remédiations de la P1 ; M3
  est un défaut d'origine. Registre : C-6-3 annotée, Q-6-1 tranchée. Rapport hors dépôt (`81-6-validate-p2.md`).
  Une passe P3 est requise (MEDIUM rendus).
- 2026-12-05 — **Validation P3** (passe complète, contexte frais ; remédiations de la P2 relues au code de l'epic et de
  la branche de 81-1b, `e8112f621`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**, tous remédiés dans la fiche. MEDIUM :
  (M1) point 4 et AC-10 nommaient une occurrence « depuis la release de l'Epic TVA-1 » au manuel
  (`securite.tex:70`, 81-1b) qui n'existe pas : la ligne dit « depuis la version qui les introduit » et « livrée avec
  la version qui les introduit » — défaut venu de la remédiation P1-M4 (déjà faux à sa date, 81-1b étant à
  `e8112f621` depuis 08:58) ; existant, AC-10, AC-11 point 7, Dev Notes et C-6-4 (annotée, ici et au registre)
  corrigés. Les remédiations de la P2 (liste `vat-codes-box-` de `i18n-keys.test.ts:1573-1575`, décomptes 29/25 et
  22/18 en onze et dix fichiers, AC-9) sont justes au code. LOW : divergence des libellés de méthode aussi sur la TDFN
  en allemand, italien et anglais (existant, AC-7, C-6-2) ; en-tête `vat-codes-labels.ts:5-8` et commentaires de
  `i18n-keys.test.ts` (`:1480-1486`, `:1508-1511`, `:1737`) qui nomment la famille des méthodes (AC-6) ; commentaire
  `VatCodeDialog.test.ts:142` (AC-2) ; la limite de l'AC-4 (code de 200 posé par l'API) n'a pas de test, ce qui
  est admis (comportement par construction de `valider_code`, aucune installation n'en porte) — non remédié.
  Rapport hors dépôt (`81-6-validate-p3.md`). Une passe P4 est requise (MEDIUM rendu).
- 2026-12-05 — **Validation P4** (passe complète, contexte frais ; remédiations de la P3 relues au code de l'epic et de
  la branche de 81-1b, `e8112f621`, et aux fichiers de `docs/` des branches de 81-4a et de 81-5) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW**, tous remédiés dans la fiche. Les remédiations de la P3 sont justes au code : aucune
  occurrence « Epic TVA-1 » au manuel (`securite.tex:70` dit « la version qui les introduit », deux fois), libellés de
  méthode divergents en quatre langues (`messages.ftl` de l'epic et de 81-1b), lignes de `i18n-keys.test.ts`
  (`:1484`, `:1511`, `:1572-1575`, `:1659`, `:1737`, `:1758`), de `vat-codes-labels.ts` (`:5-8`, `:13-15`, `:66-69`) et de
  `VatCodeDialog.test.ts` (`:142`, `:255-258`) ; décomptes 29/25 et 22/18 `begin tx`/`commit tx` en onze et dix fichiers
  recomptés au `grep -rnF` ; aucune garde de `src/routes/` ne s'oppose à un module `tx.rs`. LOW : (L1) `AppError` ne
  dérive pas `PartialEq` : le test de `routes/tx.rs` (AC-8) lit la variante par `matches!` ; (L2) imports de
  `VAT_CODE_METHOD_LABELS` et `methodLabel` des tests (`i18n-keys.test.ts:31`, `vat-codes-labels.test.ts:18`, `:21`)
  absents de l'AC-6 ; (L3) le repli français de la table partagée n'était pas dit : l'ancien repli `Taux forfaitaires`
  (`vat-codes-labels.ts:36`) aurait été recopié (AC-7) ; (L4) trois choix de structure (constante supprimée, table
  partagée, G32 par fichier) sans entrée au registre : C-6-6. Registre : C-6-6. Rapport hors dépôt
  (`81-6-validate-p4.md`). Aucun MEDIUM rendu : la boucle peut se clore sur cette passe (§ *Review Iteration Rule*,
  aucune remédiation ne touche la production).
- 2026-12-05 — **Mise à jour (2026-12-05) : ordre et recouvrements avec 81-1c, 81-1d.** L'epic ayant fusionné 81-4b et
  81-5b (`76018b2f5`) et validé 81-1c et 81-1d (en développement) : la branche reprend l'epic ; 81-6 passe **en dernier**
  (après 81-1c, 81-1d et 81-5a) ; lignes de § *Existant* relues sur l'epic fusionné. **Recouvrements** (§ *Recouvrements*) :
  (a) 81-1c **ne retire pas le 200** (elle ajoute 235, vide `acquisition`, exige la catégorie de 415, redéfinit
  `CHIFFRES_COUVERTS` en quatorze chiffres fixes) : **AC-1 conservé**, liste `sale` à `[205, 220, 221, 225, 230, 235, 280]`,
  test `CHIFFRES_COUVERTS` étendu si 81-1c en a posé un ; AC-2 : liste `vat-codes-box-` à quatorze clés nominatives ;
  (b) **AC-4 réduit** : l'exception de désactivation de 81-1c permet de désactiver un code de 200 employé (la limite ne
  porte plus que sur la modification, la réactivation et la suppression) ; test ajouté ; AC-1 tient compte de l'ordre
  « lecture puis règle » de 81-1c ; (c) 81-1d ne crée aucune clé `vat-method-` ni ne touche `methodLabel` : **AC-5 à AC-7
  inchangés**, lignes d'emploi à relire (dialogue), `CANDIDATES_ATTENDUES` à recompter ; (d) point 3 : copies en
  `routes/vat_codes.rs:412-426` (décalage de 81-4b), décomptes 29/22 `begin tx`/`commit tx` inchangés, aucun site neuf ;
  (e) point 4 : `docs/api-external.md` **n'en porte plus** (renommé par la reprise de l'epic), restent
  `docs/migrations-idempotence-audit.md` (`123-125`, avec `tva1-4a`) et `docs/MULTI-TENANT-SCOPING-PATTERNS.md` ; AC-10
  réduit en conséquence, T0 recompte les ajouts de 81-1c, 81-1d et 81-5a. Plafond de quatre issues inchangé. Choix
  C-6-7 ajouté (registre, union). **À revalider** : AC-1 (liste après 81-1c et ordre du `PUT`), AC-4 (limite
  réduite), AC-10 (périmètre), T0 ; **revalidation à faire** (une passe, contexte frais).
- 2026-12-05 — **Validation Pu1** (revalidation après la mise à jour `99ef90df6`, puis passe complète, contexte frais ;
  lignes relues au code de la branche, `8c645f210`, et aux fiches de 81-1c, 81-1d — branche `story/tva1-1c-codes-lisibles`
  — et de 81-5a) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW** avant remédiation, tous remédiés dans la fiche. MEDIUM :
  (M1) l'AC-9 disait `vat_codes_e2e` modifiée par les seuls cas de l'AC-1, alors que la mise à jour ajoute à l'AC-4 un test
  de désactivation dans ce fichier — contradiction **venue de la mise à jour** ; AC-9 corrigée. Points revalidés justes au
  code et aux fiches : liste `sale` `[205, 220, 221, 225, 230, 235, 280]` et ordre « lecture puis règle » du `PUT` (AC-10
  de 81-1c) ; quatorze clés `vat-codes-box-` (quinze à l'epic, +235 −383 par 81-1c, −200 ici) ; réunion des
  `form_boxes()` égale aux quatorze `CHIFFRES_COUVERTS` de 81-1c ; exception de désactivation et ordre règle (`400`)
  avant gel (`409`) ; AC-10 (`grep` : `api-external.md` sans occurrence, audit `:123-125`, `MULTI-TENANT` `:334`, `:342`,
  `:345`, `:346`) ; décomptes 29/22 `begin tx`/`commit tx` en quinze fichiers (quatre copies, onze en ligne), emplois
  6/10/9/10 ; `CANDIDATES_ATTENDUES` 204 (`:571`). LOW : (L1) lignes périmées non relues par la mise à jour — auto-tests
  d'extracteur de l'AC-2 (`:4940-4977` → `:5015-5050`), littéraux 200 des Dev Notes (`:4908`, `:4913` → `:4982`, `:4987`,
  `:5153`, `:5163`), manuel des Dev Notes (`:604-606` → `:616-618`), « 200 compris » de `i18n-keys.test.ts` en `:1520` ;
  (L2) AC-4 : la première phrase ignorait la désactivation, le test ne disait pas le code employé, et doublait celui de
  81-1c (étendu s'il se paramètre) ; (L3) 81-1d retire aussi une candidate (`optionText`) ; (L4) T0 : textes de 81-1c sur
  `form_box` (docs de `form_boxes()`, `VatCodeRules`, entité, `api-external.md`) à purger du 200, en-tête de la migration
  `20261205000001` intouché (P8) ; (L5) la note d'API de l'AC-4 complète le paragraphe que 81-1c écrit (son AC-16), sans
  le redire. Registre inchangé. Rapport hors dépôt (`81-6-validate-pu1.md`). Une passe de plus est requise (MEDIUM
  rendu).
- 2026-12-05 — **Validation Pu2** (passe ciblée sur la remédiation de la Pu1, `git show 91820892f` ; lignes citées relues au code de la branche et aux fiches de 81-1c et 81-1d, branche `story/tva1-1c-codes-lisibles`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Lignes de la Pu1 relues et justes : `textes_coherents.rs` `:4980`, `:4982`, `:4987`, `:5017`, `:5033`, `:5040`, `:5153`, `:5163`, `:36-37` ; `i18n-keys.test.ts` `:1493`, `:1517-1520`, `:1582-1585`, `:1670` ; `rapports-comptables.tex:616-618` ; `VatCodeDialog.svelte:183` (`optionText`, candidate de la garde, retirée par 81-1d) ; `i18n-libelle-en-dur.test.ts:571` ; AC-16 et exception de désactivation de 81-1c ; aucun autre site du chiffre 200 (grep sur crates, frontend, docs). LOW : (L1) AC-4 : l'extension au 200 du test de 81-1c ne garantissait pas un code employé, seul cas qui montre que le gel ne bloque pas la désactivation — condition écrite, cas dédié sinon ; (L2) « employé » énuméré en partie (équivalent, compte) : renvoi à la liste close `EMPLOIS`, ligne d'écriture comprise ; (L3) AC-2 : plage `:5015-5050` mêlant le témoin vert du 200, un témoin de `PART_DEDUCTIBLE` (`:5022-5028`, gardé) et quatre témoins rouges : détaillée ; T0 : la phrase « (200 à 910) » du AC-4 de 81-1c devient « 205 à 910 ». Registre inchangé. Rapport hors dépôt (`81-6-validate-pu2.md`). Aucun MEDIUM : la boucle peut se clore sur cette passe (remédiation sans code de production).
- 2026-12-05 — **Étape 0 (T0), développement.** Fusion de `epic/tva-1-codes` dans la branche (`9597259dc`, sans conflit ;
  l'epic porte 81-1c, `edd3d18e8`, et 81-1d, `f090c1335`). **Écart à l'ordre de la fiche** : 81-5a n'est **pas** fusionnée
  dans l'epic (branche `story/tva1-5a-ligne-codee-formulaire` en développement sur l'autre place) ; le développement de
  81-6 commence quand même, sur instruction de l'orchestrateur (« 81-5a se développe en parallèle … ne touche pas à ses
  fichiers ; les catalogues i18n et compteurs se recompteront à la fusion »). Lignes relues au code fusionné :
  `vat_codes.rs:77` (`Self::Sale => &[200, 205, 220, 221, 225, 230, 235, 280]` — 81-1c **n'a pas** retiré le 200, AC-1
  entier), `:68` (« cette liste fermée (200 à 910) »), `:315` (table de `valider_code`, « 200, 220, 221, 225, 230, 280 »),
  `:689-691` (`CHIFFRES_COUVERTS`, quatorze chiffres fixes sans 200), `:819` (boucle `[200, 220, 221, 225, 230, 280]`) ;
  aucun test liant `form_boxes()` et `CHIFFRES_COUVERTS` n'existe (le test neuf de l'AC-1 n'en étend aucun) ;
  `vat-codes.rules.ts:39` (ligne du 200), `:62` (`CHIFFRES_NON_PROPOSES = [200]`, seule valeur), `:90` (branche
  `|| r.formBox === current`) ; `vat-codes-labels.ts:33-37` (`VAT_CODE_METHOD_LABELS`, repli « Taux forfaitaires »), `:41`
  (200), `:66-70` (`methodLabel`), `:86` et `:104` (sites épinglés par `ANGLE_MORT_LIBELLE_DE_CODE` et
  `ANGLE_MORT_DESCRIPTION_DE_CODE` de `i18n-keys.test.ts`, que le retrait décale : non cités par la fiche) ;
  `i18n-keys.test.ts:31` (import), `:1490` (`sitesTotal: 4430`), `:1534` (« 200 compris »), `:1595` (famille
  `vat-codes-method-`), `:1597-1600` (liste `vat-codes-box-` à quinze valeurs, 200 compris), `:1692`, `:1793` ;
  `i18n-libelle-en-dur.test.ts:578` (`CANDIDATES_ATTENDUES = 204`, `conforme` 182 à `:1095`) ; `textes_coherents.rs:36-37`,
  `:4921` (`OUVERTURE_NON_PROPOSES`), `:5015-5051` (témoins de `liste_sur_une_ligne`), `:5101-5116` (contrôle des
  non proposés), `:5189-5205` (G32, table des méthodes) ; `VatCodeDialog.svelte:36`, `:376`, `:413`, `:423` (emplois de
  `methodLabel` après 81-1d) ; `VatCodeDialog.test.ts:143` (commentaire), `:289-293` (valeur courante 200) ;
  `+page.svelte:38`, `:277` ; `VatSettingsScreen.svelte:38`, `:141`, `:460`, `:546` ; `rapports-comptables.tex:630-631`
  (« le chiffre 200 … n'est pas proposé ») ; `docs/api-external.md:1769` (« la liste fermée des chiffres (200 à 910) »,
  écrite par 81-1c). Point 3 recompté (`grep -rnF`) : 29 `begin tx`, 22 `commit tx`, copies en `mcp_prompts.rs:427`,
  `mcp_keys.rs:228`, `vat_settings.rs:423`, `vat_codes.rs:511` (décalée par 81-1c), emplois 6/10/9/10 inchangés.
  Point 4 recompté : `docs/migrations-idempotence-audit.md:123-125` (dont `tva1-4a`, « Epic 81 » déjà) et
  `MULTI-TENANT-SCOPING-PATTERNS.md:334`, `:342`, `:345`, `:346` ; aucune occurrence ailleurs dans `docs/`, le README ou
  `website/`. Test de désactivation de 81-1c (`vat_codes_e2e.rs:1048-1116`) : code `acquisition` à 383 **non employé** —
  le cas du 200 employé s'ajoute donc en test dédié (AC-4). Aucun site neuf employant `begin`/`commit` ni `200` dans les
  ajouts de 81-1c et 81-1d hors ceux ci-dessus.
- 2026-12-05 — **Développement** (statut `review`) : tests d'abord, rouges constatés (Vitest 6, nextest 5), puis le code
  (`2f77f5165`), la documentation (`ac39781a4`) et la correction d'une assertion E2E (`70cf28df9`). Sondes négatives de
  l'AC-3 jouées et défaites (G31 rouge sur l'écran seul ; G31 et G32 rouges sur le serveur seul). Gates : nextest complète
  7733/7733 (20 ignorés), gate frontend vert (414 fichiers, 7274 tests), E2E partiel 10/10 au second passage. Choix
  C-6-8 à C-6-12 au registre ; écarts au Dev Agent Record. Aucune issue de dette absorbée hors des quatre points ; les
  neuf points de l'AC-11 sont proposés en textes d'issue à l'orchestrateur.

### Clôture de la revue de code (2026-12-05)

P1 complète (modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW. Corrigés par l'orchestrateur : registre C-6-12 (ligne `EXPORT`), phrase ambiguë de `docs/api-external.md` sur le code de chiffre 200 employé, place de l'import `super::tx` dans `routes/mcp_prompts.rs` (déplacement d'une ligne, sans effet). Noté : l'assertion E2E des réglages ne distingue pas l'ancien texte du nouveau en français ; le partage est prouvé par Vitest et par l'écran des codes. En issues : chiffre sans libellé affiché « 200 — 200 », copies de `capturePath` dans les E2E. Boucle close sur une passe sans rien au-dessus de LOW. Statut `done`.
