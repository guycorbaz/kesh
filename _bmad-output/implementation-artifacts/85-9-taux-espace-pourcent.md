# Story 85-9 : Une espace avant « % » dans les taux

Status: done

*Epic 85 « Les documents codés » (TVA-5). Correction de fin d'epic, relevée par l'Epic 87 à sa reprise de l'Epic 85
(refs #2053).*

## Contexte

Le formateur unique des taux de 85-4a/85-4b (`format_vat_rate` au serveur et au PDF, `formatSwissRate` plus le gabarit
`common-vat-rate` à l'écran) collait « % » au nombre en italien et en anglais (« 8.1% »). Le mainteneur a décidé sur
#2053 qu'une espace précède « % » dans les quatre langues : « 8,1 % » en fr-CH, « 8.1 % » en de-CH, it-CH et en-CH.
L'Epic 104 (branche `pr/tva-104`, commits `192f4801b`, `14ec8fe74`, `270e3cd44`, `c61c5d126`, `54a399657`) applique
déjà cette règle aux taux qu'elle touche ; cette story l'applique aux taux de l'Epic 85, sous la **même forme**, pour
que la reprise de `main` ne produise ni deux règles ni deux constantes.

**Hors périmètre** : tout taux qui n'est pas de l'Epic 85 (il vient de `main` et passera avec la reprise) — dont le
formulaire de TVA (`kesh-report/src/pdf/vat_form.rs`, Epic 83, traité par 104). *(Annoté le 2026-12-17 : l'`<option>{v}%</option>`
d'`InvoiceForm.svelte` et le `TVA {p.vatRate}%` de `ProductPicker.svelte`, code de `main`, sont entrés dans le
périmètre par décision du coordinateur — voir le Change Log, « Complément ».)*

## Critères d'acceptation

- **AC-1** — `format_vat_rate` rend `{nombre} %` (espace ordinaire U+0020) dans les quatre langues, la virgule en
  français ; aucune espace insécable.
- **AC-2** — Les 19 clés de l'inventaire de 85-4b (AC-18), plus les deux autres clés de l'Epic 85 qui écrivent un taux
  suivi de « % » (`invoices-warning-rate-from-code-no-line`, 85-4b revue P1 ; `supplier-invoices-line-vat-proposal-not-applied`,
  85-7b), portent `{ $var } %` dans les quatre catalogues ; aucun gabarit d'aucun catalogue ne colle une variable à « % ».
- **AC-3** — Le PDF (colonne *TVA*, pied complet et compact, ancien récapitulatif, rappel) imprime l'octet 0x20 entre
  le nombre et « % », dans les quatre langues ; ni 0xA0, ni rien.
- **AC-4** — Les tests qui figeaient l'ancien rendu passent au nouveau ; un test rougit si l'espace disparaît dans l'une
  des quatre langues (Rust et Vitest) ; une mutation le montre.
- **AC-5** — Références de rendu `kesh-qrbill/tests/fixtures/apres-85-6/` recapturées (empreintes et `sources.sha256`),
  seuls les taux changeant.
- **AC-6** — Manuel FR (`facturation.tex`, R475) à la nouvelle règle ; `docs/api-external.md` sans copie du symptôme.
- **AC-7** — Captures en thème clair : un écran de saisie avec un taux, le PDF d'une facture codée en anglais.

## Forme retenue et alignement sur l'Epic 104

- **Caractère** : l'espace **ordinaire** partout, comme 104 : ses catalogues écrivent `{ $rate } %` (U+0020, vérifié à
  l'octet sur `192f4801b`), et son PDF imprime l'octet 0x20 (test `l_espace_entre_le_taux_et_son_signe_est_l_octet_0x20_du_flux`).
- **Pas de constante `INSECABLE` dans `kesh-qrbill`.** Chez 104, U+00A0 n'est qu'un **marqueur interne** de la coupe des
  lignes du formulaire de TVA (`couper_en_lignes`), rendu en 0x20 avant tout rendu, parce que ce formulaire coupe un
  texte qui contient des taux. Le PDF de facture de l'Epic 85 ne coupe jamais un texte qui porte un taux : la colonne
  *TVA* est une cellule, les libellés du pied se tronquent (`truncate_display`, borne `PIED_LIBELLE_MAX_CHARS`, le plus long
  libellé tient : `la_base_du_pied_n_est_jamais_tronquee`), les mentions (seules lignes coupées, `couper_ligne_a`) ne
  portent aucun taux. Un marqueur n'y aurait rien à lier ; U+00A0 imprimé serait retiré par `lopdf` (pas d'octet
  imprimable en WinAnsi) et collerait le signe. Le flux imprimé est donc **identique** à celui de 104 (0x20), sans
  seconde constante ni seconde exemption de la garde cp1252 (`EXEMPTIONS_CP1252` reste propre à `pdf/vat_form.rs` de
  104). La garde existante `l_ecriture_des_taux_ne_porte_ni_insecable_ni_hors_winansi` le tient.
- **Fusion avec `main`** : les clés communes avec 104 (`vat-codes-select-option*`, `common-vat-rate-option-not-valid-at-date`,
  `invoice-line-vat-rate-not-valid-at-date-error`, et depuis la revue de code P1 les trois `error-vat-rate-not-valid-*`)
  prennent ici le même texte que chez 104 ; les `product-vat-*-2018`, que 104 garde écrites en dur (« 7.70 % »), sont
  des gabarits depuis 85-4b : le conflit se résout en gardant le gabarit (`{ $rate } %`), même espace. **Place du
  « % »** (revue P1, M1) : une seule règle des deux côtés, le gabarit le pose et le code n'écrit que le nombre — au
  serveur, `vat_rate_not_valid_at_date_response` reprend le texte de 104 (`taux_court`, `locale_de_l_installation`,
  repli `{rates} %`), d'où une seule copie à la fusion ; à l'écran, `libelleTauxHorsDate` garde la version de 85-4b
  (nombre par `formatSwissRate`, pendant frontend de `taux_court` ; « % » par le gabarit commun). Un « % » doublé ou
  perdu rougit `les_refus_de_taux_hors_vigueur_portent_un_seul_pourcent` (serveur) et
  `taux-hors-date-quatre-langues.test.ts` (écran). Aucune règle concurrente.

## Fusion

- **Taux du manuel : la forme de 104 l'emporte, manuel et `forme_latex` ensemble** (revue de code P2, M1) : virgule
  décimale et insécable LaTeX, « 8,1~\% », comme l'écran fr-CH (« 8,1 % »). Les cinq sites de cette story
  (`carnet-d-adresses.tex`, ligne *Taux TVA* ; `ecritures-comptables.tex:101` ; `rapports-comptables.tex`, ligne
  *TVA due*, paragraphe *Part non déductible* et bloc `taux-2018-2023`) et `forme_latex` (garde G1,
  `crates/kesh-db/src/repositories/vat_rates.rs`, module de tests) sont des copies au caractère près de `pr/tva-104`.
  À la fusion, un conflit sur ces lignes se résout en prenant **les deux** du côté de 104 : manuel seul ou
  `forme_latex` seul ferait rougir G1 (`le_manuel_cite_les_taux_poses_par_kesh`).
- Le paragraphe *Part non déductible* diffère encore de 104 par les guillemets de « taux inconnu à la date » (`«~…~»`
  ici, posés par 85-8b, `ea82e6dc9`) : écart antérieur à cette story, sans rapport avec les taux ; le conflit, s'il
  survient, garde la forme `«~…~»` du manuel.

## Sites touchés (recomptés depuis le diff)

- `crates/kesh-core/src/accounting/vat_lines_documents.rs` (`format_vat_rate`) et ses tests (table + test neuf) ;
- catalogues `it-CH` et `en-CH` : 21 clés chacun (42 lignes) et le commentaire d'en-tête du bloc 85-4b (2 lignes) ;
  fr-CH et de-CH déjà conformes ;
- `kesh-api` : `helpers.rs` (test), `errors.rs` (commentaire, test), `tests/vat_codes_libelles.rs` (gabarit unique) ;
- `kesh-qrbill` : `src/pdf.rs` (commentaire, 6 attentes, test neuf), `tests/rendu_avant_apres.rs` (motif de la
  recapture), `tests/fixtures/apres-85-6/` (9 empreintes + `sources.sha256`), `examples/capture_qr_facture.rs` (pièce
  anglaise de la recette) ;
- frontend : `ecriture-des-taux.test.ts`, `InvoiceSettlements.vat-shares.test.ts`, commentaire de
  `vat-rates-at-date.svelte.ts` ; `tests/e2e/vat-rate-at-date.spec.ts` (attente périmée depuis 85-4b, voir Change Log) ;
- manuel `docs/manual/fr/chapitres/utilisateur/facturation.tex` (R475).

`docs/api-external.md` : aucune copie du symptôme (grep `[0-9]%` et `}%` : seules des formes « 8,1 % » en prose).
`sitesTotal` : inchangé (aucun appel `i18nMsg` ajouté ni retiré).

## Tests

- Rust : `format_vat_rate_rend_les_chaines_de_l_ecran` (table it/en à la nouvelle forme),
  `format_vat_rate_met_une_espace_avant_le_signe_dans_les_quatre_langues` (neuf),
  `l_espace_avant_le_signe_est_l_octet_0x20_dans_les_quatre_langues` (neuf, octets bruts des opérandes `Tj`),
  `les_taux_s_ecrivent_par_locale_au_pied_au_compact_et_en_colonne`, `langue_taux_des_quatre_locales`,
  `les_refus_de_taux_hors_vigueur_portent_un_seul_pourcent` (revue P1 ; remplace `taux_d_un_message_comme_a_l_ecran_dans_les_quatre_langues`), `chaque_cle_de_taux_porte_son_taux_dans_la_graphie_de_sa_locale`,
  `neuf_pieces_chiffrees_se_rendent_comme_a_la_85_6`.
- Vitest : `ecriture-des-taux.test.ts` (inventaire + deux clés, règle unique ; « une espace avant « % » dans chacune des
  quatre langues » : chaîne complète et aucun gabarit collé, par locale), `InvoiceSettlements.vat-shares.test.ts`.
  `taux-hors-date-quatre-langues.test.ts` (revue P1 : `libelleTauxHorsDate` et `libelleTaux` rendus par les quatre
  catalogues, un seul « % »). Les tests neufs d'`InvoiceForm` et de `ProductPicker` passent par le texte de repli du
  mock `i18nMsg` (`'{ $rate } %'`) : ils tiennent le site et `formatSwissRate`, non les catalogues, que tiennent
  `ecriture-des-taux.test.ts` et `taux-hors-date-quatre-langues.test.ts`.
- **Mutations** (journaux sous `kesh-gate-logs/epic-tva/epic-85/e859/`) :
  - `format_vat_rate` en anglais remis à `{nombre}%` : `mutation-en-colle.log`, **5 rouges sur 5** (les deux tests de
    `kesh-core`, l'octet brut, l'écriture par locale, les références de rendu) ; rétablie.
  - `common-vat-rate` d'it-CH remis à `{ $rate }%` : `mutation-it-vitest.log`, **5 rouges** (gabarit it-CH, deux cas de la
    table, chaîne complète it-CH, aucun gabarit collé it-CH) ; rétablie, `vitest-cible.log` 177/177.

## Captures (thème clair)

`kesh-gate-logs/epic-tva/epic-85/85-9/captures/` : `01-saisie-facture-taux-fr.png` (saisie d'une facture codée, taux
« 0 % », « 8,1 % », pied « TVA 8,1 % », run E2E de la story) ; `02-facture-codee-en.pdf` et `02-facture-codee-en-1.png`
(facture codée en anglais : colonne « 8.1 % », « 2.6 % », pied « VAT 8.1 % on CHF 1'000.00 »). Revue P1 (M2) :
`03-selecteur-article-fr.png` et `03-selecteur-article-en.png` (sélecteur d'article : « TVA 8,1 % » en fr-CH, « TVA
8.1 % » en en-CH, là où l'écran écrivait « TVA 8.10% »), `04-saisie-facture-taux-en.png` (saisie d'une facture en
en-CH : options « 8.1 % », « 2.6 % », pied « VAT 8.1 % », « VAT 2.6 % ») et `04-saisie-facture-taux-fr.png`.

## Notes de version

- Les taux s'écrivent avec une espace avant « % » dans les quatre langues : « 8,1 % » en français, « 8.1 % » en
  allemand, en italien et en anglais — à l'écran, dans les messages et sur le PDF des factures, avoirs et rappels. Un
  PDF figé n'est pas réécrit.

## Change Log

- 2026-12-17 — Développement (refs #2053). Forme alignée sur l'Epic 104 : espace ordinaire, octet 0x20 au flux ;
  pas de constante `INSECABLE` dans `kesh-qrbill` (motif ci-dessus). Références `apres-85-6/` effacées puis recapturées
  par `capturer_references_apres_85_6` ; diff des textes avant/après : seuls les taux (`8.1%` → `8.1 %`, `0%` → `0 %`,
  libellés du pied). Le premier E2E partiel a rougi sur `vat-rate-at-date.spec.ts:87` en fr-CH (« 7.70% » attendu,
  « 7,7 % » reçu) : attente périmée depuis 85-4b (`07ff2c3d5`, `ef08c88bb`), sans rapport avec it/en ; corrigée dans la
  story (même règle d'écriture des taux), E2E rejoué.

- 2026-12-17 — **Complément (décision du coordinateur)** (refs #2053). #2053 vaut pour tout le produit : les deux sites
  de `main` qui collaient le signe entrent dans le périmètre.
  - **Sites** : `ProductPicker.svelte` — `TVA {p.vatRate}%` remplacé par `TVA {libelleTaux(p.vatRate, i18nLocale())}`
    (formateur unique ; « TVA 8,1 % », « TVA 8.1 % » hors du français) ; `InvoiceForm.svelte` — l'`<option>{v}%</option>`
    n'existe plus sur la branche : 85-4b l'a remplacé par `libelleTaux(v, i18nLocale())` (`07ff2c3d5`) ; aucun
    changement de code, un test le tient désormais dans les quatre langues. Deux commentaires remis à la forme espacée
    (`invoices.types.ts` « TVA {taux} % », `SupplierInvoiceForm.svelte` « option fixe `0 %` »).
  - **Tests** : `ProductPicker.test.ts` (neuf, 4 cas : fr-CH « TVA 8,1 % », de/it/en-CH « TVA 8.1 % », aucun chiffre
    collé à « % ») ; `InvoiceForm.test.ts` — locale du mock rendue réglable (`vi.hoisted`, remise à fr-CH avant chaque
    test), 4 cas « 85-9 — options du taux en … » (`8,1 % / 2,6 % / 0 %`, `8.1 % / 2.6 % / 0 %`). Ciblé : 139/139
    (`e859/compl-vitest.log`).
  - **Mutations** (`e859/mutation-sites-main.log`, jouées ensemble, fichiers de test indépendants) : `ProductPicker`
    remis à `{p.vatRate}%` → 4 rouges sur 4 ; option d'`InvoiceForm` remise à `{v}%` → 8 rouges (les 4 cas neufs,
    `AC-B8 — une ligne à taux actif`, 3 tests du taux à la date) ; 12 rouges, 127 verts ; rétablies.
  - **Grep du symptôme** dans `frontend/src` (`[0-9}]%`, `}%<`), sites restants : styles CSS (`color-mix(… 22%, …)`,
    largeurs `w-[30%]`, `translate-y-[calc(-50%…)]`) — pas des taux affichés ; `ProjectReturnView.svelte:17`
    (rendement d'un projet, `44.44%`) et `ScoreBadge.svelte:32` (score de rapprochement) — pourcentages qui ne sont pas
    des taux de TVA, code de `main` hors de l'Epic 85, avec en plus un séparateur décimal non localisé pour le premier :
    non traités ici, à tracer en issue par le coordinateur.
  - **Gates** au commit de code `dfd05b2b5` : `cargo fmt --check` vert (aucun Rust touché, pas de nextest) ;
    `front.sh 9 final-compl` : check, lint-i18n-ownership, test:unit **9346 tests (528 fichiers)**, build, verts ;
    E2E partiel (port 3860 : invoices, invoice-vat-codes, vat-rate-at-date, products, product-revenue-account,
    invoice-pied-par-taux, invoice-comment-lines, invoice-line-reorder) **59 passés, 1 échec** (`e859/e2e-compl/`) :
    `invoice-comment-lines.spec.ts:176` attend `colspan="6"` sur la ligne de commentaire de l'avoir, l'écran rend 7
    depuis la colonne ajoutée par 85-5 (`fc86dc015`) — attente périmée, sans rapport avec cette story, à tracer.
  - Fichier d'epic (l. 187-189 et 485) mis à la forme de #2053 ; l. 191, citation de l'ancienne forme de préparation,
    laissée telle quelle (historique). Registre : C-0-14 annoté.

- 2026-12-17 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW (refs #2053).
  - **M1 corrigé** (prémisse vérifiée : `errors.rs` écrivait « % » par `format_vat_rate`, gabarits `{ $rates }` sans
    signe ; `pr/tva-104` : `{ $rates } %` et `taux_court`, `errors.rs:3808` de 104). Décision de l'orchestrateur :
    une seule règle, celle de 104. Les trois `error-vat-rate-not-valid-*` des quatre catalogues portent `{ $rates } %`
    (texte identique à 104, comparé ligne à ligne) ; `vat_rate_not_valid_at_date_response` et
    `locale_de_l_installation` reprennent le texte de 104 mot pour mot (`taux_court`, replis `{rates} %`) ;
    `taux_d_un_message` et `locale_des_messages` (85-4b) retirés, leur test unitaire avec. Écran : `libelleTauxHorsDate`
    garde la forme de 85-4b (nombre par `formatSwissRate`, pendant de `taux_court` ; « % » par le gabarit commun aux
    deux branches) : revenir au taux brut de 104 aurait rendu « 8.10 % » en français, contre AC-18 de 85-4b ; aucun
    « % » de plus d'un côté ni de l'autre. Tests neufs : `les_refus_de_taux_hors_vigueur_portent_un_seul_pourcent`
    (`vat_codes_libelles.rs`, remplace `les_refus_de_taux_hors_vigueur_n_ajoutent_pas_de_pourcent` : message rendu
    par le serveur dans les quatre langues, trois bases, un et deux taux, un seul « % ») et
    `taux-hors-date-quatre-langues.test.ts` (écran, quatre catalogues). Commentaire de `vat_rate_at_date_e2e.rs`
    remis à `taux_court`. Fiche (§ Fusion) et registre (C-0-14) disent la règle et les tests.
  - **Mutations** (`e859/`) : serveur écrivant « % » en plus → `mutation-m1-serveur-double.log`, 1 rouge
    (« 7,7 % ; 3,7 % % ») ; `error-vat-rate-not-valid-today` d'it-CH sans « % » → `mutation-m1-serveur-sans.log`,
    1 rouge ; écran passant `libelleTaux` au gabarit → `vitest-m1-mut1.log`, 4 rouges sur 4 (« 8,1 % % ») ;
    `common-vat-rate-option-not-valid-at-date` d'en-CH sans « % » → `vitest-m1-mut2.log`, 1 rouge. Toutes rétablies.
  - **M2 corrigé** : captures du sélecteur d'article (fr-CH, en-CH) et de la saisie d'une facture en en-CH (§ Captures),
    prises par un spec temporaire non versionné (KESH_LANG=en pour la seconde instance).
  - **LOW du périmètre, corrigés** : L1 `invoices.rs:350` « TVA {taux} % » ; L2 — la recapture de `apres-85-6/` a
    aussi rafraîchi l'empreinte de `types.rs` dans `sources.sha256`, périmée depuis 85-6b1 (`21809046f`) — seuls les
    taux changent dans les textes ; L3 — manuel : `carnet-d-adresses.tex:95`, `ecritures-comptables.tex:101`,
    `rapports-comptables.tex:538`, `:550` (même ligne que 104, `14ec8fe74`) et `:899` à l'insécable LaTeX `~\%` ;
    la garde G1 de `kesh-db` (`forme_latex`, `vat_rates.rs`) cherche désormais `8.1~\%` ; grep `[0-9]\\%` sans `~` sur
    `docs/manual` : vide ; L6 — portée des tests d'`InvoiceForm` et de `ProductPicker` écrite au § Tests.
  - **LOW hors périmètre** (L4 rendements de `kesh-report` collés, L5 « TVA »/« CHF » en dur de `ProductPicker`) :
    déjà au registre des issues à ouvrir, non touchés.
  - **Gates** : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert (`e859/clippy-p1.log`) ; nextest ciblé
    (`vat_codes_libelles`, `vat_rate_at_date_e2e`, tests `errors::` de `kesh-api`, `vat_rates::` de `kesh-db`)
    73/73 (`e859/cible-p1.log`) ; nextest complet **9117 passés, 31 ignorés** (`e859/final-p1.log`, dev2) ;
    `front.sh 9 final-p1` : check, lint-i18n-ownership, test:unit **9350 tests (529 fichiers)**, build, verts ;
    E2E partiel (vat-rate-at-date, products, invoice-vat-codes — ce motif prend aussi supplier-invoice-vat-codes —,
    port 3860) **26 passés, 0 échec**, plus le spec de capture (`e859/e2e-p1/`, place 2 obtenue par `place.sh`).

- 2026-12-18 — **Revue de code P2** (passe ciblée sur `72e3b54b5`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW (refs #2053).
  - **M1 corrigé** (décision du coordinateur) : la forme de l'Epic 104, « 8,1~\% » (virgule, comme l'écran fr-CH),
    reprise telle quelle au manuel FR et dans `forme_latex`. Note : `forme_latex` se trouve dans le module de tests de
    `crates/kesh-db/src/repositories/vat_rates.rs` (garde G1), et non dans `textes_coherents.rs`. Copie au caractère
    près de `pr/tva-104` : `carnet-d-adresses.tex` (ligne *Taux TVA*), `ecritures-comptables.tex:101`,
    `rapports-comptables.tex` (ligne *TVA due* et bloc `taux-2018-2023`), et `forme_latex` avec son commentaire de
    doc. Le paragraphe *Part non déductible* (`:550`) n'avait que `100~\%`, déjà identique à 104. Contrôle (dans le
    worktree) :
    `diff <(grep -F '<repère>' <f>) <(git show pr/tva-104:<f> | grep -F '<repère>')` pour les trois lignes repères
    (`Taux TVA} : le sélecteur`, `Vente d'une marchandise à crédit`, `TVA due} : la TVA facturée`),
    `diff <(sed -n '/taux-2018-2023:debut/,/taux-2018-2023:fin/p' …) <(git show pr/tva-104:… | sed -n …)` pour le bloc,
    et la même chose sur `fn forme_latex` et son commentaire de doc : **les cinq `diff` sont vides**. Écart restant à
    la ligne 550 : les guillemets `«~…~»` posés par 85-8b (`ea82e6dc9`), sans rapport avec les taux (voir § Fusion).
    `grep -rnE '[0-9]\.[0-9]~\\%' docs/manual/fr` ne rend plus que `facturation.tex:703`, qui cite la forme allemande ;
    `grep -rnoE '[0-9]\\%' docs/manual/fr` ne rend rien. Le § Fusion dit que la forme de 104 l'emporte, manuel et
    `forme_latex` ensemble.
  - **PDF** : `user-manual` régénéré hors du dépôt (`tmp/manuel-m1-859/`, `make user`, stable en trois passes), texte
    aplati (`pdftotext | tr '\n' ' ' | tr -s ' '`) : « TVA 8,1 % », « (0 %, 2,6 %, 3,8 %, 8,1 %) »,
    « (8,1 %, 3,8 %, 2,6 % », « 7,7 % (taux normal), 3,7 % (hébergement) et 2,5 % », une occurrence chacun ;
    aucun `[0-9]%` collé. Seul « 8.1 % » restant : la forme allemande citée par `facturation.tex:703`. Aucun PDF commité.
  - **L1, L2, L3** : aucune action. L2 est déjà proposé en issue.
  - **Gates** : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert (`e859/clippy-p2.log`) ; nextest ciblé
    `binary(textes_coherents) | test(le_manuel_cite_les_taux_poses_par_kesh)` : **70/70 passés**, G1 comprise
    (`e859/p2.log`, lancé par `place.sh 1`, journal : serveur dev4). Aucun Rust de production touché (`forme_latex`
    est dans `mod tests`) : le nextest ciblé suffit, pas de nextest complet.

## Dev Agent Record

- Gates : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert (`e859/clippy.log`) ; au commit de code
  `1a5e903ff` : nextest complet **9118 passés, 31 ignorés** (`e859/final.log`, dev2), front **check, lint-i18n-ownership,
  test:unit 9338 tests (527 fichiers), build** verts (`e859/final/`) ; E2E partiel (invoice-vat-codes, vat-rate-at-date,
  products, port 3860) : 17 passés, 1 échec (l'attente périmée ci-dessus) (`e859/e2e-final/`) ; au dernier commit de
  code `c78bf1adc` (correctif de la seule chaîne attendue du spec E2E) : E2E partiel des mêmes trois specs **18 passés,
  0 échec** (`e859/e2e-final-2/`). Nextest et front n'ont pas été rejoués à `c78bf1adc`, qui ne touche qu'une chaîne
  d'un spec Playwright, hors de leur périmètre.
- Aucune migration, aucune route touchée.
- 2026-12-18 — **Revue de code P3** (passe ciblée sur `48adb926c`, modèle A) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**. Les cinq `diff` contre `pr/tva-104` rejoués : vides. Seconde mutation de G1 (taux collé hors des lignes repères) : G1 ne rougit pas — L2 de la P2 confirmé, issue P3 déjà proposée (portée de G1). **Correction du décompte du PDF** (L2 de cette passe ; l'entrée P2 reste telle quelle, relevé daté) : dans le manuel utilisateur régénéré, « TVA 8,1 % » figure **4 fois**, non une ; les trois autres formes citées par l'entrée P2 y figurent une fois chacune. L1 déjà proposé en issue. **Boucle close** : P1 0/0/2/6 → P2c 0/0/1/3 → P3c 0/0/0/2. Statut `done`.
