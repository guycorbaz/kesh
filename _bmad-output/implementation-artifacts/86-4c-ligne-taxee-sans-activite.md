# Story 86-4c — Une ligne de vente taxée sans activité, en TDFN

Status: review

> *(Annotation du 2026-12-24, Story 86-9 : référence légale relue au texte officiel, RS 641.201, état au 1.1.2025.)*
> L'interdiction d'opter sous la TDFN se lit à l'**art. 77 al. 3 OTVA**, non à l'al. 2 (qui dit qui ne peut pas adopter la
> méthode) ; au taux forfaitaire, elle se lit à l'**art. 97 al. 3 OTVA** : l'extension n'est plus « par décision, à
> confirmer » (C-4c-10). Elle vise l'art. 21 al. 2 LTVA, ch. 1 à 24 et 27 à 31 (TDFN), ch. 1 à 24, 27 et 29 à 31
> (forfait). Le texte ci-dessous et son Change Log restent tels qu'écrits à leur date.

<!-- Statut `review` pour le **second temps** (AC-16 à AC-20, T5 à T9, T5b, T6b) : la revue de code du premier temps
(AC-1 à AC-15) est close (P1, 0/0/0/4, LOW corrigés en `467b8b976`) ; C-4c-11, le second temps a sa revue complète. -->



<!-- Fiche écrite par bmad-create-story le 2026-12-19, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête 4e68ee65b : 86-1a, 86-1b et 86-4a fusionnées). Origine : revue d'intégration de la fusion de 86-4a (LOW-1,
LOW-2 ; rapport hors dépôt, dossier des journaux de l'epic), décision du coordinateur (option (a) : refuser à la
validation, et rendre le repli de l'avoir et du solde exact). Lignes citées : ce commit ; elles se relisent à l'étape 0
(T0). Fiche courte, **serveur seul**. -->

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale nette**
(TDFN) ou au **taux forfaitaire**,
je veux que **Kesh refuse de valider une facture dont une ligne porte un code de vente imposable sans activité**, en me
disant quel code est en cause et comment lui donner une activité, et que **l'avoir ou le solde d'une facture déjà
écrite ainsi ne débite jamais une TVA que la vente n'a pas créditée**,
afin que **le grand livre ne compte aucun chiffre d'affaires que le décompte TDFN ne sait pas placer, et qu'aucune
diminution ne fausse la TVA due**.

Et (second temps, décisions du coordinateur du 2026-12-19) je veux que **Kesh refuse aussi une vente imposée par
option** (chiffre 205) dans une telle année — l'art. 77 al. 2 OTVA interdit d'opter sous la TDFN ; au taux forfaitaire, par décision du coordinateur, à confirmer (C-4c-10) —, que **le
jeu suisse ne la déclare plus valide** en TDFN ni au taux forfaitaire, et que **la fiche de facture dise si la vente
a été écrite TVA comprise**, pour que l'écran du solde (86-4b) explique juste.

## Origine et défaut

- **Revue d'intégration de 86-4a, LOW-1** : une vente datée d'une année en TDFN (convenu) dont une ligne porte un code
  de vente **imposable** (genre `sale`, sans chiffre du formulaire, donc à catégorie de taux) **sans activité** passe
  la validation : le rang 4 (`refus_de_ligne`, `crates/kesh-core/src/accounting/vat_lines.rs:637-639`,
  `NotValidForMethod`) ne teste que `c.methods.contains(m)`, et `assembler_vente_tdfn` ne lit pas l'activité. La vente
  s'écrit TVA comprise, sans ligne de TVA (forme TDFN), mais aucun code d'activité ne la porte : le formulaire TDFN ne
  sait pas la compter (86-5a1 la refuse au calcul, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, Q-5a-5).
- **Comment un tel code existe** (la règle `ActivityRequired` de 86-1b, `vat_codes.rs:469-471`, n'agit qu'à la création
  et au `PUT`) : (a) **code créé avant la release de l'Epic 86** — l'Epic 81 admettait une vente imposable valide en
  TDFN sans activité, et le `PUT` la tolère tant qu'il n'élargit pas ses méthodes (`regle_toleree`,
  `crates/kesh-api/src/routes/vat_codes.rs:520-541`, C-1-11) ; c'est le cas réel, en production ; (b) import d'une
  sauvegarde, SQL. Un code employé ne change plus d'activité (`409 VAT_CODE_IN_USE` étendu, 86-1b). Un code d'une autre
  juridiction que `CH` n'atteint pas un document de vente : le contrôle de genre le refuse avant
  (`code_de_vente_admis`, `vat_lines_documents.rs:106-110`, appelé par `sale_documents_vat.rs:661-672`).
- **Effet sur l'avoir et le solde** (lu au code, ce commit) : la forme de la vente est `Tdfn { avec_code_d_activite:
  false }` (`diminutions_tva.rs:121-176`). `cas_de_la_forme` (`:398`) ne range au cas (c) que la forme à code
  d'activité ; le reste est « ordinaire ». Conséquences :
  - **avoir** : `expected_vat` est vide pour toute forme TDFN (`credit_notes.rs:722-735`), donc `vat_lines` est vide ;
    le repli `repli()` (`:1038-1077`, `generate_credit_note_journal_lines`, `:270`) écrit alors **crédit de la créance
    HT, débit du produit HT** et aucune ligne de TVA : la créance de la vente (TTC) reste ouverte de la TVA légale, et
    le produit (TTC) n'est corrigé que du HT. Ce repli est pris (i) à une date **effective** si le code n'y est pas
    valide (étape 4, rang 4 → `code_unusable`), (ii) à une date **non assujettie** ou en **reçu** (`etape_service` →
    repli), (iii) à une date en TDFN si le code est devenu inutilisable depuis la vente (étape 4, rangs 2 à 8). Le
    commentaire de `credit_notes.rs:990-998` justifie ce repli par « exportations seules, HT = TTC » : faux pour une
    vente taxée. *(Le rapport de revue parlait d'une TVA débitée sans contrepartie : l'écriture lue au code ne débite
    aucune TVA — `vat_lines` est vide —, elle laisse la créance et le produit faux du montant de la TVA légale. Le
    défaut est le même, sa forme est celle-ci.)* À une date effective où le code est encore valide, le miroir **codé**
    s'écrit (montants TTC sur un code taxé, sans ligne de TVA) : exact en comptes, inexact pour le décompte effectif.
  - **solde** (suivi ligne à ligne, `invoice_settlements_write.rs:770-797`, `:926-937`, `:1004-1083`) : à une date en
    TDFN, la ventilation TDFN s'applique (`cas_de_la_forme` → `Tdfn`) et son repli écrit la nature au montant entier,
    sans code (`:1041-1047`) — **exact** ; hors TDFN, le cas est « ordinaire » : `expected_vat` = la TVA du pied, la
    lecture `sale_vat_lines` échoue (la vente n'a aucune ligne de TVA) et l'erreur est avalée (`:933`), puis
    l'appariement (par code à l'étape 4, ou par taux au repli) rend `not_found()` : **`409 SALE_VAT_NOT_FOUND`**, rien
    d'écrit. Le solde ne fausse donc rien, mais il est **impossible** (à confirmer à l'étape 0 par le test 6 avant le
    correctif).
- **LOW-2** : second site du prédicat « TDFN ou taux forfaitaire » : `crates/kesh-api/src/routes/vat_activities.rs:1080`
  (`matches!(m, VatMethod::NetTaxRate | VatMethod::FlatRate)`), venu de 86-1b ; la doc de `VatMethod::impot_au_decompte`
  (`vat_codes.rs:146-157`) le dit « seul test de ces deux méthodes du dépôt ».
- **Art. 77 al. 2 OTVA (décision du coordinateur, 2026-12-19 ; établi par la recherche, `recherche-q-3-1.md` § 2.4,
  hors dépôt)** : sous la méthode des taux de la dette fiscale nette et des taux forfaitaires, l'assujetti ne peut pas
  opter pour l'imposition des prestations exclues du champ de l'impôt. La réponse Q-4c-1 (« 86-4c ne la refuse pas »)
  et la décision de l'orchestrateur qui la suivait (« l'option n'est pas interdite ») sont **retirées**. Or le jeu
  suisse déclare le code de vente à option valide pour les trois méthodes (`crates/kesh-core/src/accounting/vat_codes.rs:610-618`,
  `Some(205)`, `TOUTES`), si bien qu'une facture TDFN à ligne 205 se valide aujourd'hui (rang 4 : la méthode est
  admise) et s'écrit TVA comprise, chiffre que le formulaire TDFN ne compte pas (Q-5a-5). Toute installation existante
  porte ce code ainsi : la réinstallation du jeu (`install_swiss_set_in_tx`,
  `crates/kesh-db/src/repositories/vat_codes.rs:628`) ne modifie aucun code présent, à l'exception bornée des anciens
  codes d'acquisition (`:657-686`, règle écrite à la doc `:614-620`).
- **La limite relevée par la passe P9 de 86-4b** : l'aide de chaque nature du dialogue de solde
  (`writeOffNatureHelp`) ne sait pas qu'une vente TDFN est TVA comprise quand aucune base ne porte de code d'activité
  (le seul champ rendu est `saleHasActivityCode`, `crates/kesh-api/src/routes/invoices.rs:408-411`, `:1044`) ; C-4c-6
  l'avait laissée comme limite, le coordinateur demande le champ.

## Critères d'acceptation

### A. Le refus à la validation (point 1 du périmètre)

1. **AC-1 — Un seul prédicat de la « vente imposable »** : la condition « genre `sale` et aucun chiffre du formulaire »
   s'écrit **une fois**, `pub fn vente_imposable(kind: VatCodeKind, form_box: Option<u16>) -> bool` dans
   `crates/kesh-core/src/accounting/vat_codes.rs`, appelée par `valider_code` (aujourd'hui la variable locale
   `vente_imposable`, `:459`), par `regle_toleree` (`routes/vat_codes.rs:534-535`, `lu.kind() == Some(Sale) &&
   lu.form_box_u16().is_none()`) et par l'AC-2. Une vente imposable porte toujours une catégorie de taux
   (`categorie_exigee(Sale, None) = Some(true)`) : la catégorie n'est pas retestée.
2. **AC-2 — Le refus.** À la validation d'une facture client (`sale_documents_vat::controler_validation`,
   `sale_documents_vat.rs:651-717`, seul appelant de vente : `invoices.rs:2873`), **quand le verdict de la date est
   `ServiParTdfn`** (TDFN ou taux forfaitaire, convenu — `service_documents_codes`, jamais un test de méthode écrit à la
   main), toute ligne **chiffrée** dont le code est une vente imposable (AC-1) **sans activité**
   (`vat_codes.activity_id` NULL) est refusée, **première ligne dans l'ordre des positions** :
   `400 VAT_CODE_NOT_VALID_FOR_METHOD` — le code du rang 4, lu par `CodeRefusTva::NotValidForMethod.as_str()`, **aucun
   second littéral ni code neuf** —, `details { line, vatCodeId, vatCode, reason: "activity_missing" }` (`line` =
   position 1-based, `vatCode` = le code court du code). Rien n'est écrit (la transaction est abandonnée ; la facture
   reste brouillon). Le contrôle se place **après** la pré-passe des rangs 1 à 7 (`:673-689`) et **avant**
   `VAT_CODE_REQUIRED` (`:690-716`) : une ligne refusée par un rang 1 à 7 garde son refus (C-4c-3).
3. **AC-3 — Où le refus ne s'applique pas** (non-régression) : code d'activité (admis) ; vente au chiffre 220/221 ou à
   tout autre chiffre sans activité — exportations, prestations exonérées ; la vente 205 (option) n'est pas une vente
   imposable au sens de l'AC-1 et ne prend pas ce refus-ci, mais le sien (AC-16, `reason: "option_not_allowed"`) ; date en
   méthode effective, en reçu (TDFN comprise : `NonServi(Received)`, l'écriture de l'Epic 85), non assujettie ;
   l'enregistrement d'un brouillon ; l'écriture manuelle, l'assistant, le geste « attributs de ligne » et le recodage
   (rang 4 inchangé, C-4c-2, Q-4c-2) ; l'avoir et le solde (ils recopient les codes de la vente, partie B).
4. **AC-4 — Le refus au dépôt** : variante neuve `RefusDocumentTva::CodeWithoutActivity { line: usize, vat_code_id:
   i64, vat_code: String }` (`crates/kesh-db/src/errors.rs:1558`), dont `code()` (`:1650`) rend
   `CodeRefusTva::NotValidForMethod.as_str()` ; le prédicat est une fonction pure de `kesh-core`
   (`vat_lines_documents.rs`, à côté de `code_de_vente_admis`), `vente_sans_activite_en_tdfn(c: &CodeLu, activite:
   bool, service: ServiceDocumentsCodes) -> bool`, `match` exhaustif sur `service` (aucun bras `_`). **L'activité se lit sans seconde requête par
   ligne** : la boucle du genre (`:659-672`) lit déjà chaque code, mais par `vat_lines::code_lu_de_la_societe`
   (`vat_lines.rs:395`), qui **jette** le `VatCode` (`lire_code`, privé, rend `(VatCode, CodeLu)`) — l'`activity_id`
   n'y est donc pas disponible. Helper neuf, `pub async fn code_lu_avec_activite_de_la_societe(tx, company_id, id) ->
   Result<Option<(CodeLu, bool, String)>, DbError>` — le code lu, `activity_id.is_some()` et le code court
   (`VatCode::code`, que `CodeLu` ne porte pas et que `details.vatCode` exige) —, à côté de `code_lu_de_la_societe`
   (qui devient son `map` sur le premier élément : une seule lecture, aucune seconde écriture de la règle) ; la boucle
   du genre l'appelle et retient, par identifiant de code, ce triplet dans une `HashMap<i64, (CodeLu, bool, String)>`
   (`CodeLu` est `Clone`) que le contrôle de l'AC-2 relit après la pré-passe : le prédicat y lit `&CodeLu` et
   l'activité, le refus le code court (aucune lecture de plus ; un code inconnu n'y figure pas, la pré-passe l'a
   refusé avant : rang 1, `VAT_CODE_NOT_FOUND`, toute ligne chiffrée codée y passant).

### B. Le texte du refus (point 2)

5. **AC-5 — Le message** (`crates/kesh-api/src/errors.rs`, `vat_document_refusal`, `:2496`) nomme le code et dit le
   remède, clé neuve **`error-vat-line-code-without-activity`** (arguments `$line`, `$code`), quatre locales
   (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), en français :
   « Ligne { $line } : le code TVA « { $code } » est une vente imposable sans activité ; au taux de la dette fiscale
   nette ou au taux forfaitaire, une vente imposable se comptabilise par le code de son activité. Un administrateur
   donne une activité à ce code dans Paramètres → Codes TVA, ou choisissez un code d'activité. »
   Le chemin est celui de l'écran d'aujourd'hui (carte *Codes TVA* de `/settings`, lien `/settings/vat-codes`,
   `frontend/src/routes/(app)/settings/+page.svelte:1434-1435` ; les messages existants disent « Paramètres → Codes
   TVA », `messages.ftl:5341`, `:5352`), relu à l'étape 0 (C-4c-4). Les traductions suivent les noms d'écran de chaque
   locale (relus dans les catalogues, jamais inventés : de-CH « Einstellungen → MWST-Codes », it-CH « Impostazioni →
   Codici IVA », en-CH « Settings → VAT codes », clé `error-vat-rate-not-valid-at-date` de chaque locale) ; le
   catalogue fr-CH écrit l'apostrophe typographique (’), la clé neuve aussi.
6. **AC-6 — Ce que l'écran en fait : renvoi à 86-4b** (C-4c-5). L'écran existant **ne rend pas le chemin cliquable** :
   la fiche de facture (`frontend/src/routes/(app)/invoices/[id]/+page.svelte:736-772`) affiche `err.message` en texte
   dans le dialogue de validation et en notification (`notifyError`), et, pour les codes de
   `REFUS_DE_LIGNE_A_LA_VALIDATION` (`:244-251`, qui contient déjà `VAT_CODE_NOT_VALID_FOR_METHOD`), le numéro et la
   description de la ligne ; la seule branche selon le rôle est `CONFIGURATION_REQUIRED` (`:761-768`), en texte. Le
   rendu selon la charte (VO7 et décision du mainteneur sur Q-3-7 : chemin à noms cliquables pour l'Administrateur,
   « Demandez à l'administrateur de donner une activité au code « X ». » pour les autres rôles, phrase du rôle dans la
   notification) est **à 86-4b** : critère à ajouter à sa fiche par l'orchestrateur (texte proposé en « Renvoi à
   86-4b »). 86-4c ne touche aucun fichier d'écran de `frontend/` ; elle n'y touche que la fixture de test du jeu
   suisse et le type du compte rendu de son installation (AC-17, AC-18).

### C. L'avoir et le solde d'une vente déjà écrite ainsi (point 3)

7. **AC-7 — La forme dit « TVA comprise »** : `FormeVente::Tdfn` gagne un champ `tva_comprise: bool` — vrai si une
   ligne de base porte un code de vente **à catégorie de taux** (code d'activité ou non : la TVA légale est dans la
   base, AC-5 de 86-4a) ; faux pour une vente dont les bases n'ont que des codes sans catégorie (exportations,
   prestations exonérées : HT = TTC). `forme_de_la_vente` (`diminutions_tva.rs:183`) lit, dans la **même** requête par
   code, `activity_id` **et** `kind`, `rate_category` (aucune seconde lecture) ; `des_lignes` (`:157`) reçoit les deux
   ensembles (sites : `forme_de_la_vente` `:207`, l'aide de test `suite_avec` `:704` et le test `:743-770`) ; la lecture
   par le `pool` (`forme_de_l_ecriture_de_vente`, `:214`, fiche de facture) passe par la même fonction : aucune
   seconde lecture à changer. Méthode neuve `a_une_tva_comprise()`. **`a_un_code_d_activite()` ne sert plus qu'au champ
   `saleHasActivityCode`** (AC-22 de 86-4a), inchangé (C-4c-6).
8. **AC-8 — La classification** : `cas_de_la_forme` (`:398`) range au cas (c) `TdfnHorsBranche` une vente en TDFN **à
   TVA comprise** (et non plus « à code d'activité ») à une date hors de la branche TDFN ; une vente en TDFN sans TVA
   comprise reste `Ordinaire`. Seule écriture de la règle (lue par `etape_0` et par le solde) ; aucun autre site ne
   la récrit.
9. **AC-9 — L'avoir** (`credit_notes.rs:990-1105`) : `tdfn_a_activite` devient « la vente est en TDFN **à TVA
   comprise** » (`a_une_tva_comprise()`). Pour une telle vente : le cas (c) (date effective, reçu, non assujettie) écrit
   le **miroir de la vente sans code** (`MiroirSansCode`, chemin existant) ; tout repli de l'étape 4 à une date en TDFN
   (code devenu inutilisable, code d'achat) écrit **ce même miroir sans code**, TVA comprise, recoupé (AC-12 (ii) de
   86-4a) — **jamais** l'écriture d'avant, hors taxe. La facture et son avoir s'annulent compte par compte. Avertissement
   : celui du cas (`sale_method_differs`, `received`, rien à une date non assujettie, ou `code_unusable` /
   `purchase_code_on_sale` pour le repli de l'étape 4), inchangé. Le commentaire `:990-998` est récrit (AC-13).
10. **AC-10 — Le solde** (`invoice_settlements_write.rs:770-797`, `:1004-1083`) : sans changement de code propre — la
    ventilation TDFN suit `cas_de_la_forme` (AC-8). Une vente en TDFN à TVA comprise soldée (escompte, perte) **hors**
    TDFN rend le cas (c) : nature au montant entier, sans code, `write_off_vat = []`, `expected` vide, avertissement du
    cas ; plus de `409 SALE_VAT_NOT_FOUND`. À une date en TDFN, inchangé (ventilation par code ; repli de l'étape 4 :
    nature au montant entier, sans code). Le commentaire `:776-780` est récrit (AC-13).
11. **AC-11 — Sans effet sur les autres formes** : une vente à TVA séparée (cas (b) et ordinaire de 85-5), une vente en
    TDFN d'exportations seules (miroir codé ordinaire, `documents_tdfn_e2e.rs:476`, et repli d'avant exact,
    `:1323-1330`), une vente en TDFN à code d'activité (cas (a) et (c) de 86-4a) s'écrivent exactement comme avant.

### D. Le prédicat de méthode, le commentaire, la documentation (points 4 et 5)

12. **AC-12 — LOW-2** : `routes/vat_activities.rs:1080` appelle `m.impot_au_decompte()` ; comportement identique. Aucun
    autre `matches!` sur ces deux variantes hors `vat_codes.rs:155` (relu : `grep -rn "NetTaxRate *|\|FlatRate *|"
    crates --include=*.rs`, hors tests).
13. **AC-13 — Les commentaires « exportations seules, HT = TTC »** sont récrits sur la règle d'AC-7 (« sans TVA
    comprise : bases à codes sans catégorie ») : `credit_notes.rs:990-998`, `invoice_settlements_write.rs:776-780`, le
    commentaire de test `diminutions_tva.rs:836`, et ceux de `documents_tdfn_e2e.rs:476` et `:1323-1330` s'ils
    décrivent la règle (non le cas du test). **Les commentaires qui nomment la règle « à code d'activité »** se
    récrivent dans le même patch : `grep -rn "à code d'activité\|a_un_code_d_activite\|avec_code_d_activite" crates
    --include=*.rs` (relevé à ce commit hors tests : `diminutions_tva.rs:121-125` (doc de `FormeVente::Tdfn`), `:284`,
    `:335`, `:381`, `:389` (« (a) et (c) »), `:443` ; `credit_notes.rs:746-749` ; `invoice_settlements_write.rs:779`),
    chacun trié : la règle de classification dit « à TVA comprise » ; `saleHasActivityCode` et la doc de
    `a_un_code_d_activite()` (`:145`) gardent « code d'activité ».
14. **AC-14 — `docs/api-external.md`** : le paragraphe de l'avoir en TDFN (`:1322`, « Une vente en TDFN sans code
    d'activité (exportations seules) suit le miroir codé ordinaire » ; « (c) Vente en TDFN portant un code
    d'activité ») et celui du solde disent « à TVA comprise » ; le refus de l'AC-2 s'ajoute à la section de la
    validation d'une facture (code, `details`, `reason`), marqué **changement de contrat** (une validation qui réussissait
    — en écriture non codée avant la release de l'Epic 86 — est refusée). Sites du refus : la liste de la validation
    (`:918-919`, 85-4a), la ligne `VAT_CODE_NOT_VALID_FOR_METHOD` du tableau des erreurs (`:3703`, qui dit « Idem :
    code non valide pour la méthode » et ne connaît que `details.line`) et la phrase de la liste de la fiche de
    facture sur les années en TDFN (`:935-941`) ; greppe `VAT_CODE_NOT_VALID_FOR_METHOD` dans le fichier à la fin.

### E. Tests (point 6)

15. **AC-15** — un test et une mutation par cas (sections « Tests prescrits » et « Mutations prescrites ») ;
    non-régression de la méthode effective, de l'Epic 85 et des exportations TDFN.

### F. Second temps — l'option interdite en TDFN, le jeu suisse, le champ de l'écran (décisions du coordinateur, 2026-12-19)

**Portée de la règle (C-4c-10).** L'art. 77 al. 2 OTVA vise la **TDFN** ; la recherche Q-3-1 ne fonde pas son
extension au **taux forfaitaire** (relevé de la passe P17 de 86-3). Les AC-16 à AC-18 l'appliquent aussi au taux
forfaitaire par **décision du coordinateur**, réversible, dont la base légale (art. 97 ss OTVA) reste à confirmer par
le décideur TVA. Si elle n'est pas confirmée : le refus se borne à `net_tax_rate` (le verdict `ServiParTdfn` ne porte pas la
méthode, `vat_lines_documents.rs:168` : le contrôle lirait alors celle de l'année, sans second test écrit à la main),
l'AC-17 garde `flat_rate` au code et l'AC-18 ne retire que `valid_net_tax_rate`.

16. **AC-16 — Le refus de l'option** (art. 77 al. 2 OTVA). Au même contrôle que l'AC-2 (`controler_validation`, après
    la pré-passe, avant `VAT_CODE_REQUIRED`, verdict `ServiParTdfn` — TDFN ou taux forfaitaire, convenu), une ligne
    **chiffrée** dont le code est de genre `sale` au chiffre de l'option — lu par la constante
    `kesh_core::accounting::vat_form::CHIFFRE_OPTION` (`vat_form.rs:64`), jamais par un `205` littéral ni par le nom
    du code — est refusée : **même refus** que l'activité manquante, `400 VAT_CODE_NOT_VALID_FOR_METHOD` (code lu par
    `CodeRefusTva::NotValidForMethod.as_str()`), `details { line, vatCodeId, vatCode, reason: "option_not_allowed" }`.
    Une seule boucle sur les lignes dans l'ordre des positions rend le **premier** refus de l'une ou l'autre raison.
    Prédicat pur de `kesh-core`, à côté de `vente_sans_activite_en_tdfn` : `option_en_tdfn(c: &CodeLu, service:
    ServiceDocumentsCodes) -> bool` (`c.kind == Sale && c.form_box == Some(CHIFFRE_OPTION)`, `match` exhaustif sur
    `service`, aucun bras `_`), lu sur le `CodeLu` déjà retenu par la table de l'AC-4 (aucune lecture de plus). Variante
    `RefusDocumentTva::OptionNotAllowed { line: usize, vat_code_id: i64, vat_code: String }`, `code()` = celui du rang
    4. Message, clé neuve **`error-vat-line-option-not-allowed`** (`$line`, `$code`), quatre locales ; en français
    (apostrophe typographique du catalogue) : « Ligne { $line } : le code TVA « { $code } » est une vente imposée par
    option ; l’option n’est pas possible sous la méthode des taux de la dette fiscale nette ni sous celle des taux
    forfaitaires ; choisissez un code sans option. » (si C-4c-10 n'est pas confirmé, le membre « ni sous celle des taux
    forfaitaires » tombe ; 86-4b, AC-9, garde sa phrase d'écran « sous la méthode de l'année ») Traductions sur le même patron, jamais inventées pour les noms d'écran (aucun ici). **Admis** : les
    exportations et prestations exonérées (220), tout autre chiffre, l'option à une date effective, reçue ou non
    assujettie, l'avoir et le solde (ils recopient la vente), l'écriture manuelle (rang 4 générique inchangé, C-4c-2 :
    le jeu corrigé par l'AC-17 et l'AC-18 la refuse déjà au rang 4 en TDFN). **Une fois le code corrigé** (installation
    neuve, ou réinstallation de l'AC-18), la ligne 205 d'une facture en TDFN est refusée par le **rang 4 générique**
    (`pre_passe_par_positions` : la méthode n'est plus admise), **sans `reason`** (`details.line` seule, message du rang
    4) : `reason: "option_not_allowed"` n'apparaît que tant que le code reste valide pour la méthode de l'année. Les deux
    refus ont le même code d'API et la même ligne ; 86-4b rend le premier par une phrase d'écran propre (sa clé
    `invoices-…`, 86-4b AC-9, C-4b-11 ; repli sur le message du serveur sans `vatCode`) et le second par le message du
    serveur (`reason` absente ; « Renvoi à 86-4b », AC-y). Test 11 : la même facture après la réinstallation.
17. **AC-17 — (a) La constante du jeu suisse** : le code de vente à option de `JEU_SUISSE`
    (`crates/kesh-core/src/accounting/vat_codes.rs:610-618`) passe de `TOUTES` à `EFF` : une installation neuve le
    déclare valide en méthode effective seule. Recompte à T0 de ce qui en dépend : `grep -rn "OPTION\|TOUTES"
    crates/kesh-core/src/accounting/vat_codes.rs`, `grep -rnE "\b205\b" crates --include=*.rs` (hors migrations),
    `grep -rn "OPTION" frontend/src` — relevé à ce commit : le test du jeu (`vat_codes.rs:1360-1400`, ordre et
    `valider_code`, inchangé par `EFF`) ; aucun test Rust ne nomme `"OPTION"` hors ce fichier ; la fixture du
    frontend `frontend/src/lib/features/vat-codes/jeu-suisse.test-helper.ts:24` (`['OPTION', 'sale', 205, 'normal',
    TOUTES]`, qui se dit « dans l'ordre de `JEU_SUISSE` ») passe à `EFF`, et l'assertion `vat-code-select.test.ts:480`
    (`codesDeVente`, sans méthode) reste verte ; les codes 205 des aides de test (`crates/kesh-api/tests/common/xml_tva.rs:358`,
    `vat_codes_e2e.rs:592`, `:780`) sont créés par SQL ou par la route, hors du jeu : à relire à T0 (une validation de
    facture en TDFN à ligne 205 y rougirait par l'AC-16 ; la remonter sur une date effective, jamais affaiblir
    l'assertion). Le manuel : `rapports-comptables.tex:853` décrit le code sans ses méthodes (inchangé), mais la note
    `:905-910` les dit (« les trois méthodes pour les autres ») : à corriger, AC-19.
18. **AC-18 — (b) La réinstallation corrige le code des installations existantes, sans migration.** Dans
    `install_swiss_set_in_tx` (`crates/kesh-db/src/repositories/vat_codes.rs:628`), après la boucle des codes retirés
    (`:657-686`), une **seconde exception**, sur le modèle de la première : l'`UPDATE` de `:669-672` (`UPDATE vat_codes
    SET form_box = ?, active = FALSE, version = version + 1 WHERE company_id = ? AND code = ? AND kind = ? AND
    jurisdiction = ? AND form_box IS NULL`) et sa règle (doc `:614-620` : un code « présent dans la forme qu'installait
    la Story 81-1c » est corrigé, « un code de même nom d'une autre forme n'est pas touché »). Reprise : `UPDATE
    vat_codes SET valid_net_tax_rate = FALSE, valid_flat_rate = FALSE, version = version + 1 WHERE company_id = ? AND
    code = ? AND kind = 'sale' AND jurisdiction = 'CH' AND form_box = ? AND rate_category = ? AND valid_effective =
    TRUE AND valid_net_tax_rate = TRUE AND valid_flat_rate = TRUE` — le nom, le chiffre et la catégorie lus sur
    l'entrée de `JEU_SUISSE` dont le chiffre est `CHIFFRE_OPTION` (l'entrée unique ; `DbError::Invariant` si elle
    manque, comme `:659-668`), genre et juridiction par `VatCodeKind::Sale.as_str()` et `Juridiction::CH.as_str()` ;
    « l'utilisateur ne l'a pas modifié » = le code est encore dans la forme que posait le jeu jusqu'ici (genre,
    juridiction, chiffre, catégorie, et les trois méthodes cochées). Un code ainsi modifié (catégorie changée, une
    méthode déjà retirée ou la méthode effective retirée), ou de même nom d'une autre forme, n'est pas touché. Le
    code n'est ni désactivé ni renommé ; `active`, libellé, part déductible, équivalences et lignes restent intacts.
    **Compte rendu** : champ neuf `codes_restricted: Vec<String>` de `SwissSetReport` (JSON `codesRestricted` à la
    route, `codes_restricted` au détail de l'audit `vat_code.swiss_set_installed`, `to_json` `:549`), compté par
    `installed_anything()` (`:541-545`) pour que l'entrée d'audit s'écrive quand seule la correction a eu lieu. Doc de
    la fonction (`:599-627`) : « à deux exceptions près ». Type du compte rendu à l'écran
    (`frontend/src/lib/features/vat-codes/vat-codes.types.ts:107-110`) et sa maquette de test
    (`frontend/src/routes/(app)/settings/vat-codes/vat-codes-page.test.ts:223`) : le champ s'ajoute, rien ne l'affiche (C-4c-9). `docs/api-external.md:2553-2574`
    (la route `POST /vat-codes/swiss-set`) : la seconde exception et `codesRestricted`. **Sans migration** (C-4c-8).
    À relire à T0 : une équivalence de méthode dont la **cible** est ce code pour `net_tax_rate` ou `flat_rate`
    (table `vat_code_equivalences`, colonne `equivalent_code_id`, `vat_codes.rs:52`, et la règle qui contrôle une
    équivalence à son écriture). L'option n'étant pas admise sous ces méthodes, une telle équivalence est fausse en
    droit : l'`UPDATE` ne l'épargne pas ; elle reste écrite, et son emploi (proposition, recodage) rencontre le rang 4
    comme pour tout code non valide pour la méthode — à confirmer à T0 au code, ligne lue citée au Change Log ; si
    une lecture la rend en erreur `500` ou la propose malgré tout, le dire et l'ouvrir en issue.
19. **AC-19 — Manuel FR** (`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, paragraphe *Le jeu suisse*,
    `:848-853`) : une phrase — « Sous la méthode des taux de la dette fiscale nette et sous celle des taux forfaitaires,
    l'option pour l'imposition des prestations exclues n'est pas possible (art. 77 al. 2 OTVA) : \texttt{OPTION} n'est
    valable qu'en méthode effective, et une facture d'une telle année qui le porte est refusée à la validation ; une
    société installée avant cette version réinstalle le jeu suisse depuis \emph{Paramètres} → \emph{Codes TVA}, qui
    retire ces deux méthodes au code s'il est resté tel que le jeu l'avait posé. » **Et la phrase de la note
    « À confirmer avec votre fiduciaire : des réglages de départ »** (`keshnote` `:904-914`, phrase `:905-910`, après le
    paragraphe *Le jeu suisse* et non dans lui), qui dit les méthodes de chaque code (« la méthode effective seule pour
    les ventes imposables \texttt{TVA}, \texttt{TVARED}, \texttt{TVAHEB}, les diminutions…, \texttt{DEGR} et
    \texttt{REDDED} ; les trois méthodes pour les autres ») : elle devient fausse avec l'AC-17, \texttt{OPTION}, qui
    n'est pas dans la première liste, y comptant aujourd'hui parmi « les autres ». \texttt{OPTION} sort des « autres »
    **sans entrer dans la liste des réglages de départ** : la note dit ces méthodes « réglages de départ que
    l'administrateur peut modifier […], non une lecture de la loi », alors que la méthode effective seule de
    \texttt{OPTION} suit l'art. 77 al. 2 OTVA (TDFN ; taux forfaitaire par décision, à confirmer, C-4c-10) et que le
    refus de l'AC-16 s'applique même si un administrateur rend au code une autre méthode. La note le dit en une
    incise (« \texttt{OPTION} n'est valable qu'en méthode effective, par la loi : voir ci-dessus ») ; le « contenu »
    de \texttt{OPTION}, dit plus loin dans la même phrase, reste un réglage à confirmer. `.tex` seulement (pas de PDF).
    *(Annoté le 2026-12-20, revue de code P2, M-1 : les deux phrases prescrites attribuaient à la loi l'exclusion au
    taux forfaitaire, que C-4c-10 dit non fondée et à confirmer. Le manuel dit désormais : « Sous la méthode des taux
    de la dette fiscale nette, l'option pour l'imposition des prestations exclues n'est pas possible (art. 77 al. 2
    OTVA) ; Kesh l'écarte aussi sous celle des taux forfaitaires, point à confirmer avec votre fiduciaire », le code
    « perd les deux méthodes que Kesh ne lui admet plus », et l'incise de la note « par la loi pour la TDFN et, au
    taux forfaitaire, à confirmer ».)*
20. **AC-20 — Le champ de l'écran `saleVatIncluded`** : `InvoiceResponse` (`crates/kesh-api/src/routes/invoices.rs:402-411`)
    gagne `sale_vat_included: Option<bool>` (`#[serde(skip_serializing_if = "Option::is_none")]`, JSON
    `saleVatIncluded`), posé au même site que `sale_has_activity_code` (`:1042-1045`) par
    `forme.a_une_tva_comprise()` (AC-7) : vrai pour `FormeVente::Tdfn { tva_comprise: true, .. }`, faux pour toute
    autre forme ; **même présence** que `saleForm` (facture émise seulement ; absent d'un brouillon et des autres
    réponses ; `None` à `:593`). Doc-comment sur le modèle de `:408-410`. `docs/api-external.md:943-945` : « et
    `saleVatIncluded` (l'écriture de vente est TVA comprise — en TDFN, une base porte un code à catégorie de taux) ».
    Nom inscrit aux noms partagés du fichier d'epic. 86-4b s'en sert pour `writeOffNatureHelp` (« Renvoi à 86-4b »).

## Tâches

- [x] **T0 — Étape 0** : relire chaque ligne citée sur la tête de la branche au moment du développement ; recompter les
  sites (`grep -rn "a_un_code_d_activite\|avec_code_d_activite" crates`, `grep -rn "vente_imposable" crates`) ; lancer
  le test 6 (solde) **avant** le correctif et noter son statut réel (`409` attendu) au Change Log ; recompter les
  sites du compte rendu de la réinstallation (`grep -rn "codes_retired\|codesRetired" crates frontend/src docs`, relevé :
  `kesh-db/tests/vat_codes_repository.rs`, `vat_codes_e2e.rs:263`, `:278`, `:1762`, `:1769`, `onboarding_audit_e2e.rs:449`,
  le type et sa maquette, `docs/api-external.md:2571` ; aucun ne compare la structure entière à ce commit) et relire ceux qui comparent la structure entière ; inventaire de
  l'« Inventaire des tests existants à risque » des Dev Notes.
- [x] **T1 — kesh-core** : `vente_imposable` (AC-1), `vente_sans_activite_en_tdfn` (AC-4) et leurs tests unitaires.
- [x] **T2 — kesh-db** : `RefusDocumentTva::CodeWithoutActivity` et `code()` (AC-4) ; helper de lecture
  `code_lu_avec_activite_de_la_societe` (`vat_lines.rs`, AC-4) ; le contrôle dans
  `controler_validation` (AC-2) ; `FormeVente` (AC-7), `cas_de_la_forme` (AC-8), l'avoir (AC-9) ; commentaires (AC-13).
- [x] **T3 — kesh-api** : rendu du refus (AC-5), `regle_toleree` sur `vente_imposable` (AC-1), LOW-2 (AC-12) ; clé i18n
  en quatre locales ; `docs/api-external.md` (AC-14).
- [x] **T4 — Tests** (section suivante), mutations relevées au Change Log ; gates.

**Ajouts au second temps** (reçus du coordinateur pendant le développement du premier, 2026-12-19 ; à faire avec T5 à
T9, non faits au premier temps) :

- [x] **T5b — Lectures d'export génériques** (source : consigne commune de l'Epic 110, story 110-5, « export global
  lu dans un instantané », hors dépôt, dossier de l'epic TVA) : les lectures d'export de `vat_activities` et de
  `vat_net_rates` (écrites par 86-1a, lues par `build_global_export`) prennent un exécuteur générique `E:
  sqlx::Executor<'e, Database = MySql>`, au modèle de `vat_codes::list_by_company_with` ; compatible avec les
  appelants actuels (`&MySqlPool`) ; un test les appelle avec une connexion (`&mut MySqlConnection`) ou une
  transaction. #431 (acteur d'audit) n'est pas touché ici : adapté à la reprise de `main`.
- [x] **T6b — Acteur d'audit** (source : même consigne, section « Signature arrêtée », Epic 110, 110-2) : tout
  écrivain d'audit **neuf** prend `acteur: Acteur` (jamais `user_id: i64` seul), écrit `NewAuditLogEntry::par(acteur,
  …)`, la route passe `current_user.acteur()`, les tests `Acteur::utilisateur(uid)` ; un écrivain qui passe déjà par
  `for_actor` n'a rien à changer. Cas visé : la trace `codes_restricted` de la réinstallation du jeu suisse (AC-18).
  Le premier temps n'ajoute aucun écrivain d'audit.

Second temps (C-4c-11 : revue complète propre, après celle du premier) :

- [x] **T5 — kesh-core** : `option_en_tdfn` (AC-16) et ses tests ; `JEU_SUISSE` (AC-17).
- [x] **T6 — kesh-db** : `RefusDocumentTva::OptionNotAllowed` et le contrôle (AC-16) ; seconde exception de
  `install_swiss_set_in_tx`, `codes_restricted`, `installed_anything()`, doc (AC-18).
- [x] **T7 — kesh-api** : rendu du refus (AC-16), clé i18n en quatre locales ; `saleVatIncluded` (AC-20) ;
  `docs/api-external.md` (AC-16, AC-18, AC-20).
- [x] **T8 — frontend (tests et type seulement)** : fixture `jeu-suisse.test-helper.ts` (AC-17), type et maquette du
  compte rendu (AC-18). **Manuel** (AC-19 : la phrase du paragraphe *Le jeu suisse*, `:848-853`, et celle de la note
  `:905-910`).
- [x] **T9 — Tests 8 à 12**, mutations M10 à M16 ; gates.

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

1. **kesh-core, table de vérité** de `vente_sans_activite_en_tdfn` : vente imposable sans activité × `ServiParTdfn` →
   vrai ; même code avec activité → faux ; vente au chiffre 220 → faux ; vente au chiffre 205 → faux ; `Servi`,
   `NonServi(Received { tdfn: true })`, `NonAssujetti` → faux. Et `vente_imposable` : (`sale`, `None`) vrai ;
   (`sale`, `Some(220)`), (`sale`, `Some(205)`), (`purchase`, `None`), (`outside`, `None`) faux.
2. **Refus à la validation** (`crates/kesh-api/tests/documents_tdfn_e2e.rs`, montage existant : 2025 en TDFN convenu ;
   code taxé valide pour les trois méthodes sans activité par l'aide `code_de_vente(…, Some("normal"), None, None,
   true)`, `:53-80`) : facture à deux lignes (ligne 1 code d'activité, ligne 2 le code sans activité) →
   `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details == { line: 2, vatCodeId, vatCode: "TS", reason: "activity_missing" }`,
   message fr qui contient « TS » et « Paramètres → Codes TVA » ; la facture reste `draft`, aucune écriture créée
   (compte des `journal_entries` inchangé). La même au **taux forfaitaire** (année réglée `flat_rate`, convenu).
3. **Non-régression de la validation** : le même code à une date **effective** (2024) → validée ; en **reçu** TDFN
   (montage de `invoice_vat_codes_e2e.rs:756-790`) → l'écriture de l'Epic 85, `received` ; une ligne d'exportation
   (chiffre 220, sans activité) en TDFN → validée ; le code d'activité → validée (tests existants de
   `documents_tdfn_e2e.rs`, verts).
4. **kesh-db, la forme** (`diminutions_tva.rs`, tests du module, `:743`) : `des_lignes` rend `tva_comprise` vrai pour une
   base à code taxé sans activité, vrai pour une base à code d'activité, faux pour des bases d'exportation seules ;
   `cas_de_la_forme(Servi | NonServi(_) | NonAssujetti, Tdfn { tva_comprise: true, avec_code_d_activite: false })` →
   `TdfnHorsBranche` ; `tva_comprise: false` → `Ordinaire` ; `ServiParTdfn` → `Tdfn`.
5. **Avoir** (`documents_tdfn_e2e.rs`) : vente validée en 2025 (TDFN) avec le code d'activité, puis
   `UPDATE vat_codes SET activity_id = NULL` (l'état d'un code importé ou restauré : C-4c-7) — la vente est désormais
   « TDFN, TVA comprise, sans code d'activité ». Le montage `monter` (`:88-135`) règle 2024 effective, 2025 en TDFN,
   2026 effective. (i) avoir daté de 2026 (effective ; le code n'y est pas valide, `valid_effective` faux) → miroir
   sans code : créance créditée **TTC**, produit débité TTC, **aucune ligne sur un compte de TVA**, facture et avoir
   s'annulent compte par compte, `sale_method_differs` (`saleForm: "tdfn"`) ; *avant le correctif* : créance créditée
   HT. (ii) avoir daté de 2025 après `UPDATE vat_codes SET valid_net_tax_rate = FALSE, valid_flat_rate = FALSE` (code
   devenu inutilisable) → `code_unusable`, miroir sans code TTC. (iii) date non assujettie (`UPDATE vat_registrations
   SET registered_to = '2025-12-31'`, patron de `:659-662`, avoir daté de 2026) → miroir sans code, aucun
   avertissement.
6. **Solde** (même montage, `invoice_settlements_write`) : escompte daté de 2026 → `201`, une ligne de nature au
   montant entier sans code, aucune ligne de TVA, `writeOffVat == []`, `sale_method_differs` ; *avant le correctif* :
   `409 SALE_VAT_NOT_FOUND` (statut constaté à T0, écrit au Change Log). Escompte daté de 2025 → ventilation par code
   inchangée (non-régression).
7. **LOW-2** : le test existant qui refuse une équivalence inverse de méthode `effective`
   (`vat_activities_e2e.rs:1341`, `codes[0].reverseEquivalences[0]`) reste vert ; s'il ne fait pas rougir la mutation
   M8, en ajouter un.

Second temps :

8. **kesh-core, table de vérité** de `option_en_tdfn` : genre `sale` au chiffre `CHIFFRE_OPTION` × `ServiParTdfn` →
   vrai ; même code × `Servi`, `NonServi(Received { tdfn: true })`, `NonAssujetti` → faux ; vente au chiffre 220, vente
   imposable sans chiffre, achat → faux. Et le jeu (`vat_codes.rs`, test du jeu) : l'entrée au chiffre `CHIFFRE_OPTION`
   est unique et porte `EFF`.
9. **Refus de l'option** (`documents_tdfn_e2e.rs`, même montage que le test 2 ; code 205 créé par SQL valide pour les
   trois méthodes — l'état d'une installation existante) : facture à deux lignes (ligne 1 code d'activité, ligne 2 le
   code 205) → `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details == { line: 2, vatCodeId, vatCode, reason:
   "option_not_allowed" }`, message fr qui contient le code et « choisissez un code sans option » ; facture `draft`,
   aucune écriture. La même au taux forfaitaire (C-4c-10). Non-régression : la même ligne en 2024 (effective) →
   validée ; une ligne 220 en TDFN → validée ; une facture dont la ligne 1 est sans activité et la ligne 2 à option →
   le premier refus, `activity_missing`, ligne 1.
10. **kesh-db, la réinstallation** (`crates/kesh-db/tests/vat_codes_repository.rs`, patron du code retiré `:520-560`) :
    (i) jeu installé, puis `UPDATE` remettant le code 205 aux trois méthodes (la forme d'avant) → réinstallation :
    `valid_net_tax_rate` et `valid_flat_rate` faux, `valid_effective` vrai, `active` inchangé, `version` + 1,
    `codes_restricted == [<code>]`, `to_json(false)["codes_restricted"]`, `to_json(true)["codesRestricted"]` ; (ii) le
    même code modifié par ailleurs (catégorie `reduced`, ou `flat_rate` déjà retiré) → intact, `codes_restricted` vide ;
    (iii) seconde réinstallation → rien, `installed_anything()` faux ; (iv) installation neuve → le code en `EFF`,
    `codes_restricted` vide.
11. **kesh-api, la route et l'audit** (`vat_codes_e2e.rs`, patron `:1747-1770`) : `POST /vat-codes/swiss-set` sur le
    code remis à la forme d'avant → `codesRestricted` le nomme, l'entrée `vat_code.swiss_set_installed` porte
    `codes_restricted` ; **sans effet en méthode effective** : une facture datée d'une année effective à ligne 205,
    validée après la réinstallation, s'écrit comme avant (miroir de l'écriture d'avant la réinstallation) ; et **la
    facture de l'année en TDFN à ligne 205** (montage du test 9 : une année en TDFN convenu, ligne 1 un code
    d'activité, ligne 2 le code du jeu remis à la forme d'avant ; le fichier de test le monte ou le test vit dans
    `documents_tdfn_e2e.rs`), refusée avant la réinstallation avec `reason: "option_not_allowed"`, l'est
    après par le rang 4 générique** : `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details.line` = 2, aucune `reason`.
12. **`saleVatIncluded`** (`documents_tdfn_e2e.rs`) : `GET` d'une facture TDFN validée à code d'activité → `true` ; la
    même après `UPDATE vat_codes SET activity_id = NULL` (C-4c-7) → `true`, `saleHasActivityCode == false` ; une
    facture TDFN d'exportations seules → `false` ; une facture à TVA séparée → `false` ; un brouillon → champ absent.

## Mutations prescrites (chacune doit faire rougir au moins un test, relevé au Change Log)

- **M1** retirer le contrôle de l'AC-2 → test 2.
- **M2** ne pas exiger l'absence d'activité (refuser toute vente imposable en TDFN) → test 3 (code d'activité) et tests
  existants de `documents_tdfn_e2e.rs`.
- **M3** remplacer `vente_imposable` par « genre `sale` » (ignorer le chiffre) → test 1 et test 3 (exportation).
- **M4** appliquer le refus à `Servi` ou à `NonServi(Received)` → tests 1 et 3.
- **M5** `details` sans `vatCode` ou sans `reason` → test 2.
- **M6** `cas_de_la_forme` sur `avec_code_d_activite` (l'ancienne règle) → tests 4, 5 (i), 6.
- **M7** l'avoir sur `a_un_code_d_activite()` (l'ancienne condition du repli) → test 5 (ii).
- **M8** retirer le filtre de `routes/vat_activities.rs:1080` → test 7.
- **M9** `tva_comprise` vrai pour un code sans catégorie → test 4 et le test d'exportation `:1323-1330` de
  `documents_tdfn_e2e.rs`.
- **M10** retirer le contrôle de l'AC-16 → test 9.
- **M11** appliquer le refus de l'option à `Servi` → tests 8 et 9 (2024).
- **M12** lire le chiffre 220 au lieu de `CHIFFRE_OPTION` (ou ignorer le chiffre) → tests 8 et 9 (ligne 220).
- **M13** laisser `TOUTES` au code 205 de `JEU_SUISSE` → test 8 (jeu) et test 10 (iv).
- **M14** retirer de l'`UPDATE` la condition sur les méthodes ou sur la catégorie → test 10 (ii).
- **M15** ne pas compter `codes_restricted` dans `installed_anything()` → test 11 (audit).
- **M16** `saleVatIncluded` lu sur `a_un_code_d_activite()` → test 12 (code rendu sans activité).

## Dev Notes

### Ce que cette story ne fait pas

- Aucun écran (AC-6 : renvoi à 86-4b) ; aucune migration (C-4c-8) ; aucun changement de `refus_de_ligne` (rang 4
  générique inchangé, C-4c-2). Manuel : les deux phrases de l'AC-19 (86-4b porte le manuel des documents en TDFN, son
  AC-6). `frontend/` : la fixture de test et le type du compte rendu seulement (AC-17, AC-18).
- La proposition de code (`proposer_code`, `vat_lines.rs:296`) et le sélecteur de l'écran : leur filtrage en TDFN
  (vente imposable sans activité, et l'option depuis l'art. 77 al. 2 OTVA) est à 86-3 (AC-3b, décision de
  l'orchestrateur sur Q-4c-3).

### Pièges

- **Le code d'API est celui du rang 4** : `VAT_CODE_NOT_VALID_FOR_METHOD` vient de `CodeRefusTva::NotValidForMethod
  .as_str()` ; ne pas l'écrire en littéral dans `RefusDocumentTva::code()`.
- **Le refus naît dans la validation, pas dans `create_in_tx`** : l'écriture réelle (`invoices.rs:3035-3101`) traite
  tout `VatLineRefused` comme un invariant (seconde passe) ; un refus levé là deviendrait un `500`.
- **`forme_de_la_vente` lit une fois par code** : ajouter `kind`, `rate_category` à la requête existante (`:195-202`),
  sans boucle neuve ; `des_lignes` reste pure.
- **`saleHasActivityCode` ne bouge pas** (C-4c-6) : la route qui le rend lit `a_un_code_d_activite()` ; ne pas la
  brancher sur `tva_comprise`.
- **Aide `common/tva.rs::code`** (`crates/kesh-api/tests/common/tva.rs:200-222`) : elle crée par SQL des codes valides
  pour les trois méthodes sans activité — une vente imposable ainsi créée est exactement l'état refusé. Inventaire
  (inventaire des tests existants à risque, ci-dessous).

### Inventaire des tests existants à risque (point 7, T0)

Relevé à ce commit, **à recompter à T0** :
`grep -rlnE "VatMethod::(NetTaxRate|FlatRate)" crates/kesh-api/tests crates/kesh-db/tests` croisé avec les validations
de facture (`/validate`) et les codes `sale` à catégorie sans `activity_id`.
- Seul `controler_validation` porte le refus : les tests d'écriture manuelle, d'assistant, d'attributs de ligne et de
  recodage en TDFN (`journal_entries_vat_e2e.rs:580-608` `en_tdfn_la_ligne_de_tva_est_refusee`, `:685-704`, `:1194`
  `la_proposition_d_un_code` ; `journal_entries_vat_assistant_e2e.rs:941`, `:1127` ; `journal_entry_line_attributes_e2e.rs:950-975`,
  `:1045-1060` ; `vat_recoding_e2e.rs:843-860` ; `vat_pairing_e2e.rs:1053`, `:1755`) emploient de tels codes **sans
  valider de facture** : non touchés (ils rougiraient tous si le rang 4 générique changeait — c'est l'une des raisons
  de C-4c-2).
- Validations de facture à une date en TDFN convenu : `documents_tdfn_e2e.rs` (codes taxés à activité, exportation sans
  activité, `:138-152` ; le code de la société B, `:1004-1013`, porte une activité) — non touchés ;
  `invoice_vat_codes_e2e.rs:756-790` et `diminutions_codees_e2e.rs:578-600` : années **reçues** ou factures validées en
  effective — non touchés.
- Si T0 trouve un test qui valide en TDFN une facture à code taxé sans activité : le dire au Change Log et le remonter
  avec un code d'activité (le patron de `documents_tdfn_e2e.rs:138`), jamais en affaiblissant l'assertion.

### Modules et taille

`kesh-core` (vat_codes, vat_lines_documents), `kesh-db` (errors, vat_lines, sale_documents_vat, diminutions_tva, credit_notes,
commentaire de invoice_settlements_write), `kesh-api` (errors, routes/vat_codes, routes/vat_activities), `kesh-i18n`
(une clé, quatre locales), `docs/api-external.md` : cinq modules, sous le seuil de la règle de splitting préventif ;
aucune migration.

**Signal de découpage déclaré (C-4c-11)** : le second temps ajoute `kesh-db` `repositories/vat_codes.rs`, `kesh-api`
`routes/invoices.rs`, une seconde clé i18n, le manuel FR et `frontend/` (fixture de test et type) — six modules avec
`frontend/`, au-dessus du seuil de cinq. Par C-0-18, aucune story ne sort plus : la fiche sépare ses deux temps
(AC-1 à AC-15, T0 à T4, tests 1 à 7, M1 à M9 ; puis AC-16 à AC-20, T5 à T9, tests 8 à 12, M10 à M16), chacun avec sa
revue de code complète ; le second part du commit du premier.

### Gates (au dernier commit de code)

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **nextest complète** (la story
touche `crates/kesh-db/` : sans ciblage, `nextest.sh`), gate frontend complet (`front.sh` : les catalogues
`kesh-i18n` changent, la fixture et le type du second temps aussi ; `lint-i18n-ownership` les lit), **aucun E2E** (aucun parcours d'écran ne change ; le parcours du
refus est à 86-4b, AC-6). `scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Revue d'intégration de 86-4a (hors dépôt, dossier des journaux de l'epic), LOW-1 et LOW-2.
- Fiche `86-4a-documents-tdfn-serveur.md` : AC-2, AC-5, AC-12 à AC-15, AC-19 (inventaire des écritures de documents),
  AC-22, C-4a-6, C-4a-13 ; fiche `86-1b-activites-taux-nets-routes.md` : AC-2, C-1-7, C-1-11, C-1-16 ; fiche
  `86-5a1-formulaire-xml-tdfn-serveur.md` : Q-5a-5 ; fiche `86-4b-documents-tdfn-ecran.md` : AC-3, AC-6.
- Registre `epic-86-choix-autonomes.md` : C-3-29 (205 interdite en TDFN, art. 77 al. 2 OTVA), décisions du mainteneur
  sur Q-3-7 (charte, VO7) ; charte d'interface (`origin/main`, VO7) ; entrée « Art. 77 al. 2 OTVA : l'option
  interdite en TDFN — établi par la recherche » (2026-12-19), qui remplace la décision sur Q-4c-1.
- Recherche Q-3-1 (hors dépôt, dossier de l'epic TVA, § 2.4) : art. 77 al. 2 OTVA ; passe P17 de 86-3 (portée au taux
  forfaitaire non fondée, C-4c-10) ; passe P9 de 86-4b (limite de `writeOffNatureHelp`, AC-20).

## Renvoi à 86-4b (texte proposé, à ajouter à sa fiche par l'orchestrateur)

> **AC-x — Le refus « code sans activité » à la validation** (86-4c AC-2, AC-5). Dans le dialogue de validation de la
> fiche de facture (`routes/(app)/invoices/[id]/+page.svelte`), un refus `VAT_CODE_NOT_VALID_FOR_METHOD` dont
> `details.reason === "activity_missing"` se rend selon le rôle (charte VO7, décision du mainteneur sur Q-3-7) :
> l'Administrateur lit le message avec le chemin à noms cliquables (*Paramètres* → `/settings`, *Codes TVA* →
> `/settings/vat-codes`), le code nommé (`details.vatCode`) ; les autres rôles lisent « Demandez à l'administrateur de
> donner une activité au code « { $code } ». », sans chemin ; la notification reprend la phrase du rôle, sans lien.
> Clés neuves en quatre locales, Vitest des deux rôles, capture, E2E du refus (un code taxé sans activité par SQL), et
> une phrase au manuel (section des documents en TDFN).
>
> **AC-y — Le refus de l'option** (86-4c AC-16). Un refus `VAT_CODE_NOT_VALID_FOR_METHOD` dont `details.reason ===
> "option_not_allowed"` se rend par une phrase d'écran propre (clé d'écran, qui nomme le code et donne le remède ; le
> message du serveur ne nomme que la TDFN), la même pour tous les rôles, sans lien (le remède — choisir un code sans
> option — est à la portée de qui saisit la facture), repli sur le message du serveur sans `vatCode` *(annoté le
> 2026-12-19 : reporté ainsi dans 86-4b, AC-9 et C-4b-11, qui remplacent le « message du serveur » d'abord proposé)* ; le numéro et la description de la ligne comme pour les
> autres codes de `REFUS_DE_LIGNE_A_LA_VALIDATION`. Vitest et E2E du refus (un code 205 valide en TDFN, posé par SQL).
>
> **AC-z — L'aide de chaque nature du solde lit `saleVatIncluded`** (86-4c AC-20 ; limite relevée par la passe P9
> de 86-4b). `writeOffNatureHelp` dit « TVA comprise » d'après `saleVatIncluded === true` (et non plus
> `saleHasActivityCode`) : une vente TDFN taxée sans code d'activité (code importé ou restauré) reçoit l'aide juste
> (aucune ligne de TVA n'est corrigée ; la contre-passation se fait TVA comprise, sans code). Vitest des trois cas
> (code d'activité, taxé sans activité, exportations seules).

## Choix autonomes et questions produit

- **C-4c-1** — **Refus porté par un `RefusDocumentTva` à code de rang 4.** *Contexte* : le refus doit nommer le code
  (identifiant et code court) ; `RefusTva` (kesh-core) ne porte ni l'un ni l'autre, et `CodeLu` ne porte pas l'activité.
  *Retenu* : variante `CodeWithoutActivity` de `RefusDocumentTva` (le canal des refus de document, qui porte déjà
  `vatCodeId`), dont le code d'API est celui du rang 4 (`CodeRefusTva::NotValidForMethod.as_str()`) : un seul code de
  refus, aucun champ neuf sur `RefusTva` ni sur `CodeLu` (une quarantaine de constructions de test). *Alternatives* :
  étendre `RefusTva` et `CodeLu` (plus large, mêmes effets) ; un code d'API neuf (écarté par le périmètre). *Réversible*.
- **C-4c-2** — **Documents seulement ; rang 4 générique inchangé.** *Contexte* : le défaut naît de l'écriture TVA
  comprise des documents (`assembler_vente_tdfn`) ; une écriture manuelle écrit ce que l'utilisateur écrit, et le
  formulaire TDFN signale déjà la ligne (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant, 86-5a1). *Retenu* : refus à la
  validation de facture seule. *Alternative* : étendre `refus_de_ligne` (toutes écritures) — change le contrat de
  l'écriture manuelle, de l'assistant, des attributs de ligne et du recodage, et rougit une dizaine de tests dans six
  fichiers (inventaire des Dev Notes) ; à décider par le mainteneur (Q-4c-2). *Réversible*.
- **C-4c-3** — **Ordre** : après la pré-passe des rangs 1 à 7, avant `VAT_CODE_REQUIRED` ; une ligne inconnue, inactive
  ou non valide pour la méthode garde son refus (le rang 4 au sens strict passe avant le cas « sans activité »).
- **C-4c-4** — **Chemin du message** : « Paramètres → Codes TVA », nom de l'écran d'aujourd'hui (carte et lien de
  `/settings`, messages existants), et non « Paramètres → TVA → Codes » de la consigne, qui ne correspond à aucun écran
  de la branche (VO7 : nommer le lieu qui existe) ; relu à T0 ; si 86-2 range les codes sous un onglet *TVA* avant le
  développement, le message suit l'écran.
- **C-4c-5** — **Écran renvoyé à 86-4b** : 86-4b porte déjà les changements de la fiche de facture pour les documents
  en TDFN (dialogue du solde, avis, i18n d'écran, captures, E2E, manuel) et n'est pas développée ; deux stories sur le
  même fichier d'écran au même moment sont à éviter (tableau des fichiers communs), et le périmètre de 86-4c est
  « serveur seul, fiche courte » *(annoté : vrai du premier temps ; le second touche aussi la fixture et le type du
  compte rendu au frontend, et deux phrases du manuel, C-4c-11)*. Jusqu'à 86-4b, le message du serveur s'affiche en texte (il dit « un
  administrateur… », lisible des deux rôles) ; les deux stories sortent dans la même release.
- **C-4c-6** — **`saleHasActivityCode` inchangé.** Le champ garde son sens (une base porte un code d'activité) ; la
  décision de l'avoir et du solde lit `tva_comprise`. Pour la seule vente « TDFN, taxée, sans code d'activité » (code
  importé ou restauré), la phrase du dialogue de solde de 86-4b (AC-3) restera celle de 85-5, qui n'est pas fausse (le
  solde s'écrit sans code et se signale) ; **l'aide de chaque nature** (`writeOffNatureHelp`, « La TVA due est
  corrigée au prorata des taux de la facture. », même condition `saleHasActivityCode === true`) reste, elle, inexacte
  pour cette vente (aucune TVA n'est corrigée, aucune ligne de TVA n'existe) : limite assumée du cas rare, à tracer
  avec Q-4c-3 (issue « l'aide du solde d'une vente TDFN taxée sans code d'activité », ou champ `saleVatIncluded` à
  86-4b si le décideur le veut). *Alternative* : un champ `saleVatIncluded` — un ajout de contrat pour un cas
  rare ; écarté. *Réversible*.
  *(Annoté le 2026-12-19 : l'alternative est retenue par décision du coordinateur — champ `saleVatIncluded`, AC-20 ;
  `saleHasActivityCode` reste inchangé, et l'aide de chaque nature passe à 86-4b sur le champ neuf, « Renvoi à
  86-4b », AC-z.)*
- **C-4c-7** — **Montage des tests de l'avoir et du solde par `UPDATE … activity_id = NULL`** après une validation à
  code d'activité : c'est l'état d'une vente écrite avant le correctif ou d'un code importé, que la validation corrigée
  ne permet plus de produire par l'API ; même patron que les `UPDATE vat_codes` des tests de 85-5.
- **Q-4c-1** — **La vente à option (chiffre 205)** est à catégorie et sans activité possible (86-1b réserve l'activité
  aux ventes sans chiffre) ; le registre la dit **interdite en TDFN** (C-3-29, art. 77 al. 2 OTVA) et le formulaire TDFN
  ne la compte pas (Q-5a-5), mais le jeu suisse la déclare valide pour les trois méthodes. *Réponse retenue* : 86-4c ne
  la refuse pas (le périmètre vise la vente imposable sans chiffre ; le remède « donnez-lui une activité » n'existe pas
  pour elle) ; son avoir et son solde sont couverts par AC-7 (`tva_comprise` lit la catégorie). *Recommandation* :
  ouvrir une issue (« on trace toujours ») pour retirer `net_tax_rate` et `flat_rate` de l'option au jeu suisse, ou la
  refuser à la validation en TDFN.
  *(Annoté le 2026-12-19 : réponse **retirée** — l'art. 77 al. 2 OTVA, établi par la recherche, interdit l'option en
  TDFN ; décision du coordinateur : refus à la validation (AC-16), jeu suisse en méthode effective (AC-17),
  réinstallation qui corrige les installations existantes (AC-18), sans migration ; extension au taux forfaitaire
  selon C-4c-10.)*
- **Q-4c-2** — **Étendre le refus aux écritures manuelles** (rang 4 générique) ? *Réponse retenue* : non (C-4c-2).
  *Recommandation* : au mainteneur, avec l'epic de suite des taux forfaitaires ou 86-9.
- **Q-4c-3** — **La proposition et le sélecteur** offrent encore un tel code en TDFN (la proposition conduit alors au
  refus). *Réponse retenue* : hors périmètre ; le refus dit le remède. *Recommandation* : issue « ne pas proposer une
  vente imposable sans activité en TDFN » (`proposer_code` pour le genre `Vente`, `codeOffertALaMethode` à l'écran).
  *(Annoté le 2026-12-19 : le filtrage est à 86-3 (AC-3b, décision de l'orchestrateur) ; depuis l'art. 77 al. 2 OTVA,
  la vente 205 n'y est plus offerte en TDFN (86-3, `c5bd3a1b4`).)*
- **C-4c-8** — **Sans migration : la réinstallation corrige.** *Contexte* : les installations existantes portent le
  code d'option valide pour les trois méthodes. *Retenu* (décision du coordinateur) : la constante du jeu (AC-17) et
  une seconde exception bornée de la réinstallation (AC-18), sur le modèle de celle des codes retirés ; le geste de
  l'administrateur est écrit au manuel (AC-19), et le refus de l'AC-16 couvre la facture d'ici là, que la base soit
  corrigée ou non. *Alternative* : une migration de données (`UPDATE` du code) — triage P7, rejeu après restauration,
  et une migration de plus dans l'epic ; écartée. *Réversible* (aucun schéma ne bouge).
- **C-4c-9** — **`codesRestricted` n'est pas affiché à l'écran.** Comme `codesRetired` (`+page.svelte:418-442`
  n'affiche que les codes installés et ignorés) ; le code corrigé se voit à la liste des codes (ses méthodes), et
  l'audit le dit. *Alternative* : une ligne de plus au compte rendu de l'écran — un fichier d'écran que 86-2 touche ;
  à 86-9 si le mainteneur le veut. *Réversible*.
- **C-4c-10** — **Le taux forfaitaire, par décision du coordinateur.** L'art. 77 al. 2 OTVA vise la TDFN ; l'extension
  au taux forfaitaire (refus, constante, réinstallation) n'est pas fondée par la recherche Q-3-1 (passe P17 de 86-3) :
  décision du coordinateur, **réversible**, base légale (art. 97 ss OTVA) **à confirmer par le décideur TVA** ; repli
  écrit en tête de la section F. Les taux forfaitaires restent non servis par le formulaire (ex-86-6, epic de suite).
- **C-4c-11** — **Deux temps dans une fiche** (C-0-18) : le signal de découpage est déclaré (Dev Notes, « Modules et
  taille ») ; le second temps a sa revue complète, après celle du premier.

## Notes de version (à assembler à la release)

- ⚠️ **Changement de contrat de l'API** : à la validation d'une facture datée d'une année au taux de la dette fiscale
  nette ou au taux forfaitaire (contre-prestations convenues), une ligne dont le code TVA est une vente imposable sans
  activité est refusée — `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode, reason:
  "activity_missing" }`. Le message nomme le code et dit où lui donner une activité.
- L'avoir ou le solde d'une facture déjà comptabilisée TVA comprise avec un tel code (code repris d'une version
  antérieure, d'une sauvegarde ou d'un import) contre-passe la facture telle qu'elle a été écrite, TVA comprise, sans
  code ; un solde de ce cas hors de la TDFN n'est plus refusé (`409 SALE_VAT_NOT_FOUND`).
- ⚠️ **Changement de contrat de l'API** : l'option pour l'imposition des prestations exclues n'est pas possible au taux
  de la dette fiscale nette (art. 77 al. 2 OTVA ; au taux forfaitaire par décision, à confirmer) — à la validation
  d'une facture d'une telle année, une ligne au code de vente à option (chiffre 205) est refusée, `400
  VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode, reason: "option_not_allowed" }`. Le jeu suisse
  installe désormais `OPTION` pour la seule méthode effective ; **une société existante réinstalle le jeu suisse**
  (*Paramètres → Codes TVA*) : la réinstallation retire ces deux méthodes au code resté tel que le jeu l'avait posé
  et le dit (`codesRestricted`, audit). Aucune migration.
- `GET /invoices/{id}` d'une facture émise : champ `saleVatIncluded` (l'écriture de vente est TVA comprise).

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif ; premier temps seulement (C-4c-11).

### Debug Log References

Journaux hors dépôt, dossier des journaux de l'epic, `e864c/` : `t0-rouge` (tests écrits avant le code), `clippy-1`,
`clippy-2`, `cible-2`, `mut-A` à `mut-D` (mutations), `final` (nextest complète), `final/front-*` (gate frontend).

### Completion Notes List

**Premier temps (AC-1 à AC-15), tête du code `4b43811c6`.**

- **AC-1** : `vat_codes::vente_imposable(kind, form_box)` (kesh-core), appelée par `valider_code` (la variable locale
  devient `imposable`), par `regle_toleree` (`routes/vat_codes.rs`) et par le prédicat de l'AC-4.
- **AC-2, AC-4** : `vat_lines::vente_sans_activite_en_tdfn(&CodeLu, activite, service)` (kesh-core, à côté de
  `code_de_vente_admis`, `match` exhaustif sans `_`) ; `RefusDocumentTva::CodeWithoutActivity { line, vat_code_id,
  vat_code }`, `code()` = `CodeRefusTva::NotValidForMethod.as_str()` ; helper `code_lu_avec_activite_de_la_societe`
  (kesh-db `vat_lines.rs`), dont `code_lu_de_la_societe` est désormais le `map` (une seule lecture) ; dans
  `controler_validation`, la boucle du genre retient `HashMap<i64, (CodeLu, bool, String)>`, relue par le contrôle
  « 3 bis » placé après `pre_passe_par_positions` et avant `VAT_CODE_REQUIRED`.
- **AC-5** : clé `error-vat-line-code-without-activity` (`$line`, `$code`) en quatre locales, rendue par
  `vat_document_refusal` avec `details { line, vatCodeId, vatCode, reason: "activity_missing" }`.
- **AC-6** : aucun fichier de `frontend/` touché (renvoi à 86-4b).
- **AC-7, AC-8** : `FormeVente::Tdfn { tva_comprise, avec_code_d_activite }`, `a_une_tva_comprise()` ;
  `forme_de_la_vente` lit en **une** requête par code `activity_id, kind, rate_category` ; `des_lignes(lignes,
  codes_d_activite, codes_a_categorie)` (code de vente à catégorie = `kind = 'sale'` et `rate_category` posé) ;
  `cas_de_la_forme` range au cas (c) une vente `tva_comprise: true`.
- **AC-9** : l'avoir lit `a_une_tva_comprise()` (`tdfn_tva_comprise`) pour le repli sans code. **AC-10** : le solde
  suit `cas_de_la_forme`, aucun code propre changé (commentaire seul). **AC-11** : formes à TVA séparée, exportations
  TDFN et code d'activité inchangées (tests existants verts).
- **AC-12** : `routes/vat_activities.rs` appelle `m.impot_au_decompte()` ; `grep -rn "NetTaxRate *|\|FlatRate *|"
  crates --include=*.rs` ne rend plus que `vat_codes.rs:155` (le prédicat lui-même).
- **AC-13** : commentaires récrits (`credit_notes.rs`, `invoice_settlements_write.rs`, `diminutions_tva.rs` doc de
  `FormeVente::Tdfn`, `Suite::MiroirSansCode`, `etape_0`, `CasDeLaForme::TdfnHorsBranche`,
  `DecisionDiminution::MiroirSansCode`, commentaire de test `:836` ; `documents_tdfn_e2e.rs` doc du test `:1323`) ;
  `saleHasActivityCode` et la doc de `a_un_code_d_activite()` gardent « code d'activité ». Le commentaire de
  `documents_tdfn_e2e.rs:476` décrit le cas du test (exportations), laissé.
- **AC-14** : `docs/api-external.md` — paragraphe TDFN de la validation (refus, `details`, changement de contrat),
  ligne `VAT_CODE_NOT_VALID_FOR_METHOD` du tableau des erreurs, solde (c) et avoir (c) « à TVA comprise ».
- **AC-15** : tests 1 à 7, mutations M1 à M9 relevées (Change Log).

**Écarts à la fiche.**

- Test 5 (ii) : l'`UPDATE` prescrit (`valid_net_tax_rate = FALSE, valid_flat_rate = FALSE`) viole la contrainte « au
  moins une méthode » pour le code d'activité du montage (`valid_effective` faux) : le test rend aussi
  `valid_effective = TRUE`. Le code reste inutilisable en TDFN (rang 4), le cas visé.
- Test 6 : le solde rend `200`, non `201` (statut existant de la route, comme les tests de 86-4a).
- Test 7 : le test existant (`vat_activities_e2e.rs`, méthode `effective` d'une équivalence inverse) **ne rougissait
  pas** sous M8 (la cible, déjà valide pour `effective`, était refusée par le contrôle suivant, même champ) : une
  assertion sur le message du filtre (« net_tax_rate ou flat_rate ») y est ajoutée.
- Inventaire des tests existants à risque : la nextest complète n'a rien rougi ; aucun test existant ne validait en
  TDFN une facture à code taxé sans activité (aucun remonté).
- E2E : aucun (la fiche n'en prescrit pas : aucun parcours d'écran ne change, AC-6) ; captures : aucune (aucun
  contrôle visible).

**Gates réellement exécutés (premier temps).**

- `cargo fmt --all -- --check` : vert.
- `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy-2` ; `clippy-1` rouge sur
  `doc_lazy_continuation` dans la doc de `controler_validation`, corrigé).
- Nextest ciblée (`cible-2`) : 104 tests, 104 verts.
- **Nextest complète** au commit `4b43811c6` (`final`, profil ci) : **9243 exécutés, 9243 verts**, 31 ignorés.
- **Gate frontend** (`front.sh`, même tête) : check, lint-i18n-ownership, test:unit (**527 fichiers, 9322 tests**),
  build : verts.

**LOW de la revue P1 du premier temps** (`467b8b976`) : LOW-1 (`docs/api-external.md`, liste de la validation),
LOW-2 (it-CH « scelga »), LOW-3 (règle pure `vat_codes::vente_a_categorie`, documentée plus large que
`vente_imposable`, lue par `forme_de_la_vente`, testée), LOW-4 (test `facture_tdfn_ordre_des_refus_sans_activite` :
première de deux lignes fautives ; pré-passe avant le refus).

**Second temps (AC-16 à AC-20, T5b, T6b), dernier commit de code `f66149ef8`.**

- **AC-16** : `vat_lines::option_en_tdfn(&CodeLu, service)` (kesh-core, `match` exhaustif, chiffre lu par
  `CHIFFRE_OPTION`) ; `RefusDocumentTva::OptionNotAllowed { line, vat_code_id, vat_code }` (code du rang 4) ; contrôle
  dans la même boucle « 3 bis » que l'activité manquante (premier refus des deux) ; clé
  `error-vat-line-option-not-allowed` en quatre locales ; `details.reason = "option_not_allowed"`.
- **AC-17** : `OPTION` en `EFF` dans `JEU_SUISSE` ; fixture du frontend alignée.
- **AC-18** : seconde exception de `install_swiss_set_in_tx` (nom, chiffre, catégorie lus sur l'entrée du jeu au
  chiffre `CHIFFRE_OPTION`, `DbError::Invariant` si elle manque) ; `SwissSetReport::codes_restricted`, compté par
  `installed_anything()`, rendu par `to_json` (`codes_restricted` / `codesRestricted`) ; doc « à deux exceptions » ;
  type `SwissSetReport` du frontend et sa maquette (champ non affiché, C-4c-9). Lu au code (T0) : une équivalence
  dont la cible est `OPTION` pour `net_tax_rate` ou `flat_rate` n'est plus proposée après la restriction
  (`equivalent_pour_la_methode` exige `cible.methods.contains(methode)`, `vat_lines_documents.rs:157-170`) ; aucune
  lecture ne la rend en `500` ; rien à ouvrir.
- **AC-19** : manuel FR (`rapports-comptables.tex`) — le paragraphe *Le jeu suisse* dit « deux exceptions » et
  porte la phrase de l'AC-19 ; la note des réglages de départ sort `OPTION` des « autres » (« valable qu'en méthode
  effective, par la loi »). `.tex` seul.
- **AC-20** : `InvoiceResponse::sale_vat_included` (`saleVatIncluded`), posé par `a_une_tva_comprise()`, même présence
  que `saleForm`.
- **T5b** : les lectures d'export `vat_activities::list_by_company` et `vat_net_rates::list_by_company` étaient déjà
  génériques sur l'exécuteur (86-1a) ; test ajouté (`vat_activities_repository.rs`) qui les lit sur une connexion et
  dans une transaction, mêmes résultats que sur le pool.
- **T6b** : aucun écrivain d'audit neuf ; la trace `vat_code.swiss_set_installed` (`trace_swiss_set_in_tx`) passe déjà
  par `NewAuditLogEntry::for_actor(user_id, api_key_id, …)` : rien à changer (règle de la consigne).
- **Docs** : `docs/api-external.md` (refus de l'option, tableau des erreurs, `saleVatIncluded`, réinstallation et
  `codesRestricted`).

**Écarts et tests existants touchés (second temps).**

- Trois tests lisaient au jeu suisse « une vente au taux normal valide en TDFN » — l'ancien `OPTION`
  (`contrepartie_tva_e2e::banque_tdfn_base_seule`, `journal_entries_vat_assistant_e2e::{tdfn_sans_ligne_de_tva,
  le_code_propose_par_equivalence, un_code_de_vente_sur_un_achat_est_refuse_partout}`) : le code se crée désormais
  par SQL (vente imposable sans chiffre, trois méthodes ; helper `code_vente_trois_methodes`), assertions intactes.
  À noter pour 86-3 (filtrage de la proposition en TDFN) : ces montages proposent une vente imposable sans activité.
- Deux comparaisons « réponse du geste = GET » (`invoice_settlement_response_e2e`, `project_reassignment_e2e`)
  retirent aussi `saleVatIncluded`, rendu par le détail seul (comme `saleForm`).
- Test 11 vit dans `documents_tdfn_e2e.rs` (montage TDFN disponible) et passe par la route ; le test 10 est au dépôt
  (`vat_codes_repository.rs`).
- Test 8 (kesh-core) écrit avec son code (non constaté rouge avant) ; sa sensibilité est prouvée par M11, M12, M13.

**Gates réellement exécutés (second temps).**

- fmt : vert. clippy (`clippy-t2`, puis `clippy-t2b` après les réparations) : verts.
- Nextest ciblées : `t2-low` 28/28, `t2-cible` 106/106, `t2-repare` 91/91.
- Mutations (`mut-E` à `mut-G`) : M10 à M16 et les deux mutations de la LOW-4 rougissent (détail au Change Log).
- Nextest complète au commit `e97e167b5` (`final-t2`) : 9252 exécutés, **11 rouges** (tests existants ci-dessus),
  réparés ; **nextest complète au dernier commit de code `f66149ef8` (`final-t2b`) : 9252 exécutés, 9252 verts**, 31
  ignorés.
- **Gate frontend** (`front.sh 4c final-t2`, au commit `e97e167b5`, aucun fichier du frontend ni des catalogues changé
  depuis) : check, lint-i18n-ownership, test:unit (527 fichiers, 9322 tests), build : verts.
- E2E : aucun (aucun écran ne change : type et fixture seulement) ; captures : aucune.

### File List

- `crates/kesh-core/src/accounting/vat_codes.rs`
- `crates/kesh-core/src/accounting/vat_lines_documents.rs`
- `crates/kesh-core/src/accounting/vat_lines_documents_tests.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/vat_lines.rs`
- `crates/kesh-db/src/repositories/sale_documents_vat.rs`
- `crates/kesh-db/src/repositories/diminutions_tva.rs`
- `crates/kesh-db/src/repositories/credit_notes.rs`
- `crates/kesh-db/src/repositories/invoice_settlements_write.rs`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/routes/vat_codes.rs`
- `crates/kesh-api/src/routes/vat_activities.rs`
- `crates/kesh-api/tests/documents_tdfn_e2e.rs`
- `crates/kesh-api/tests/vat_activities_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/api-external.md`
- `_bmad-output/implementation-artifacts/86-4c-ligne-taxee-sans-activite.md`
- Second temps : `crates/kesh-api/src/routes/invoices.rs`, `crates/kesh-db/src/repositories/vat_codes.rs`,
  `crates/kesh-db/tests/vat_codes_repository.rs`, `crates/kesh-db/tests/vat_activities_repository.rs`,
  `crates/kesh-api/tests/common/tva_contrepartie.rs`, `crates/kesh-api/tests/contrepartie_tva_e2e.rs`,
  `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`, `crates/kesh-api/tests/invoice_settlement_response_e2e.rs`,
  `crates/kesh-api/tests/project_reassignment_e2e.rs`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `frontend/src/lib/features/vat-codes/jeu-suisse.test-helper.ts`, `frontend/src/lib/features/vat-codes/vat-codes.types.ts`,
  `frontend/src/routes/(app)/settings/vat-codes/vat-codes-page.test.ts` ; et, de nouveau, les fichiers du premier temps
  `vat_codes.rs` et `vat_lines_documents.rs` (+ tests) de kesh-core, `errors.rs` et `sale_documents_vat.rs`,
  `diminutions_tva.rs` de kesh-db, `errors.rs` de kesh-api, `documents_tdfn_e2e.rs`, les quatre catalogues.

## Change Log

- 2026-12-19 — Fiche créée (`drafted`) depuis la revue d'intégration de 86-4a (LOW-1, LOW-2) et la décision du
  coordinateur (option (a)). Lu au code (tête 4e68ee65b) : le repli de l'avoir d'une vente « TDFN, taxée, sans code
  d'activité » écrit la créance et le produit hors taxe sans ligne de TVA (`vat_lines` vide) — et non une TVA débitée,
  comme le disait le rapport ; le solde hors TDFN rend `409 SALE_VAT_NOT_FOUND` (par lecture, à confirmer à T0) ;
  l'écran existant ne rend pas le chemin cliquable (renvoi à 86-4b, C-4c-5). Choix C-4c-1 à C-4c-7, questions Q-4c-1 à
  Q-4c-3. Validation P1 complète à faire.
- 2026-12-19 — **Validation P1 (passe ciblée, modèle B)**, décompte CRITICAL/HIGH/MEDIUM/LOW **0/0/1/6** ; statut
  maintenu `drafted` (un MEDIUM : une passe de plus suivra). Passe complète de la fiche neuve contre le code de la
  branche (86-1a, 86-1b, 86-4a fusionnées). Confirmé au code, ligne lue : le défaut de l'avoir (`expected_vat` vide en
  forme TDFN, `credit_notes.rs:722-735` ; `repli()` `:1038`, crédit de la créance et débit du produit hors taxe, aucune
  ligne de TVA), le solde hors TDFN (`expected_vat` = TVA du pied, `sale_vat_lines` avalée `:933`, appariement vide,
  `not_found()`), le rang 4 qui ne lit pas l'activité (`vat_lines.rs:636-639`), `vente_imposable` en variable locale
  (`vat_codes.rs:459`), le seul `matches!` hors `impot_au_decompte` (`vat_activities.rs:1080`), l'exportation 220 hors
  refus (`vente_imposable` faux dès qu'un chiffre est posé), la seconde passe de `invoices.rs:3088` (invariant), le
  renvoi d'écran (`+page.svelte` : `err.message` en texte, `REFUS_DE_LIGNE_A_LA_VALIDATION`), les décomptes (quinze AC,
  sept tests, neuf mutations, douze stories de l'epic).
  - **MEDIUM-1** — l'AC-4 disait lire l'activité « dans la même lecture que le code », mais la boucle du genre appelle
    `code_lu_de_la_societe` (`vat_lines.rs:395`), qui jette le `VatCode` : l'`activity_id` n'y est pas. Remède : helper
    `code_lu_avec_activite_de_la_societe`, table `HashMap<i64, bool>` relue après la pré-passe (AC-4, T2, Modules).
  - **LOW-1** — « AC-17 » cité trois fois (T0, Pièges, titre des Dev Notes) alors que la fiche n'a que quinze AC :
    renommé « Inventaire des tests existants à risque ». **LOW-2** — lignes citées décalées (`controler_validation`
    `:651-717`, pré-passe `:673-689`, `VAT_CODE_REQUIRED` `:690-716`, `regle_toleree` `:520-541`) : corrigées.
    **LOW-3** — AC-13 ne couvrait pas les commentaires « à code d'activité » (`diminutions_tva.rs:121-125`, `:284`,
    `:335`, `:381`, `:389`, `:443` ; `credit_notes.rs:746-749` ; `invoice_settlements_write.rs:779`) : relevé par la
    valeur ajouté. **LOW-4** — AC-14 ne nommait que la section de la validation : ajoutés la ligne du tableau des
    erreurs (`docs/api-external.md:3703`, « Idem… » sans `reason`) et les phrases `:918-919`, `:935-941`. **LOW-5** —
    C-4c-6 disait la phrase du dialogue de solde « pas fausse » sans citer l'aide de chaque nature
    (`writeOffNatureHelp`), inexacte pour cette vente : limite nommée, à tracer avec Q-4c-3. **LOW-6** — AC-5 :
    noms d'écran de-CH, it-CH, en-CH et apostrophe typographique du catalogue précisés ; AC-7 : sites de
    `des_lignes` (`:207`, `:704`, tests) et lecture par le `pool` nommés.
  - Décompte relu à la source après remédiation : 15 AC, 7 tests, 9 mutations, les valeurs `AC-17`, `:649-711`,
    `:673-690`, `:691-711`, `:514-540` n'existent plus dans la fiche hors la présente entrée (grep de la valeur). Copies signalées dans d'autres
    fiches, non modifiées : 86-4b AC-3 (phrase et aide du dialogue de solde, `saleHasActivityCode`, `:131-150`, `:309`,
    `:382`), et le renvoi « Renvoi à 86-4b » de cette fiche, que l'orchestrateur n'a pas encore reporté à 86-4b.
- 2026-12-19 — **Validation P2 (passe ciblée, modèle A)**, lentille unique sur la remédiation P1 (`ab270c4af`) ;
  décompte CRITICAL/HIGH/MEDIUM/LOW **0/0/1/0** ; statut maintenu `drafted` (un MEDIUM : une passe de plus suivra).
  - **MEDIUM-1** — le helper de la P1 rendait `(CodeLu, bool)` et la table ne retenait que `HashMap<i64, bool>` : le
    contrôle de l'AC-2 n'y trouvait ni le `&CodeLu` que le prédicat `vente_sans_activite_en_tdfn` exige, ni le code
    court de `details.vatCode` (`CodeLu` ne le porte pas, `kesh-core` `vat_lines.rs:124-146`) — d'où une seconde
    lecture que la même phrase interdisait. Remède (AC-4) : le helper rend `(CodeLu, bool, String)`, la table
    `HashMap<i64, (CodeLu, bool, String)>`.
  - Confirmé au code, ligne lue : `lire_code` privé (`vat_lines.rs:246`), `code_lu_de_la_societe` (`:395`, autres
    appelants inchangés : `products.rs:85`, `sale_documents_vat.rs:771`, `diminutions_tva.rs:587`,
    `supplier_documents_vat.rs:266`, `:470`, `:635`), boucle du genre `sale_documents_vat.rs:659-672`, `service` connu
    avant elle (`:658`), pré-passe `:673-689` (rang 1 sur toute ligne chiffrée codée), `VAT_CODE_REQUIRED` `:690-716`,
    `regle_toleree` `vat_codes.rs:520-541`, sites de `des_lignes` (`diminutions_tva.rs:207`, `:704`, `:743-770`),
    `forme_de_l_ecriture_de_vente` (`:214`, passe par `forme_de_la_vente`), commentaires « à code d'activité »
    (`:121-125`, `:284`, `:335`, `:381`, `:389`, `:443`, `credit_notes.rs:748`, `invoice_settlements_write.rs:779`),
    `docs/api-external.md` `:918-919`, `:935-941`, `:3703`, noms d'écran des quatre catalogues
    (`error-vat-rate-not-valid-at-date`), lien `/settings/vat-codes` (`+page.svelte:1434-1435`). Les LOW de la P1 sont
    justes. Valeur grepée : `(CodeLu, bool)>` et `HashMap<i64, bool>` ne subsistent dans la fiche que dans l'entrée P1 ;
    le helper n'est cité dans aucune autre fiche.
- 2026-12-19 — **Art. 77 al. 2 OTVA, jeu suisse (a)+(b), champ de l'écran (décisions du coordinateur)** ; statut
  `drafted` (le second temps n'a passé aucune validation). La réponse Q-4c-1 et la décision « l'option n'est pas
  interdite » sont retirées : l'art. 77 al. 2 OTVA interdit d'opter en TDFN (établi par la recherche Q-3-1, § 2.4).
  Section F neuve : AC-16 (refus de l'option, même code que l'activité manquante, `reason: "option_not_allowed"`,
  chiffre lu par `CHIFFRE_OPTION`, clé `error-vat-line-option-not-allowed`), AC-17 (le code à option de `JEU_SUISSE`
  en `EFF`, recompte des dépendances relevé), AC-18 (seconde exception de `install_swiss_set_in_tx` sur le modèle de
  celle des codes retirés, `vat_codes.rs:614-620`, `:669-672` ; `codesRestricted` au compte rendu et à l'audit ; sans
  migration), AC-19 (phrase du manuel FR), AC-20 (`saleVatIncluded` au `GET` de la facture) ; T5 à T9, tests 8 à 12,
  mutations M10 à M16 ; « Renvoi à 86-4b » complété (AC-y, AC-z) ; C-4c-6, Q-4c-1, Q-4c-3 annotés ; C-4c-8 à C-4c-11
  neufs. Portée au taux forfaitaire : **décision du coordinateur**, réversible, base légale (art. 97 ss OTVA) à
  confirmer par le décideur TVA (C-4c-10, relevé de la passe P17 de 86-3). Signal de découpage déclaré (six modules
  avec `frontend/`) : deux temps, chacun sa revue complète (C-4c-11, C-0-18). Lignes citées relues à ce commit
  (`vat_codes.rs:610-618` du cœur, `repositories/vat_codes.rs:541-545`, `:599-627`, `:628`, `:657-686`,
  `invoices.rs:402-411`, `:593`, `:1042-1045`, `vat_form.rs:64`, `vat_lines_documents.rs:168`,
  `docs/api-external.md:943-945`, `:2553-2574`, `rapports-comptables.tex:848-853`, fixture `:24`). Décompte relu à la
  source : 20 AC, 12 tests, 16 mutations. Fichier d'epic et registre alignés. Une validation complète du second temps
  suivra.
- 2026-12-19 — **Validation P3 (passe ciblée, modèle B)**, lentille unique sur la remédiation `9d9eec66b`, passe
  complète de la fiche entière ; décompte CRITICAL/HIGH/MEDIUM/LOW **0/0/1/4** ; statut maintenu `drafted` (un
  MEDIUM : une passe de plus suivra).
  - **MEDIUM-1** — l'AC-17 disait le manuel « inchangé hors l'AC-19 » après avoir relu `rapports-comptables.tex:853`
    seul ; or `:905-910` dit les méthodes de chaque code (« la méthode effective seule pour … ; les trois méthodes pour
    les autres », `OPTION` étant des « autres ») : faux dès l'AC-17, et l'AC-19 ne le touchait pas. Remède : AC-17, AC-19,
    T8.
  - **LOW-1** — AC-16 ne disait pas que, le code corrigé (installation neuve ou réinstallation), la ligne 205 en TDFN
    est refusée par le rang 4 générique, sans `reason` : écrit à l'AC-16, au test 11. **LOW-2** — `vente_imposable`
    est à `vat_codes.rs:459` (non `:460`) : corrigé. **LOW-3** — chemin complet de `vat-codes-page.test.ts`
    (`frontend/src/routes/(app)/settings/vat-codes/`) donné à l'AC-18 ; T0 recompte les sites du compte rendu
    (`codes_retired`). **LOW-4** — C-4c-5 (« serveur seul, fiche courte ») annoté : vrai du premier temps seulement.
  - Confirmé au code, ligne lue : `JEU_SUISSE` `OPTION` `Some(205)`, `TOUTES` (`vat_codes.rs:610-618`), `EFF`/`TOUTES`
    (`:569-570`) ; `CHIFFRE_OPTION` (`vat_form.rs:64`) ; `valider_code` (`:459-471`, `EFF` ne déclenche pas
    `ActivityRequired`) ; `install_swiss_set_in_tx` (`repositories/vat_codes.rs:628`, boucle `:658-686`, `UPDATE` `:669-672`,
    doc `:614-620`), `installed_anything()` (`:541-545`), `to_json` (`:549`), `trace` gardée par `installed_anything`
    (`:748`) ; colonnes `valid_effective`, `valid_net_tax_rate`, `valid_flat_rate` et `CHECK` (au moins une méthode,
    `20261203000001_vat_codes.sql:52-73`) : retirer deux méthodes laisse `valid_effective` ; aucune migration (P1-P8), la
    règle « non modifié » reprend celle de l'exception existante (forme exacte) ; `controler_validation`
    (`sale_documents_vat.rs:651`, boucle du genre `:660`, pré-passe `:689`, `VAT_CODE_REQUIRED` `:690`) ; `ServiParTdfn`
    (`vat_lines_documents.rs:168`, ne porte pas la méthode : repli C-4c-10 juste) ; `FormeVente`/`cas_de_la_forme`
    (`diminutions_tva.rs:121`, `:398`) ; `sale_form`/`sale_has_activity_code` (`invoices.rs:402-411`, `:1042-1045`, `:593`) ;
    `routes/vat_activities.rs:1080` ; `vat_defaults.rs` (unicité par genre, chiffre, catégorie : `OPTION` sans effet) ;
    sites de l'API (`api-external.md` `:943-945`, `:2553-2574`, `:918-919`, `:935-941`, `:3703`).
  - Décompte relu à la source : 20 AC, 12 tests, 16 mutations. Valeurs grepées : `:460`, `inchangé hors l'AC-19`, `les
    trois méthodes pour les autres`. Copies signalées dans d'autres fiches, non modifiées (valent à leur date) :
    86-5a1 Q-5a-5 (`:1055`, `OPTION` valide pour les trois méthodes), 86-1b (`:502`, `OPTION` 205, toutes méthodes).
- 2026-12-19 — **Validation P4 (passe ciblée, modèle A)**, lentille unique sur la remédiation P3 (`4c151ad0e`) ;
  décompte CRITICAL/HIGH/MEDIUM/LOW **0/0/1/4** ; statut maintenu `drafted` (un MEDIUM : une passe de plus suivra).
  - **MEDIUM-1** — l'AC-19 de la P3 faisait entrer `OPTION` dans la liste des méthodes de la note « À confirmer avec
    votre fiduciaire : des réglages de départ » (`rapports-comptables.tex:904-914`), qui dit ces méthodes « réglages de
    départ que l'administrateur peut modifier […], non une lecture de la loi » : faux pour `OPTION`, dont la méthode
    effective seule suit l'art. 77 al. 2 OTVA et dont le refus (AC-16) vaut même si un administrateur rend une autre
    méthode au code (`valider_code`, `vat_codes.rs:459-471`, ne l'en empêche pas : 205 n'est pas une vente imposable).
    La P3 situait aussi la phrase « dans le même paragraphe » : elle est dans la note, après le paragraphe. Remède :
    AC-19 (`OPTION` hors des réglages de départ, incise qui renvoie à la loi), AC-17, T8.
  - **LOW-1** — AC-16 : « tant que le code porte encore les trois méthodes » → « tant que le code reste valide pour la
    méthode de l'année » (le rang 4 lit la seule méthode de l'année ; un code à qui l'on n'a retiré que `flat_rate`
    garde `option_not_allowed` en TDFN). **LOW-2** — la valeur « une phrase » du manuel survivait à la P3 (Dev Notes
    « la seule phrase de l'AC-19 », C-4c-5 « une phrase du manuel ») : « deux phrases ». **LOW-3** — test 11 : la
    facture en TDFN de `vat_codes_e2e.rs` n'avait pas de montage (année TDFN, ligne 1 à code d'activité, sans quoi
    `details.line` ne vaut pas 2) : montage du test 9 nommé. **LOW-4** — relevé de T0 sur `codes_retired` incomplet :
    `vat_codes_e2e.rs:1762`, `:1769`, `docs/api-external.md:2571` ajoutés ; aucun site ne compare la structure entière.
  - Confirmé au code, ligne lue : rang 4 d'un document par `pre_passe_par_positions` (`sale_documents_vat.rs:689`,
    `vat_lines.rs:424-465`), avant tout contrôle de l'AC-16 ; refus `VatLineRefused` rendu `details { line }` seul,
    `reason` réservé au rang 3 (`kesh-api/src/errors.rs:2252-2290`) — le LOW-1 de la P3 est juste ; `vente_imposable`
    `vat_codes.rs:459` ; `JEU_SUISSE` : seul `OPTION` porte `TOUTES` parmi les ventes à catégorie (`:569-660`) ;
    `vat-codes-page.test.ts:223` sous `frontend/src/routes/(app)/settings/vat-codes/` ; note du manuel `:904-914`,
    phrase `:908`.
  - Décompte relu à la source : 20 AC, 12 tests, 16 mutations. Valeurs grepées : `porte encore les trois méthodes`,
    `seule phrase de l'AC-19`, `une phrase du manuel`, `même paragraphe` : aucune hors les entrées datées. Copie
    signalée, non modifiée : fichier d'epic (`epic-86-tdfn-taux-forfaitaires.md:176`, « une phrase au manuel »).
  - **LOW-5** (signalé pendant la passe, L2 de la P11 de 86-4b) — l'AC-16 (`:236`) et le renvoi AC-y disaient que
    86-4b rend `option_not_allowed` par le message du serveur ; 86-4b a retenu une phrase d'écran propre (AC-9,
    C-4b-11 : le message du serveur ne nomme que la TDFN). Les deux phrases alignées ; le refus sans `reason` (code
    corrigé) reste rendu par le message du serveur. Décompte de la passe porté à **0/0/1/5**. Relevé, non corrigé (hors
    de la lentille, venu de `9d9eec66b`) : le message français de l'AC-16 ne nomme que la TDFN alors que le refus vaut
    au taux forfaitaire (C-4c-10).
- 2026-12-19 — **Validation P5 (passe ciblée, modèle B)**, lentille unique sur la remédiation P4 (`64dc8c11b`) et
  l'alignement `f6e2aef6f` (AC-16, renvoi AC-y) ; décompte CRITICAL/HIGH/MEDIUM/LOW **0/0/0/1** ; statut
  `ready-for-dev` (rien au-dessus de LOW).
  - Relu au code et à la fiche, juste : OPTION hors des « réglages de départ » (AC-19, AC-17, T8) ; « deux phrases »
    (Dev Notes, C-4c-5) ; « reste valide pour la méthode de l'année » (AC-16) ; montage du test 11 ; relevé T0 de
    `codes_retired` ; l'alignement AC-16 / AC-y sur 86-4b (AC-9, C-4b-11, l. 326-335) : le refus à `reason` est rendu par
    la phrase d'écran, le refus du rang 4 (sans `reason`) par le message du serveur, comme 86-4b le dit. Aucune valeur
    périmée trouvée par grep (`porte encore`, `seule phrase`, `une phrase du manuel`).
  - **LOW-1** — le message français de l'AC-16 ne nommait que la TDFN alors que le refus vaut aussi au taux
    forfaitaire (C-4c-10, relevé de la P4) : « ni sous celle des taux forfaitaires » ajouté, avec le repli si C-4c-10
    n'est pas confirmé ; les autres locales suivent le même patron (AC-16). Corrigé aussi hors fiche : fichier d'epic,
    « une phrase au manuel » → « deux phrases au manuel ».
  - Copie signalée, non modifiée : 86-4b C-4b-11 et AC-9 disent que le message du serveur « ne nomme que la TDFN » ;
    avec ce message élargi le motif n'est plus exact (la phrase d'écran reste justifiée : code nommé, remède) — à
    l'orchestrateur.
  - Décompte relu à la source : 20 AC, 12 tests, 16 mutations.
- 2026-12-19 — **Développement du premier temps** (AC-1 à AC-15, T0 à T4), code `4b43811c6` ; statut `review` pour le
  premier temps (C-4c-11 : le second temps attend la clôture de sa revue).
  - **Étape 0 (T0), lignes relues sur la tête `e0a655232`** : `controler_validation` (`sale_documents_vat.rs:651-717`,
    `service` connu avant la boucle du genre `:658-672`, pré-passe `:673-689`, `VAT_CODE_REQUIRED` `:690-716`) ;
    `code_lu_de_la_societe` (`vat_lines.rs:395-401`) sur `lire_code` privé (`:246-258`) ; `vente_imposable` locale
    (`vat_codes.rs:459`) ; `regle_toleree` (`routes/vat_codes.rs:520-541`) ; `impot_au_decompte`
    (`vat_codes.rs:146-157`) et le seul autre `matches!` (`routes/vat_activities.rs:1080`) ; `FormeVente`
    (`diminutions_tva.rs:121-176`), `forme_de_la_vente` (`:183-212`), `cas_de_la_forme` (`:398-419`) ; l'avoir
    (`credit_notes.rs:715-760`, `:990-1105`) ; le solde (`invoice_settlements_write.rs:770-797`) ; le rendu des refus
    (`kesh-api/src/errors.rs:2496-2680`) ; le lien `/settings/vat-codes` (`settings/+page.svelte:1434-1435`, C-4c-4
    juste) ; noms d'écran des catalogues (`error-vat-rate-not-valid-at-date`, quatre locales). Sites recomptés :
    `a_un_code_d_activite\|avec_code_d_activite` hors tests — `invoices.rs:1044`, `diminutions_tva.rs` (doc, méthode,
    `des_lignes`, `cas_de_la_forme`), `credit_notes.rs:999` ; `vente_imposable` — `vat_codes.rs:459-469` et le test
    `:1063`. Inventaire des tests à risque : 18 fichiers de test nomment `VatMethod::NetTaxRate|FlatRate` ; aucun ne
    valide en TDFN convenu une facture à code taxé sans activité (confirmé par la nextest complète). Rapports et
    registres relus : aucune entrée de `issues-a-ouvrir.md`, `REPRISE.md` ni `reprises-croisees.md` ne vise 86-4c ;
    `REPRISE-journal.md` (entrées du 2026-12-19, création à P5) et le registre (section 86-4c, décisions « Art. 77 al. 2
    OTVA ») concordent avec la fiche ; fichier d'epic (noms partagés `activity_missing`, `option_not_allowed`,
    `codesRestricted`, `saleVatIncluded`, l. 151-155) : la fiche les suit. Aucune contradiction avec une décision C-0-*.
  - **Tests rouges avant le code** (`t0-rouge`, tests e2e 2, 3, 5-6) : test 2 rouge (`200` au lieu de `400`, la
    facture se validait) ; **test 6 : `409 SALE_VAT_NOT_FOUND` constaté** (`details.expected = [{ rate: "8.10",
    amount: "8.10" }]`), comme la fiche l'attendait par lecture ; test 3 vert (non-régression). Les tests unitaires
    de kesh-core et kesh-db (tests 1 et 4) ne compilaient pas sans le code (fonctions et champ absents).
  - **Mutations** (chacune appliquée par l'outil d'édition, puis retirée ; journaux `mut-A` à `mut-D`) : M1 (contrôle
    retiré) → test 2 ; M2 (activité non exigée) → tests 1, 2 et 3, et dix tests existants de `documents_tdfn_e2e.rs` (M2 et M9 lancées
    ensemble, `mut-C` : le onzième rouge de ce fichier, le test d'exportation, est celui de M9) ;
    M3 (genre seul) → tests 1 et 3 ; M4 (refus aussi en `Servi`) → tests 1 et 3, et trois tests existants ; M5
    (`details` sans `reason`) → test 2 ; M6 (`cas_de_la_forme` sur `avec_code_d_activite`) → tests 4 et 5-6 ; M7
    (avoir sur `a_un_code_d_activite()`) → test 5 (ii) (créance créditée HT 100 au lieu de 108.10) ; M8 (filtre
    retiré) → test 7 **après ajout** d'une assertion sur le message (le test existant restait vert) ; M9
    (`tva_comprise` toujours vrai) → test 4, et le test d'exportation `avoir_tdfn_sans_activite_miroir_non_recoupe_se_replie`
    (`409 SALE_VAT_NOT_FOUND`) et les tests des étapes 0 à 3.
  - **Gates** : fmt vert ; clippy vert (2ᵉ passage) ; nextest ciblée 104/104 ; **nextest complète 9243/9243** (31
    ignorés) ; **gate frontend vert** (527 fichiers, 9322 tests ; check, lint-i18n-ownership, build). Aucun E2E
    (aucun parcours d'écran), aucune capture (aucun contrôle visible).
  - **Écarts** : test 5 (ii) rend aussi `valid_effective = TRUE` (contrainte « au moins une méthode ») ; le solde
    rend `200` ; une assertion de message ajoutée au test 7. Détail au Dev Agent Record.
  - **Ajouts au second temps reçus du coordinateur** (2026-12-19, consigne commune de l'Epic 110, stories 110-5 et
    110-2, hors dépôt) : lectures d'export de `vat_activities` et `vat_net_rates` sur exécuteur générique, avec un test
    sur une connexion (T5b) ; tout écrivain d'audit neuf sur `Acteur` (T6b, cas de `codes_restricted`). Écrits aux
    Tâches ; non faits au premier temps, qui n'écrit aucune lecture d'export ni aucun écrivain d'audit.
  - Décompte relu à la source : 20 AC, 12 tests, 16 mutations ; premier temps : tests 1 à 7 écrits (1 : deux tests
    unitaires ; 2, 3, 5-6 : trois tests e2e ; 4 : un test du module ; 7 : une assertion ajoutée), M1 à M9 relevées.
- 2026-12-19 — **Revue de code P1 du premier temps** (modèle B, passe complète, rapport hors dépôt) : 0/0/0/4, close ;
  les quatre LOW corrigés au premier commit du second temps, `467b8b976` (LOW-1 liste de la validation de l'API ;
  LOW-2 it-CH « scelga » ; LOW-3 `vente_a_categorie`, règle pure de kesh-core ; LOW-4 test de l'ordre des refus).
  Mutations de la LOW-4 relevées : « dernière ligne » (`.rev()`) → `facture_tdfn_ordre_des_refus_sans_activite`
  (ligne 3 au lieu de 2, `mut-F`) ; « contrôle avant la pré-passe » → le même test (`activity_missing` ligne 1 au lieu de
  `VAT_CODE_INACTIVE` ligne 2, `mut-G`).
- 2026-12-19 — **Développement du second temps** (AC-16 à AC-20, T5 à T9, T5b, T6b), commits `e97e167b5` (code, tests,
  docs, manuel, frontend) et `f66149ef8` (tests existants alignés) ; statut `review` (second temps).
  - **Étape 0, lignes relues sur `467b8b976`** : `JEU_SUISSE` (`vat_codes.rs:631-643`, `OPTION` `Some(205)`
    `TOUTES`) ; `CHIFFRE_OPTION` (`vat_form.rs:64`) ; `install_swiss_set_in_tx` et sa première exception
    (`repositories/vat_codes.rs:604-700`), `SwissSetReport` (`:524-611`), `trace_swiss_set_in_tx` (`:770-795`,
    `for_actor` : T6b sans objet) ; `InvoiceResponse` (`invoices.rs:398-416`, `:593-600`, `:1045-1052`) ; lectures
    d'export (`exports/global.rs:470-476` → `vat_activities::list_by_company` `:42-63`, `vat_net_rates::list_by_company`
    `:95-111`, déjà génériques) ; équivalences (`vat_lines_documents.rs:157-170`, `vat_lines.rs:317-356`) ; fixture
    (`jeu-suisse.test-helper.ts:24`), type (`vat-codes.types.ts:106-113`), maquette (`vat-codes-page.test.ts:223`) ;
    manuel (`rapports-comptables.tex:848-914`) ; sites `\b205\b` des tests (`xml_tva.rs:358` : écritures, non des
    factures ; `vat_codes_e2e.rs:592`, `:780` : règles du code) — aucun ne valide de facture en TDFN.
    Consigne de l'Epic 110 relue (hors dépôt) : 110-5 et « Signature arrêtée » de 110-2.
  - **Mutations** (outil d'édition, puis retirées ; `mut-E` à `mut-G`) : M10 (contrôle retiré) → test 9 ; M11 (refus
    aussi en `Servi`) → test 8 et test 9 (2024) ; M12 (chiffre 220) → test 8, test 9 et les tests d'exportation de
    `documents_tdfn_e2e.rs` ; M13 (`TOUTES`) → test 8 (jeu), test 10 (iv), test 11 et
    `installation_puis_second_appel` ; M14 (conditions de méthode et de catégorie retirées) → test 10 (ii), et (iv) (l'installation neuve se restreint
    aussitôt), avec `installation_puis_second_appel` et `l_installation_retire_les_anciens_codes_d_acquisition` ;
    M15 (`codes_restricted` hors de `installed_anything()`) → test 10 (i) (`vat_codes_repository.rs`, l'assertion
    « la correction seule s'inscrit ») — dans `mut-G`, le test 11 rougissait déjà par M12, sa ligne d'audit n'a pas
    été isolée ; M16 (`a_un_code_d_activite()`) → test 12 (code rendu sans activité).
  - **Gates** : fmt et clippy verts ; nextest complète à `e97e167b5` : 9252, 11 rouges (tests existants qui lisaient
    l'ancien `OPTION` ou comparaient la réponse d'un geste au GET) — réparés en `f66149ef8` ; **nextest complète à
    `f66149ef8` : 9252/9252** (31 ignorés) ; gate frontend vert à `e97e167b5` (527 fichiers, 9322 tests ; frontend et
    catalogues inchangés depuis). Aucun E2E, aucune capture (aucun écran ne change).
  - Décompte relu à la source : 20 AC, 12 tests, 16 mutations ; second temps : tests 8 (deux tests kesh-core), 9, 11,
    12 (trois tests e2e), 10 (deux tests du dépôt), T5b (un bloc dans un test existant), M10 à M16 relevées.
- 2026-12-20 — **Revue de code P2** (passe complète, modèle A ; second temps et LOW du premier) : décompte
  CRITICAL/HIGH/MEDIUM/LOW **0/0/1/4**. Prémisses relues au code avant correction :
  - **M-1, corrigé** — `rapports-comptables.tex:881-884`, `:915` attribuaient à la loi l'exclusion de l'option au taux
    forfaitaire, que C-4c-10 dit non fondée (`docs/api-external.md` le disait juste). Le manuel dit maintenant « que Kesh
    ne lui admet plus », « (art. 77 al. 2 OTVA) ; Kesh l'écarte aussi sous celle des taux forfaitaires, point à
    confirmer avec votre fiduciaire », « par la loi pour la TDFN et, au taux forfaitaire, à confirmer » ; AC-19
    annotée. Valeur grepée (« que la loi lui refuse », « par la loi », « et sous celle des taux forfaitaires,
    l'option ») : le commentaire de `JEU_SUISSE` (kesh-core) qui disait « par la loi » est aligné ; aucune autre copie
    (catalogues, API, autres manuels). Texte sans test automatisé (le `.tex` n'en a pas). *(Annoté le 2026-12-20,
    revue de code P3 : « aucune autre copie (API) » était inexact — le grep avait porté la formulation et non la
    valeur « art. 77 al. 2 OTVA » ; il restait `docs/api-external.md:2586`, `repositories/vat_codes.rs:535`, `:630`,
    `:706` et la fixture du frontend, alignés en P3.)*
  - **L-1, corrigé** — `docs/api-external.md:919-921` : la liste de la validation cite aussi `option_not_allowed`.
  - **L-2, corrigé** — doc-comment de `POST /vat-codes/swiss-set` (`routes/vat_codes.rs:1238-1240`) : deux exceptions,
    audit « si quelque chose est installé, retiré ou restreint ».
  - **L-3, corrigé** — test 10 (ii) : deux formes de plus (méthode effective retirée ; TDFN retirée, forfait coché).
    Mutations relevées : `valid_effective = TRUE` retiré de l'`UPDATE` → `CheckConstraintViolation
    (chk_vat_codes_methods)`, réinstallation en échec (`p2-mut-eff`) ; `valid_net_tax_rate = TRUE` retiré → code
    restreint à tort (`p2-mut-net`). Mutations retirées.
  - **L-4, hors périmètre, renvoyé en issue** (texte proposé au rapport de remédiation) : l'extension au taux
    forfaitaire (C-4c-10) n'est pas au registre `kesh_vat::droit`.
  - Fichiers de production : commentaires seuls (doc de la route, commentaire de `JEU_SUISSE`) ; aucune ligne de code
    exécutable changée. Gates : fmt vert ; clippy vert (`clippy-p2`) ; nextest ciblée `vat_codes_repository` (deux
    mutations, 14/15 chacune, rouge attendu) ; **nextest complète (`review-p2`) : 9252/9252**, 31 ignorés. Front non
    rejoué (aucun fichier du frontend touché).
- 2026-12-20 — **Revue de code P3** (passe ciblée sur la remédiation P2 `89da53161`, modèle B) : décompte
  CRITICAL/HIGH/MEDIUM/LOW **0/0/0/1** ; boucle close (rien au-dessus de LOW). Statut maintenu `review` (`done` après le
  gate d'intégration).
  - **L-1, corrigé** — copies résiduelles de « art. 77 al. 2 OTVA » attribué sans réserve à la restriction du code à
    option au taux forfaitaire : `docs/api-external.md:2586-2587`, `repositories/vat_codes.rs:535` (doc de
    `codes_restricted`), `:630` (doc de `install_swiss_set_in_tx`, relevé en plus par le grep de la valeur), `:706`
    (commentaire de la seconde exception), `jeu-suisse.test-helper.ts:24` : « art. 77 al. 2 OTVA pour la TDFN ; le
    forfait par décision, à confirmer (C-4c-10) ». Valeur grepée (`art. 77 al. 2`) dans `crates`, `frontend/src`,
    `docs` : les sites restants portent déjà la réserve (`vat_lines_documents.rs:134`, `kesh-api/src/errors.rs:2628`,
    `kesh-db/src/errors.rs:1595`, `api-external.md:951`, `:3728`). Copies hors de la story, non modifiées (au
    coordinateur) : fichier d'epic (`epic-86-tdfn-taux-forfaitaires.md:176`, `:286`, notes de version), et la section
    *Story* de cette fiche (l. 21-23), écrite à sa date.
  - Commentaires et documentation seuls, aucune ligne exécutable. Gates : fmt vert ; clippy vert (`clippy-p3`) ; pas
    de nextest (aucun code exécutable changé).
  - **Tendance des revues de code** : premier temps P1 complète (modèle B) 0/0/0/4 ; second temps P2 complète
    (modèle A) 0/0/1/4 ; P3 ciblée (modèle B) 0/0/0/1. Tous les findings corrigés dans la story, sauf L-4 de la P2
    (hors périmètre, issue proposée au rapport de remédiation P2).
