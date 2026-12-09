# Story 83-3b — Concordance et corrections à l'écran

Status: done

<!-- Fiche écrite le 2026-12-06, en autonomie, sur `epic/tva-3-xml`, par regroupement de deux filles d'écran non
validées : `83-3b-concordance-ecran.md` (fille de 83-3, 9 AC) et `83-4b-corrections-impot-prealable-ecran-pdf.md`
(fille de 83-4, 7 AC), retirées du dépôt par le même commit. Motif (C-0-7) : l'epic tient en dix stories au plus,
et les deux filles touchent les mêmes fichiers (vue du décompte de 83-2b, catalogues, section du manuel). Chaque AC
porte entre parenthèses son origine ; rien n'est retiré hors des doublons nommés au § « Ce qui a été fusionné ».
Les noms des fichiers d'écran et de PDF de 83-2 (filles 83-2a, 83-2b) ne sont pas encore au code : l'étape 0 les
relit. Validation à lancer. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui prépare son décompte dans Kesh**,
je veux **voir, à l'écran du décompte de la période, la concordance avec mes comptes de TVA et la liste des écritures
qui l'expliquent, chacune avec un lien vers l'écriture ; et, à l'écran comme au PDF du formulaire, le motif de chaque
correction de l'impôt préalable et, code par code, la part non déductible attendue, avec les avertissements qui s'y
rapportent**,
afin de **corriger ou recoder ce qui manque, justifier mes corrections et repérer une déduction excessive avant de
déposer**, sans chercher l'écart à la main (#392, #393).

- Epic **83**, partie écran des stories **3.3** (concordance) et **3.4** (corrections, part déductible) de la
  conception. Fiches mères : `83-3-concordance.md` et `83-4-corrections-impot-prealable.md` (`split`) ; serveur :
  `83-3a-concordance-serveur.md` et `83-4a-corrections-impot-prealable-serveur.md`.
- **Issues** : commits `refs #392 #393` ; la PR de l'epic porte `closes #392` (fermé par 83-3a et cette story) et
  **`refs #393`** seulement (fermeture partielle, fiche 83-4).
- **Aucune migration**, aucune route neuve. Code Rust touché : le seul rendu du PDF du formulaire (`kesh-report`) et
  le remplissage de ses libellés (`kesh-api`), pour les deux sections neuves de l'AC-10, et trois tests de `kesh-api`
(fixture du test cp1252 des libellés du PDF et largeur des vrais libellés des quatre locales, AC-10 ; G33 (g), AC-12).

## Ce qui a été fusionné (origine des AC)

| AC de 83-3b | Origine | AC de 83-3b | Origine |
|---|---|---|---|
| AC-1 | 83-3b (concordance) AC-1 | AC-9 | 83-4b AC-3 (affichage ; catalogue → AC-12) |
| AC-2 | 83-3b AC-2 | AC-10 | 83-4b AC-4 |
| AC-3 | 83-3b AC-3 | AC-11 | 83-4b AC-5 |
| AC-4 | 83-3b AC-4 | AC-12 | 83-3b AC-7 et la partie catalogue de 83-4b AC-3 |
| AC-5 | 83-3b AC-5 | AC-13 | 83-3b AC-8 et la partie E2E de 83-4b AC-7 |
| AC-6 | 83-3b AC-6 | AC-14 | 83-3b AC-9 (manuel) et 83-4b AC-6 |
| AC-7 | 83-4b AC-1 | AC-15 | 83-3b AC-9 (captures) et la partie recette de 83-4b AC-7 |
| AC-8 | 83-4b AC-2 | | |

**Doublons retirés** (rien d'autre) : les deux recomptes de `sitesTotal` et les deux exigences « quatre locales, lint
de propriété vert » (un seul bloc de catalogue, AC-12) ; les deux paragraphes « seul le `.tex` change » et les deux
renvois au manuel (AC-14) ; les deux recettes visuelles (une seule série de captures, AC-15) ; les deux étapes 0 et
les deux tâches de gates (T0, T8). **Contradiction levée** : 83-3b (concordance) n'exigeait aucune nextest (aucun
Rust), 83-4b une nextest complète si le PDF touche une crate Rust ; le PDF de l'AC-10 vit dans `kesh-report` (fiche
83-2a, AC-4) : la nextest complète s'impose à la story entière (T8). **Préfixe des clés** : `vat-concordance-*` de
83-3b est remplacé par `vat-form-concordance-*` (C-3b-3, règle de propriété des clés du dossier `vat-form/`).

## Critères d'acceptation

### La concordance (section de l'écran du décompte)

**AC-1 (83-3b AC-1) — La section et son seul point de contact avec 83-2 (C-3-1).** Un composant neuf
`VatConcordanceSection.svelte` (nom au choix du développement, **un** composant), placé dans le dossier de
fonctionnalité que 83-2b crée pour l'écran du décompte (`frontend/src/lib/features/vat-form/`, fiche mère 83-2,
« Dossier de l'écran »), avec son client d'API (`GET /api/v1/vat-periods/{year}/{period}/concordance`) et ses types
(`ConcordanceTva` de 83-3a AC-9, champs recopiés tels quels) dans des fichiers **à lui** : `vat-concordance.api.ts`,
`vat-concordance.types.ts` et `vat-concordance-labels.ts` (les tables des genres, des motifs et des statuts, AC-12 ;
C-3b-8 ; noms confirmés ou écart au Change Log à l'étape 0). Pour la concordance, le seul
fichier de 83-2b modifié est la page (ou la vue) du décompte : **un import et une balise**, sous le formulaire, à
l'endroit du commentaire repère que 83-2b y laisse, avec `year` et `period` en propriétés. Le Dev Agent Record cite
le diff de ce fichier (deux lignes). La balise se place **dans la branche où le formulaire est affiché** (si le
commentaire repère de 83-2b est hors de cette branche, les deux lignes vont dans la branche, à l'endroit le plus
proche) : c'est ce qui garantit l'AC-2 sans que la section ne sache rien du formulaire. Le type de `period` de la
réponse est celui de `vat-form.types.ts` (83-2b), réemployé et non recopié. *(Les AC-7 à AC-9, eux, modifient le
détail par chiffre et la liste des avertissements de 83-2b : voir « Fichiers de 83-2 touchés », Dev Notes.)*

**AC-2 (83-3b AC-2) — Le chargement.** La section charge la concordance **après** que le formulaire de la même
période s'est affiché, et la recharge quand la période change (aucune requête pour une période que le formulaire
refuse : un `409 VAT_FORM_UNAVAILABLE` est montré par 83-2b, la section ne s'affiche pas). Pendant le chargement, un
état « chargement » ; une erreur réseau ou `500` → message d'erreur de la section seule (le formulaire reste lisible) ;
un `409` ou un `404` de la route de la concordance (réglage changé entre les deux requêtes) → même message d'erreur de
la section, par le message d'erreur commun (`lib/shared/utils/error-message.ts`). **Tests** : la section seule
(Vitest) charge à son montage et recharge quand `year` ou `period` change ; **une réponse tardive d'une période
abandonnée est ignorée** (la section garde l'identité de sa dernière requête, ou l'annule, et n'écrit l'état que si la
réponse est celle de la `year` et de la `period` courantes : sans cela, les chiffres d'une autre période
s'afficheraient sous le formulaire de celle-ci) — test : deux requêtes en vol, la première résolue **après** la
seconde, l'état montre la seconde (la liste des comptes de l'AC-5 ne dépend pas de la période : elle se lit au plus
une fois par montage de la section et se réemploie, sans garde ni test de réponse tardive) ; « aucune requête pour une période
refusée » se vérifie **à l'hôte** — un cas ajouté au test de `VatFormScreen` de 83-2b (formulaire en `409` : la
section n'est pas rendue, aucun appel à `…/concordance`).

**AC-3 (83-3b AC-3) — Le résumé.** Un tableau à deux lignes (*TVA due*, *Impôt préalable*) et trois colonnes
(*Formulaire*, *Comptes de TVA*, *Différence*), montants au format suisse (`formatReportAmount`,
`lib/features/reports/reports.api.ts:310`, comme 83-2b) ; la **différence** est celle de la réponse
(`difference.taxDue = ledger.taxDue − form.taxDue`, 83-3a AC-2 : *Comptes de TVA* moins *Formulaire*, signe affiché
tel quel, jamais recalculé ; le test Vitest de la différence prend une réponse où elle est négative) ; sous lui,
le statut :
- `balanced` → « Les comptes de TVA concordent avec le formulaire. » ;
- `amount_deviations_only` → « Les comptes concordent ; certaines TVA s'écartent de base × taux (à vérifier). » ;
- `discrepancies` → « N écarts à examiner : les lignes ci-dessous expliquent la différence. » (`N` = le nombre
  d'entrées de `discrepancies`, des **écarts** et non des écritures : une écriture peut porter plusieurs lignes, une
  ligne deux écarts, 83-3a AC-9 ; pluriel par la règle i18n du dépôt ; deux écarts de signes opposés peuvent donner
  une différence nulle, la phrase ne promet pas une différence non nulle).
Si la période est `provisional`, la mention « provisoire » de 83-2b vaut aussi pour la section (aucune mention en
double). Les comptes lus (`ledger.accounts`) se listent en une ligne (numéro et nom, lien vers le grand livre du
compte sur les bornes **calendaires** de la période, `period.calendarFrom`–`period.calendarTill` — celles que lit la
concordance, 83-3a AC-10 —, composant existant `AccountLink` (`from`, `to`) / `LedgerIconLink`,
`frontend/src/lib/features/reports/`).

**AC-4 (83-3b AC-4) — La liste des écarts.** Une table : date, numéro d'écriture (lien vers l'écriture,
`EntryLink.svelte`, `lib/shared/navigation/`, patron des liens d'écriture des rapports), journal, libellé, compte,
code (vide si sans code), débit, crédit, **effet sur la TVA due**, **effet sur l'impôt préalable**, et le **genre** en
clair. Un libellé par genre (`UNCODED_LINE_ON_VAT_ACCOUNT`, `CODED_LINE_NOT_COUNTED`, `TAX_LINE_OFF_VAT_ACCOUNT`,
`TAX_LINE_ON_OTHER_SIDE`, `TAX_AMOUNT_DEVIATION`) et par motif (`foreign_code`, `deferred_role`, `base_role`,
`form_warning` — ce dernier affiche, depuis le champ `formWarning` de l'écart, le titre de l'avertissement du
formulaire par `vatFormWarningTitle(code)`, fonction exportée par 83-2b pour cette story (83-2b AC-1, « Surface
exportée pour 83-3b »), sans doublon de clé) ; un écart base ×
taux affiche « attendu X, trouvé Y » (`expected`, `found`). Pied de table : la somme des effets, égale à la
différence du résumé (le test Vitest le vérifie sur une réponse simulée) ; la somme est une addition **décimale** des
chaînes de l'API (`sumAmounts` de `vat-form-sum.ts`, l'aide du pied du détail de 83-2b, réemployée ; jamais de
flottant). Un genre ou un motif inconnu
(réponse d'un serveur plus récent) s'affiche par son code brut, sans planter (test). **Colonnes** : celles de 83-2b
par leurs clés (`vat-form-column-date`, `-entry`, `-journal`, `-description`, `-account`, `-code`, `-debit`,
`-credit`), réemployées ; seules les colonnes *effet sur la TVA due*, *effet sur l'impôt préalable* et *genre* ont des
clés `vat-form-concordance-*` ; la table est un composant de cette section (la forme des lignes diffère de celle de
`VatFormLinesTable` : écarts, effets, genre), qui réemploie `EntryLink` et la mise en forme des montants sans
redéfinir un lien (C-3b-8). **Aucune pagination** : toutes les entrées s'affichent, le pied étant la somme de toutes
(C-3b-7) ; test de 1 500 entrées simulées (pied exact, rendu sans erreur). Le libellé de l'écriture et le nom de
compte s'affichent comme **texte** (jamais en HTML) : test avec un libellé `<b>x</b>` rendu littéralement.

**AC-5 (83-3b AC-5) — Les comptes désignés.** Si `designatedAccountMismatches` n'est pas vide, un avis, **une
phrase par entrée**, selon son `side` (`taxDue` ou `inputTax`) : « Le compte désigné pour la TVA due (n° X) n'est
pas le compte qui porte le rôle TVA due (n° Y) : la TVA des factures y est passée hors de la concordance. », et sa
sœur pour l'impôt préalable (« … pour l'impôt préalable … factures fournisseur … ») ; si `roleAccountId` est `null`,
la variante « … aucun compte ne porte le rôle TVA due ». La réponse ne porte que des identifiants
(`{ side, designatedAccountId, roleAccountId }`, 83-3a AC-7) : les numéros se résolvent par la liste des comptes
existante (`fetchAccounts(true)`, `lib/features/accounts/accounts.api.ts:11`, archivés compris), lue **seulement** si
la liste n'est pas vide ; un identifiant introuvable ou une lecture en échec → la phrase sans numéro (C-3b-5). Lien
vers *Paramètres → Facturation* (`/settings/invoicing`, où se règlent `defaultVatPayableAccountId` et son pendant ;
la page s'ouvre en lecture seule pour un non-Administrateur, `settings/invoicing/+page.svelte:249`). Tests : une
entrée de chaque côté ; `roleAccountId` `null` ; comptes non résolus.

**AC-6 (83-3b AC-6) — La phrase sur les documents non codés (Q-3-4, Q-3-3).** Si au moins un écart
`UNCODED_LINE_ON_VAT_ACCOUNT` existe, une phrase d'aide sous la liste : « Une ligne sans code sur un compte de TVA
vient le plus souvent d'une facture ou d'un avoir, dont la TVA n'est pas encore codée : recodez ces écritures pour
qu'elles entrent au formulaire. Ne recodez pas la TVA reportée par l'écriture d'ouverture : elle n'appartient pas à
la période. » — la phrase ne dit **pas** de recoder toute ligne listée : la TVA reportée au bilan d'ouverture
(Q-3-3) recodée entrerait au formulaire et le fausserait. Lien vers l'écran de recodage de l'Epic 82 **s'il existe
dans la branche** à l'intégration (sinon, sans lien ; à relire à l'intégration des Epics 81 à 83 ; le test Vitest
couvre la variante présente dans la branche).

### Les corrections de l'impôt préalable et la part déductible (écran du formulaire)

**AC-7 (83-4b AC-1) — Le motif au détail des chiffres 410, 415, 420.** Au détail d'un chiffre (le détail par
chiffre de 83-2b : `VatFormBoxDetail.svelte`, qui y monte, par **un import et une balise**, un composant neuf
`VatFormCorrections.svelte` ; si les propriétés réelles de `VatFormBoxDetail` (relues à l'étape 0) ne lui donnent
pas déjà le formulaire entier, `VatFormScreen` lui passe `corrections` par **un attribut de plus** sur la balise
existante, cité au Dev Agent Record), quand `corrections` porte au moins une
entrée de ce `box`, un tableau « Corrections » s'affiche **au-dessus** du tableau des lignes de 83-2b
(`VatFormLinesTable.svelte`, inchangé) : une ligne par entrée de `corrections` de ce chiffre (une
entrée par écriture, chiffre et code, C-4-7), dans l'ordre de la réponse, avec sa date, son numéro d'écriture lié
(`EntryLink`, `entryId`), son code, son **motif** (`reason`, 83-4a AC-1) et son montant ; pied « Total » égal au
chiffre (addition décimale, comme l'AC-4). Le chiffre « de correction » se reconnaît **à la réponse** (un `box`
présent dans `corrections`), **jamais** par un numéro écrit dans le code (aucun littéral 410, 415 ou 420 dans
l'écran : règle de 83-2b AC-4 ; `grep -nE "\b4(10|15|20)\b"` des fichiers ajoutés ou modifiés **hors tests**
(`*.test.ts` exclus : les fixtures portent ces chiffres) au Dev Agent Record, vide). Le motif s'affiche en
entier (retour à la ligne, pas de troncature silencieuse, C-4-12). Colonnes par les clés de 83-2b
(`vat-form-column-date`, `-entry`, `-code`, `-contribution`), réemployées ; seule la colonne du motif a sa clé
(`vat-form-corrections-column-reason`, « Motif »). Test Vitest : un
formulaire de fixture à deux entrées 415 et une 410 → le détail du 415 rend deux lignes et celui du 410 une, avec
leurs motifs, total = chiffre ; un motif de 500 caractères rendu entier ; le détail d'un chiffre sans entrée (ou une
période sans correction) n'affiche pas de tableau « Corrections » vide ; un motif `<b>x</b>` (texte libre saisi par
l'utilisateur) rendu littéralement, jamais en HTML.

**AC-8 (83-4b AC-2) — La section « Part non déductible (information) ».** Sous les chiffres de l'impôt préalable,
une section — composant neuf `VatFormNonDeductible.svelte`, monté dans `VatFormScreen.svelte` par un import et une
balise, **à la suite de la section « Calcul de l'impôt »** (après sa dernière ligne — 500 ou 510, puis l'arrondi
s'il existe — et avant la section « Autres flux de fonds », 83-2b AC-4 ; **jamais** entre 479 et 500/510, qui
couperait le calcul du solde ; l'emplacement exact suit la structure de la vue, nommé au Change Log à l'étape 0) —, présente
**seulement** si `nonDeductible` n'est pas vide (C-4-11), en tableau : code, taux, part
déductible (%), base, TVA attendue, part déductible attendue, part non déductible attendue, impôt préalable déduit.
Une phrase dit qu'il s'agit d'une information **sans effet sur les chiffres du décompte**, et que la part déductible
est **celle du code aujourd'hui** : la changer modifie cette information pour les périodes passées, jamais leurs
chiffres (C-4-13 de 83-4a). Une ligne par entrée (code et taux : un code peut porter deux lignes, deux taux dans la
période), dans l'ordre de la réponse. Un taux inconnu (`rate: null`) s'affiche « taux inconnu à la date », sans
montants attendus (C-4-9) ; base et impôt préalable déduit s'affichent. Montants au format suisse
(`formatReportAmount`, aucun nouveau helper). Un total d'affichage de la section est permis (Q-4-5 : le serveur n'en
rend pas), par addition décimale ; si une entrée porte des attendus `null`, les totaux des trois colonnes d'attendus
ne s'affichent pas (un tiret), ceux de la base et du déduit oui. Test Vitest : section absente quand la liste est
vide ; présente avec deux codes, dont un à deux taux ; taux inconnu (et total des attendus masqué) ; phrase de la
part d'aujourd'hui présente.

**AC-9 (83-4b AC-3, affichage) — Les deux avertissements.** `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` et
`VAT_FORM_CORRECTION_NEGATIVE` (83-4a AC-4, AC-5) s'affichent dans le bloc des avertissements de 83-2b (AC-6), comme
**non bloquants** (C-4-10) : leur ligne de **code** porte le **titre sans variable** posé au catalogue par 83-4a
(AC-10 de 83-4a ; `vat-form-warning-non-deductible-not-split`, `vat-form-warning-correction-negative`, forme de
C-2-21, titre obtenu par `vatFormWarningTitle(code)` de 83-2b ; C-4-16 : cette story **ne les pose pas**) et le
nombre d'avertissements. Les lignes que nomment ces deux codes sont **comptées** (elles contribuent au 400/405 ou au
410/415/420) : ouvrir la section des lignes non comptées de 83-2b n'y mènerait à rien. Le composant
`VatFormWarnings.svelte` de 83-2b déplie déjà chaque code en **une entrée par avertissement** (date, catégorie, lien
vers l'écriture par `EntryLink` quand `lineId` désigne une ligne de `lines`, sinon `vat-form-warning-no-line`, 83-2b
AC-6) : cette story **n'ajoute ni seconde liste ni second lien**, elle ajoute à l'entrée de ces deux codes (et d'eux
seuls) le **message détaillé** (clés neuves à variables, AC-12, C-3b-4), par un composant neuf
`VatFormWarningDetail.svelte` appelé depuis l'entrée (une balise, sans réécrire le composant) — « L'impôt préalable déduit ({ $found }) dépasse la part déductible attendue ({ $expected }) : la
part non déductible n'a peut-être pas été portée à la charge. » ; « Le chiffre { $box } ({ $label }) est négatif pour
la période. » (libellé du chiffre par `formBoxLabel`) — montants par `formatReportAmount` ; le lien vers l'écriture
est celui de l'entrée de 83-2b (`lineId` surligné), non redéfini. Les entrées des **autres** codes restent telles que
83-2b les rend. Les entrées de la table `VAT_FORM_WARNING_LABELS` (`vat-form-labels.ts`, 83-2b AC-12 (f)) de ces deux
codes **reviennent à 83-4a** (83-2b AC-12 (f) ; G33 (f) rougit sinon) — mais sa fiche, `ready-for-dev`, ne le dit
pas encore (reprise croisée en attente) : l'étape 0 le vérifie et, si elles manquent, les ajoute avec leur sonde au
Change Log. Test Vitest : un avertissement de chaque code → titre, message détaillé à valeurs, lien vers
la bonne écriture ; deux avertissements du même code → deux entrées, chacune son message ; `role="status"` du bloc
quand ce sont les seuls avertissements ; `lineId` absent → message détaillé et `vat-form-warning-no-line`, sans lien ;
un avertissement d'un autre code → aucun message détaillé ajouté.

### Le PDF et le CSV du formulaire

**AC-10 (83-4b AC-4) — Le PDF.** Le PDF du formulaire de 83-2a (`render_vat_form_pdf`, `kesh-report`) porte, après
les chiffres : (a) une section « Corrections de l'impôt préalable » (par chiffre : date, numéro, code, motif, montant)
quand `corrections` n'est pas vide ; (b) la section « Part non déductible (information) » de l'AC-8 quand
`nonDeductible` n'est pas vide (C-4-11), avec la phrase « information, part déductible du code aujourd'hui » et, pour
une entrée à `rate` `null`, la mention « taux inconnu à la date » sans attendus ; (c) les deux avertissements dans le
bloc des avertissements du PDF de 83-2a — **rien à écrire** : le bloc de 83-2a imprime tout code de
`CodeAvertissementFormulaire::ALL` par son titre et son nombre ; un test le vérifie seulement. Les chiffres des
corrections se regroupent **par `box` des entrées de `corrections`**, libellé du chiffre par la clé
`vat-codes-box-<n>` (aucun littéral 410, 415, 420 ; sections en fonctions séparées, appelées après celles de 83-2a).
Libellés par le mécanisme de libellés du PDF de 83-2a (`VatFormPdfLabels`, rempli par `kesh-api` depuis
`kesh-i18n` dans la langue de la société ; aucune chaîne en dur hors de lui) ; **les libellés neufs tombent sous les
deux contraintes testées de 83-2a AC-5** : la fixture du test de `kesh-api` qui remplit les libellés dans les quatre
locales porte aussi des `corrections` et un `nonDeductible` (dont une entrée à taux `null`), si bien que les libellés
neufs sont refusés hors cp1252 ou avec une marque d'isolation Fluent (U+2068, U+2069). Un motif long passe à la ligne
sans déborder de la colonne (l'aide de retour à la ligne de 83-2a, la seule, C-4-12). **Mise en page (C-3b-6)** : ni
tableau à colonnes, ni texte plus large que sa place dans l'une des quatre langues — chaque élément s'imprime comme une
ligne du formulaire de 83-2a, un **libellé qui passe à la ligne** et son **montant à droite**, par l'aide de 83-2a :
une correction = le libellé « date, n° d'écriture, code — motif » (date par `format_swiss_date`) et son montant ; une
entrée de part non déductible = une ligne d'en-tête « code, taux, part déductible du code (%) » puis cinq lignes
libellé-montant (base, TVA attendue, part déductible attendue, part non déductible attendue, impôt préalable
déduit), les **trois** montants attendus (TVA attendue, part déductible attendue, part non déductible attendue :
`expectedTax`, `expectedDeductible`, `expectedNonDeductible`, seuls `null` selon 83-4a AC-3 et C-4-9) remplacés par
la mention « taux inconnu à la date » quand `rate` est `null`, la base et l'impôt préalable déduit restant imprimés
(comme à l'écran, AC-8).
Le **motif est un texte saisi par l'utilisateur** : un caractère hors cp1252, une tabulation ou un saut de ligne n'y
fait jamais échouer le rendu (les sauts de ligne et tabulations deviennent des espaces avant la mesure ; le reste est
rendu comme le font les autres PDF du dépôt pour un libellé libre — test : un motif à emoji et à saut de ligne rend un
PDF valide, sans erreur). Tests : rendu du PDF d'un
formulaire de fixture, texte relu par l'extracteur du dépôt (`crate::texte_pdf::poses`, `texte_pdf.rs:29`, ou l'aide
`pdf_text` des tests de `pdf.rs:3776` — aucune troisième aide, ni `lopdf::extract_text`, règle de 83-2a AC-4),
contenant les motifs et les montants ; un motif de 500 caractères **en mots séparés par des espaces** (l'aide de
83-2a coupe aux espaces ; un mot plus long que la colonne est une limite de cette aide, signalée à 83-2a, non
traitée ici) passe à la ligne sans que le montant ne quitte sa
colonne (abscisse relue par `poses`), dans `kesh-report` avec des libellés de test de 60 caractères ; et un test de `kesh-api`
qui remplit les **vrais** libellés des quatre locales, rend le PDF et vérifie que, par ligne, le texte du libellé finit
avant l'abscisse du montant (`poses` pour les abscisses, `kesh_qrbill::largeur_mm` pour la largeur) ; entrée à taux `null` ; formulaire sans correction ni part non déductible :
aucune des deux sections ; un formulaire qui porte les deux avertissements : leurs titres au bloc.

**AC-11 (83-4b AC-5) — Le CSV.** Rien à ajouter : le CSV des lignes comptées de 83-2a porte déjà le libellé de
l'écriture de chaque ligne contributive au 410, 415, 420. Un test le vérifie sur une ligne de correction (le motif
s'y lit).

### Libellés, tests, manuel, recette

**AC-12 (83-3b AC-7 ; 83-4b AC-3, catalogue) — Libellés, quatre locales.** Toutes les clés neuves dans **un bloc**
`# Story 83-3b` des quatre catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), préfixées
`vat-form-` (C-3b-3) : `vat-form-concordance-*` (section, genres, motifs, statuts, avis, phrase d'aide),
`vat-form-corrections-*`, `vat-form-non-deductible-*`, et les deux messages **détaillés** de l'AC-9,
`vat-form-non-deductible-not-split-detail` (variables `{ $found }`, `{ $expected }`) et
`vat-form-corrections-negative-detail` (variables `{ $box }`, `{ $label }`) — **hors** du préfixe
`vat-form-warning-`, que G33 (d) de 83-2a réserve aux titres sans variable et dont elle refuse toute clé orpheline
(C-3b-4). Les **titres** des deux avertissements (`vat-form-warning-non-deductible-not-split`,
`vat-form-warning-correction-negative`) ne sont **pas** posés ici : 83-4a les pose (83-4a AC-10, C-4-16) ;
l'étape 0 vérifie qu'ils sont au catalogue. Colonnes déjà posées par 83-2a et 83-2b (`vat-form-column-*`)
réemployées, non doublées. Repli français dans les composants
(`i18nMsg(clé, repli)`, `$lib/shared/utils/i18n.svelte`) ; les libellés du PDF lisent **les mêmes clés** (fiche
mère 83-2, C-2-13). **Les clés à variables** (nombre d'écarts, « attendu X, trouvé Y », numéros des comptes désignés,
les deux messages détaillés, les libellés du PDF) suivent la garde `lib/shared/i18n-entrees-a-variables.test.ts` (repli
et quatre locales aux mêmes variables, comme 83-2b AC-12). `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (4447 à la tête des fiches d'origine) **recompté depuis la source** après
fusion, et non additionné ; garde G33 de `textes_coherents.rs` verte, et **étendue** (g), **avec une règle de nommage
écrite une fois** : les clés se dérivent de la valeur serveur en minuscules, `_` → `-` —
`vat-form-concordance-kind-<valeur>` (genres de `GenreEcartConcordance::ALL`), `vat-form-concordance-reason-<valeur>`
(motifs de `MotifNonCompte::ALL`), `vat-form-concordance-status-<valeur>` (statuts de 83-3a AC-7 ; la garde lit la
liste fermée **Rust** des statuts comme elle lit les deux autres — 83-3a AC-7 la dit « liste fermée testée » sans la
nommer : reprise croisée **acquise** : 83-3a livre le type fermé des statuts et sa constante `ALL`, à côté de
`GenreEcartConcordance::ALL`, valeurs lues par leur forme JSON comme `as_str()` en G28 ; l'étape 0 relit le nom réel
au code de 83-3a et le cite ; si la constante manque, **c'est 83-3a qu'on rouvre** (signalé à l'orchestrateur), cette
story n'ajoute rien à `kesh-core`, qui n'est pas un de ses modules) — et les tables
`CONCORDANCE_KIND_LABELS`, `CONCORDANCE_REASON_LABELS`, `CONCORDANCE_STATUS_LABELS` de
`vat-concordance-labels.ts` (C-3b-8) ont, par l'extracteur commun des tables TypeScript de la garde (patron G28 et
G33 (e), (f)), exactement les valeurs des trois listes fermées de 83-3a (lues de `kesh-core`, non recopiées), dans les
deux sens, chacune avec sa clé dérivée dans les quatre catalogues, et aucune clé `vat-form-concordance-(kind|reason|
status)-*` orpheline ; assertion positive adossée (tables non vides) ; sonde négative au Dev Agent Record.

**AC-13 (83-3b AC-8 ; 83-4b AC-7, E2E) — Tests.**
- Vitest de la section de concordance : les trois statuts ; liste vide ; chaque genre et chaque motif (libellé) ;
  genre inconnu ; pied = différence ; avis des comptes désignés ; phrase des documents non codés ; erreur de
  chargement ; pas de requête quand le formulaire est refusé ; liens d'écriture et de compte.
- Vitest du client d'API de la concordance (URL, `year`, `period`).
- Vitest des AC-7 à AC-9 (listés à chaque AC).
- Tests `kesh-report` du PDF (AC-10) et test du CSV (AC-11).
- **E2E Playwright**, données créées par l'API dans la spec (aucun seed nouveau ; mise en place au patron de
  83-2b AC-14 : `seedTestState('with-company')`, jeu suisse `POST /vat-codes/swiss-set`, inscription et année
  `effective`, `quarterly`, `agreed`, **période close de l'année précédente**, dates calculées depuis `todayInZurich`,
  nettoyage par `retirerInscriptions`) :
  - spec neuve `frontend/tests/e2e/vat-concordance.spec.ts` : une année réglée, une facture validée (TVA sans code)
    et une écriture codée dans la période → la section montre un écart « TVA sans code » sur la ligne de la facture,
    le pied égale la différence, le lien ouvre l'écriture ; une période sans écart → « concordent » ;
  - spec neuve, ou cas ajouté à celle de l'écran de 83-2b : une écriture de correction 415 et un achat à 50 % non
    scindé passés par l'API → l'écran du formulaire montre le motif au détail du 415, la section part non
    déductible et l'avertissement `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` avec son message détaillé et son lien ;
  - codes retrouvés **par genre, chiffre, catégorie et juridiction**, ou créés par `POST /vat-codes` (le code à 50 %)
    — jamais par nom (règle de l'epic) ; un compte désigné rendu différent du compte de rôle par
    `PUT /company/invoice-settings` pour l'avis de l'AC-5 ;
  - rôle Consultation : la section de concordance et la section part non déductible s'affichent (routes ouvertes à
    tous les rôles, 83-3a AC-10) ;
  - les captures de l'AC-15 sont prises par ces specs (`capturePath`, patron de 83-2b AC-15).

**AC-14 (83-3b AC-9 ; 83-4b AC-6) — Manuel utilisateur.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
section `\label{sec:decompte-tva}` (`:521` à la tête des fiches d'origine, réécrite par 83-2b) :
- une sous-section « Concordance » — ce que l'on compare, les cinq genres d'écart en une phrase chacun, l'invariant
  (la différence est la somme des écarts), la phrase sur les documents non codés **et l'écriture d'ouverture, qu'on ne
  recode pas** (Q-3-3), les comptes désignés, ce que la concordance ne lit pas (comptes différés, TVA étrangère), et
  qu'elle n'existe que là où le formulaire est servi (méthode effective, contre-prestations convenues, période
  assujettie : ni TDFN, ni taux forfaitaire, ni contre-prestations reçues) ;
- un paragraphe « Corrections de l'impôt préalable » (codes de correction 410, 415, 420 ; le motif est le libellé de
  l'écriture ; un exemple de part privée) et un paragraphe « Part non déductible » (information, renvoi à la saisie
  scindée, `ecritures-comptables.tex:121-127`, et aux deux avertissements) ; limites écrites : factures fournisseur
  (documents codés), corrections non calculées par Kesh, **part déductible lue sur le code aujourd'hui** (C-4-13) ;
- une capture de la section part non déductible (thème clair, `docs/manual/fr/screenshots/`).
**Seul le `.tex` change** (aucun PDF de manuel commité ; PDF à la release). Gardes de textes vertes
(`textes_coherents.rs` : aucun nom de tiers, aucune règle propre à un utilisateur). Le prompt de revue nomme le
manuel et exige le contrôle du `.tex` contre le code (règle de `CLAUDE.md`).

**AC-15 (83-3b AC-9 ; 83-4b AC-7, recette) — Recette visuelle.** Captures d'écran (thème clair, base de
démonstration) de chaque état touché : les trois statuts de la concordance, l'avis des comptes désignés, la phrase
des documents non codés ; le détail d'un chiffre de correction ; la section part non déductible (dont une entrée à
taux inconnu) ; les deux avertissements avec leurs messages détaillés ; le PDF (sections corrections et part non
déductible). Prises par les specs de l'AC-13 (`capturePath`), rangées sous
`kesh-gate-logs/epic-tva/epic-83/e833b/captures/`, jointes au Dev Agent Record et au prompt de revue.

## Tâches

- [x] T0 — Étape 0 : relire au code l'écran de 83-2b (dossier, vue, commentaire repère, détail par chiffre, liste
  des avertissements, format des montants, liens d'écriture), le PDF et le CSV de 83-2a (`render_vat_form_pdf`,
  `VatFormPdfLabels`, retour à la ligne, forme des clés d'avertissement), la réponse réelle de 83-3a (un appel e2e)
  et les champs de 83-4a (`corrections`, `nonDeductible`, avertissements) ; vérifier que les titres
  `vat-form-warning-non-deductible-not-split` et `vat-form-warning-correction-negative` sont aux quatre catalogues
  (C-4-16), et que leurs entrées sont à la table `VAT_FORM_WARNING_LABELS` de `vat-form-labels.ts` (83-4a, G33 (f) ;
  sinon les ajouter) ; relire les noms **réels** des composants de 83-2b (`VatFormScreen`, `VatFormWarnings`,
  `VatFormBoxDetail`, `VatFormLinesTable`, `VatFormUncounted`) et de leurs propriétés ; écrire au Change Log les noms
  retenus et tout écart, ligne lue citée.
- [x] T1 — Types et clients d'API : `ConcordanceTva` et son client (AC-1) ; types du formulaire de 83-2b complétés
  de `corrections`, `nonDeductible` et des champs optionnels des avertissements (`expected`, `found`, `box`).
- [x] T2 — Section de concordance (AC-2 à AC-6), montage dans la vue de 83-2b (deux lignes).
- [x] T3 — Écran du formulaire : `VatFormCorrections` au détail des chiffres (AC-7, dans `VatFormBoxDetail`),
  `VatFormNonDeductible` (AC-8, dans `VatFormScreen`), `VatFormWarningDetail` (AC-9, appelé depuis `VatFormWarnings`).
- [x] T4 — Catalogues i18n ×4, un bloc, `sitesTotal` recompté ; G33 (g) et sa sonde négative (AC-12).
- [x] T5 — PDF (AC-10, `kesh-report` et libellés dans `kesh-api`, fixture du test cp1252 de 83-2a AC-5 étendue) et
  test du CSV (AC-11).
- [x] T6 — Vitest et E2E (AC-13).
- [x] T7 — Manuel et captures (AC-14, AC-15).
- [x] T8 — Gates : `cargo fmt --all -- --check` et clippy du workspace (`lourd.sh`), nextest complète (le PDF touche
  `kesh-report` et `kesh-api`), `front.sh` (check,
  lint-i18n-ownership, test:unit, build), E2E partiel (specs neuves et specs de l'écran du décompte de 83-2b).

## Dev Notes

- **Contrats** : `ConcordanceTva` de 83-3a (AC-9) ; les listes fermées (genres, motifs, statuts) sont recopiées en
  types TypeScript **avec** un repli pour une valeur inconnue (AC-4). `FormulaireTva.corrections`, `nonDeductible` et
  les deux avertissements de 83-4a.
- **Ce que l'écran ne fait pas** : il ne recalcule rien ; il affiche `corrections` et `nonDeductible` tels que le
  serveur les rend (aucune somme de contrôle recalculée côté client, hors total d'affichage de la section part non
  déductible si le développement en met un — Q-4-5).
- **Saisie** : inchangée ; la scission existe depuis 81-5a (`taxLineOffer`, `vat-lines.ts:435`) et le manuel la
  décrit (`ecritures-comptables.tex:121-127`). Les acquisitions partiellement déductibles ne sont pas scindées à la
  saisie (limite de la mère 83-4, Q-4-4).
- **Écran existant** : `frontend/src/lib/features/reports/VatReportView.svelte` (l'ancien rapport, avec son bloc
  « Écart de réconciliation », `:52-55`) est retiré par 83-6 (partie A — ex-83-2c) ; ne rien y ajouter.
- **Composants réemployables** : `AccountLink.svelte`, `LedgerIconLink.svelte`, `ReportPeriodHeading.svelte`
  (`frontend/src/lib/features/reports/`) ; `EntryLink.svelte` (`lib/shared/navigation/`) ; `i18nMsg`
  (`$lib/shared/utils/i18n.svelte`). Un composant d'un autre dossier n'emporte pas ses clés : la section n'utilise que
  des clés `vat-form-*` ou globales (lint de propriété).
- **Fichiers de 83-2 touchés** (83-2b AC-1 : cinq composants, pas une vue) : pour la concordance, la seule vue du
  décompte `VatFormScreen.svelte` (deux lignes, C-3-1) ; pour les corrections et la part déductible, **trois**
  composants de 83-2b, chacun par un import et une balise, et des composants neufs à nous — `VatFormBoxDetail.svelte`
  (monte `VatFormCorrections`, AC-7), `VatFormWarnings.svelte` (appelle `VatFormWarningDetail` depuis l'entrée des deux
  codes, AC-9), `VatFormScreen.svelte` (monte `VatFormNonDeductible`, AC-8) ; `VatFormLinesTable.svelte` et
  `VatFormUncounted.svelte` ne changent pas ; les types du formulaire (`vat-form.types.ts`) ; **pas** `vat-form-labels.ts`
  (les tables de la concordance vivent dans `vat-concordance-labels.ts`, C-3b-8, sauf l'ajout éventuel des deux codes à
  `VAT_FORM_WARNING_LABELS` de l'AC-9) ; les tests de `VatFormScreen` (cas de l'AC-2) et de `VatFormWarnings`/
  `VatFormBoxDetail` (un cas chacun) ; le rendu PDF de 83-2a (`kesh-report`) avec le remplissage de
  `VatFormPdfLabels` (`kesh-api`) et son test cp1252. Chaque fichier de 83-2 modifié est cité au Dev Agent Record avec
  son diff.
- **Recouvrement** : catalogues i18n et manuel partagés par blocs (règle des fichiers communs de `CLAUDE.md`) ; la
  section du manuel est relue à l'intégration avec l'Epic 82.
- **Recette visuelle** obligatoire (contrôles visibles neufs) : AC-15.

### Splitting préventif

Modules : paquet npm `frontend`, `kesh-i18n` (catalogues), `docs/manual/fr`, `kesh-report` (rendu du PDF) et
`kesh-api` (remplissage des libellés du PDF, au plus quelques lignes ; tests : fixture cp1252, G33 (g)) — **cinq**,
au seuil de la règle, non au-delà (recompté en validation P1 puis P2 : les ajouts des deux passes restent dans ces cinq ; la story est large — quinze AC, deux filles regroupées — mais chaque AC reste dans ces modules : signal de découpage non levé, la P2 n'a trouvé que des raccords aux composants de 83-2b et des précisions).
Pas de découpage (le regroupement est la décision C-0-7). Si l'étape 0 montre que les libellés du PDF se remplissent
sans toucher `kesh-api` (liste de clés lue par `kesh-report`), le compte tombe à quatre . La constante `ALL`
des statuts que lit G33 (g) est livrée par 83-3a (AC-12, reprise croisée acquise) : cette story ne touche pas
`kesh-core`, elle reste à cinq modules (validation P4).

### Choix propres à la story (à reporter au registre par union ; numéros d'origine gardés)

- **C-3b-1** (83-3b d'origine) — La section se charge après le formulaire, par sa propre requête (la concordance est
  un second rapport tracé) ; alternative : un seul appel qui rend les deux (contrat plus lourd, trace confondue).
  Réversible.
- **C-3b-2** (83-3b d'origine) — Les écarts ne se regroupent pas par document à l'écran (Q-3-4) : une ligne par ligne
  d'écriture, comme la route. Réversible : un regroupement d'affichage.
- **C-3b-3** (regroupement) — Les clés neuves sont préfixées `vat-form-` (`vat-form-concordance-*`, et non
  `vat-concordance-*` comme l'écrivait 83-3b d'origine) : le composant vit dans `lib/features/vat-form/`, dont la
  règle de `frontend/scripts/lint-i18n-ownership.js` (`keyBelongsToFeature`, dossier à tiret) n'admet que les clés
  `vat-form-*`. Alternative : un dossier `vat-concordance/` à part (deux dossiers pour un écran). Réversible.
- **C-3b-4** *(validation P1)* — Les deux avertissements de 83-4a gardent leur **titre sans variable**
  (`vat-form-warning-<suffixe>`, C-2-21, posé par 83-4a, AC-10 de 83-4a, C-4-16) ; leur message **détaillé** à variables
  (`found`, `expected`, `box`), affiché à l'écran sous la ligne du code avec un lien vers l'écriture, prend une clé
  neuve hors du préfixe `vat-form-warning-` (`vat-form-non-deductible-not-split-detail`,
  `vat-form-corrections-negative-detail`), pour que G33 (d) ne la tienne pas pour orpheline. Le PDF n'imprime que
  les titres (bloc de 83-2a). Alternative : message à variables sous la clé du titre (contraire à C-2-21 et à G33
  (c)). Réversible.
- **C-3b-5** *(validation P1)* — Les numéros des comptes désignés de l'avis (AC-5) se résolvent à l'écran par la
  liste des comptes existante, lue seulement si l'avis s'affiche ; à défaut, la phrase sans numéro. Alternative :
  demander à 83-3a d'ajouter les numéros à `designatedAccountMismatches` (contrat plus riche, fiche serveur à
  rouvrir). Réversible.
- **C-3b-6** *(validation P2)* — Le PDF n'a pas de tableau à colonnes pour les corrections ni pour la part non
  déductible : chaque élément est un libellé qui passe à la ligne et son montant à droite (l'aide de 83-2a, la seule).
  Motif : huit colonnes (part non déductible) ne tiennent pas en A4 portrait avec des en-têtes allemands ou italiens,
  et l'aide de 83-2a ne sait pas renvoyer à la ligne dans une colonne de tableau. Alternative : paysage ou colonnes
  abrégées (une seconde mise en page). Réversible.
- **C-3b-7** *(validation P2)* — La liste des écarts n'est ni paginée ni plafonnée à l'écran : le serveur rend tous les
  écarts (83-3a, aucun plafond) et le pied est leur somme. Avant l'Epic 85, la TVA de chaque facture non codée est un
  écart : un trimestre chargé en compte beaucoup. Alternative : pagination d'affichage (le pied resterait la somme de
  tout, à dire). Réversible ; une lenteur constatée à l'usage s'ouvre en issue.
- **C-3b-8** *(validation P2)* — La table de la liste des écarts est un composant de la section, qui réemploie les
  clés de colonnes de 83-2b et `EntryLink` sans réemployer `VatFormLinesTable` (la forme des lignes diffère) ; les
  tables de libellés de la concordance et ses types vivent dans des fichiers à elle (`vat-concordance-labels.ts`,
  `vat-concordance.types.ts`, `vat-concordance.api.ts`), non dans ceux de 83-2b, pour que la section ne modifie que
  la balise de la vue. Alternative : étendre `vat-form-labels.ts` (un fichier de 83-2b de plus à modifier). Réversible.
- **C-4-11** (83-4b d'origine) — La section part non déductible ne s'affiche que si elle a du contenu, au PDF comme à
  l'écran : un formulaire sans code partiellement déductible ne change pas d'aspect.
- **C-4-12** (83-4b d'origine) — Le motif s'affiche en entier, à la ligne, jamais tronqué (une correction se justifie
  par son texte).

S'appliquent aussi : C-3-1 à C-3-11 et Q-3-1 à Q-3-4 (mère 83-3), C-4-1 à C-4-6 et Q-4-1 à Q-4-4 (mère 83-4), C-4-7
à C-4-16 et Q-4-5, Q-4-6 (83-4a ; C-4-13 : part déductible du code aujourd'hui ; C-4-16 : titres des deux
avertissements posés par 83-4a), C-2-13 et C-2-21 (83-2a, 83-2b), C-0-7 (regroupement).

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| **83-2** (83-2a, 83-2b) | 83-2b : l'écran du décompte dans `lib/features/vat-form/` (vue d'une période, `year` et `period` connus, commentaire repère pour la section), la mention « provisoire », la liste des avertissements traduits avec lien vers l'écriture, le détail par chiffre ; **aucune** section de concordance (C-3-1). 83-2a : `render_vat_form_pdf` et `VatFormPdfLabels` (mécanisme de libellés, bloc des avertissements, retour à la ligne des textes longs), le CSV des lignes comptées avec le libellé de l'écriture. 83-6 (partie A, ex-83-2c) : le retrait de `VatReportView.svelte` et de son bloc de réconciliation ; la section du manuel réécrite (83-2b). | 83-2a `ready-for-dev` ; 83-2b et 83-6 (ex-83-2c) `drafted` |
| **83-3a** | la route `…/concordance` et `ConcordanceTva` (AC-9 de 83-3a), listes fermées de genres, motifs et statuts (`GenreEcartConcordance::ALL`, `MotifNonCompte::ALL`, et une type fermé des statuts et sa constante `ALL`, que 83-3a AC-7 ne nomme pas encore : reprise croisée acquise, AC-12), `designatedAccountMismatches` | `drafted` |
| **83-4a** | `FormulaireTva.corrections` (`box`, `entryId`, `entryNumber`, `entryDate`, `vatCodeId`, `vatCode`, `reason`, `amount`), `nonDeductible` (champs de son AC-3, attendus `null` si taux inconnu), avertissements `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (`lineId`, `expected`, `found`) et `VAT_FORM_CORRECTION_NEGATIVE` (`box`, `lineId`), `blocking: false` ; les **titres** des deux avertissements au catalogue, sans variable (83-4a AC-10, C-4-16) et leurs entrées à `VAT_FORM_WARNING_LABELS` de 83-2b (G33 (f) ; absentes de la fiche 83-4a à ce jour, reprise croisée en attente, l'étape 0 les ajoute au besoin) — cette story n'y pose que les messages détaillés (C-3b-4) | `ready-for-dev` |
| 83-1a, 83-1b (83-1 `split`) | les refus `409 VAT_FORM_UNAVAILABLE` (83-1b, affichés par 83-2b) ; `FormulaireTva` et les listes fermées (83-1a) | `ready-for-dev` |
| 81-5a | scission à la saisie, paragraphe du manuel | done, fusionnée |
| Epic 82 | l'écran de recodage (lien facultatif de l'AC-6) | en développement, epic parallèle |

## Notes de version

- **Ajouté** — L'écran du décompte de TVA montre la **concordance** de la période : le formulaire en regard des comptes
  de TVA due et d'impôt préalable, et la liste des écritures qui expliquent la différence, avec un lien vers chacune
  (#392).
- **Ajouté** — L'écran et le PDF du décompte de TVA montrent le motif de chaque correction de l'impôt préalable
  (410, 415, 420) et, pour les codes d'achat partiellement déductibles, la part non déductible attendue et l'impôt
  préalable déduit, avec leurs avertissements (#393, en partie).

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, 2026-12-07.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-83/e833b/` (hors dépôt) : `vitest-*.log`, `check.log`, `clippy.log`,
`report-rouge.log` (rouge constaté), `report-vert.log`, `report-csv.log`, `api-cible*.log`, et ceux des gates finals
(cités sous « Gates réellement exécutés »).

### Completion Notes List

**Étape 0 (T0) — relu au code, noms retenus et écarts** :
- Écran de 83-2b : `VatFormScreen.svelte` (repère `<!-- 83-3b : section Concordance -->`, dans la branche
  `{:else if form && sections && payable}` du formulaire affiché, sous `VatFormUncounted`), `VatFormBoxDetail.svelte`
  (propriétés `form`, `box`, `rate`, `onClose` : le formulaire entier, donc `corrections` sans attribut de plus),
  `VatFormWarnings.svelte` (entrée unique `{#each g.liste as w, i (i)}`, `data-testid="vat-form-warning-entry"`),
  `VatFormLinesTable.svelte` et `VatFormUncounted.svelte` (inchangés). Surface exportée : `vatFormWarningTitle`
  (`vat-form-labels.ts`), `sumAmounts` (`vat-form-sum.ts`, quatre décimales), type `VatFormPeriod`
  (`vat-form.types.ts:49`) réemployé par `vat-concordance.types.ts`.
- **Écart de nom** : la clé « ne vise aucune ligne » est `vat-form-warnings-no-line` (catalogue `fr-CH`, bloc 83-2b),
  non `vat-form-warning-no-line` comme l'écrit l'AC-9 ; réemployée telle quelle.
- Titres des deux avertissements de 83-4a aux quatre catalogues (`vat-form-warning-non-deductible-not-split`,
  `vat-form-warning-correction-negative`, bloc « Story 83-4a ») et leurs entrées dans `VAT_FORM_WARNING_LABELS`
  (`vat-form-labels.ts`, neuf entrées, posées par 83-2b selon C-0-9) : présents, rien à ajouter.
- Liste fermée des statuts de 83-3a : `StatutConcordance::ALL` (`kesh-core/src/accounting/vat_concordance.rs:211`,
  macro `liste_fermee!`, `as_str` = forme JSON), à côté de `GenreEcartConcordance::ALL` et `MotifNonCompte::ALL` :
  G33 (g) les lit, `kesh-core` non touché.
- PDF de 83-2a : `render_vat_form_pdf`, `VatFormPdfLabels` (`kesh-report/src/pdf/vat_form.rs`), aide unique
  `couper_en_lignes` et `ligne` ; libellés remplis par `libelles_du_pdf` (`kesh-api/src/routes/vat_periods.rs`) :
  `kesh-api` reste un module touché (cinq modules, compte de la fiche).
- Emplacement de `VatFormNonDeductible` : après la `</section>` de « II. Calcul de l'impôt » (dont la dernière ligne
  est le solde 500/510 puis l'arrondi), avant « III. Autres flux de fonds ».
- Écran de recodage de l'Epic 82 : absent de la branche (`frontend/src/routes/(app)/` sans route de recodage) — AC-6
  sans lien (C-3b-13).
- Change Log de la fiche : aucun point renvoyé « à l'étape 0 » hors ceux de T0 ci-dessus (les entrées P3/P4 renvoient
  à l'étape 0 la constante `ALL` des statuts et les entrées de `VAT_FORM_WARNING_LABELS` : vérifiées ci-dessus).

**Reprises croisées (`reprises-croisees.md`) appliquées** :
- « titres d'avertissement toujours posés par 83-4a ; noms des composants de 83-2b » : vérifié (T0).
- « nommer `sumAmounts`, `vatFormWarningTitle`, une balise dans l'entrée de `VatFormWarnings`, type `VatFormPeriod` » :
  appliqué (pied de la concordance et des corrections par `sumAmounts` ; titre de l'avertissement du motif
  `form_warning` par `vatFormWarningTitle` ; `<VatFormWarningDetail warning={w} />` dans l'entrée).
- « garde de réponse tardive sans le piège de 83-2b P4 M1 » : le jeton de la section n'est remplacé que par sa propre
  lecture suivante (aucun autre geste ne l'invalide) ; test à deux requêtes en vol.
- « 83-3b : le message détaillé de `VAT_FORM_RATE_OF_OTHER_PERIOD` s'ajoute aux siens » : appliqué
  (`vat-form-rate-of-other-period-detail`, C-3b-10).
- « 83-3a : numéros des comptes désignés (option, C-3b-5) » : résolus à l'écran par `fetchAccounts(true)`.
- « 83-3a AC-7 : type fermé des statuts et constante `ALL` » : acquis, lu par G33 (g).
- Fin d'epic (`onRetryAccounts`) : sans objet (aucun `AccountAutocomplete` monté par cette story).

**Ce qui a été fait** :
- AC-1 à AC-6 : `VatConcordanceSection.svelte`, `vat-concordance.api.ts`, `vat-concordance.types.ts`,
  `vat-concordance-labels.ts` (trois tables, clés dérivées). Diff de `VatFormScreen.svelte` pour la concordance :
  `+ import VatConcordanceSection from './VatConcordanceSection.svelte';` et le repère remplacé par
  `<VatConcordanceSection year={form.period.year} period={form.period.number} />` (deux lignes).
- AC-7 : `VatFormCorrections.svelte`, monté dans `VatFormBoxDetail.svelte` par `import VatFormCorrections …` et
  `<VatFormCorrections corrections={form.corrections} {box} />` (au-dessus du tableau des lignes) ; commentaire
  d'en-tête de 83-2b reformulé (il citait « 410/415/420 », que le grep de l'AC-7 relève).
  `grep -nE "\b4(10|15|20)\b"` des fichiers ajoutés ou modifiés hors tests et fixtures : **vide**.
- AC-8 : `VatFormNonDeductible.svelte`, monté dans `VatFormScreen.svelte` (`import` + balise).
- AC-9 : `VatFormWarningDetail.svelte`, appelé dans l'entrée de `VatFormWarnings.svelte` (`import` + balise), pour
  les deux codes de 83-4a et `VAT_FORM_RATE_OF_OTHER_PERIOD`.
- AC-10 : `dessiner_corrections`, `dessiner_part_non_deductible` (`kesh-report`), appelées après les sections de
  83-2a ; onze libellés neufs dans `VatFormPdfLabels`, remplis par `libelles_du_pdf` depuis les clés de l'écran.
- AC-11 : test `le_motif_d_une_correction_se_lit_au_csv` (rien à ajouter au CSV).
- AC-12 : bloc `# Story 83-3b` aux quatre catalogues (48 clés chacun, recomptées par `awk` sur le bloc) ; G33 (g)
  (`g33_les_tables_de_la_concordance_egalent_les_listes_fermees_du_serveur`) et sa **sonde négative**
  (`g33_g_sonde_negative` : valeur retirée, valeur inventée, suffixe faux, clé absente, clé orpheline — chacun rouge) ;
  `sitesTotal` 4517 → **4574** relevé par la garde ; `sitesGabarit` 22 → 25 ; préfixes dynamiques 20 → 23 ;
  `i18n-libelle-en-dur` 209 → 212 candidates (`conforme` 190).
- AC-13 : Vitest (section, client, composants, hôtes), tests `kesh-report` et `kesh-api`, spec E2E
  `vat-concordance.spec.ts`.
- AC-14 : manuel `rapports-comptables.tex` (sous-section Concordance, paragraphes Corrections, Part non déductible,
  limites), `docs/api-external.md` (PDF du formulaire).

**Tests d'abord** : côté Rust, les tests du PDF ont été écrits avant le code et constatés **rouges**
(`report-rouge.log` : 13 erreurs de compilation, champs absents de `VatFormPdfLabels`), puis verts. Côté écran, les
tests Vitest ont été écrits avec les composants, avant leur premier lancement, et ont passé au premier run : le
rouge n'y a **pas** été constaté (écart à la consigne, déclaré). G33 (g) est verte dès son écriture (tables et clés
posées avant) : sa sonde négative atteste qu'elle sait rougir.

**Gates réellement exécutés** (journaux sous `kesh-gate-logs/epic-tva/epic-83/e833b/`) :
- en cours : `cargo fmt --all -- --check` vert à chaque commit Rust ; Vitest `src/lib/features/vat-form/` **13
  fichiers, 128 tests verts** (`vitest-ecran.log`) ; Vitest `src/lib/shared/` + `vat-form/` **59 fichiers, 718 tests
  verts** et `lint-i18n-ownership` vert (`vitest-i18n-2.log`, après recompte des gardes) ; `npm run check` **0 erreur**
  (31 avertissements, aucun dans les fichiers de la story, `check.log`) ; `kesh-report` : rouge constaté
  (`report-rouge.log`), puis **19/19** tests `vat_form` (`report-vert.log`) et **57/57** tests CSV
  (`report-csv.log`) ; nextest ciblée `kesh-api` (`textes_coherents` + `routes::vat_periods::tests`) : **58/59** au
  premier passage (`api-cible.log`, le test de largeur comparait des chaînes WinAnsi décodées en Latin-1 — corrigé),
  puis **59/59** (`api-cible-2.log`) ; E2E partiel `vat-concordance.spec.ts` + `vat-form.spec.ts` : **2 passés, 0
  échec** (`e2e-1/`, au commit `c6064fbb6`) ;
- nextest complète au commit `9fa23ec65` : **8002/8004, 2 échecs** (`final.log`) — la garde des chemins cités par les
  catalogues (lien « Paramètres → Facturation », lieu inexistant) et la garde cp1252 du code de production du PDF
  (échappements `\u{2014}`) : corrigés au commit `c490b744a`, puis `leger` : **21/21** (`fix-cp1252.log`) ;
- **au dernier commit de code `c490b744a`** : clippy du workspace **vert** (`clippy-final-2.log`) ; **nextest complète
  8004/8004 verts, 24 ignorés** (`final-2.log`, place 1) ; gate frontend : `check` **vert**, `lint-i18n-ownership`
  **vert**, `test:unit` et `build` **en échec d'infrastructure** (`final-2/front-test-unit.log` : « Failed to connect
  to user scope bus via local transport » — le gestionnaire systemd utilisateur de la station a redémarré à 00:47:49
  et `systemd-run --user` est refusé depuis ; `mem-guard.sh` ne peut plus poser son cgroup) ; **E2E final non
  rejoué** (`e2e-final/` : `cp` du frontend construit vers `/tmp` refusé, « Disk quota exceeded »). Ces deux gates
  (`front.sh 3b final`, `e2e.sh 3b e2e-final 3837 tests/e2e/vat-concordance.spec.ts tests/e2e/vat-form.spec.ts`)
  restent **à rejouer** quand la station le permettra : les commits `9fa23ec65` et `c490b744a` ne touchent, côté
  écran, que deux classes CSS (`whitespace-nowrap`), le repli d'un lien et les captures de la spec. Rien d'autre n'est
  déclaré vert.

**Captures (AC-15)** : prises par `vat-concordance.spec.ts` au passage `e2e-1` (au commit `c6064fbb6`), rangées sous
`kesh-gate-logs/epic-tva/epic-83/e833b/captures/` (hors dépôt) : `01-concordance-ecarts`, `02-concordance-equilibree`,
`03-concordance-ecarts-base-fois-taux`, `04-part-non-deductible-et-avertissement`, `05-detail-correction-415`,
`06-avis-comptes-designes` (et celles de 83-2b). Le passage final, qui les reprend en captures de section et y joint
le PDF (`07-pdf-corrections-part-non-deductible.pdf`), n'a pas tourné (ci-dessus) ; il a effacé les captures du
premier passage au démarrage (chaîne `chaine-finale-2.sh`) — **elles sont à reprendre** avec l'E2E final. Les deux
captures du manuel (`tva-decompte-concordance-ecarts.png`, `tva-decompte-part-non-deductible.png`) sont citées par le
`.tex` mais **pas encore versées** dans `docs/manual/fr/screenshots/` pour la même raison. L'état « taux inconnu » de la
part non déductible n'a pas de capture d'écran (non constructible par l'API sur une base de démonstration) : couvert par
Vitest et par le test du PDF.

### File List

Ajoutés :
- `frontend/src/lib/features/vat-form/VatConcordanceSection.svelte` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/VatFormCorrections.svelte` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/VatFormNonDeductible.svelte` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/VatFormWarningDetail.svelte` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/vat-concordance-labels.ts`
- `frontend/src/lib/features/vat-form/vat-concordance.api.ts` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/vat-concordance.types.ts`
- `frontend/src/lib/features/vat-form/vat-concordance.test-helper.ts`
- `frontend/tests/e2e/vat-concordance.spec.ts`
- *(à verser avec l'E2E final)* `docs/manual/fr/screenshots/tva-decompte-concordance-ecarts.png`,
  `tva-decompte-part-non-deductible.png`

Modifiés (fichiers de 83-2 : diffs cités sous « Ce qui a été fait ») :
- `frontend/src/lib/features/vat-form/VatFormScreen.svelte` (deux imports, deux balises), `VatFormBoxDetail.svelte`
  (un import, une balise, commentaire d'en-tête), `VatFormWarnings.svelte` (un import, une balise),
  `vat-form.types.ts` (type `VatFormNonDeductible`)
- `frontend/src/lib/features/vat-form/VatFormScreen.test.ts`, `VatFormBoxDetail.test.ts`, `VatFormWarnings.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `crates/kesh-report/src/pdf/vat_form.rs`, `crates/kesh-report/src/pdf/vat_form/tests.rs`, `crates/kesh-report/src/csv.rs`
- `crates/kesh-api/src/routes/vat_periods.rs`, `crates/kesh-api/tests/textes_coherents.rs`
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/api-external.md`
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-3b-9 à C-3b-13)
- `_bmad-output/implementation-artifacts/83-3b-concordance-corrections-ecran.md`

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) par regroupement de `83-3b-concordance-ecran.md` (9 AC, C-3b-1, C-3b-2) et
  `83-4b-corrections-impot-prealable-ecran-pdf.md` (7 AC, C-4-11, C-4-12), retirées du dépôt (C-0-7 : borne de dix
  stories, fichiers communs) : 15 AC (répartition au § « Ce qui a été fusionné »), choix neuf C-3b-3 (préfixe des
  clés) ; cinq modules, au seuil.
- 2026-12-06 — **Validation P1** (passe complète, modèle A ; première passe de la fiche regroupée) : **0 CRITICAL,
  0 HIGH, 8 MEDIUM, 10 LOW**, tous de la rédaction d'origine ou du regroupement (aucune remédiation antérieure, aucun
  recyclage). Remédié dans la fiche : avertissements de 83-4a — titres sans variable posés par 83-4a ou 83-2a
  (C-2-21, C-4-16), messages détaillés à variables sous des clés neuves hors du préfixe `vat-form-warning-`, C-3b-4
  (M1) ; ces avertissements nomment des lignes comptées : liste par avertissement avec message détaillé et lien
  d'écriture (`lineId` → `entryId` par `lines`) au lieu de la section des lignes non comptées (M2) ; détail des
  corrections : tableau au-dessus de celui de 83-2b, chiffre reconnu par `corrections[].box`, aucun littéral 410, 415,
  420, test reformulé par chiffre (M3) ; comptes désignés : la réponse ne porte que des identifiants, les deux côtés et
  `roleAccountId` `null`, numéros par `fetchAccounts(true)`, C-3b-5 (M4) ; phrase des documents non codés qui invitait
  à recoder aussi l'écriture d'ouverture (Q-3-3) (M5) ; part déductible du code aujourd'hui (C-4-13) dite à l'écran, au
  PDF et au manuel (M6) ; libellés neufs du PDF soumis au test cp1252 et marques d'isolation de 83-2a AC-5 (M7) ;
  « aucune requête pour une période refusée » rendu testable : balise dans la branche du formulaire affiché, test à
  l'hôte (M8). LOW remédiés : extracteur de texte du PDF du dépôt au lieu de `lopdf` ; bloc des avertissements du PDF
  déjà servi par 83-2a ; taux `null` et totaux d'attendus au PDF et à l'écran ; bornes calendaires du lien de compte,
  `formatReportAmount`, addition décimale ; `409`/`404` de la concordance ; G33 (g) sur les listes fermées de la
  concordance ; E2E (codes par genre et chiffre, Consultation, compte désigné, captures par la spec) ; manuel (méthodes
  non servies, écriture d'ouverture) ; clés de colonnes et type `period` réemployés ; fichiers de 83-2b touchés
  nommés (`VatFormScreen.svelte`, composants neufs). Choix neufs C-3b-4, C-3b-5 (à reporter au registre par
  l'orchestrateur). Incohérences relevées dans d'autres fiches (au rapport). Statut laissé `drafted` (passe suivante
  requise : MEDIUM rendus).
- 2026-12-06 — **Validation P2** (passe complète, modèle B ; deuxième passe de la fiche regroupée) : **0 CRITICAL,
  0 HIGH, 5 MEDIUM, 11 LOW** avant remédiation. Deux MEDIUM viennent de remédiations de la P1 (recyclage : M1, noms des
  composants de 83-2b écrits « une seule vue » à la remédiation d'un LOW de la P1 ; M2, la « liste par avertissement » de
  la remédiation M2 de la P1 redoublait celle de 83-2b AC-6), trois de la rédaction d'origine (M3 réponse tardive d'une
  période abandonnée ; M4 garde G33 (g) sans règle de nommage ni fichier ; M5 mise en page du PDF de la part non
  déductible, huit colonnes). Remédié dans la fiche : composants de 83-2b relus (`VatFormBoxDetail`, `VatFormWarnings`,
  `VatFormScreen` ; `VatFormLinesTable` et `VatFormUncounted` inchangés), composants neufs `VatFormCorrections`,
  `VatFormNonDeductible`, `VatFormWarningDetail`, chacun par un import et une balise (AC-7, AC-8, AC-9, T3, Dev
  Notes) ; message détaillé ajouté à l'entrée existante de 83-2b, sans seconde liste ni second lien (AC-9) ; réponse
  tardive ignorée, test à deux requêtes (AC-2) ; clés de la concordance dérivées de la valeur serveur, trois tables dans
  `vat-concordance-labels.ts`, garde (g) dans les deux sens et sans clé orpheline (AC-12, C-3b-8) ; PDF en libellés qui
  passent à la ligne et montants à droite, test de largeur dans les quatre locales (AC-10, C-3b-6). LOW remédiés :
  signe de la différence (AC-3) ; « N écarts » et non « N écritures » (AC-3) ; clés de colonnes de 83-2b réemployées
  (AC-4) ; motif et libellés rendus en texte, motif non cp1252 ou à saut de ligne au PDF (AC-4, AC-7, AC-10) ; absence de
  pagination dite et testée (AC-4, C-3b-7) ; emplacement de la section part non déductible (AC-8) ; garde des clés à
  variables (AC-12) ; mise en place des E2E au patron de 83-2b (AC-13) ; entrées de `VAT_FORM_WARNING_LABELS` des deux
  codes de 83-4a vérifiées à l'étape 0 (AC-9, T0) ; fmt et clippy au gate (T8) ; statuts de la table des dépendances
  (83-1a, 83-1b, 83-2a, 83-4a `ready-for-dev`). Choix neufs C-3b-6, C-3b-7, C-3b-8 (à reporter au registre par
  l'orchestrateur). Incohérences relevées dans d'autres fiches (au rapport). Statut laissé `drafted` (passe suivante
  requise : MEDIUM rendus).
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une lentille, la remédiation du commit
  de validation P2) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW**, tous nés de la remédiation P2 ou de reprises croisées
  non appliquées. MEDIUM : G33 (g) lisait « les statuts de 83-3a » comme une liste fermée Rust, que 83-3a AC-7 ne
  nomme pas (« liste fermée testée ») — garde non écrivable pour les statuts : constante `ALL` des statuts demandée à
  83-3a (reprise croisée), à défaut ajoutée à l'étape 0 (sixième module, `kesh-core`, déclaré) (AC-12, Dépendances,
  Splitting) *(le repli est retiré à la P4)* ; AC-10 « les quatre montants attendus » pour **trois** champs `null` (83-4a AC-3, C-4-9 ; l'AC-8 dit
  trois) : corrigé, base et impôt préalable déduit imprimés. LOW : « ou 83-2a » / « sinon 83-2a » retirés (reprise
  croisée ; titres posés par 83-4a, AC-10 de 83-4a) aux AC-9, AC-12, C-3b-4, « S'appliquent aussi », Dépendances ;
  entrées de `VAT_FORM_WARNING_LABELS` dites « ajoutées par 83-4a » alors que sa fiche ne le dit pas encore ;
  emplacement de `VatFormNonDeductible` (après 500/510 et l'arrondi, jamais entre 479 et 500) ; propriété
  `corrections` de `VatFormBoxDetail` non garantie par 83-2b (un attribut de plus si besoin) ; surface exportée de
  83-2b nommée (`vatFormWarningTitle`, `sumAmounts`) ; « deux tests de `kesh-api` » → trois ; garde de réponse
  tardive sans objet pour la liste des comptes (indépendante de la période) ; grep des 410/415/420 hors fichiers de
  test ; motif de 500 caractères en mots (l'aide de 83-2a coupe aux espaces, limite signalée). Remédiations P2 relues
  justes au code : `largeur_mm` (`kesh-qrbill/src/largeurs.rs:514`, dépendance de `kesh-api` et `kesh-report`),
  `format_swiss_date` (`kesh-report/src/pdf.rs:411`), `poses` (`texte_pdf.rs:29`), `pdf_text` (`pdf.rs:3776`),
  `vat-codes-box-410/415/420` (catalogue `fr-CH`, l. 5114-5116), `cles_d_une_table` et G28 (`textes_coherents.rs:2817`,
  `:4841`), clés de colonnes et cinq composants de 83-2b (AC-1, AC-6, AC-7, AC-12 de 83-2b), réponse tardive déjà
  reprise par 83-2b (son AC-2), sans pagination (C-3b-7), C-3b-6, C-3b-8. Valeurs grepées après patch : `ou 83-2a`,
  `sinon 83-2a`, `quatre montants`, `deux tests de`, `table des avertissements` (seule l'entrée P1 du Change Log,
  relevé daté, garde la première). Aucun choix neuf. Statut laissé `drafted` (MEDIUM rendus : passe suivante requise).
- 2026-12-06 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle A ; une lentille, la remédiation du commit
  de validation P3) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**. Les deux MEDIUM de la P3 sont remédiés juste : les
  trois montants à `null` (83-4a AC-3, l. 113 : `expectedTax`, `expectedDeductible`, `expectedNonDeductible`, `rate`
  étant l'en-tête) sont ceux de l'AC-8 et de l'AC-10 ; la constante `ALL` des statuts est bien absente de 83-3a
  (`grep -n "ALL" 83-3a` : genres et motifs seuls). LOW : (1) le **repli** de la P3 (ajouter la constante dans
  `kesh-core`, sixième module) contredit la reprise croisée acquise (83-3a la livre) et la règle de découpage :
  retiré aux AC-12 et Splitting, remplacé par « on rouvre 83-3a » ; (2) les entrées de `VAT_FORM_WARNING_LABELS`
  « reviennent à 83-4a » (83-2b AC-6 le dit) mais 83-4a n'a aucun module `frontend` (ses quatre modules, fiche l. 267) :
  signalé au rapport, le repli de l'étape 0 de cette story reste. Valeurs grepées : `sixième` (seule la P1/P3 datée
  garde la mention), `quatre montants` (entrée P3 datée seule), `ou 83-2a`, `deux tests de` : aucune copie vivante.
  Autres remédiations P3 relues justes : `vatFormWarningTitle`, `sumAmounts`, `vat-form-sum.ts` (83-2b AC-1, l. 47-49),
  emplacement de `VatFormNonDeductible` (83-2b AC-4, l. 103-107 : 500/510 puis arrondi, puis section III), réponse
  tardive des comptes (AC-5, l. 132 cohérente), grep hors tests, motif en mots (83-2a l. 111, coupure aux espaces),
  titres posés par 83-4a (AC-10 de 83-4a), « trois tests de `kesh-api` ». Aucun choix neuf. Statut `ready-for-dev`.
- 2026-12-07 — **Développement** (modèle A, `bmad-dev-story`, non interactif). Étape 0 : lignes lues citées au Dev
  Agent Record (repère et branche du formulaire de `VatFormScreen.svelte`, propriétés de `VatFormBoxDetail`, entrée de
  `VatFormWarnings`, `StatutConcordance::ALL` à `vat_concordance.rs:211`, entrées de `VAT_FORM_WARNING_LABELS` et
  titres de 83-4a présents, écran de recodage absent). Écran (AC-1 à AC-9), PDF et CSV (AC-10, AC-11), catalogues et
  G33 (g) avec sonde négative (AC-12), Vitest, tests Rust et E2E (AC-13), manuel et `api-external.md` (AC-14),
  captures (AC-15). Écarts : clé réelle `vat-form-warnings-no-line` ; lien de l'avis vers « Administration →
  Facturation » (lieu réel du menu, garde `les_chemins_cites_aux_catalogues_existent`), non « Paramètres →
  Facturation » ; AC-6 sans lien (C-3b-13) ; capture d'une entrée de part non déductible à taux inconnu non prise à
  l'écran (aucune donnée de ce cas ne se crée par l'API sur une base de démonstration : couverte par Vitest et par le
  test du PDF) ; rouge constaté côté Rust, non côté Vitest. Choix C-3b-9 à C-3b-13 au registre. Gates au dernier commit de code `c490b744a` : clippy et nextest complète
  (8004/8004) verts ; `test:unit`, `build` et E2E final bloqués par la station (bus systemd utilisateur refusé depuis
  00:47, quota de `/tmp`), à rejouer avec les captures. Statut `in-progress` (T7 et T8 non cochés) : passe à `review`
  quand ces trois gates auront tourné verts.

- **Revue de code P1 — remédiation** (passe complète, modèle A ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW).
  - **M1** (gates et recette au dernier commit) : rejoués. `front.sh 3b final4` : check, lint-i18n-ownership, `test:unit`
    (430 fichiers, 7548 tests), build verts ; E2E partiel `vat-concordance.spec.ts` et `vat-form.spec.ts` :
    2 passés ; les deux PNG du manuel (`tva-decompte-concordance-ecarts.png`, `tva-decompte-part-non-deductible.png`)
    versés depuis les captures de ce passage ; T7 et T8 cochés, statut `review`.
  - **L1** corrigé (PDF : deux-points sans espace avant, en dur plus dans une locale) ; **L2** corrigé (variante
    `vat-form-rate-of-other-period-detail-no-expected` ×4 locales, test Vitest) ; **L3** corrigé (énoncé du test de largeur
    restreint à ce qu'il vérifie) ; **L4** corrigé (taux collé au signe dans l'en-tête du PDF, test adapté) ;
    **L5** corrigé (manuel : « par ligne de base ») ; **L6** corrigé (`h3`, test de balise).
  - **L7** (AC-6 sans lien vers le recodage) : hors périmètre, à porter au registre des reprises de l'intégration.
  - Découvert au gate : la garde de l'Epic 37 `fx-account-filter-inventory` rougissait sur `VatConcordanceSection`
    (lecture de comptes) ; exemption justifiée écrite en commentaire de la section (recherche des numéros, pas un
    sélecteur). `sitesTotal` 4574 → 4575.
  - Rien de rejeté. Gates au dernier commit de code `0ea0c8531` : fmt vert ; clippy du workspace vert ; nextest
    complète 8004 passés, 24 ignorés (`final3`, lancée au même contenu de code) ; Vitest ciblé après l'exemption
    145/145 puis complet 7548/7548.


- **Revue de code P2** (2026-12-08, passe ciblée sur `6bab80465..ce1139c8e`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  2 LOW — boucle de revue terminée. L1 (deux-points avec espace aux sections de 83-2a du PDF) renvoyé au solde 83-6 ;
  L2 sans action. Trend : P1 complète 0/0/1/7 → P2 ciblée 0/0/0/2. Gate final au dernier commit de code
  `0ea0c8531` : nextest complète 8004/8004, front.sh vert (Vitest 7548), E2E partiel 2/2, PNG versés. Statut : done.
