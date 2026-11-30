# Story 71-4 : Frontend — formulaires d'écriture, de facture, de règlement groupé et de solde d'ouverture (#1183, #1191, #1232, #1419, #1048, #1072)

Status: review (développement terminé le 2026-11-30 ; validation terminée sur la P3, LOW Y1 à Y3 corrigés à l'étape 0 ; gate complet et E2E complet au dernier commit de code, § Dev Agent Record)

*Fiche rédigée le 2026-11-30 (Sonnet 5.5, en autonomie), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-71-4-formulaires`, branche `story/71-4-formulaires` (clé de `sprint-status.yaml` : `71-4-formulaires-frontend`), partie de `epic/71-corrections-0204` = `6b05e703b`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-71-corrections-0204.md`. Release visée : vendredi 2026-12-04. **Aucune migration, aucune règle métier changée, aucun changement d'API** : frontend et catalogues i18n seuls, aucune route ne bouge ; aucun effet sur un compte ou une écriture (les envois restent bloqués ou refusés exactement comme avant). Six issues, toutes P4 : les cinq de l'epic, plus **#1232**, venue de la 71-2 (même fichier que #1191).*

## Story

En tant qu'utilisateur qui saisit une écriture, une facture, un règlement groupé ou un solde d'ouverture, je veux que chaque message d'erreur disparaisse quand je corrige son champ, qu'une cause n'affiche pas deux messages, que le libellé « Contact » désigne son champ et que les avis du règlement groupé et du solde d'ouverture ne se contredisent plus, afin de ne jamais lire un message périmé ni confirmer un geste que l'écran sait refusé.

## Ce qui se lit au code (`6b05e703b`)

Les six défauts existent ; aucune issue n'est déjà corrigée ; aucune ne révèle une règle métier, une migration ni un changement d'API.

### #1183 — « Ligne incomplète » s'ajoute au message d'un montant refusé

`frontend/src/lib/features/journal-entries/JournalEntryForm.svelte:1197-1203` : `{:else if status === 'partial'}` affiche « Ligne incomplète » (`journal-entry-form-incomplete-line`). `lineStatuses` vient de `classifyLine` (`balance.ts:262-290`), qui rend `'partial'` dès qu'un des deux montants ne se lit pas (`:278`) ; en parallèle `lineProblems` (`:624`, `lineAmountProblem`, `balance.ts:128`) rend `'ambiguous'` ou `'unreadable'`, et les messages propres s'affichent aux `:1233` et `:1246`. Pour un montant refusé, les deux blocs s'affichent. Remède : la branche « Ligne incomplète » exige `lineProblems[i] === null`.

### #1191 — le bandeau d'erreur de la facture reste après la correction

`frontend/src/lib/components/invoices/InvoiceForm.svelte` : `errorMsg` (`:276`) est posé au refus de `validateClient()` (`:741-743`) et remis à `''` seulement à l'envoi suivant (`:740`, `:480`, `:579`, `:894`) ; le bandeau (`:914-921`, `data-testid="invoice-form-error"`) ne se recalcule jamais. Seul le refus D4 (client non choisi) se retire déjà seul (`onContactDraftChange`, `:189`). `errorMsg` porte aussi des refus du **serveur** (`:763`, `:770`, `:802`, `:837`) qui, eux, ne doivent pas disparaître à la frappe.

### #1232 — « Contact » ne désigne aucun champ

`InvoiceForm.svelte:933` : `<label … for="invoice-contact">Contact</label>` ; aucun élément ne porte `id="invoice-contact"` (`grep -n invoice-contact` : le `for` seul, plus `invoice-contact-unresolved-error`). `ContactPicker.svelte` (`lib/components/invoices/`, `$props`, `:44-50`) rend un `<Input>` sans `id` (`:315`). Le texte « Contact » est en français en dur alors que la clé `invoice-form-contact` existe dans les quatre catalogues (`messages.ftl:661`) et n'est **employée nulle part** (`grep -rn "invoice-form-contact" frontend/src` : vide). Le libellé n'est donc pas « Client », comme dit l'issue, mais « Contact » : le défaut d'accessibilité est le même.

### #1419 — « Arrondi … passé au compte d'arrondi » sans compte désigné

`lib/features/reconciliation/GroupSettlementModal.svelte:929-937` (clé `reconciliation-group-rounding-info`, `messages.ftl:1856`) affiche la phrase dès que `decomposition.rounding !== 0n`, puis, dessous, `blocks.includes('rounding-not-configured')` (`:938`, de `submitBlocks`, `roundingDesignated`, `:201`) ajoute « Aucun compte de différences d'arrondi n'est désigné ». Les deux phrases se contredisent quand aucun compte n'est désigné ; aucun effet sur les livres (l'enregistrement reste retenu). `designated === null` (réglages pas encore chargés) donne `roundingDesignated: null` : à traiter (D2).

### #1048 — l'aperçu d'un solde nul annonce « aucune écriture » puis le serveur refuse

`routes/(app)/bank-accounts/+page.svelte:1022-1027` (snippet partagé `openingFields(prefix)`, rendu à `:1371` avec `'form'` et à `:1737` avec `'row'`) : pour un montant nul l'aperçu dit « Montant nul : aucune écriture d'ouverture ne sera passée » (`bank-accounts-opening-preview-zero`). C'est exact à la **création** (`parse_opening_balance`, `routes/bank_accounts.rs:1149-1168`, accepte zéro et ne passe rien). Au **dialogue de ligne**, la route dédiée refuse le zéro (`enter_opening_balance`, `bank_accounts.rs:1697-1710`, `parse_opening_balance(…)?.ok_or_else(invalid_opening_amount)` → `OPENING_COMPLEMENT_INVALID_AMOUNT`), alors que `confirmOpeningBalance` (`:444-453`) ne bloque que `null`/illisible et que le bouton `opening-confirm-button` (`:1743-1750`) n'est désactivé que pendant l'envoi : l'utilisateur lit l'aperçu, confirme, et reçoit l'erreur. Le manuel (`user-manual.tex:3185` et son PDF) décrit l'aperçu du zéro pour la création.

### #1072 — l'erreur du solde d'ouverture reste après la correction de la saisie

Même page : `formError` (création, posé à `:719-721` ; il sert aussi à d'autres refus : carte `:501-508`, QR-IBAN `:698`, serveur `:796`, `:857`) et `openingError` (dialogue de ligne, `:450`, `:473`) ne sont remis à `null` qu'au geste suivant (`:388`, `:393`, `:435`, `:445`, `:619`, `:709`). Corriger le montant ou le sens ne les efface pas. Comportement antérieur à la 35-6, non une régression.

## Décisions

- **D1 (#1183).** Le correctif est une condition de rendu, sans toucher à `classifyLine` (qui reste `'partial'` : la ligne n'est pas envoyable) ; « Ligne incomplète » reste pour un compte ou un montant manquant, un montant nul ou négatif, un débit et un crédit ensemble. **Choix assumé (P2, W2)** : une ligne **sans compte et à montant ambigu** n'affiche plus « Ligne incomplète » (`classifyLine` rend `'partial'` dès `accountId === null`, `balance.ts:275`, et la condition `lineProblems[i] === null` le masque) ; l'envoi reste bloqué, sans effet sur les livres, et le message du compte revient à la correction du montant ; le test 1 nomme ce cas.
- **D2 (#1419).** Quand `blocks.includes('rounding-not-configured')`, la phrase d'information devient la clé neuve `reconciliation-group-rounding-pending` : « Arrondi de { $amount } : il sera passé au compte d'arrondi dès que celui-ci sera désigné. » (quatre catalogues) ; sinon, la phrase actuelle. Tant que `designated === null` (chargement), on garde la phrase actuelle : `rounding-not-configured` n'est posée qu'une fois les réglages lus (`roundingDesignated === false`) ; à vérifier au test de ce cas.
- **D3 (#1048).** Au dialogue de ligne seul (`prefix === 'row'`), un montant nul affiche la clé neuve `bank-accounts-opening-preview-zero-row` : « Le montant doit être non nul : un solde d'ouverture nul ne passe aucune écriture. » ; `confirmOpeningBalance` retient le zéro avec la même phrase (au même rang que `openingAmountRefusal`, garde de défense), et le bouton est désactivé tant que la saisie est nulle. La création garde son aperçu actuel.
- **D4 (#1191).** `InvoiceForm` mémorise l'**origine client** du bandeau (un drapeau posé quand `errorMsg` vient de `validateClient`) ; tant que le drapeau est levé, un `$effect` rappelle `validateClient()` : `null` efface le bandeau et le drapeau, un autre message le remplace. Un refus du serveur ne lève jamais le drapeau et reste jusqu'à l'envoi suivant. Le recontrôle d'`onSubmit` et le retrait du refus D4 (`:189`) se réduisent à ce mécanisme ou s'y accordent (une seule source de vérité).
- **D5 (#1072).** L'effacement se fait à la saisie du montant et au changement du sens, **seulement** pour une erreur née de la lecture de l'opening (`openingAmountRefusal`) : un refus de carte, de QR-IBAN ou du serveur reste. Réalisation au choix du développeur (message dérivé de la saisie courante, ou effacement conditionné) ; `openingError` (dialogue de ligne) est entièrement lié à la saisie et au serveur : effacé à la saisie.
- **D6 (#1232).** `ContactPicker` reçoit une propriété facultative `id` posée sur son `<Input>` ; `InvoiceForm` passe `id="invoice-contact"` et le libellé emploie `i18nMsg('invoice-form-contact', 'Contact')`. **Trois sites, même défaut, même correction, même domaine (`invoices`) (P2, W1)** : les deux autres consommateurs portent le même libellé orphelin, `routes/(app)/invoices/+page.svelte:338` (`<label for="invoice-contact-filter">`, clé `invoice-filter-contact-label` déjà employée) et `routes/(app)/invoices/due-dates/+page.svelte:517` (`<label for="dd-contact">`, clé `due-dates-contact-label` déjà employée) ; aucun élément ne porte ces `id`. Ils passent `id="invoice-contact-filter"` et `id="dd-contact"` à leur `ContactPicker` (`:339` et `:520`) ; les clés des libellés restent, aucune clé neuve. Aucune issue ne les couvre (recherche `--state all`) : ils entrent dans #1232, dans la story.
- **D7. Dépendance et fichiers communs.** `GroupSettlementModal.svelte` est aussi touché par la 71-2 (#1020, `:915`) : le second arrivé résout en gardant les deux intentions.

## Critères d'acceptation

- **AC1 (#1183).** Une ligne dont le montant est « ambigu » ou « illisible » n'affiche que le message du montant ; une ligne sans compte au montant lisible, ou sans montant, affiche encore « Ligne incomplète » (sans compte **et** à montant refusé : seul le message du montant, choix assumé de D1).
- **AC2 (#1191).** Après un refus client (« Ligne 1 : prix unitaire ambigu »), corriger la ligne fait disparaître le bandeau sans envoi ; corriger une ligne mais en laisser une autre fautive remplace le message ; un refus du serveur reste affiché à la frappe.
- **AC3 (#1232).** Sur les trois écrans (formulaire de facture, liste des factures, échéancier), un clic sur le libellé « Contact » place le curseur dans le champ ; le champ est nommé par ce libellé (`getByLabelText`), dans la langue de l'interface.
- **AC4 (#1419).** Sans compte d'arrondi désigné, la fenêtre ne dit plus « passé au compte d'arrondi » ; avec un compte désigné, la phrase est inchangée ; l'avertissement « Aucun compte… » et le blocage de l'enregistrement sont inchangés.
- **AC5 (#1048).** Au dialogue de ligne, un montant nul affiche la phrase de refus, le bouton de confirmation est désactivé, aucune requête ne part ; à la création, l'aperçu du zéro est inchangé.
- **AC6 (#1072).** Après un refus du montant (ambigu, illisible, négatif), corriger la saisie efface le message à la création comme au dialogue de ligne ; une erreur de carte, de QR-IBAN ou du serveur ne s'efface pas à la frappe du montant.
- **AC7.** Aucun fichier **Rust**, de migration ou de route touché (les catalogues vivent dans le crate `kesh-i18n` : `crates/kesh-i18n/locales/*/messages.ftl`, dont seul le texte change ; modules touchés : **cinq**, journal-entries, invoices, reconciliation, bank-accounts et `kesh-i18n`, dans la borne de la règle de splitting, P2 W3) ; quatre catalogues pour chaque clé neuve (G9) ; `sitesTotal` de `i18n-keys.test.ts` recompté depuis la source avec son périmètre ; le manuel est contrôlé contre le code (Tâches 6).

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif.

1. `JournalEntryForm` : une ligne avec un compte et `1.234` au débit (ambigu) → `journal-entry-line-…` du montant présent, « Ligne incomplète » absent ; même chose pour un montant illisible ; une ligne sans compte → présent ; une ligne sans compte **et** à montant ambigu → seul le message du montant (choix assumé de D1, W2).
2. `InvoiceForm` : refus de prix ambigu à l'envoi → bandeau ; correction du prix → bandeau absent sans nouvel envoi ; deux lignes fautives, une corrigée → message de l'autre ; refus serveur simulé → bandeau stable à la frappe.
3. `ContactPicker.test.ts` / `InvoiceForm`, **un test par site** (W1) : `getByLabelText` du libellé « Contact » désigne le champ pour le formulaire de facture (`invoice-contact`), pour la liste des factures (`invoice-contact-filter`) et pour l'échéancier (`dd-contact`) ; rouge sur `6b05e703b` pour chacun (le `for` n'a pas de cible).
4. `GroupSettlementModal` : arrondi non nul, `roundingAccountId` nul → ni « passé au compte d'arrondi » ni contradiction, la phrase « dès que celui-ci sera désigné » ; compte désigné → phrase d'origine ; réglages en chargement → phrase d'origine.
5. Page des comptes bancaires : dialogue de ligne, montant `0` → phrase de refus, bouton désactivé, `enterOpeningBalance` jamais appelée ; création, `0` → aperçu d'origine.
6. Page des comptes bancaires : création et dialogue de ligne, saisie `1.234` puis envoi refusé, puis `1'234` → message absent ; erreur de carte conservée à la frappe du montant ; au dialogue de ligne, le refus du serveur s'efface à la première frappe (D5) — *proposition de l'orchestrateur, à confirmer par le Project Lead* (revue P1, M2 : l'AC se lisait « ne s'efface pas », le code et la D5 effacent).

**Tests existants à relire ou adapter (validation P1, V1)** : `GroupSettlementModal.test.ts:424` et l'E2E `reconciliation-group.spec.ts:666`, `:675` (« Arrondi de … passé au compte d'arrondi » : valables seulement si un compte d'arrondi est désigné dans leur montage, à vérifier) ; `bank-accounts-page.test.ts:895`, `:1060` et `bank-accounts-page-credit-card.test.ts:254` (aperçu du zéro à la création : inchangé, `:1060` vise l'aperçu de ligne : à relire) ; les E2E `invoices.spec.ts:555` et `invoice-comment-lines.spec.ts:99` (bandeau `invoice-form-error` après un refus : ils ne doivent pas supposer que le bandeau survit à la correction du champ).

## Tâches

1. [x] Tests rouges (1 à 6) commités avec la preuve du rouge.
2. [x] #1183 : condition de rendu.
3. [x] #1191, #1232 : `InvoiceForm`, `ContactPicker` (`id`), libellé par la clé existante ; et les deux autres écrans : `routes/(app)/invoices/+page.svelte:338-339` (`id="invoice-contact-filter"`) et `routes/(app)/invoices/due-dates/+page.svelte:517-520` (`id="dd-contact"`).
4. [x] #1419 : clé neuve en quatre catalogues (bloc de l'Epic 71, en queue des `messages.ftl`), condition de rendu.
5. [x] #1048, #1072 : page des comptes bancaires, clé neuve en quatre catalogues.
6. [x] **Manuel contre le code** (PDF aplati : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, puis `grep -F`) : relevés à la fiche : `user-manual.tex:3185` (la création : aperçu du zéro inchangé) et `:3193` (le dialogue de ligne, « ouvre le même champ […] Outre les refus ci-dessus » : c'est là que va le refus du solde nul), `:4140` (« Arrondi de … passé au compte d'arrondi » : dire que la phrase change tant qu'aucun compte n'est désigné), le formulaire de facture et la saisie d'écriture (grep « Ligne incomplète », « bandeau » : aucun relevé au 2026-11-30, à reconfirmer). `.tex` FR seul (`docs/manual/{de,en,it}/` ne contiennent que `README.md`) ; aucun PDF commité.
7. [x] `sitesTotal` recompté ; propagation : `grep -rn 'for="' frontend/src` croisé avec les `id` de chaque `ContactPicker` (aucun `for` orphelin), `grep -rnF "Ligne incomplète"`, `grep -rn "rounding-info"`, `grep -rn "opening-preview-zero"` sur les sources, catalogues, tests et manuels.
8. [x] Recette visuelle, gates.

## Gates

Gate ciblé en cours de boucle : `cd frontend && npm run check && npm run lint-i18n-ownership && npx vitest run <fichiers touchés>` ; `cargo test -p kesh-api --test textes_coherents` (G9, G26) quand un `.ftl` bouge. Gate complet et **E2E complet** à la clôture, au dernier commit de code, base remise à zéro. Aucun nom de logiciel ni d'entreprise tiers (G26).

## Recette visuelle

Captures de chaque état, thème clair, base de démonstration, hors dépôt (`kesh-gate-logs/71-4/captures/`) : écriture manuelle avec un montant ambigu (un seul message) et avec un compte manquant (« Ligne incomplète ») ; facture avec le bandeau avant et après la correction de la ligne ; clic sur le libellé « Contact » (curseur dans le champ) sur chacun des trois écrans (formulaire de facture, liste des factures, échéancier) ; règlement groupé avec arrondi, sans puis avec compte désigné ; dialogue de solde d'ouverture de ligne avec `0` (refus, bouton désactivé) et formulaire de création avec `0` ; erreur du montant avant et après la correction, dialogue et création.

## Note de version

*Formulaires : un seul message par montant refusé, bandeau de facture qui se retire à la correction, libellé « Contact » relié à son champ, avis d'arrondi du règlement groupé et solde d'ouverture nul cohérents avec le serveur.*

## Dev Notes

- Aucune migration, route ni crate Rust ; pas de CHANGELOG ; aucun PDF de manuel commité.
- `OPENING_COMPLEMENT_INVALID_AMOUNT` reste l'autorité : l'écran n'anticipe que le refus du zéro, que `bank_accounts.rs:1697-1710` documente.
- Le dialogue de ligne et la création partagent le snippet `openingFields` : toute condition se pose sur `prefix`.

## Validation P1

Passe P1 (Sonnet 5.5, contexte de rédaction, complète, première passe), 2026-11-30. **Un finding au-dessus de LOW (0 CRITICAL, 0 HIGH, 1 MEDIUM), un LOW ; remédiés.**

| # | Sév. | Finding | Remédiation |
|---|---|---|---|
| V1 | MEDIUM | Des tests existants affirment les textes ou les états que la story change (bandeau de facture, phrase d'arrondi, aperçu du solde) et n'étaient pas listés. | Paragraphe « Tests existants à relire ou adapter » ajouté. |
| V2 | LOW | L'issue #1232 dit « Client » ; le libellé du code est « Contact », en français en dur alors que la clé `invoice-form-contact` existe sans emploi. | Écrit à la fiche (§ #1232) et en D6 : la clé est employée. |

Prémisses relues au code et **confirmées** : `rounding-not-configured` n'est posée que pour `roundingDesignated === false` (`group-settlement.ts:255`), donc le chargement (`null`) ne déclenche pas la nouvelle phrase ; la route dédiée du solde d'ouverture refuse bien le zéro (`bank_accounts.rs:1697-1710`) quand la création l'accepte ; `lineProblems` et `lineStatuses` divergent bien pour un montant refusé (`balance.ts:128`, `:278`).

**Axes exercés** : réalité de chaque symptôme au code (lignes relues) ; issue déjà corrigée (aucune) ; règle métier, migration, API cachées (aucune : refus serveur existants, aucun changement de route) ; clés existantes dans les quatre catalogues (`invoice-form-contact`) ; tests existants touchés (grep dans Vitest et `tests/e2e`) ; manuel FR contre le code (PDF aplati puis `.tex`, `:3185`, `:4140`) ; recette visuelle ; règle des cinq modules (quatre : journal-entries, invoices, reconciliation, bank-accounts) ; interdits (aucun nom tiers). **Axes non exercés** : manuels DE, IT, EN ; exécution (aucun test, par consigne) ; comportement réel du `$effect` de D4 (boucle de réactivité à éprouver au développement) ; rendu des captures.

## Validation P2

Passe P2 (Opus 5.5, contexte frais, complète, modèle différent de la P1), 2026-11-30, sur `2ba3f13c7`. **Un finding au-dessus de LOW (0 CRITICAL, 0 HIGH, 1 MEDIUM), trois LOW ; non remédiés dans cette passe (consigne : section seule) : à remédier avant la P3.**

| # | Sév. | Finding | Remédiation proposée |
|---|---|---|---|
| W1 | MEDIUM | **Inventaire incomplet du défaut de #1232 ; D6 laisse deux sites identiques.** D6 dit des deux autres consommateurs de `ContactPicker` qu'ils restent « sans changement » ; or ils portent le même libellé orphelin : `routes/(app)/invoices/+page.svelte:338` (`<label for="invoice-contact-filter">`) et `routes/(app)/invoices/due-dates/+page.svelte:517` (`<label for="dd-contact">`), aucun élément ne portant ces `id` (`grep -rn 'invoice-contact-filter\|dd-contact' frontend/src` : le `for` seul). Aucune issue ne les couvre (recherche `--state all`). Même domaine (factures), même correctif. | D6 : passer `id="invoice-contact-filter"` et `id="dd-contact"` aux deux `ContactPicker` ; AC3 et test 3 étendus aux deux écrans ; recette visuelle d'un clic sur chaque libellé. À défaut, une issue par site. |
| W2 | LOW | D1 cache un compte manquant quand le montant est aussi refusé : `classifyLine` rend `'partial'` dès `accountId === null` (`balance.ts:275`) ; avec la condition `lineProblems[i] === null`, une ligne **sans compte et à montant ambigu** n'affiche plus « Ligne incomplète », contrairement à la lettre de D1 (« reste pour un compte manquant »). Sans effet sur les livres (l'envoi reste bloqué), le message revient à la correction du montant. | Dire le cas en D1 (choix assumé) et le nommer au test 1. |
| W3 | LOW | Règle des cinq modules : les catalogues sont dans le crate `kesh-i18n` (`crates/kesh-i18n/locales/*/messages.ftl`), dont le code de production change ; le décompte est donc **cinq** (journal-entries, factures, rapprochement, comptes bancaires, `kesh-i18n`), non quatre, et l'AC7 (« aucun fichier Rust ») le tait. Toujours dans la borne. | Recompter à la fiche. |
| W4 | LOW | Manuel : le dialogue de ligne est décrit à `user-manual.tex:3193` (« ouvre le même champ […] Outre les refus ci-dessus ») ; c'est là, non à `:3185` (la création), que va le refus du zéro (D3). | Tâche 6 : `:3193`. |

Prémisses relues au code et **confirmées** : `lineProblems` et `lineStatuses` (`JournalEntryForm.svelte:622-624`, rendu `:1197-1250`) ; `validateClient` sans effet de bord (`InvoiceForm.svelte:654-700`, `readLineUnitPrice` `:625-650` pur), donc le `$effect` de D4 ne réécrit aucun état qu'il lit hors `errorMsg` et le drapeau ; retrait du refus D4 (`:189`) ; libellé en dur `:933` et `ContactPicker` sans `id` (`:44-50`, `:315`) ; `invoice-form-contact` dans les quatre catalogues (fr `:661`, de/en/it `:667`) ; `rounding-not-configured` posé pour `roundingDesignated === false` seul (`group-settlement.ts:255`), `designated === null` au chargement (`GroupSettlementModal.svelte:201`) ; `GroupSettlementModal.test.ts:424` monté avec `defaultRoundingAccountId` désigné (`:127`), et les E2E sans compte (`reconciliation-group.spec.ts:680-690`, `:1037`) n'affirment pas la phrase `group-rounding` : seuls `:665`, `:674` (compte désigné, `:183`) la lisent, inchangés ; refus du zéro par la route dédiée (`bank_accounts.rs:1705`) et aperçu partagé (`+page.svelte:1019-1030`), `confirmOpeningBalance` (`:444-453`), bouton (`:1743-1750`) ; `bank-accounts-page.test.ts:1055-1063` ne vise que des saisies refusées, non le zéro.

**Axes exercés** : remédiation de la P1 (tests existants listés en V1 relus un à un ; #1232 et son libellé « Contact », d'où W1 ; zéro du solde d'ouverture à la création et au dialogue) ; réalité de chaque issue, absence de règle métier, de migration et d'API ; tests et preuve du rouge (W2) ; recette visuelle (complète, à étendre par W1) ; modules (W3) ; manuel FR, `.tex` et PDF aplati : aperçu du zéro (« pour un montant nul (0, 0,00), il est dit qu'aucune écriture d'ouverture ne sera passée » au PDF), phrase d'arrondi (`:4140` et PDF), « Ligne incomplète » absente du `.tex` et du PDF. **Axes non exercés** : manuels DE, IT, EN ; exécution (aucun test, par consigne) ; comportement réel du `$effect` de D4 ; textes des issues autres que #1232 ; échec du chargement des réglages au règlement groupé (`designated` resté `null` : phrase d'origine, sans compte peut-être désigné).

## Validation P3

Passe P3 (Sonnet 5.5, contexte frais, complète, modèle différent de la P2), 2026-11-30, sur `44437a94d`. **Aucun finding au-dessus de LOW (0 CRITICAL, 0 HIGH, 0 MEDIUM), trois LOW ; non remédiés dans cette passe (consigne : section seule) : à corriger en un lot avant le développement.**

| # | Sév. | Finding | Remédiation proposée |
|---|---|---|---|
| Y1 | LOW | La remédiation de W1 (D6) étend #1232 aux deux pages de route, mais les **Tâches** ne les nomment pas : la tâche 3 ne cite que `InvoiceForm` et `ContactPicker`, la tâche 6 (manuel) ne dit pas où chercher le libellé « Contact » des filtres, la tâche 7 n'a aucun `grep` de propagation sur les `for=` orphelins. Un développeur qui suit les tâches seules oublie `invoices/+page.svelte:338-339` et `due-dates/+page.svelte:517-520`. | Tâche 3 : ajouter les deux pages ; tâche 7 : `grep -rn 'for="' frontend/src` croisé avec les `id` de chaque `ContactPicker`. |
| Y2 | LOW | AC1 dit « une ligne sans compte […] affiche encore « Ligne incomplète » », sans réserve ; D1 (W2) assume qu'une ligne sans compte **et** à montant ambigu ne l'affiche plus. Les deux se contredisent sur ce cas. | AC1 : « une ligne sans compte, au montant lisible, ou sans montant ». |
| Y3 | LOW | Tâche 6 : « `.tex` FR et jumeaux DE, IT, EN » ; `docs/manual/{de,en,it}/` ne contiennent que `README.md`. | Écrire « FR seul ». |

Remédiation de la P2 relue au code (`44437a94d`), **confirmée** : `invoices/+page.svelte:338` (`for="invoice-contact-filter"`, clé `invoice-filter-contact-label`) et `:339` (`<ContactPicker>` sans `id`) ; `due-dates/+page.svelte:517` (`for="dd-contact"`, clé `due-dates-contact-label`) et `:520` ; `InvoiceForm.svelte:933` (libellé en dur, `for="invoice-contact"`) ; `grep -rn 'invoice-contact-filter\|dd-contact' frontend/src` ne rend que les deux `for` ; les trois seuls consommateurs de `ContactPicker` en `.svelte` sont ces trois écrans (le D6 est donc clos) ; `ContactPicker` (`:44-50`) n'a pas de prop `id`, son `<Input>` (`:305-330`) n'en pose pas, et sa propre `$props.id()` ne sert qu'aux ids ARIA internes : une prop facultative `id` ne collisionne pas ; les clés `invoice-form-contact`, `invoice-filter-contact-label` et `due-dates-contact-label` existent dans les quatre catalogues (aucune clé neuve nécessaire) ; `kesh-i18n` compte bien comme cinquième module pour les clés neuves de D2 et D3. Manuel FR : aucun passage ne décrit le libellé « Contact » des filtres.

**Axes exercés** : remédiation de la P2 (D6 étendue, D1/W2, cinq modules, `:3193`) ; défauts neufs introduits (Y1, Y2) ; réalité de chaque `fichier:ligne` neuf ; inventaire des consommateurs de `ContactPicker` ; clés i18n existantes ; absence de règle métier, de migration, d'API ; manuel FR, `.tex` et PDF aplati (`:3185`, `:3193`, `:4140`) ; recette visuelle (couvre les trois écrans). **Axes non exercés** : manuels DE, IT, EN (sans source, Y3) ; exécution (aucun test, par consigne) ; comportement réel du `$effect` de D4 ; textes des issues ; rendu des captures.

## Dev Agent Record

Développement par Sonnet 5.5 en autonomie, le 2026-11-30, depuis `6b05e703b` (= `origin/epic/71-corrections-0204`, à jour de `main` v0.22.0). Journaux, captures et mutations de la fiche : `kesh-gate-logs/e71/71-4/` (`mutations.log`, `captures/`).

**Réalisation.** #1183 : `status === 'partial' && lineProblems[i] === null` (`JournalEntryForm.svelte`). #1191 : `clientErrorShown` + `$effect` qui rappelle `validateClient()` tant que le bandeau porte encore le message posé par lui (`showClientError`) ; un refus du serveur ne l'égale jamais et reste ; le retrait propre du refus D4 dans `onContactDraftChange` est supprimé (une seule source de vérité). #1232 : prop `id` de `ContactPicker`, posée sur ses trois consommateurs (`invoice-contact`, `invoice-contact-filter`, `dd-contact`), libellé du formulaire par la clé `invoice-form-contact`. #1419 : clé `reconciliation-group-rounding-pending` quand `rounding-not-configured`. #1048 : `openingZero`, aperçu `bank-accounts-opening-preview-zero-row` au dialogue de ligne (`prefix === 'row'`), garde dans `confirmOpeningBalance`, bouton désactivé. #1072 : `clearOpeningRefusals` à la saisie et au changement du sens ; `formAmountRefusal` ne laisse effacer à `formError` que le message né de la lecture du montant. Deux clés neuves en quatre catalogues (bloc « Epic 71 » en queue) ; manuel FR (`user-manual.tex`) : écriture, facture, solde d'ouverture (dialogue de ligne), règlement groupé. Aucun fichier Rust, migration ni route.

**Preuve du rouge** (`rouge-sur-6b05e703b.log`) : les tests neufs, joués contre le code de production de `6b05e703b` (sept fichiers `.svelte` remis par `git stash`), rendent **18 échecs** (3 pour #1183, 2 pour #1191, 1 + 3 pour #1232 — facture, liste, échéancier —, 1 pour #1419, 5 pour #1048, 4 pour #1072) ; le cas « refus du serveur reste à la frappe » (#1191) et « réglages en chargement » (#1419) sont verts avant comme après, ce sont des gardes de non-régression. **Écart** : le premier commit de tests rouges portait une apostrophe mal échappée dans `bank-accounts-page.test.ts` (fichier non transformable) ; corrigée au commit suivant, la preuve ci-dessus est celle du fichier corrigé.

**Écarts à la fiche.** (1) Les tests existants listés en V1 : `bank-accounts-page.test.ts` « -0 donne l'avis du montant nul » (dialogue de ligne) attendait « Montant nul » : adapté à la phrase de refus (D3) ; les autres (`GroupSettlementModal.test.ts:424`, `bank-accounts-page-credit-card.test.ts:254`) sont restés verts tels quels. (2) **Effet de bord de #1232 non vu à la fiche** : le libellé « Contact » relié devient le nom accessible du champ et prime sur le placeholder ; les E2E qui le cherchaient par `getByRole('combobox', { name: /Rechercher un contact/ })` (`invoices.spec.ts`, `invoice-line-reorder.spec.ts`, `invoice-comment-lines.spec.ts`, `invoice-contact-tardif.spec.ts`) échouaient (10 échecs au premier passage) ; ils désignent maintenant `{ name: 'Contact' }` (commit `47f260942`). Les tests Vitest, eux, cherchent par placeholder, inchangés. (3) `scripts/gate-ci.sh` refuse `kesh_714` (motif `kesh_ci_<suffixe>`) : joué sur `kesh_ci_714`. (4) L'E2E `reconciliation-group.spec.ts` (test « arrondi ») lit désormais la phrase sans compte désigné.

**Défaut voisin, à ouvrir en issue (hors périmètre de la story, non mécanique ici)** : `reconciliation/ManualMatchModal.svelte:185` a le même défaut que #1232 — `<label for="manual-match-counterparty">` sans élément portant cet `id` (`AccountAutocomplete`). Trouvé par le contrôle de propagation (tous les `for=` statiques de `frontend/src` croisés avec les `id`) : c'est le seul `for` orphelin restant. Issue à ouvrir par l'orchestrateur (`gh issue list --state all` n'en a pas trouvé).

**Gates** (au dernier commit de code, `47f260942`, dont le diff avec `68916d68a` ne touche que des specs E2E) :
- `npm run check` : 0 erreur, 30 avertissements (inchangés) ; `npm run lint-i18n-ownership` : PASS ; `npm run test:unit` : **347 fichiers, 6118 tests, tous verts** (sur `68916d68a`, code identique) ; `npm run build` : OK.
- `cargo test -p kesh-api --test textes_coherents` (G9, G26) : 38 verts. **`scripts/gate-ci.sh kesh_ci_714`** : **7224 passés, 0 échec, 24 ignorés**, code 0 (`gate-ci.log`). Aucun fichier Rust touché : `cargo fmt` et `clippy` non rejoués.
- **E2E complet** (port 3714, base `kesh_e2e_714`, montage de `docs/testing.md`, `LANG=fr_CH.UTF-8`), sur `68916d68a` : **586 passés, 19 ignorés, 17 échecs** — les **sept de la KF-029** (`mode-expert.spec.ts:26`, `:41` ; `onboarding-path-b.spec.ts:65`, `:92` ; `onboarding.spec.ts:57`, `:77`, `:150`), identiques à la liste de `docs/testing.md` § *Les échecs attendus*, plus **dix échecs de la story** (effet de bord de #1232, ci-dessus), corrigés dans les specs à `47f260942` ; rejeu des quatre fichiers touchés (`invoices`, `invoice-comment-lines`, `invoice-contact-tardif`, `invoice-line-reorder`) : **29 verts** (`e2e-rejeu-factures.log`). Aucun échec de pollution. Les sept de la KF-029 n'ont pas été rejoués sur `main` : ils sont ceux de la liste versionnée, aucun ne touche un fichier de la story.

**Recette visuelle** (`captures/`, thème clair, base de démonstration du préréglage `with-company`, navigateur réel ; quinze images) : 01 écriture, montant ambigu, un seul message ; 02 écriture, compte manquant, « Ligne incomplète » ; 03 facture, clic sur le libellé « Contact » (curseur dans le champ) ; 04 et 05 bandeau avant et après la correction du prix ; 06 liste des factures et 07 échéancier, clic sur le libellé ; 08 dialogue de ligne, solde `0` (refus, bouton désactivé) ; 09 et 10 son erreur avant et après correction ; 11 création, `0` (aperçu inchangé) ; 12 et 13 son erreur avant et après correction ; 14 règlement groupé sans compte d'arrondi désigné (nouvelle phrase et avertissement) ; 15 avec compte désigné (phrase d'origine). Les 01 à 13 ont été prises par un script Playwright temporaire (`captures.spec.ts`, copié le temps de la prise, jamais commité), dont les assertions ont toutes passé ; 14 et 15 viennent de l'E2E « arrondi ».

**Compteurs recomptés.** `sitesTotal` : 4071 → 4074 (+3 : `invoice-form-contact`, `reconciliation-group-rounding-pending`, `bank-accounts-opening-preview-zero-row`), relevé par la garde (« expected 4074 to be 4071 »), `sitesNonResolus` inchangé. Périmètre : de `6b05e703b` à `HEAD`.

## Change Log

- 2026-11-30 : développement (Sonnet 5.5), statut `review` : six issues (#1183, #1191, #1232, #1419, #1048, #1072) ; gates et E2E au dernier commit de code, voir § Dev Agent Record ; un défaut voisin à ouvrir en issue (`ManualMatchModal.svelte:185`).

- 2026-11-30 : étape 0 du développement : les trois LOW de la P3 (Y1 à Y3) corrigés en un lot (AC1, tâches 3, 6, 7), prémisses relues au code.
- 2026-11-30 : validation P3 (Sonnet 5.5) : 0/0/0/3, aucun finding au-dessus de LOW ; les trois LOW (Y1 à Y3) restent à corriger en un lot.
- 2026-11-30 : validation P2 (Opus) : remédiée (W1 à W4, 0/0/1/3 ; W1 : #1232 étendue aux deux autres sites, `invoices/+page.svelte:338` et `due-dates/+page.svelte:517`, un test par site ; W2 : cas assumé en D1 ; W3 : cinq modules, `kesh-i18n` compris ; W4 : manuel `:3193`).
- 2026-11-30 : validation P1 (Sonnet 5.5) 0/0/1/1, remédiée (V1, V2). Fiche créée (Sonnet 5.5). Cinq issues de l'epic retenues ; **#1232 ajoutée** depuis la 71-2 (même fichier que #1191, tient les cinq modules de la règle de splitting).
