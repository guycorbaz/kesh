# Story 78-5-textes-interface : huit défauts de texte de l'interface (#1727, #1819, #1838, #1718, #1724, #1725, #1537, #1812)

Status: drafted

## Story

En tant que **utilisateur de Kesh en français, en allemand, en italien ou en anglais**,
je veux que **chaque texte de l'interface soit dans ma langue, ponctué à ma manière, et chaque libellé relié à son champ**,
afin de ne plus lire un « Close » anglais, un « Vorschau : » à la française ou un code Stripe brut à l'écran.

- Issues (toutes **P4**) : [#1727](https://github.com/guycorbaz/kesh/issues/1727), [#1819](https://github.com/guycorbaz/kesh/issues/1819), [#1838](https://github.com/guycorbaz/kesh/issues/1838), [#1718](https://github.com/guycorbaz/kesh/issues/1718), [#1724](https://github.com/guycorbaz/kesh/issues/1724), [#1725](https://github.com/guycorbaz/kesh/issues/1725), [#1537](https://github.com/guycorbaz/kesh/issues/1537), [#1812](https://github.com/guycorbaz/kesh/issues/1812). **Epic 78**, release visée v0.23.1 (la première sacrifiée si le temps manque, d'après l'epic).
- **Aucune migration, aucun changement d'API, aucune règle métier.** Des textes et un attribut d'accessibilité. Release `c`.
- Modules touchés : frontend seul (voir le tableau), les quatre catalogues i18n, `i18n-keys.test.ts`, manuel FR.
- **Aucune issue n'est déjà corrigée** : les huit défauts ont été relus au code de `origin/main` (v0.23.0) le 2026-12-03 ; aucun paragraphe « Issues à fermer ».

## Dérogation règle de splitting — signal au Project Lead

**La règle** (CLAUDE.md, *Règle de splitting préventif*) : découper avant `bmad-create-story` une story qui touche **plus de cinq modules**, un module étant un domaine du frontend dont le code de production change. **Cette story en touche neuf** : `components/ui/dialog`, la coque `routes/(app)/+layout.svelte`, `features/reports`, `features/reconciliation`, `features/stripe`, `features/journal-entries` (+ `features/supplier-invoices`, `features/homepage`, `routes/(app)/settings`, `routes/(app)/bank-accounts` pour #1819 seule).

**Constat, sans trancher** : sept des huit issues touchent un ou deux domaines chacune ; **c'est #1819 (21 sites, 11 fichiers) qui fait dépasser la borne**, et c'est un déploiement mécanique d'un motif. **Proposition** : garder 78-5 à sept issues (cinq domaines : `ui/dialog`, layout, `reports`, `reconciliation`, `stripe`), et sortir **#1819 en story 78-5b** (« story zéro » = le motif posé ici par #1727 et le helper de D2 ; puis déploiement mécanique, revu fichier par fichier). **La fiche est rédigée pour les huit**, #1819 en bloc **séparable** (D2, tâches finales) : si le Project Lead tranche pour le découpage, le bloc passe tel quel dans la fiche 78-5b. Le plan de repli de l'epic (« couper 78-5 d'abord ») reste ouvert.

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

| Issue | Code défectueux |
|---|---|
| #1727 | `frontend/src/lib/components/ui/dialog/dialog-content.svelte` l. 42 : `<span class="sr-only">Close</span>`, anglais en dur ; tout dialogue qui garde `showCloseButton` (par défaut) l'annonce aux lecteurs d'écran, quelle que soit la langue. |
| #1819 | 21 sites, `grep -rnE "\)\}\s*:\s*(\{\|$\|<)" frontend/src --include=*.svelte` : le deux-points est écrit **après** l'appel `i18nMsg`, avec une espace en dur (`)} :`, **15 sites**) ou sans espace (`)}:`, **6 sites** : `supplier-invoices/import/+page.svelte` l. 552 et 555, `IncomeStatementView.svelte` l. 149, `JournalReportView.svelte` l. 122, 127, 137). Résultat : « Vorschau : » en DE, IT et EN (espace à la française) et, aux six sites sans espace, « Total débit: » en français. Précédent : la 71-2a (`settings-invoicing-format-preview-label`, `settings/invoicing/+page.svelte` l. 493, 526, 562) met le deux-points **dans la clé**, avec une espace insécable U+00A0 en fr-CH seulement ; son test est `settings-invoicing-page.test.ts` l. ~940. *Les numéros de ligne de l'issue ont dérivé (par exemple `bank-accounts/+page.svelte` l. 1691, non 1611) : le développeur relance le grep et se sert de **sa** sortie.* |
| #1838 | `frontend/src/routes/(app)/+layout.svelte` l. 107 : `{ i18nKey: 'nav-invoices', fallback: 'Facturer', href: '/invoices' }` ; la clé `nav-invoices` vaut « Factures » (`fr-CH/messages.ftl` l. 123). |
| #1718 | `frontend/src/lib/features/reports/fiscal-year-menu.ts` l. 153 (fonction d'en-tête, `reports-nav-heading-part`) : `fiscalYear: parDefaut ? texte : `« ${texte} »``. Les guillemets français sont écrits dans le code, pour les quatre langues. Le message `reports-nav-heading-part` (`de-CH` l. 4605) reçoit `{ $fiscalYear }`. |
| #1724 | `frontend/src/lib/features/reports/entry-documents.ts` l. 109-113 (`entryDocumentItemLabel`) : `` `${genre} ${ref}` `` puis `` ` — ${fileName}` `` ; l'ordre et le tiret ne se règlent pas par langue. |
| #1725 | `entry-documents.ts` l. 120-125 (`entryDocumentErrorMessage`) : toute erreur d'API d'une facture ou d'un avoir passe par `pdfErrorMessage` (`frontend/src/lib/shared/utils/pdf-error.ts` l. 41 : repli `invoice-pdf-error-generic`, « Erreur lors du téléchargement du PDF »), alors que la visionneuse **affiche** et ne télécharge rien. |
| #1537 | `frontend/src/lib/features/stripe/stripe-labels.ts` l. 240-244 (`refund`) : « Remboursement : passez l'écriture à la main **(en devise)**, … » pour tout remboursement, y compris en CHF ; l. 245-249 (`other_category`) : `{ category: detail(f, 'category') }` brut ; `routes/(app)/reconciliation/stripe/+page.svelte` l. 188 : `{t.transaction?.providerType ?? ''}` brut (colonne `stripe-col-category`). Catégories connues du serveur : `kesh-reconciliation/src/stripe.rs` l. 15-24 (`charge`, `fee`, `refund`, `payout_reversal`, `payout`) ; l'issue cite aussi `dispute`. La finding porte `transaction.currency` (`provider-review.types.ts` l. 20). |
| #1812 | `frontend/src/lib/features/reconciliation/ManualMatchModal.svelte` l. 187 : `<label for="manual-match-counterparty">` ne désigne rien ; `AccountAutocomplete` (`features/journal-entries/AccountAutocomplete.svelte` l. 71-86) **accepte déjà une prop `id`** pour exactement ce cas (« pour qu'un `<label for>` extérieur… »). |

## Décisions

- **D1 — #1727 : une clé, le composant la lit.** `dialog-content.svelte` appelle `i18nMsg('ui-dialog-close', 'Fermer')` à la place de `Close`. **Le développeur lit d'abord `npm run lint-i18n-ownership`** : un composant de `components/ui` n'a pas de domaine ; le préfixe de la clé se règle d'après la règle de propriété (si elle exige un préfixe existant, il le nomme au Dev Agent Record). **Il relève ensuite les autres `sr-only` en dur de `components/ui/`** (`grep -rn "sr-only" frontend/src/lib/components/ui`) : tout texte anglais trouvé suit la même règle, sinon il est listé au Dev Agent Record et ouvert en issue (§ *Issue Tracking Rule*). **Garde** : la garde des libellés en dur (`i18n-libelle-en-dur.test.ts`) ne voit que les fonctions `*Label` ; l'issue propose d'étendre à `sr-only`. **Décision** : un test lexical dédié sur `frontend/src/lib/components/ui/**`, qui refuse un texte brut dans un `<span class="sr-only">`, **avec sonde positive sur une chaîne synthétique** ; l'extension de la garde existante n'est pas tentée (autre appareil, autre risque).
- **D2 — #1819 : un helper unique, la ponctuation dans le catalogue.** Nouvelle fonction `labelColon(text: string): string` (emplacement au choix du développeur, à côté de `i18nMsg` ou dans `shared/utils/`) : rend `text` suivi d'un message `ui-label-colon`. **Les valeurs suivent le précédent de la 71-2a** : fr-CH « `U+00A0:` » (espace insécable, puis le deux-points), de-CH, it-CH et en-CH « `:` » seul. Chaque site devient `{labelColon(i18nMsg('…', '…'))}` : l'appel `i18nMsg` **reste un site littéral** (les gardes i18n le voient toujours), la ponctuation est le seul changement. **Visible** : (a) en DE, IT et EN, l'espace avant le deux-points disparaît aux 15 sites ; (b) en FR, les 6 sites sans espace en gagnent une, insécable ; (c) en FR, les 15 autres passent de l'espace ordinaire à l'insécable (aucun retour à la ligne entre le mot et son deux-points). **Fluent** : une espace en tête de valeur est rognée ; le message s'écrit avec une chaîne littérale (`{ " " }:`) et son test lit le **catalogue servi**, non le fichier. **Garde lexicale** : aucun `)}` suivi de `:` dans un `.svelte` hors liste d'exceptions **écrite et justifiée ligne par ligne** (par ex. un `:` qui est du CSS ou du ternaire) ; sonde positive sur une chaîne synthétique. **Bloc séparable** : voir « Dérogation ».
- **D3 — #1838 : le repli devient « Factures »**, identique au fr-CH. **La garde `i18n-un-repli-par-cle.test.ts` n'a pas vu l'écart** : le développeur lit pourquoi (la table `{ i18nKey, fallback }` du menu n'est pas un site `i18nMsg` littéral, hypothèse **à vérifier**, non établie) et, au choix : étend la garde à cette table, ou **écrit l'angle mort** (comme l'exige le § *Inventorier les sites NON RÉSOLUS*) avec la liste des replis de la table, **tous relus contre le catalogue** (`nav-*` : un écart de plus est corrigé dans la story, un LOW du même module).
- **D4 — #1718 : une clé par forme.** `reports-nav-heading-part` garde sa forme par défaut (`{ $fiscalYear }` = « 2025 » nu) ; **nouvelle clé `reports-nav-heading-part-named`** qui porte les guillemets **dans le message de chaque locale** (fr « … », de « … » ou „…“ et it « … » d'après l'usage de **chaque** catalogue, en « … » anglais pour en : le développeur relit `grep -n "«\|„\|“" messages.ftl` par locale). `fiscal-year-menu.ts` choisit la clé (`parDefaut`) et passe le **texte nu**. Le même scan couvre les autres guillemets écrits en dur dans `features/reports/` (`grep -rn "« \|»" frontend/src/lib/features/reports --include=*.ts --include=*.svelte`, hors tests) : tout autre site est corrigé ou nommé.
- **D5 — #1724 : deux messages à variables.** `reports-nav-documents-item` (`{ $kind } { $ref }`) et `reports-nav-documents-item-file` (`{ $kind } { $ref } — { $fileName }`), dans les quatre locales ; **le tiret et l'ordre du rendu actuel sont repris tels quels dans chaque locale** (aucune décision de style nouvelle), le catalogue peut ensuite les régler. `ref` reste calculé dans le code (numéro, ou `#id` à défaut) ; `entryDocumentItemLabel` n'assemble plus rien.
- **D6 — #1725 : un repli propre à la lecture.** Nouvelle clé `reports-nav-documents-error-generic` (fr « Le document n'a pas pu être affiché. »). `entryDocumentErrorMessage` : pour une facture ou un avoir refusés par l'API, **un code nommé** (celui de `PDF_ERROR_KEYS`, `INVOICE_TOO_MANY_LINES_FOR_PDF`, `INVOICE_PDF_GONE`, `INVOICE_NOT_PDF_READY`) garde son message ; **tout autre code** prend le repli de lecture. Le moyen (un paramètre de repli à `pdfErrorMessage`, ou un prédicat exporté de `pdf-error.ts`) est au choix du développeur, **sans changer le comportement des autres appelants de `pdfErrorMessage`** (téléchargements : « Erreur lors du téléchargement du PDF » y reste exact). Une erreur qui n'est pas de l'API (réseau) rend `undefined` comme aujourd'hui.
- **D7 — #1537, deux défauts, deux remèdes.**
  - **Remboursement en CHF** : `stripeToReviewLabel` choisit, selon `f.transaction?.currency`, entre `stripe-review-refund` (inchangé, « … (en devise) … » pour une devise étrangère) et la **nouvelle clé `stripe-review-refund-chf`** (« Remboursement : passez l'écriture à la main, puis rattachez la transaction. »). **Hypothèse à confirmer** : la monnaie de référence d'une société Kesh est le franc suisse ; le test **nomme cette hypothèse** (`'CHF'` en dur, une constante nommée si une existe déjà). Sans `transaction` (finding sans transaction), le texte inchangé « en devise » est conservé.
  - **Catégories** : nouvelle fonction `stripeCategoryLabel(code)` rend le libellé traduit des catégories **connues** (`charge`, `fee`, `payout`, `payout_reversal`, `refund`, `dispute`) par des clés `stripe-category-<code>` (tirets), et **le code brut pour toute autre** (inconnue de Kesh, donc repérable pour un support : volontaire, dit en commentaire). Elle sert la colonne `stripe-col-category` et l'argument `{ $category }` du motif `other_category`. **Les libellés (quatre langues) se relisent par le Project Lead** : ce sont des mots nouveaux.
- **D8 — #1812 : `id="manual-match-counterparty"` sur `AccountAutocomplete`.** La prop existe ; aucun composant ne change. **Effet de bord à contrôler** (constaté à la 71-4) : les specs E2E qui cherchent ce champ par son nom accessible ; le développeur lance `grep -rn "manual-match\|Compte de contrepartie" frontend/tests/e2e frontend/src` et corrige ce que le nouveau nom accessible casse.

## Critères d'acceptation

1. **AC-1 (#1727)** — Le bouton de fermeture par défaut d'un dialogue annonce « Fermer » (fr), « Schliessen » (de), « Chiudi » (it), « Close » (en) selon la langue de l'installation ; plus de `Close` en dur dans `components/ui/dialog/` ; aucun autre texte anglais en dur dans un `sr-only` de `components/ui/` (ou listé et ouvert en issue).
2. **AC-2 (#1819)** — Aux 21 sites, le deux-points suit la langue : en DE, IT et EN, **aucune espace** avant lui ; en FR, **une espace insécable** avant lui, y compris aux six sites qui n'en avaient pas ; la garde lexicale ne trouve plus aucun site hors exceptions justifiées.
3. **AC-3 (#1838)** — Sans catalogue chargé, l'entrée du menu des factures affiche « Factures » ; la garde (ou l'angle mort écrit) couvre la table du menu.
4. **AC-4 (#1718)** — Un exercice renommé, en-tête « partie de l'exercice » : les guillemets sont ceux de la langue (D4) dans les quatre locales ; un exercice au nom par défaut reste nu ; **le code de `fiscal-year-menu.ts` n'écrit plus aucun guillemet**.
5. **AC-5 (#1724)** — Le libellé d'un justificatif vient d'un message Fluent à variables ; le rendu actuel est inchangé en fr, de, it, en (tiret et ordre repris tels quels).
6. **AC-6 (#1725)** — Une erreur d'API sans code nommé, sur une facture ou un avoir, dit « Le document n'a pas pu être affiché. » ; un code nommé (dont `410 INVOICE_PDF_GONE`) garde son message ; le téléchargement de PDF d'une facture garde son repli « Erreur lors du téléchargement du PDF ».
7. **AC-7 (#1537)** — Remboursement en CHF : le texte ne dit pas « (en devise) » ; en devise étrangère : inchangé. La colonne *Catégorie Stripe* et le motif « autre catégorie » montrent un libellé traduit pour les six catégories connues, le code brut pour une autre.
8. **AC-8 (#1812)** — `getByLabelText('Compte de contrepartie')` rend le champ du rapprochement manuel ; un clic sur le libellé y place le focus.
9. **AC-9 (non-régression)** — Les tests existants passent sans assouplissement, sauf ceux qui **figeaient** un texte défectueux (« Close », « Facturer », la forme des guillemets de l'en-tête, « Erreur lors du téléchargement du PDF » d'une visionneuse), chacun nommé au Dev Agent Record avec son motif.
10. **AC-10 (catalogues)** — Les quatre catalogues portent les clés de « Catalogues i18n » ; la parité des locales (`loader.rs::parity_between_locales`), `i18n-keys.test.ts`, `i18n-un-repli-par-cle.test.ts` et `lint-i18n-ownership` passent **sans assouplissement** ; `sitesTotal` est recompté.
11. **AC-11 (manuel)** — voir « Manuel ».

## Tests à écrire, en rouge d'abord

Chaque test est **vu rouge sur `origin/main`**, pour la bonne raison.

1. **#1727** — rendu d'un `Dialog.Content` avec bouton de fermeture : texte accessible « Fermer » en fr, « Schliessen » en de (catalogue de test chargé par locale, motif de `settings-invoicing-page.test.ts` l. ~940) ; **garde lexicale** `sr-only` sur `components/ui/**` + **sonde positive** (chaîne synthétique `<span class="sr-only">Close</span>`).
2. **#1819** — test du helper : `labelColon('Aperçu')` rend `Aperçu` + U+00A0 + `:` en fr, `Vorschau:`/`Anteprima:`/`Preview:` dans les autres locales (catalogue **servi**) ; **un rendu par famille de site** (`JournalEntryForm` totaux, `IncomeStatementView` résultat net, `BankAccountsCard` dernière transaction) en fr et de ; **garde lexicale** (aucun `)}` + `:` hors exceptions) avec sonde positive.
3. **#1838** — le test du layout (`layout-i18n.test.ts`, existe) : sans catalogue, l'entrée affiche « Factures » ; **la garde étendue**, ou l'angle mort : le test de la table lit chaque `fallback` contre le catalogue fr-CH (par la clé), **sonde positive** : un repli faux synthétique est refusé.
4. **#1718** — `fiscal-year-menu.test.ts` : exercice renommé, quatre locales, guillemets de la langue ; exercice par défaut nu ; **assertion de source** : aucun `«` ni `»` dans `fiscal-year-menu.ts` (sonde positive synthétique).
5. **#1724** — `entry-documents.test.ts` : le message à variables, avec et sans nom de fichier, par locale ; `ref` = numéro, ou `#id` à défaut (cas existant).
6. **#1725** — `entry-documents.test.ts` : erreur d'API sans code nommé → repli de lecture ; `INVOICE_PDF_GONE` → message du serveur ; **non-régression** : `pdfErrorMessage` d'un téléchargement garde « Erreur lors du téléchargement du PDF ».
7. **#1537** — `stripe-labels.test.ts` : refund CHF sans « en devise », refund EUR avec ; sans `transaction`, texte inchangé ; `stripeCategoryLabel` des six catégories par locale et le code brut d'une inconnue ; colonne et motif `other_category` rendus avec le libellé (`stripe-page.test.ts`).
8. **#1812** — `ManualMatchModal` : `getByLabelText` rend l'entrée ; clic sur le libellé : focus.

## Mutations à jouer

Chacune est **restaurée, le fichier touché** (`touch`), le diff relu.

- **M1** — remettre `Close` en dur → test 1 rougit. **M2** — `labelColon` rend le texte sans suffixe → test 2 rougit ; retirer le helper d'un site → la garde lexicale rougit. **M3** — repli `'Facturer'` remis → test 3 rougit. **M4** — `«` remis dans `fiscal-year-menu.ts` → test 4 rougit. **M5** — `entryDocumentItemLabel` de nouveau concaténé → test 5 rougit (un message neuf de la locale qui diffère). **M6** — repli de lecture retiré → test 6 rougit. **M7** — `stripeToReviewLabel` ignore la devise → test 7 rougit ; `stripeCategoryLabel` rend toujours le code → test 7 rougit. **M8** — `id` retiré → test 8 rougit.

## Catalogues i18n

- **Clés neuves, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), dans le **bloc de l'Epic 78**, en fin de fichier, sous `# --- Epic 78 — Story 78-5 (#1727, #1819, #1718, #1724, #1725, #1537) : textes de l'interface ---` : `ui-dialog-close` (D1), `ui-label-colon` (D2), `reports-nav-heading-part-named` (D4), `reports-nav-documents-item`, `reports-nav-documents-item-file` (D5), `reports-nav-documents-error-generic` (D6), `stripe-review-refund-chf` (D7), `stripe-category-charge`, `-fee`, `-payout`, `-payout-reversal`, `-refund`, `-dispute` (D7). **Treize clés** par locale ; chaque locale **traduit** (aucune copie du français : `fr-CH` sert de base de repli aux trois autres et masque un oubli, *cf.* `i18n-keys.test.ts`, en-tête). Un conflit avec un autre epic se résout en gardant les deux côtés.
- **⚠️ `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` se recompte** : les appels neufs (`labelColon` : un site ; `dialog-content`, le menu des documents, Stripe : quelques-uns) changent le total ; **ne pas deviner, recompter depuis la source par le test lui-même**, avec son périmètre au Dev Agent Record, **et de nouveau après la fusion des autres stories de l'epic** (conflit attendu, résolu par recomptage). `reports-nav-heading-part` et `stripe-review-refund` gardent leur clé.
- Les textes allemands, italiens et anglais sont **relus par le Project Lead** : ce sont des mots neufs. Les libellés des catégories Stripe en particulier.

## Manuel, captures

- **Manuel FR** (`docs/manual/fr/user-manual.tex`), phrases de 25 mots au plus, sans « depuis la version X » :
  - **Stripe** (section du rapprochement Stripe, près de la l. ~4018 : « Remboursements, retours de versement… se passent à la main ») : « La colonne \emph{Catégorie Stripe} nomme la catégorie dans la langue de l'écran. Un remboursement en francs ne parle pas de devise. »
  - **Visionneuse** (l. ~5064, § justificatifs) : « Si le document ne peut pas s'afficher, la visionneuse le dit, avec le motif précis du refus quand le serveur en donne un. »
  - **Rien d'autre à écrire** : la ponctuation (#1819), le repli du menu (#1838), les guillemets de l'en-tête (#1718), le libellé des justificatifs (#1724) et le `for` (#1812) ne décrivent aucune règle. **Vérifier le PDF aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le texte du manuel : « Fermer » de la visionneuse (l. ~5064) reste exact ; le manuel ne cite pas « Close ».
  - Les dossiers `docs/manual/{de,it,en}/` ne contiennent qu'un `README.md` : rien à y modifier.
- **Captures** (§ *Recette visuelle* : des textes visibles changent), thème clair, base de démonstration, hors dépôt (`kesh-gate-logs/`), recadrées, jointes au Dev Agent Record et au prompt de la revue :
  1. un dialogue avec sa croix (lecteur d'écran : une capture de l'arbre d'accessibilité, ou le `aria-label`/texte `sr-only` relevé par le test), en fr et en de ;
  2. les totaux de la saisie d'une écriture (« Total débits : ») et le résultat net, en **fr** (espace insécable) et en **de** (sans espace) ;
  3. le menu latéral, entrée « Factures » ;
  4. l'en-tête « partie de l'exercice » d'un exercice renommé, en fr et en de ;
  5. la liste des justificatifs d'une écriture, avec un document fournisseur ;
  6. la page Stripe, motifs « à examiner » : un remboursement en CHF, un en devise, la colonne *Catégorie Stripe* traduite ;
  7. le rapprochement manuel : clic sur le libellé *Compte de contrepartie*, focus sur le champ.

## Notes de version

- Textes de l'interface : le bouton de fermeture des dialogues, annoncé aux lecteurs d'écran, est traduit ; le deux-points qui suit un libellé respecte la langue (plus d'espace avant lui en allemand, en italien et en anglais, et une espace insécable en français) ; l'en-tête d'un exercice renommé porte les guillemets de la langue ; le repli du menu des factures dit « Factures ». La visionneuse de justificatifs ne parle plus de téléchargement quand elle ne peut pas afficher un document. Sur la page Stripe, un remboursement en francs ne renvoie plus à la devise, et les catégories sont traduites. Le libellé du compte de contrepartie du rapprochement manuel est relié à son champ.

## Points à confirmer par le Project Lead

- **Le découpage** (« Dérogation règle de splitting ») : 78-5 à sept issues et **78-5b** pour #1819, ou la story unique.
- **Les textes neufs en allemand, italien et anglais**, dont les six libellés de catégories Stripe.
- **L'espace insécable en français** (D2) : alignée sur la 71-2a ; elle change un peu l'aspect des 15 sites déjà corrects.
- **L'hypothèse du franc suisse** (D7) : un remboursement en CHF n'est pas « en devise ».

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), huit défauts revérifiés au code de `origin/main` (v0.23.0) ; numéros de ligne d'issues périmés, recalés ; signal de dérogation au splitting déclaré. Validation à lancer (§ *Review Iteration Rule*).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
