# Story 83-2a — Le formulaire : exports PDF et CSV (serveur)

Status: done

<!-- Fille de 83-2 (`83-2-formulaire-ecran-pdf.md`, découpage C-2-1), écrite par bmad-create-story le 2026-12-06 en
autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 en validation, non développée). Lignes citées : ce commit.
Validation P1 : lignes recontrôlées à la tête `0a6164455` (aucun changement de `crates/` ni de `docs/` depuis) ; la
fiche suit désormais les filles 83-1a et 83-1b (validation P3) et non plus la mère 83-1, découpée. -->

## Story

En tant qu'**assujetti à la TVA (ou sa fiduciaire)**,
je veux **télécharger le formulaire de décompte d'une période en PDF, présenté comme le formulaire de l'AFC, et la
liste des lignes du grand livre comptées, chiffre par chiffre, en CSV**,
afin de **reporter et archiver mon décompte, et de contrôler chaque chiffre hors de Kesh**.

- Epic **83**, fille **a** de 83-2. **Aucune migration**, **aucune issue fermée**. Ajout au contrat de l'API (route
  neuve) ; l'ancien rapport reste servi (retrait : 83-6, partie A — ex-83-2c, C-0-8).
- Modules : `kesh-report`, `kesh-api`, `kesh-i18n` (catalogues), `docs/api-external.md` — quatre, sous le seuil.
  `kesh-core` n'est **pas** modifiée (le calcul, ses constantes et ses listes closes sont 83-1a).
- Dépend de **83-1a** (le calcul : `FormulaireTva`, `CHIFFRES_DU_FORMULAIRE`, constantes `CHIFFRE_*`,
  `CodeAvertissementFormulaire::ALL`) et de **83-1b** (le service tracé générique sur l'usage, les routes, les refus, la
  trace) ; tableau exact en § *Dépendances*.

## Critères d'acceptation

### La route

**AC-1 — `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`** (C-2-2). Montée à côté des routes
de 83-1b (`routes/vat_periods.rs`, routes authentifiées de `lib.rs`), tous rôles, clés d'API comprises (comme
`…/form`) ; société de `current_user.company_id`. **Ordre des contrôles** : `format` d'abord — absent ou autre que
`pdf`/`csv` (casse comprise : `PDF` refusé) → `400 VALIDATION_ERROR` par `validate_format`
(`routes/reports.rs:273`, réemployé : rendu `pub(crate)` ou déplacé dans `routes/` commun, **une seule** définition ;
le type `ExportFormat` de ce fichier est l'alias de `services::rapports::FormatExport`, `routes/reports.rs:53`) ;
puis le contrôle de forme de `year` **dans le handler** — `annee_du_chemin` (`routes/vat_settings.rs:320`, privée
aujourd'hui ; 83-1b la rend `pub(crate)`, AC-2) : `400 VALIDATION_ERROR` qui nomme `year` ; le service reçoit un `year:
i32` déjà contrôlé (83-1b AC-6, puce 1), il ne juge pas la forme —, puis **exactement** les refus de la route `…/form`
(83-1b AC-2 : `409 VAT_FORM_UNAVAILABLE` et sa `reason`, `404 VAT_PERIOD_NOT_FOUND`, dans l'ordre de cet AC), obtenus
en appelant le **service tracé de 83-1b**, `rapports::formulaire_tva_rapport(&acces, &lecture, year, period, Export(format))`
(83-1b AC-6, puce 2 : générique sur l'usage, bras export de la trace déjà écrit) — aucun contrôle recopié, aucun
service neuf qui relise le formulaire. **Puis**, avant `Rapport::exporter`, les lectures propres à l'export :
l'identité de la société (`load_pdf_context`, `routes/reports.rs:1097`) et les inscriptions suisses avec leur numéro
(AC-4, C-2-19) ; un échec de l'une d'elles laisse le `Rapport` abandonné, **sans trace** (patron des exports
existants, `routes/reports.rs:1095-1096`). Réponse : `200`, `Content-Type` de `FormatExport::content_type()` (PDF
`application/pdf`, CSV `text/csv; charset=utf-8`), `Content-Disposition` par `crate::util::build_content_disposition`
(`filename*=UTF-8'<lang>'…`, patron `build_export_response_with_locale`, `routes/reports.rs:1159`). Tests e2e :
`format` absent, `xlsx`, `PDF` → 400 ; `year` non entier ou hors de 1000 à 9999 avec un `format` valide → 400 qui
nomme `year`, et avec `format=xlsx` → 400 qui nomme `format` (le format passe d'abord) ; une année non réglée → 409 `year_not_set` **même** avec `format=pdf` (le format
valide ne masque pas le refus) ; `format=xlsx` sur une année non réglée → 400 (le format passe d'abord) ; une période
dont le formulaire porte un avertissement **bloquant** (ligne `tax` datée d'avant l'inscription,
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`, 83-1a AC-13) → **200** en PDF et en CSV (C-2-6 : l'export n'est jamais refusé
pour un avertissement) ; une période qui porte, à côté d'écritures `CH`, une écriture de fixture d'un code `DE`
(patron du test `DE` de 83-1b AC-4) → aucun enregistrement du CSV ne nomme la ligne `DE`, et les sommes du CSV sont
celles du formulaire (consigne de l'epic : filtre `CH` explicite, test `DE`).

**AC-2 — Nom du fichier** (C-2-5). `kesh-<slug>-<société>-<calendarFrom>_<calendarTill>[-<provisoire>].<ext>` :
`<slug>` = valeur de la clé neuve `vat-form-filename` dans la langue de la société (`decompte-tva`,
`mwst-abrechnung`, `rendiconto-iva`, `vat-settlement` — glossaire `docs/i18n-glossaire.md:130` : « décompte TVA |
MWST-Abrechnung | rendiconto IVA | VAT settlement »), slugifiée par `crate::util::slugify_max` comme les autres types ;
société par `slugify` ; bornes **calendaires** de la période (`period.calendarFrom`, `period.calendarTill`, format
`AAAA-MM-JJ`) ; suffixe si `period.provisional` : la valeur de la clé `vat-form-filename-provisional` (traduite :
`provisoire`, `provisorisch`, `provvisorio`, `provisional`), **slugifiée elle aussi**. Les bornes et `provisional` se
lisent dans le `FormulaireTva` rendu : le `Rapport` n'expose son contenu que dans la fermeture de `exporter`
(`services/rapports.rs:573`, `periode()` rend `None` hors `DetailsTrace::Periode`, `:530`), si bien que le handler
**recopie** ces trois valeurs hors de la fermeture pendant le rendu, puis construit le nom après — sans accesseur neuf
sur `Rapport` ni seconde lecture. La construction réemploie celle de `build_filename` (`routes/reports.rs:1186`)
**réécrite pour prendre deux dates** au lieu d'un `ReportPeriod` (`kesh-report/src/period.rs:16`, qui porte un
`fiscal_year_id` qu'une période de TVA n'a pas), et `build_export_response_with_locale` (`:1159`, qui prend
aujourd'hui un `&ReportPeriod`) de même : une seule fonction chacune, leurs appelants existants inchangés au caractère
près (test : les noms des exports existants ne changent pas — tests `build_filename_*` de `routes/reports.rs`,
`:1241`, `:1251`, verts sans modification d'attendu). Tests unitaires : T2 2025 clos →
`kesh-decompte-tva-<soc>-2025-04-01_2025-06-30.pdf` ; provisoire → suffixe `-provisoire` ; locale `de-CH` →
`kesh-mwst-abrechnung-…-provisorisch.csv` ; locale `en-CH` → `vat-settlement`.

**AC-3 — La trace** (C-2-17). Un export réussi écrit **une** trace `report.exported` par le bras export de la
variante de `DetailsTrace` que pose 83-1b (83-1b AC-6 et AC-7 : la trace suit le rendu, un rendu en échec n'écrit
rien ; **cette story ne touche ni à `tracer` ni à la variante**), `details_json` en snake_case `{ "report_type":
"vat-form", "format": "pdf"|"csv", "year", "period", "period_start", "period_end" }` — mêmes clés que la trace
d'affichage de 83-1b (AC-7 : `period_start`/`period_end` = bornes **calendaires**), plus `format`. Une clé d'API écrit
`actor_type = 'api_key'`. Un refus (400, 404, 409) n'écrit **aucune** trace. Tests e2e : PDF et CSV, session et clé
d'API ; refus sans trace. `tests/services_motif.rs` : **deux** lignes neuves à `TABLE_DES_TRACES`, numéros **21** et
**22** (`formulaire_tva_export_pdf`, `formulaire_tva_export_csv`), service `Svc::FormulaireTva` (posé par 83-1b avec
sa ligne 20, `formulaire_tva_affichage`), usages `Usg::Pdf` et `Usg::Csv`, au patron des lignes 9 et 10
(`:467-486`) ; l'assertion des effectifs passe de vingt lignes et dix-neuf couples (état laissé par 83-1b) à
**vingt-deux lignes et vingt et un couples**, recomptés à la source (`grep -cE '^        num: [0-9]+,'
crates/kesh-api/tests/services_motif.rs`, la commande de 83-1b : `grep -c 'num:'` compte aussi deux lignes qui ne sont
pas des lignes de la table), et le commentaire de tête (`:4`, « dix-huit handlers ») suit le nombre de
handlers recompté.

### Le PDF

**AC-4 — Au format du formulaire** (méthode effective, sections de l'AFC). `kesh-report/src/pdf.rs` (ou module neuf
`pdf/vat_form.rs` si `pdf.rs`, 5798 lignes, gêne la revue — au choix du développement, une seule définition ; un
module neuf est alors ajouté aux deux gardes qui ne lisent aujourd'hui que `pdf.rs` : le test
`le_code_de_production_de_pdf_ne_contient_que_du_cp1252`, `pdf.rs:5682`, et la liste des fichiers de G25,
`textes_coherents.rs:3021`) :
`pub fn render_vat_form_pdf(form: &FormulaireTva, ctx: &PdfContext, entete: &VatFormPdfEntete, labels:
&VatFormPdfLabels) -> Result<Vec<u8>, ReportError>`, où `VatFormPdfEntete { vat_number: Option<String>,
established_on: NaiveDate }` porte ce que le formulaire ne porte pas ; réemploie `PdfBuilder` (privé aujourd'hui avec ses champs — `cursor_y`, `font_bold` —, ses méthodes — `new`,
`current_layer`, `ensure_space_for_row`, `write_line`, `write_right`, `finalize` —, les constantes de mise en page
— `FONT_SIZE_PT`, `LINE_HEIGHT_MM`, `MARGIN_LEFT_MM`, `AMOUNT_RIGHT_MM` — et `draw_header_with`,
`draw_totals_footer`, `format_rate` : un module neuf se déclare **enfant** de `pdf` (`mod vat_form;` dans `pdf.rs`,
fichier `pdf/vat_form.rs`, et `pub use vat_form::{render_vat_form_pdf, VatFormPdfEntete, VatFormPdfLabels};` dans `pdf.rs`
— `lib.rs` ne re-exporte les rendus que par `pdf::…`, `lib.rs:71-111`, et un module enfant privé n'est pas atteignable
autrement), qui voit ces éléments privés sans en changer la visibilité ; un module frère les exigerait
tous en `pub(crate)` ; la garde cp1252 coupe le fichier à `#[cfg(test)]\nmod tests` et `.expect("borne des tests")` :
le fichier neuf porte donc un module de tests, ou la garde étendue tolère l'absence de borne), `draw_header_with`
(`pdf.rs:752`), `draw_totals_footer` (`:888` : les lignes de 299, 399, 479 et de 500 ou 510), `format_swiss_amount` (`:348`), `format_swiss_date` (`:411`),
`format_rate` (`:2010`). **Chaque section est une fonction séparée** (en-tête, provisoire, avertissements, I, II,
III), pour que 83-3b ajoute les siennes (corrections, part non déductible) sans réécrire le rendu. **Un libellé plus
large que sa colonne passe à la ligne** (mesure par `kesh_qrbill::largeur_mm`, importé `pdf.rs:31`, coupure aux espaces, la ligne de
montant alignée sur la dernière ligne du libellé) : `write_line` ne renvoie pas à la ligne (`pdf.rs:258`), et un
libellé allemand ou italien d'un chiffre (`vat-codes-box-220`) déborderait sur le montant ; cette aide est **la seule**
du rendu du formulaire, et 83-3b la réemploie (C-4-12). Contenu, dans cet ordre :
1. **En-tête** : `draw_header_with(builder, ctx, titre, from, till, Some(nom de la période))`, où `from`/`till` sont
   `period.from`/`period.till` (`Option<NaiveDate>` : `None` exclu par le service de 83-1b, mais **jamais de
   `unwrap`** — repli sur `calendarFrom`/`calendarTill`) — nom de
   la société ; titre (`vat-form-pdf-title`, « Décompte TVA — méthode effective ») ; période aux bornes
   **assujetties** `period.from`–`period.till`, précédée de `ctx.section_labels.header_period` que `kesh-api` pose à
   la valeur de la clé neuve `vat-form-period-label` (« Période », « Zeitraum », « Periodo », « Period ») ; en
   `detail`, son nom (« 2e trimestre 2025 », clés `vat-form-period-<periodicity en kebab>` avec `{ $number }`,
   `{ $year }`) ; puis le **numéro TVA** (`vat-form-uid`, C-2-7 : `entete.vat_number`, ligne omise si `None`) et la
   **date d'établissement** (`vat-form-established-on`, `entete.established_on`).
2. **« Provisoire »** si `period.provisional` : une ligne en gras sous l'en-tête (`vat-form-provisional`,
   « Provisoire — la période n'est pas terminée »).
3. **Avertissements** : si `warnings` n'est pas vide, un bloc qui donne le nombre d'avertissements **bloquants** et
   non bloquants (`vat-form-warnings-count`), puis une ligne par **code** présent, dans l'ordre de
   `CodeAvertissementFormulaire::ALL` (son titre, clé de l'AC-7, et le **nombre d'avertissements** de ce code — non le
   nombre de lignes : un avertissement peut ne nommer aucune ligne, `lineId` facultatif, 83-1a C-1a-7) ; un
   formulaire qui porte un avertissement bloquant dit en plus `vat-form-pdf-not-fileable` (« Ce décompte laisse des
   lignes non comptées : à corriger avant le dépôt »). L'export n'est **jamais refusé** pour un avertissement (C-2-6 :
   c'est le XML de 83-5b qui refuse). Un code inconnu de `ALL` ne peut pas paraître (le calcul ne construit un
   avertissement que par le type, 83-1a AC-9).
4. **I. Chiffre d'affaires** : 200, 205, 220, 221, 225, 230, 235, 280, 289, 299 — chiffre, libellé, montant (lus
   dans `figures`, **dans l'ordre de `figures`**, sans liste recopiée).
5. **II. Calcul de l'impôt** : une ligne par élément de `suppliesPerRate` (chiffre, libellé de catégorie, taux par
   `format_rate`, base, impôt), puis par élément d'`acquisitions` (idem, libellé `vat-form-acquisition-rate`) ; quand
   un chiffre d'acquisition porte **plusieurs** lignes (plusieurs taux), une ligne de plus, en gras, après les
   siennes : `vat-form-acquisition-total` (« Ligne unique du chiffre, telle que le portail la reçoit »), qui est **la
   ligne que la crate écrit**, non une somme : `kesh_vat::tax::merge_acquisitions` (`kesh-vat/src/tax.rs:264`, D8 de
   83-5a) — au **taux le plus élevé** des lignes, base = impôt exact total ÷ ce taux arrondie au centime, impôt =
   `merged_tax` de la ligne écrite — avec la mention `vat-form-acquisition-mixed-rates` (« taux différents réunis »).
   Le portail ne garde qu'une ligne 383 et le PDF sert de modèle à une saisie manuelle : une somme des bases au taux le
   plus élevé donnerait un autre impôt (conception § 5 ; consigne de l'epic « 383 agrégé comme la crate le fait » ;
   C-2-18, C-2-23). La fusion est **une fonction pure** de `kesh-report` (`acquisition_fusionnee(&[…lignes d'un
   chiffre]) -> Option<MergedAcquisition>`), qui convertit chaque ligne en `RatedTurnover` (taux en centièmes, base en centimes — une
   valeur qui n'est pas un entier de centièmes ou de centimes, ou un `Overflow` de la crate, **omet** la ligne de
   total et sa mention : les lignes par taux restent, et le XML de 83-5b refuse ce cas). Retour aux `Decimal` du rendu,
   exact : taux `Decimal::new(i64::from(line.tax_rate.hundredths()), 2)` (`hundredths()` rend un `u32`, `Decimal::new` prend un
   `i64`), base `Decimal::new(line.turnover.cents(), 2)`, impôt
   `Decimal::try_from_i128_with_scale(merged_tax.floor_units(), 12)` (une ligne seule a un impôt entier en 10⁻¹² franc,
   `is_exact()` vrai ; un refus de la conversion omet la ligne comme un `Overflow`), imprimé par `format_swiss_amount`,
   qui l'arrondit au centime comme les autres montants ; un seul taux : aucune ligne
   de total (la ligne du taux est déjà la ligne écrite) ; **399** (total de l'impôt dû,
   `totals.taxDue`) ; 400, 405, 410, 415, 420 (de `figures`) ; **479** (`totals.inputTax`) ; puis **500** ou **510**
   (celui des deux qui n'est pas nul ; 500 à zéro si les deux le sont), et, si `roundPayableTo5ct`, la ligne
   `vat-form-payable-rounded` (`totals.payableRounded`, valeur absolue).
6. **III. Autres flux de fonds** : 900, 910.
**Répartition des `figures` entre les sections** : I = les chiffres qui précèdent la constante `CHIFFRE_` de 400 de
83-1a (`CHIFFRE_PREALABLE_CHARGES`) dans `CHIFFRES_DU_FORMULAIRE`, III = ceux de `CHIFFRE_` 900 et 910, II = le reste ;
**aucun numéro de chiffre écrit en dur** hors des deux totaux propres au formulaire, 399 et 479, qui ne sont des
chiffres d'aucun code ni de `figures` : deux constantes publiques nommées de `kesh-report`
(`CHIFFRE_TOTAL_IMPOT_DU`, `CHIFFRE_TOTAL_IMPOT_PREALABLE`), **les seules** écritures de ces nombres dans le code de
production (elles ne peuvent pas vivre dans le `vat_form.rs` de `kesh-core` (83-1a), dont la garde de 83-1a AC-5 rougit sur tout nombre de 300
à 399) ; 500 et 510 se lisent par les constantes `CHIFFRE_*` de 83-1a (consigne de l'epic : « aucun numéro de chiffre
3xx écrit en dur »). Un formulaire tout à zéro **n'est pas** rendu par `draw_empty_message` : il s'imprime avec ses
zéros (un formulaire à zéro se dépose). Tests unitaires (`kesh-report`) : signature `%PDF-1.` ; texte relu par
l'extracteur du dépôt (`crate::texte_pdf::poses`, `texte_pdf.rs:29`, ou l'aide `pdf_text` des tests de `pdf.rs`,
`:3776` — **aucune** troisième aide, ni `lopdf::extract_text`), avec des `labels` de test à jetons uniques,
contenant chaque chiffre de `figures`, les deux taux d'une fixture à deux lignes 303 (changement de taux),
« Provisoire » si et seulement si `provisional`, le bloc des avertissements si et seulement s'il y en a (et le compte
d'un avertissement sans `lineId`), la ligne de total d'acquisition si et seulement si un chiffre 38x porte deux
taux, **égale à la ligne rendue par `merge_acquisitions`** pour la même fixture (taux le plus élevé, base ≠ somme des
bases, impôt = `merged_tax` arrondi au centime par `kesh_vat::tax::round(…, Rounding::Cent)` puis formaté, ce que le
test compare au texte relu), absente quand une base n'est pas au centime ; un libellé de 200 caractères passe à la ligne sans que le montant ne bouge de sa colonne (abscisse relue par
`poses`) ; un formulaire tout à zéro rend un PDF non vide qui porte 200 et 500.

**AC-5 — Libellés dans la langue de la société** (C-2-3, Q-2-1 tranchée par le décideur TVA le 2026-12-06 : le PDF
est dans la **langue de la comptabilité**). La « langue de la société » de cette fiche **est** la langue de la
comptabilité : la colonne `companies.accounting_language`, que lit `rapports::identite_societe`
(`services/rapports.rs:1088-1107`, `SELECT name, accounting_language FROM companies`) ; aucun changement de lecture.
`VatFormPdfLabels` (struct de `kesh-report`, aucun
défaut français en dur hors de `#[cfg(test)]`) est rempli par `kesh-api` depuis `kesh-i18n`, dans la locale de la
société (`rapports::identite_societe`, `services/rapports.rs:1095` → `util::map_language_to_bcp47` →
`kesh_i18n::Locale`, `state.i18n.format`), **à partir du formulaire rendu**, dans la fermeture de `exporter` (la
résolution est synchrone) : un libellé par chiffre présent, par élément de `suppliesPerRate` et d'`acquisitions` (même
rang), par code d'avertissement présent, plus les libellés fixes. Clés : `vat-codes-box-<n>` pour les chiffres d'un
code (déjà dans les quatre catalogues, `fr-CH/messages.ftl:5105-5118`), clés neuves `vat-form-box-<n>` pour 200, 289,
299, 399, 479, 500, 510, `vat-category-<c>` pour la catégorie d'une ligne 3xx ou 38x (`fr-CH/messages.ftl:2884` et
suivantes) — une catégorie propre à la société n'a pas de clé (colonne libre, angle mort assumé de
`i18n-keys.test.ts`) : le libellé est alors la catégorie elle-même, jamais la clé brute que rend `format` —,
`vat-form-*` pour le reste (titre, sections, colonnes, provisoire, avertissements, période). Les autres libellés du
`PdfContext` restent ceux de `PdfContext::fr_ch_default` (`pdf.rs:325`), sauf `section_labels.header_period` (AC-4) ;
le pied de page « page X / Y » (`pdf.rs:632`) n'est pas traduit (C-2-22). **Deux contraintes du PDF, testées** :
(a) les marques d'isolation que Fluent pose autour de chaque variable (U+2068, U+2069) sont **retirées** de tout
libellé à variables (patron `errors.rs:93-100`, `invoice_pdf_service.rs:373`) — elles ne s'écrivent pas en Helvetica ;
(b) tout libellé que lit `VatFormPdfLabels` tient en **cp1252** dans les quatre locales (Helvetica intégrée ne sait
écrire que WinAnsi ; les catalogues sont l'angle mort déclaré du test de `pdf.rs:5675-5677`, #943) : test de `kesh-api`
qui remplit les libellés d'un formulaire de fixture (tous les chiffres, deux taux, un avertissement de chaque code,
période provisoire) dans chacune des quatre locales et refuse tout caractère hors cp1252 et toute marque d'isolation
(le prédicat `est_cp1252`, aujourd'hui privé au module de tests de `pdf.rs:5670`, sorti des tests et rendu `pub`
dans `kesh-report`, une seule définition, que le test de `pdf.rs:5682` appelle aussi). Une clé absente
d'une locale retombe sur la valeur `fr-CH` (comportement de `kesh-i18n`, `loader.rs:110-124`). Test e2e : société en
`de-CH` → le PDF porte le titre allemand et `vat-codes-box-220` allemand ; en `fr-CH` → français.

### Le CSV

**AC-6 — Les lignes comptées, chiffre par chiffre** (C-2-4). `kesh-report/src/csv.rs` :
`pub fn render_vat_form_csv<W: Write>(form: &FormulaireTva, writer: W) -> Result<(), ReportError>`, réemployant
`write_bom` (`csv.rs:131`), `make_writer` (`:47`, `;`, CRLF) et `txt` (`:42`, neutralisation des cellules texte). En-tête
fixe, en français comme tous les CSV de Kesh (`csv.rs:919`) :
`Chiffre;Taux;Partie;Montant;Date;Écriture;Journal;Compte;Intitulé;Code TVA;Rôle;Groupe;Débit;Crédit;Base déclarée;Libellé;Avertissement;ID ligne;ID écriture`.
**Source de chaque colonne** (champs de `lines[]`, 83-1a AC-12) : `Date` = `entryDate` ; `Écriture` = `entryNumber` ;
`Journal` = `journal.as_str()` (patron `csv.rs:792`) ; `Compte` = `accountNumber` ; `Intitulé` = `accountName` ;
`Code TVA` = `vatCode` ; `Rôle` = `vatRole` (`base` ou `tax`, rôle **de la ligne** ; `Partie` est celui de la
contribution) ; `Groupe` = `vatGroup` ; `Débit`, `Crédit` = `debit`, `credit` ; `Base déclarée` = `declaredBase` ;
`Libellé` = `description` (le libellé de l'écriture, que 83-3b attend sur les lignes de correction) ; `ID ligne` =
`lineId` ; `ID écriture` = `entryId`. **Cellules texte** (passées par `txt`) : `Journal`, `Compte`, `Intitulé`,
`Code TVA`, `Libellé` et les codes d'avertissement — le numéro de compte est un texte saisi (dix octets au plus, aucun
autre contrôle, `routes/accounts.rs:120`), passé par `txt` dans tous les CSV du dépôt (`csv.rs:40`, « noms et numéros
de compte » ; `:118`, `:796`) ; les autres sont des nombres, des dates ou des identifiants.
**Un enregistrement par contribution** d'une ligne (`lines[].contributions[]`) : une ligne qui contribue à deux
chiffres (200 et 303, par exemple) donne deux enregistrements. `Partie` = `base` ou `tax` ; `Taux` vide hors 3xx/38x.
Puis **un enregistrement par ligne sans contribution**, `Chiffre`, `Taux`, `Partie`, `Montant` vides. **`Avertissement`**
porte, sur **chaque** enregistrement d'une ligne, les codes de **tous** les avertissements qui la nomment
(`warnings[].lineId`), dans l'ordre de `CodeAvertissementFormulaire::ALL`, séparés par `, ` — une ligne comptée peut
en porter un (`VAT_FORM_DECLARED_BASE_IGNORED`, non bloquant, 83-1a AC-4 ; ceux de 83-4a) ; vide pour une ligne
qu'aucun avertissement ne nomme (ligne « sans contribution admise », 83-1a AC-9 (b), ou ligne de base hors des jours
inscrits, 83-1a AC-13). Un avertissement sans `lineId`, ou dont la ligne n'est pas à `lines` (ligne `DE`), n'a pas
d'enregistrement : le PDF et l'écran le disent. **Ordre** : par chiffre dans l'ordre du formulaire (celui de
`figures`, les 3xx et 38x à leur rang numérique entre 299 et 400, par taux décroissant), puis dans l'ordre de `lines` ;
les lignes sans contribution à la fin. **Montants exacts** (C-2-20) : `Montant`, `Débit`, `Crédit` et `Base déclarée`
s'écrivent **sans arrondi**, en notation ISO, deux décimales au moins et autant que la valeur en porte (au plus
quatre, `DECIMAL(19,4)`) — `format_amount_iso` (`:57`) arrondit au centime, si bien qu'une somme de montants arrondis
pourrait différer du chiffre ; une aide neuve de `csv.rs`, une seule ; `Taux` par `format_amount_iso` (`8.10`). Textes
échappés comme le fait déjà le CSV du journal (test `journal_csv_echappe_les_cellules_texte_pas_les_montants`,
`csv.rs:2168` : injection de formule neutralisée sur les cellules texte, jamais sur les montants). Aucune ligne de
total (289, 299, 399, 479, 500, 510 ne sont pas des contributions). Formulaire sans ligne → en-tête seul. Tests :
**somme** des `Montant` par (`Chiffre`, `Taux`, `Partie`) égale au chiffre du formulaire, pour chaque chiffre hors
totaux, sur une fixture à plusieurs genres (vente, diminution 235, acquisition deux côtés, achat, hors champ ; codes
construits par genre, chiffre et catégorie, jamais par nom) **dont une ligne à quatre décimales** ; une ligne à deux
contributions → deux enregistrements ; une ligne sans contribution avertie → `Avertissement` rempli ; une ligne
comptée avertie → `Avertissement` rempli sur chacun de ses enregistrements ; une ligne à deux avertissements → deux
codes ; BOM et `;` ; libellé `=SUM(A1)` neutralisé, et de même un numéro de compte, un intitulé de compte et un code TVA commençant par `=`
(colonnes `Compte`, `Intitulé` et `Code TVA`).

### Libellés et gardes

**AC-7 — Catalogues.** Clés neuves dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/
messages.ftl`), en un bloc `# Story 83-2a` : `vat-form-filename`, `vat-form-filename-provisional`,
`vat-form-pdf-title`, `vat-form-pdf-not-fileable`, `vat-form-provisional`, `vat-form-period-label`,
`vat-form-section-turnover`, `-section-tax`, `-section-other`, `vat-form-column-box`, `-column-rate`, `-column-base`,
`-column-tax`, `-column-amount`, `vat-form-box-200`, `-289`, `-299`, `-399`, `-479`, `-500`, `-510`,
`vat-form-supply-rate` et `vat-form-acquisition-rate` (libellé d'une ligne 3xx, d'une ligne 38x : variable
`{ $category }` seule — le libellé de la catégorie, AC-5 —, le taux s'imprime dans sa colonne), `vat-form-acquisition-total`, `vat-form-acquisition-mixed-rates`, `vat-form-payable-rounded`,
`vat-form-period-monthly`, `-quarterly`, `-half-yearly`, `-yearly` (variables `{ $number }`, `{ $year }`),
`vat-form-warnings-count` (variables `{ $blocking }`, `{ $other }`), `vat-form-uid`, `vat-form-established-on`, et,
pour **chaque** code de `CodeAvertissementFormulaire::ALL` (83-1a AC-9 : six codes, **huit** une fois 83-4a posée, qui en ajoute deux : le remplissage et G33 lisent `ALL`, jamais
un nombre), un **titre sans variable**
`vat-form-warning-<suffixe>` (C-2-21) où le suffixe est le code sans son préfixe `VAT_FORM_` ou, à défaut, `VAT_`, en
minuscules, `_` → `-` (patron de `suffixe_de_code`, `textes_coherents.rs:4802-4806` ; `VAT_FORM_BOX_UNRESOLVED` →
`vat-form-warning-box-unresolved`, `VAT_RATE_MISSING_AT_DATE` → `vat-form-warning-rate-missing-at-date`) ; la règle
s'écrit **une fois**, fonction publique de `kesh-api` (`cle_du_titre_d_avertissement(code: &str) -> String`, dans
`services/formulaire_tva.rs` de 83-1b), que le remplissage des libellés et G33 appellent. Libellés des totaux au plus
près du formulaire officiel de l'AFC dans chaque langue (« Total des contre-prestations convenues », « Total des
déductions », « Chiffre d'affaires imposable », « Total de l'impôt dû », « Total de l'impôt préalable », « Montant à
payer », « Avoir de l'assujetti ») ; aucun nom de tiers ; glossaire respecté (`docs/i18n-glossaire.md`). L'écran
(83-2b) emploie les mêmes clés : elles appartiennent au dossier `lib/features/vat-form/` (règle de
`frontend/scripts/lint-i18n-ownership.js`).

**AC-8 — Garde G33, côté catalogue** (`crates/kesh-api/tests/textes_coherents.rs`, ligne neuve au tableau d'en-tête,
patron G28 et G32 ; numéro libre, relu sur `epic/82-saisie-recodage` le 2026-12-06) : (a) chaque chiffre de
`CHIFFRES_DU_FORMULAIRE` (83-1a AC-14) a une clé de libellé dans les quatre catalogues — `vat-codes-box-<n>` s'il est
dans l'union des `VatCodeKind::form_boxes()` de tous les genres — lue telle quelle dans `CHIFFRES_COUVERTS`
(`kesh-core/src/accounting/vat_codes.rs:694`, égale à cette union par le test de `:1142` ; aucune union recalculée
dans la garde) ; 200 n'y est pas —, sinon `vat-form-box-<n>` ; (b)
`CHIFFRE_TOTAL_IMPOT_DU` et `CHIFFRE_TOTAL_IMPOT_PREALABLE` (constantes de `kesh-report`, AC-4) ont leur
`vat-form-box-<n>`, et chaque `VatPeriodicity::ALL` a son `vat-form-period-<kebab>` ; (c) chaque code de
`CodeAvertissementFormulaire::ALL` a `cle_du_titre_d_avertissement(code)` dans les quatre catalogues, **sans
variable** ; (d) aucune clé `vat-form-box-<n>` ni `vat-form-warning-<…>` des catalogues n'est orpheline (les deux
sens). Assertion positive adossée (le fichier est lu, les listes ne sont pas vides). 83-2b étend G33 à la table de
l'écran ((e), (f)) ; 83-4a ajoute ses deux codes à `ALL` et leurs titres au catalogue, que (c) exige alors. Sonde
négative au Dev Agent Record : retirer une clé d'un catalogue rougit G33.

**AC-9 — `docs/api-external.md`.** La section des routes du décompte (posée par 83-1b, AC-8) reçoit l'export :
paramètre `format`, ordre des contrôles, nom du fichier, forme du CSV (colonnes, un enregistrement par contribution,
lignes sans contribution, montants exacts, colonne des avertissements), langue du PDF, trace `report.exported`. Le
tableau des ressources lisibles (ligne posée par 83-1b, à côté de `:243`) cite l'export. Aucun code d'erreur neuf.
Aucune garde de textes ne rougit (G25, G26).

## Tâches

- [x] T1 — `kesh-report` : `render_vat_form_pdf`, `VatFormPdfEntete`, `VatFormPdfLabels`, sections en fonctions
  séparées, aide de retour à la ligne, fusion des acquisitions par `merge_acquisitions` (dépendance `kesh-vat` ajoutée à
  `crates/kesh-report/Cargo.toml`, `Cargo.lock` régénéré, C-2-23), `CHIFFRE_TOTAL_IMPOT_DU`, `CHIFFRE_TOTAL_IMPOT_PREALABLE`, `est_cp1252` rendu
  `pub` (AC-4, AC-5) ; `render_vat_form_csv` et l'aide des montants exacts (AC-6) ; re-exports dans `lib.rs` (bloc
  `// Story 83-2a`) ; tests unitaires (extracteur `texte_pdf`).
- [x] T2 — `kesh-api` : handler `export_vat_form` dans `routes/vat_periods.rs` (`annee_du_chemin` avant le service ; sa requête `{ format }` propre) ; `validate_format`,
  `load_pdf_context`, `render_csv_to_vec`, `mesurer` partagés ; `build_filename` et
  `build_export_response_with_locale` à deux dates (AC-2) ; remplissage de `VatFormPdfLabels` depuis `kesh-i18n`,
  marques d'isolation retirées (AC-5) ; `cle_du_titre_d_avertissement` (AC-7) ; le commentaire de `EXIGENCE_IDENTITE_SOCIETE` (« neuf routes d'export », `services/rapports.rs`) recompté, cette route
  étant une dixième ; lecture des inscriptions suisses et
  choix du numéro TVA dans `services/formulaire_tva.rs` (couche `services/`, jamais dans le handler, règle de la
  32-3 ; C-2-19) ; montage `lib.rs` ; appel de `rapports::formulaire_tva_rapport` en `Export(format)` (83-1b).
- [x] T3 — Catalogues (AC-7), G33 côté catalogue (AC-8), test cp1252 des libellés des quatre locales (AC-5).
- [x] T4 — Tests e2e `crates/kesh-api/tests/vat_form_export_e2e.rs` (AC-1 à AC-6 : refus, en-têtes, nom, trace,
  avertissement bloquant → 200, `DE` absent du CSV, CSV sommé contre le JSON de `…/form` de la même période, PDF de-CH
  et fr-CH) ; lignes 21 et 22 de `services_motif.rs` et effectifs recomptés.
- [x] T5 — `docs/api-external.md` (AC-9).
- [x] T6 — Captures : le PDF d'une période close avec 303 à deux taux et une acquisition à deux taux, celui d'une
  période provisoire avec un avertissement bloquant, et un PDF en `de-CH`, rendus en PNG (`pdftoppm -png -r 80`), dans
  `kesh-gate-logs/epic-tva/epic-83/e832a/captures/` ; joints au Dev Agent Record et au prompt de revue.
- [x] T7 — Gates au dernier commit de code : nextest complète (`nextest.sh 2a final`), gate frontend (`front.sh`,
  pour les catalogues et `i18n-keys.test.ts`), pas d'E2E Playwright (aucun écran) ; `sitesTotal`
  (`i18n-keys.test.ts:1506`) recompté depuis la source par le test (aucun site frontend neuf attendu : il ne doit pas
  bouger).

## Dev Notes

- **Ce qui existe et se réemploie** : `ExportFormat` (alias de `FormatExport`, `routes/reports.rs:53`),
  `validate_format` (`:273`), `mesurer` (`:293`, la mesure du span `report_export`), `render_csv_to_vec` (`:1144`),
  `load_pdf_context` (`:1097`), `resolve_type_slug` (`:1124` — **non** réemployée : elle lit
  `reports-filename-{type}`, et le décompte n'est pas un type de rapport des *Rapports* ; le slug se lit par
  `vat-form-filename`), `build_export_response_with_locale` (`:1159`), `build_filename` (`:1186`, tests `:1241`,
  `:1251`). Ces aides sont privées à `routes/reports.rs` : les rendre `pub(crate)` ou les déplacer dans un module
  commun (`routes/export_commun.rs`), au choix, **sans dupliquer**.
- **Patron du handler** : `export_vat_report` (`routes/reports.rs:1031-1080` : span `report_export`, service en
  `Export(format)`, `load_pdf_context`, `exporter` avec le rendu dans la fermeture, réponse) ; ici `report_type =
  "vat-form"` et le service est `rapports::formulaire_tva_rapport` de 83-1b. La fermeture de `exporter` est
  synchrone (`FnOnce(&T) -> Result<Vec<u8>, AppError>`, `services/rapports.rs:573-583`) : tout ce qui est asynchrone
  (identité de la société, inscriptions) se lit **avant**, tout ce qui dépend du formulaire (libellés, numéro TVA
  choisi à `period.till`, nom du fichier) se calcule **dedans** ou s'en recopie.
- **Numéro TVA** (C-2-7, C-2-19) : `services/formulaire_tva.rs` porte `inscriptions_suisses(acces, lecture) ->
  Result<Vec<VatRegistration>, AppError>` (par `vat_settings::load_for_company`,
  `kesh-db/src/repositories/vat_settings.rs:54`, inscriptions `CH`/`domestic` seulement ; exigence
  `EXIGENCES_FORMULAIRE_TVA.affichage`, lecture sans trace) et la fonction pure `numero_tva_a_la_date(&[VatRegistration],
  date) -> Option<&str>`, qui juge la couverture par `inscription_a_la_date` (83-1a AC-13) appliquée à
  `VatRegistration::inscription()` (`kesh-db/src/entities/vat_settings.rs:42`) — **aucune seconde écriture** du
  prédicat. 83-5b les réemploie pour l'UID du XML (83-1b D-1b-3). La date est `period.till` (`Option`, repli sur
  `calendarTill` comme l'en-tête de l'AC-4, jamais de `unwrap`) ; deux inscriptions ne se
  chevauchent pas (`VAT_REGISTRATION_OVERLAP`), si bien qu'une seule couvre une date.
- **Date d'établissement** : jour de Zurich, `Lecture::aujourd_hui` (`services/poignees.rs:62`) ; jamais
  `Utc::now()`, garde `date_du_jour_garde.rs`. Les tests e2e n'assertent pas cette date (ou passent par
  `common::horloge::avec_horloge`, 83-1b AC-1).
- **Les PDF des rapports sont en français** aujourd'hui (`VatPdfLabels::fr_ch_defaults`, `ProjectExpensesPdfLabels`,
  « i18n PDF déférée ») : le formulaire est le premier PDF de rapport traduit (C-2-3). Ne pas toucher aux autres.
- **`kesh-report` dépend déjà de `kesh-core`** (`Cargo.toml:8`) : il prend `&FormulaireTva` directement. **Une
  dépendance est ajoutée** : `kesh-vat` (crate pure, sans dépendance, 83-5a) pour la ligne de total des acquisitions
  (`merge_acquisitions`, C-2-23) ; 83-1a l'ajoute à `kesh-core` pour son arrondi, aucun cycle.
- **Arrondi** : `payableRounded` vient du formulaire ; le PDF n'arrondit rien lui-même hors de l'affichage au
  centime de `format_swiss_amount`. Les taux s'impriment par `format_rate` (`pdf.rs:2010`, aujourd'hui propre à
  l'ancien rapport) : le réemployer, ce qui le garde en 83-6 (partie A).
- **Ne pas** imprimer les `lines` au PDF (Q-2-2) : le CSV les porte ; un PDF du formulaire tient sur une à deux pages.
- **Factures non codées** (83-1b, Q-1-2) : un PDF d'une période dont les ventes ne sont pas encore recodées affiche
  des zéros ; c'est voulu, et c'est le manuel (83-2b) qui le dit.
- **Méthodes et régimes non servis** : TDFN, taux forfaitaire (Epic 86), contre-prestations reçues (Epic 87), année
  non réglée ou non inscrite sont refusés par le service de 83-1b (`409 VAT_FORM_UNAVAILABLE`) avant tout rendu :
  l'export n'en connaît aucun. Le titre du PDF dit « méthode effective » ; l'Epic 86 en ajoutera d'autres.

- **Diminutions (décision du décideur TVA du 2026-12-06, Q-1-3 et Q-1-8, calcul de 83-1a)** : une diminution hérite
  du code de la ligne diminuée — une exportation diminuée (code `EXPORT` négatif) réduit le 200 et le 220, jamais le
  235 ; le code de diminution de la contre-prestation (chiffre 235) est réservé aux ventes imposables ; une diminution
  d'une vente ancienne va au chiffre et au taux anciens tant que le formulaire les porte. Pour le PDF et le CSV : un
  formulaire de 2024 peut donc porter une ligne de `suppliesPerRate` au chiffre ancien (302, 7,7 %) à côté des lignes
  303 ; la section II rend **chaque** élément de `suppliesPerRate`, sans liste de chiffres recopiée (AC-4), et un
  chiffre 220 peut être réduit par une exportation négative. Rien à coder de plus ici ; un test PDF le constate sur la
  fixture de l'AC-4 si 83-1a livre le cas.

### Ce que 83-2a rend aux stories aval

| Story | Ce qu'elle trouve ici |
|---|---|
| 83-2b | la route d'export et le nom de fichier du serveur (`Content-Disposition`) ; les clés `vat-form-*` du PDF (période, provisoire, sections, colonnes, totaux, titres d'avertissement sous la forme `vat-form-warning-<suffixe>` de l'AC-7) ; G33 (a) à (d), qu'elle étend |
| 83-3b | `render_vat_form_pdf`, `VatFormPdfLabels` (rempli par `kesh-api` depuis le formulaire), sections en fonctions séparées, aide de retour à la ligne, bloc des avertissements par code ; le CSV avec la colonne `Libellé` et la colonne `Avertissement` sur chaque enregistrement |
| 83-4a | la forme des titres d'avertissement (AC-7) et G33 (c), qui exige les titres de ses deux codes |
| 83-5b | `inscriptions_suisses` et `numero_tva_a_la_date` (UID) ; `cle_du_titre_d_avertissement` et les titres traduits des avertissements (refus d'un XML à avertissement bloquant) ; la ligne **écrite** du PDF pour le chiffre 383 — la ligne du taux s'il n'y en a qu'un, la ligne de total à plusieurs taux —, qui doit rester égale à l'élément 383 qu'écrit le XML (Q-2-6) ; `totals.acquisitionBase` (la somme des bases) n'est imprimée nulle part au PDF et diffère de cette base à plusieurs taux |

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-report` (`#[cfg(test)]`) | PDF : signature, chiffres présents, deux taux 303, provisoire oui/non, avertissements oui/non, compte d'un avertissement sans `lineId`, total d'acquisition à deux taux oui/non et égal à `merge_acquisitions`, absent si une base n'est pas au centime, libellé long à la ligne (abscisse du montant inchangée), tout à zéro non vide ; CSV : en-tête, une ligne par contribution, sommes par chiffre = formulaire (ligne à quatre décimales), ligne avertie sans et avec contribution, deux avertissements, ligne sans contribution admise, BOM, `;`, injection neutralisée, formulaire sans ligne |
| `kesh-api` (`routes`, unitaires) | nom de fichier : clos, provisoire, de-CH, en-CH ; noms des exports existants inchangés ; `numero_tva_a_la_date` (couverte, non couverte) ; `cle_du_titre_d_avertissement` (chaque code de `ALL` : six, huit après 83-4a) ; libellés des quatre locales en cp1252, sans marque d'isolation |
| `kesh-api/tests/vat_form_export_e2e.rs` | format absent/`xlsx`/`PDF` → 400 ; 409 `year_not_set` avec `format=pdf` ; `xlsx` sur année non réglée → 400 ; 404 ; avertissement bloquant → 200 ; `Content-Type`, `Content-Disposition` ; trace `report.exported` (session, clé d'API) ; aucun refus tracé ; CSV sommé contre `…/form` ; ligne `DE` absente du CSV ; PDF de-CH et fr-CH |
| `kesh-api/tests/services_motif.rs` | lignes 21 et 22 ; effectifs recomptés |
| `textes_coherents.rs` | G33 (a) à (d), sonde négative au Dev Agent Record |

## Choix autonomes et questions produit

- **C-2-2** — Route d'export `…/form/export?format=pdf|csv`, au patron de `/reports/{type}/export`. Alternatives :
  `…/form.pdf` et `…/form.csv` (deux routes) ; négociation par `Accept`. Réversible avant la release.
- **C-2-3** — PDF dans la langue de la société (premier PDF de rapport traduit). Alternative : français seul, comme
  les autres rapports. Q-2-1. *(Confirmé par le décideur TVA le 2026-12-06 : langue de la comptabilité, soit
  `companies.accounting_language`, la même chose que la « langue de la société » lue par `identite_societe`.)*
- **C-2-4** — CSV : un enregistrement par contribution, lignes sans contribution à la fin, avertissements sur chaque
  enregistrement de la ligne qu'ils nomment, en-têtes français fixes (patron de tous les CSV). Alternative : un
  enregistrement par ligne et une colonne par chiffre (illisible à 20 chiffres).
- **C-2-5** — Nom de fichier aux bornes **calendaires**, suffixe « provisoire » traduit et slugifié ; c'est aussi la
  seule mention « provisoire » du CSV (un CSV de données ne porte pas de ligne de commentaire). **Écart voulu avec le
XML** : le fichier de 83-5b est nommé aux bornes **assujetties** (C-5b-18) ; le PDF et le CSV, aux bornes calendaires de
la période.
- **C-2-6** — L'export n'est jamais refusé pour un avertissement, même bloquant : le PDF le dit en tête ; seul le XML
  (83-5b) refuse.
- **C-2-7** — Numéro TVA au PDF : celui de l'inscription suisse qui couvre le dernier jour assujetti de la période.
- **C-2-17** — Trace d'export `report.exported`, mêmes détails que l'affichage plus `format` (bras export posé par
  83-1b).
- **C-2-18** *(validation P1, précisé par C-2-23)* — PDF : quand un chiffre d'acquisition porte plusieurs taux, une
  ligne de total du chiffre avec la mention « taux différents réunis », après les lignes par taux ; motif : le portail
  ne garde qu'une ligne 383 et le PDF est le modèle de la saisie manuelle (conception § 5). Les lignes par taux restent
  (détail du calcul, 83-1a C-1-7). Alternatives : une seule ligne agrégée (perd le détail) ; aucune (le PDF ne se
  reporte plus tel quel). Réversible.
- **C-2-19** *(validation P1)* — Numéro TVA lu par une fonction de service partagée (`inscriptions_suisses`,
  `numero_tva_a_la_date`), réemployée par 83-5b pour l'UID ; lue avant `exporter`, choisie dans la fermeture à
  `period.till`. Alternatives : accesseur neuf sur `Rapport` (touche à `services/rapports.rs`, que 83-1b déclare
  achevé) ; étendre `Inscription` de `kesh-core` (refusé par 83-1b, D-1b-3). Sans effet sur le comportement.
- **C-2-20** *(validation P1)* — Montants du CSV exacts (deux à quatre décimales), non arrondis au centime comme les
  autres CSV : le CSV est l'instrument de contrôle « Σ des lignes = chiffre ». Alternative : arrondi au centime, avec
  des écarts d'un centime possibles à la somme. Réversible.
- **C-2-21** *(validation P1)* — Titres d'avertissement `vat-form-warning-<suffixe>` en kebab minuscule, préfixe
  `VAT_FORM_`/`VAT_` retiré (patron G28), **sans variable** (une ligne par code au PDF et à l'écran). Un message
  détaillé à variables (83-3b : `{found}`, `{expected}`, `{box}`) prend une autre clé, que cette story ne pose pas.
- **C-2-22** *(validation P1)* — Le pied de page « page X / Y » et les libellés communs du `PdfContext` autres que la
  période restent tels quels (communs à tous les PDF de rapport). Alternative : les traduire pour tous les rapports
  (hors périmètre).
- **C-2-23** *(validation P2)* — La ligne de total d'un chiffre d'acquisition à plusieurs taux **est celle que
  `kesh_vat::tax::merge_acquisitions` écrit** (taux le plus élevé, base = impôt exact ÷ taux, arrondie au centime ;
  impôt = `merged_tax`), non la somme des bases et des impôts que C-2-18 prescrivait à la P1 : cette somme n'est pas la
  ligne du portail (autre base, autre impôt s'ils sont ressaisis au taux le plus élevé), et la consigne de l'epic veut
  « 383 agrégé comme la crate le fait ». Alternative : la somme (base ressaisie différente de celle du portail, impôt différent).
  Effet : `kesh-report` dépend de `kesh-vat`. Réversible. Q-2-6 en est tranchée.
- **Q-2-1** — Langue du PDF : la société (choix) ou l'utilisateur, ou le français comme les autres PDF ? **Tranchée par
  le décideur TVA le 2026-12-06** : la langue de la comptabilité (`companies.accounting_language`, AC-5).
- **Q-2-2** — Le PDF doit-il porter en annexe les lignes comptées (aujourd'hui : CSV seulement) ?
- **Q-2-6** *(validation P1, tranchée par C-2-23)* — Quelle valeur le PDF donne-t-il à la ligne de total d'un chiffre
  d'acquisition à plusieurs taux ? Celle du XML : la même fonction de la crate (83-5b le vérifie par un test qui
  compare la ligne du PDF à l'élément écrit).

## Dépendances

| Story | Ce que 83-2a en attend, sous ce nom (contrôle à l'étape 0 du développement, ligne lue citée au Change Log) | État |
|---|---|---|
| **83-1a** | `kesh_core::accounting::vat_form::FormulaireTva` (`Serialize`, `camelCase` ; `period` avec bornes calendaires, assujetties et `provisional`, `figures`, `suppliesPerRate`, `acquisitions`, `totals`, `lines` avec `contributions`, `warnings` avec `lineId` facultatif) ; `CHIFFRES_DU_FORMULAIRE: [u16; 19]` et les constantes `CHIFFRE_*` (AC-8, AC-14) ; `CodeAvertissementFormulaire::ALL`, `as_str`, `est_bloquant` (AC-9) ; `inscription_a_la_date` (AC-13) | drafted (validation P3) |
| **83-1b** | `rapports::formulaire_tva_rapport<U: Usage>(acces, lecture, year, period, usage)` et son bras export `report.exported` (AC-6, AC-7) ; `EXIGENCES_FORMULAIRE_TVA` ; `services/formulaire_tva.rs` (le fichier où **83-2a ajoute** `inscriptions_suisses`, `numero_tva_a_la_date`, `cle_du_titre_d_avertissement` ; 83-1b ne les porte pas) ; `routes/vat_periods.rs`, les refus et leur ordre (AC-2) ; la ligne 20 et `Svc::FormulaireTva` de `services_motif.rs` (AC-7) ; la section du décompte de `docs/api-external.md` (AC-8) | drafted (validation P3) |
| 81-1b | `vat-codes-box-<n>` (quatre catalogues) | done |
| 81-3 | `vat_registrations` (`vat_number`), `load_for_company`, `VatRegistration::inscription()` | done |
| 83-5a | `kesh_vat::tax::merge_acquisitions`, `MergedAcquisition`, `RatedTurnover`, `TaxRate`, `Amount` (D8 : la ligne unique du chiffre d'acquisition, C-2-23) | done |

## Notes de version

Voir la fiche mère (une seule entrée pour 83-2a, 83-2b et le retrait de 83-6 ; l'export y est nommé ; assemblée par 83-6, AC-17).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 83 (modèle A), mode non interactif.

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-83/e832a/` (`report-t1`, `e2e-rouge`, `clippy2`, `cible2`,
`final*`, `front-final`, `e2e-final`). Captures : `kesh-gate-logs/epic-tva/epic-83/e832a/captures/`.

### Étape 0 — dépendances relues au code (ligne lue citée)

- 83-1a : `pub struct FormulaireTva` (`kesh-core/src/accounting/vat_form.rs:755`, champs `period`, `figures`,
  `supplies_per_rate`, `acquisitions`, `totals`, `lines`, `warnings`) ; `pub const CHIFFRES_DU_FORMULAIRE: [u16; 19]`
  (`:104`) ; `CHIFFRE_PREALABLE_CHARGES = 400` (`:80`), `CHIFFRE_IMPOT_DU`, `CHIFFRE_AVOIR`, `CHIFFRE_SUBVENTIONS`,
  `CHIFFRE_AUTRES_FONDS` (`:93-99`) ; `CodeAvertissementFormulaire::ALL: [_; 6]` (`:566`), `as_str`, `est_bloquant` ;
  `AvertissementFormulaire.line_id: Option<i64>` (`:630`) ; `PeriodeDuFormulaire.from/till: Option<NaiveDate>`
  (`:687-688`) ; `inscription_a_la_date` (`vat_settings.rs:550`). Conforme à la fiche.
- 83-1b : `rapports::formulaire_tva_rapport<U: Usage>(acces, lecture, year, period: &str, usage)`
  (`services/rapports.rs:1009`, bras export de la trace `:737`) — `period` est un `&str` (segment brut), non un nombre ;
  `EXIGENCES_FORMULAIRE_TVA` (`:173`) ; `annee_du_chemin` déjà `pub(crate)` (importé par `routes/vat_periods.rs:24`) ;
  ligne 20 et `Svc::FormulaireTva` de `services_motif.rs` (`:627`, `:372`), effectifs « vingt lignes pour dix-neuf
  couples » (`:873`) et en-tête « dix-neuf handlers » (`:4`, et non « dix-huit » comme l'écrit l'AC-3 : 83-1b l'avait
  déjà recompté).
- 83-5a : `merge_acquisitions(&[RatedTurnover]) -> Result<Option<MergedAcquisition>, Overflow>` (`kesh-vat/src/tax.rs:264`),
  `MergedAcquisition { line, rates, original_tax, merged_tax }` (`:247`).
- 81-3 : `load_for_company` filtre déjà `CH`/`domestic` (`kesh-db/src/repositories/vat_settings.rs:71-77`).

### Gates réellement exécutés (dernier commit de code `bb46a542d`)

- `cargo fmt --all -- --check` : vert. `cargo clippy --workspace --all-targets -- -D warnings` : vert, 0 avertissement
  (`clippy2`, après correction de deux erreurs du test e2e au premier passage `clippy`).
- Rouge constaté avant le handler : `vat_form_export_e2e` 6/6 en échec (`404`, `e2e-rouge`).
- Ciblé `kesh-report` (`report-t1`) : 21/21. Ciblé `cible2` (e2e de l'export, `services_motif`, `textes_coherents`,
  `vat_form_e2e`, lib `kesh-api`, `kesh-i18n`, `kesh-report`) : **1417 passés**, 7 ignorés (le premier passage, `cible1`,
  avait un rouge du test cp1252 lui-même — le slug anglais `vat-settlement` pris pour une clé brute —, corrigé).
- **nextest complète** (`final`, base remise à zéro, place 1) : **7906 passés**, 24 ignorés, 0 échec (5 lents).
- **Gate frontend** (`front-final`) : `check`, `lint-i18n-ownership`, `test:unit` (**7413** tests, 417 fichiers),
  `build` — tous `rc=0` ; `sitesTotal` non touché (aucun site frontend neuf), vérifié par le test.
- Pas d'E2E Playwright : aucun écran, aucune spec touchée (T7).
- Test ignoré `captures_de_la_recette_visuelle` joué à part (`captures`, 1/1) pour les PDF de la recette visuelle.

### Reprises croisées appliquées (`reprises-croisees.md`)

- « six codes → huit » : 83-4a n'est pas encore développée (ordre C-0-9) ; le remplissage, le PDF, le CSV et G33 lisent
  `CodeAvertissementFormulaire::ALL` (six aujourd'hui), jamais un nombre — rien à changer quand 83-4a ajoutera ses deux
  codes, sinon leurs titres aux quatre catalogues (G33 (c) l'exigera).
- `grep -c 'num:'` → commande de 83-1b : recompte `grep -cE '^        num: [0-9]+,' crates/kesh-api/tests/services_motif.rs`
  = **22** ; l'assertion des couples est désormais calculée (`BTreeSet` des (service, usage)) = 21.
- Nom de fichier aux bornes calendaires (C-2-5) contre bornes assujetties du XML (C-5b-18) : appliqué, écrit à
  `docs/api-external.md`.
- Base 383 du XML ≠ total PDF à plusieurs taux (Q-2-6 / C-2-23) : la ligne unique imprimée est celle de
  `merge_acquisitions` (test d'égalité à la crate) ; `totals.acquisitionBase` n'est imprimée nulle part.
- Fonction de nom de fichier avec suffixe (`-rectificatif` de 83-5b, C-5b-22) : `BornesDuFichier.suffixe` (C-2a-4).
- `acquisition_fusionnee` publique (83-5b P2) : `kesh_report::acquisition_fusionnee`, et sa conversion
  `ligne_fusionnee_en_decimal` (reprise 83-5b l. 350-352).
- Retour à la ligne qui coupe dans le mot en dernier recours (83-3b P3) : `couper_en_lignes`, testé.
- Décision Q-2-1 (PDF dans la langue de la comptabilité) : appliquée (`companies.accounting_language`).

### Completion Notes List

- Route `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv` (`export_vat_period_form`) : format, puis
  `year`, puis le service tracé de 83-1b en `Export(format)` ; identité de la société et inscriptions suisses lues
  avant `exporter` ; rendu, libellés, numéro TVA et nom de fichier dans la fermeture.
- `kesh-report` : module enfant `pdf/vat_form.rs` (sections en fonctions séparées, `couper_en_lignes`, ligne unique
  d'acquisition par `merge_acquisitions`, constantes 399/479), `est_cp1252` public (une définition), `render_vat_form_csv`
  (un enregistrement par contribution, montants exacts, avertissements par ligne) ; dépendance `kesh-vat`.
- `kesh-api` : `validate_format`, `attendu`, `mesurer`, `load_pdf_context`, `render_csv_to_vec`,
  `build_export_response_with_locale` et `build_filename` partagés (`pub(crate)`), ces deux derniers à
  `impl Into<BornesDuFichier>` ; `inscriptions_suisses`, `numero_tva_a_la_date`, `cle_du_titre_d_avertissement` ;
  remplissage des libellés (marques d'isolation retirées) ; commentaire « dix routes d'export ».
- Catalogues : 39 clés `vat-form-*` par locale (`grep -c '^vat-form-'`, chaque catalogue) (bloc `## Story 83-2a`). G33 (a)–(d). G25 lit le module neuf.
- `services_motif.rs` : lignes 21 et 22, effectifs 22/21, en-tête « vingt handlers ».
- `docs/api-external.md` : paragraphe de l'export, ligne du tableau des ressources.
- Ordre « tests d'abord » : les e2e de `vat_form_export_e2e.rs` ont été écrits et constatés **rouges** avant le
  handler (6/6 en échec, `404`, journal `e2e-rouge`) ; pour `kesh-report`, tests et code ont été écrits ensemble
  (pas de constat rouge préalable) — écart à la consigne, déclaré.
- **Écarts à la fiche** : (1) handler nommé `export_vat_period_form` (et non `export_vat_form`), au patron de
  `get_vat_period_form` ; (2) lignes de total par l'aide de ligne du module et non `draw_totals_footer` (C-2a-2) ;
  (3) ligne unique d'acquisition dès deux lignes, mention seulement à deux taux (C-2a-3) ; (4) la capture « 303 à deux
  taux » montre deux taux de vente (normal et réduit, 303 et 313) : en 2025 le calcul ne met pas deux taux au même
  chiffre normal (le changement de taux de 2024 envoie l'ancien taux au chiffre ancien, Q-1-8) — la fixture du test PDF,
  elle, porte deux taux au même chiffre ; (5) aucun manuel touché : la fiche n'en prescrit pas (l'écran et le manuel
  sont 83-2b) ; (6) aucun E2E Playwright : aucun écran (T7).
- **Captures** (thème clair, `pdftoppm -png -r 80`, hors dépôt, produites par le test ignoré
  `captures_de_la_recette_visuelle` sous `KESH_CAPTURES_DIR`) : `close-fr-1.png` (période close, deux taux de vente,
  acquisition à deux taux et sa ligne unique 132.10 / 10.70 au taux de 8.10 %), `close-de-1.png` (même période,
  comptabilité en allemand), `provisoire-avertie-fr-1.png` (période provisoire, avertissement bloquant
  `VAT_TAX_ON_UNTAXED_CODE`, mention du dépôt).
- **Sonde négative G33** : `vat-form-box-479` retirée du catalogue `it-CH` → G33 rouge (« it-CH : clé vat-form-box-479
  absente », journal `sonde-g33`) ; remise → verte (`sonde-g33-retour`).
- Une édition de `kesh-report/src/lib.rs` a été faite par un court script (insertion du module de test et du bloc de
  re-exports) au lieu de l'outil d'édition — écart à la consigne, déclaré ; contenu relu.

### File List

- `Cargo.lock`, `crates/kesh-report/Cargo.toml`
- `crates/kesh-report/src/{lib.rs, pdf.rs, csv.rs, vat_form_fixture.rs}`, `crates/kesh-report/src/pdf/vat_form.rs`,
  `crates/kesh-report/src/pdf/vat_form/tests.rs`
- `crates/kesh-api/src/{lib.rs, routes/reports.rs, routes/vat_periods.rs, services/formulaire_tva.rs, services/rapports.rs}`
- `crates/kesh-api/tests/{vat_form_export_e2e.rs, services_motif.rs, textes_coherents.rs, vat_form_e2e.rs}`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/api-external.md`
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-2a-1 à C-2a-8)

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 9 AC, choix C-2-2 à C-2-7 et C-2-17, questions Q-2-1, Q-2-2.
- 2026-12-06 — **Validation P1** (passe complète, modèle A ; première passe) : **0 CRITICAL, 0 HIGH, 11 MEDIUM,
  8 LOW**, tous de la rédaction d'origine (aucune remédiation antérieure). Lignes recontrôlées à la tête
  `0a6164455` (inchangées). Remédié dans la fiche : renvois à la mère découpée remplacés par 83-1a et 83-1b, et la
  clause « si 83-1 ne l'a pas, 83-2a le fait » retirée (service tracé, `services_motif.rs` lignes 21 et 22, effectifs
  22/21) ; signature du PDF complétée (`VatFormPdfEntete` : numéro TVA, date d'établissement) et chemin du numéro TVA
  et du nom de fichier à travers la fermeture synchrone d'`exporter` ; montants exacts du CSV (`format_amount_iso`
  arrondit) ; en-tête « Période » traduit par `header_period` ; marques d'isolation Fluent et cp1252 des libellés des
  quatre locales, testés ; retour à la ligne des libellés et sections en fonctions séparées (attendus de 83-3b) ;
  forme des titres d'avertissement (kebab, sans variable) et compte par avertissement, non par ligne ; ligne de total
  des acquisitions à plusieurs taux (383 agrégé, conception § 5) ; extracteur de texte du dépôt au lieu d'un patron
  qui ne lit que `/Title` ; colonne `Avertissement` sur chaque enregistrement et plusieurs codes ; libellés par ligne
  construits depuis le formulaire. LOW remédiés : slug anglais au glossaire (`vat-settlement`), suffixe slugifié,
  catégorie sans clé, constantes 399/479 dans `kesh-report`, test « avertissement bloquant → 200 », test `DE` du CSV,
  alias `ExportFormat`, gardes cp1252 et G25 étendues à un module neuf. Choix neufs C-2-18 à C-2-22, question Q-2-6.
  Incohérences relevées dans d'autres fiches (au rapport, non corrigées ici) : 83-3b écrit les clés d'avertissement
  en majuscules (`vat-form-warning-VAT_FORM_…`) et à variables ; 83-2b dit « nombre de lignes » par code. Statut
  laissé `drafted`.
- 2026-12-06 — **Validation P2** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW** avant
  remédiation. MEDIUM : (1) la ligne de total d'un chiffre d'acquisition à plusieurs taux (remédiation P1, C-2-18)
  était une somme des bases et des impôts, alors que la crate écrit une autre ligne (`merge_acquisitions`,
  `kesh-vat/src/tax.rs:264` : taux le plus élevé, base = impôt exact ÷ taux) et que la consigne de l'epic veut « 383
  agrégé comme la crate le fait » — recyclage d'une remédiation de la P1 ; (2) le `400` sur `year` était attribué au
  service de 83-1b, qui reçoit un `year: i32` déjà contrôlé par le handler (83-1b AC-6) — la route aurait laissé la
  forme de `year` sans garde ; remédiation P1 (renvoi à 83-1b) ; (3) l'origine des dix-neuf colonnes du CSV n'était
  pas écrite (`Intitulé`, `Libellé`, `Rôle`, cellules neutralisées), conception d'origine. Remédié : AC-4 (ligne de
  total par `merge_acquisitions`, conversion et cas d'omission, test d'égalité à la crate, visibilité des aides
  de `pdf.rs` et emploi de `draw_totals_footer`, repli de `period.from`/`till`), AC-1 (`annee_du_chemin` dans le
  handler, ordre et tests `year`/`format`), AC-6 (source de chaque colonne, cellules texte), AC-7 (variables de
  `vat-form-supply-rate`), AC-8 (union des `form_boxes`), T1, T2 (commentaire « neuf routes d'export »), Dev Notes
  (dépendance `kesh-vat`), Dépendances (83-5a, 83-1b), choix C-2-23, C-2-18 et Q-2-6 précisés (la P1 reste telle
  qu'écrite). Incohérences relevées dans d'autres fiches (au rapport, non corrigées ici) : 83-5b C-5b-7 lit le numéro
  TVA par `vat_settings::load_for_company` sans réemployer `inscriptions_suisses`/`numero_tva_a_la_date` ; 83-3b écrit
  encore `vat-form-warning-VAT_FORM_…` (déjà relevé à la P1). Statut laissé `drafted`.
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `8c52d301a`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** avant remédiation, tous
  remédiés. Justes au code et cohérentes avec 83-1a et 83-1b : ligne d'acquisition par `merge_acquisitions`
  (`kesh-vat/src/tax.rs:264`, taux le plus élevé, demi loin de zéro) ; dépendance `kesh-report` → `kesh-vat` sans
  cycle (`kesh-vat` sans dépendance, `publish = false` ; `kesh-report` non publié, seul `kesh-import` passe le
  `publish --dry-run` de la CI) ; `annee_du_chemin` (`routes/vat_settings.rs:320`) dans le handler, ordre format →
  `year` → service conforme à 83-1b D-1b-5 ; `period.from`/`till` en `Option` (83-1a AC-14) ; union des
  `form_boxes()` = 14 chiffres, ceux des clés `vat-codes-box-` du catalogue. MEDIUM : (1) la table des colonnes du CSV
  (remédiation P2) excluait `Compte` des cellules passées par `txt`, alors que le numéro de compte est un texte libre de
  dix octets (`routes/accounts.rs:120`) et que tous les CSV du dépôt le neutralisent (`csv.rs:40`, `:118`, `:796`) :
  injection de formule possible par un compte `=1+1` — recyclage d'une remédiation de la P2 ; AC-6 et son test. LOW :
  visibilité de `PdfBuilder` incomplète (champs, méthodes, constantes) — module enfant `pdf/vat_form.rs` ; retour de la
  ligne fusionnée aux `Decimal` du rendu et arrondi comparé par le test ; repli de `period.till` à la date du numéro
  TVA ; `Cargo.toml` et `Cargo.lock` nommés à T1 ; G33 (a) lit `CHIFFRES_COUVERTS` plutôt que de recalculer l'union.
  Valeurs grepées dans la fiche (`Compte`, `vat_form_pdf.rs`, `period.till`, `Option<…>`) : seules restent les entrées
  historiques du Change Log. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-2a-validate-p3.md`. Statut laissé `drafted` :
  un MEDIUM a été rendu (une passe de plus est nécessaire ; sa remédiation ne touche que la fiche).
- 2026-12-06 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit `96052ba54`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, tous
  remédiés, auxquels s'ajoutent quatre reprises croisées (dont aucune n'est un défaut de la P3). Justes au code :
  colonne `Compte` par `txt` (`csv.rs:40-44`, `:118`, `:796` ; `routes/accounts.rs:120`) ; `PdfBuilder` et ses éléments
  privés (`pdf.rs:482-750`, champs, méthodes, constantes) vus d'un module enfant ; conversion `ExactAmount` →
  `Decimal` (`floor_units() -> i128`, `is_exact()`, `UNITS_PER_CENT` = 10¹⁰ donc impôt d'une ligne seule entier en
  10⁻¹² franc, `Decimal::try_from_i128_with_scale` présent en `rust_decimal` 1.43.0 du `Cargo.lock`) ; arrondi du
  rendu (`format_two_decimals`, demi loin de zéro) = `Rounding::Cent` de `kesh_vat::tax::round` (`tax.rs:78-110`) ;
  repli de `period.till` ; `kesh-vat` sans dépendance, absente de `kesh-report/Cargo.toml` et de l'entrée `kesh-report`
  du `Cargo.lock` ; `CHIFFRES_COUVERTS` (`vat_codes.rs:694`, 14 chiffres, test `:1142`). LOW : (1) `Decimal::new(line.
  tax_rate.hundredths(), 2)` ne compile pas (`u32` pour un `i64`) — `i64::from`, recyclage de la P3 ; (2) module enfant
  `pdf/vat_form.rs` privé : `lib.rs` re-exporte par `pdf::…` (`lib.rs:71-111`), d'où un `pub use` dans `pdf.rs`, et la
  garde cp1252 s'arrête sur `.expect("borne des tests")` si le fichier n'a pas de module de tests ; (3) `vat_form.rs`
  désignait désormais deux fichiers (`kesh-core` et le module enfant) à la phrase des constantes 399 et 479 : qualifié.
  Reprises croisées appliquées : « six codes » d'avertissement, huit après 83-4a (AC-7, tableau des tests) ; commande
  de recompte de l'AC-3 remplacée par celle de 83-1b ; nom de fichier aux bornes calendaires contre bornes assujetties
  du XML (C-2-5) ; ligne 383 du PDF contre l'élément du XML et `totals.acquisitionBase` (tableau des dépendances).
  Valeurs grepées dans la fiche (`six codes`, `grep -c 'num:'`, `hundredths()`, `vat_form.rs`) : seules restent les
  entrées historiques du Change Log. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-2a-validate-p4.md`. Aucun finding
  au-dessus de LOW, remédiation limitée à la fiche : validation terminée, statut `ready-for-dev`.
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées : **Q-2-1 tranchée** — le PDF est dans la langue de
  la comptabilité ; relu au code, c'est la colonne `companies.accounting_language` que lit déjà `identite_societe`
  (`services/rapports.rs:1088-1107`), ce que C-2-3 et l'AC-5 appelaient « langue de la société » : rien à corriger,
  AC-5, C-2-3 et Q-2-1 précisés. **Q-1-3 et Q-1-8 tranchées** (calcul de 83-1a) : une diminution hérite du code de la
  ligne diminuée (exportation négative au 200 et au 220, jamais au 235 ; 235 réservé aux ventes imposables), une
  diminution d'une vente ancienne au chiffre et au taux anciens tant que le formulaire les porte — Dev Notes : le PDF
  rend toute ligne de `suppliesPerRate`, chiffre ancien compris. Aucun AC ajouté ; aucune mention « Q-1-8 ouverte » ni
  « diminution d'une exportation au 235 » n'était dans la fiche. Statut inchangé.
- 2026-12-07 — **Développement** (modèle A) : étape 0 (dépendances de 83-1a, 83-1b, 83-5a relues au code, lignes citées
  au Dev Agent Record ; écart relevé : l'en-tête de `services_motif.rs` disait déjà « dix-neuf handlers », non
  « dix-huit »), reprises croisées appliquées ; route d'export, PDF (module enfant `pdf/vat_form.rs`), CSV, catalogues
  (39 clés par locale), G33, lignes 21 et 22, `docs/api-external.md`. Choix C-2a-1 à C-2a-8 au registre. Gates au
  dernier commit de code `bb46a542d` : nextest complète 7906/7906, gate frontend vert (7413 tests), clippy et fmt verts ;
  pas d'E2E Playwright (aucun écran). Statut `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 10 LOW. Prémisses relues au
  code (`vat_form.rs:536` `if du_chiffre.len() < 2`, `kesh-core/.../vat_form.rs:502-507` contribution sans catégorie,
  test e2e `.find(|l| l["box"] == …)`). **Corrigés en un lot (LOW du périmètre)** : LOW-1 (`docs/api-external.md` : la
  ligne unique du chiffre d'acquisition s'imprime dès deux lignes, la mention « taux différents réunis » quand les
  taux diffèrent) ; LOW-2, côté documentation seulement (le CSV ne porte pas la catégorie : deux catégories au même
  taux et au même chiffre s'y additionnent) ; LOW-6 (le test CSV ↔ JSON vérifie aussi, en sens inverse, que chaque
  montant non nul de `figures` hors 289, 299, 500, 510 et de `suppliesPerRate` / `acquisitions` a ses enregistrements) ;
  LOW-7 (test à deux sociétés : numéro TVA, écriture et lignes de B absents du PDF et du CSV de A ; export des deux
  formats par un utilisateur `Consultation`) ; LOW-8 (`comme_relu` : table cp1252 complète de 0x80 à 0x9F, hors
  l'ellipse que l'extracteur normalise déjà). LOW-3 : relu, aucun correctif sur le contenu (écart de process déjà
  déclaré). LOW-4 : laissé à l'orchestrateur (`sprint-status.yaml`). **Renvoyés en issue** (aucune ouverte ici) : LOW-2
  (catégorie sur la contribution ou colonne `Catégorie` au CSV), LOW-5 (libellés dynamiques du PDF hors contrôle
  cp1252, angle mort commun, #943), LOW-10 (`span.enter()` tenu à travers des `.await` dans les handlers d'export).
  LOW-9 : note pour 83-5b, aucun correctif. Fichiers de production touchés : aucun (tests et `docs/api-external.md`).
  Valeur grepée (`à plusieurs taux`) : seules restent les entrées historiques de la fiche. Gates réellement passés :
  `cargo fmt --all -- --check` vert ; clippy du workspace (`-D warnings`) vert ; nextest ciblée
  `binary(vat_form_export_e2e)` : 7 passés, 1 ignoré (aucun fichier de `kesh-db` touché ; ni gate frontend, ni E2E
  Playwright : aucun écran touché). Rapport : `kesh-gate-logs/epic-tva/epic-83/83-2a-review-p1.md`.

- **Clôture de la revue** (orchestrateur, 2026-12-07) : revue de code P1 complète 0/0/0/10 ; lot des LOW du périmètre
  (`a86b9bad1`, tests et guide d'API seulement, aucune ligne de production) ; trois LOW hors périmètre proposés en
  issues (catégorie au CSV, cp1252 des libellés dynamiques, `span.enter()` des exports). Gate final : nextest complète
  7906/7906 à `bb46a542d` (dernier commit de code de production), clippy vert et `vat_form_export_e2e` 7/7 à
  `a86b9bad1`, front.sh vert à `bb46a542d`. Statut : done.
