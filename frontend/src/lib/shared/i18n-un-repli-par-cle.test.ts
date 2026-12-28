/**
 * Garde « une clé, un repli » — sur le domaine `supplier-invoices`.
 *
 * ⚠️ **Cette garde existe parce qu'un défaut RÉEL l'a rendue nécessaire, et il n'était
 * visible ni au test, ni à l'écran.** `supplier-invoices-col-total` servait TROIS sites
 * avec deux replis : « TTC » sur le total de la facture (`invoice.totalAmount`, documenté
 * *TTC (Σ HT + Σ TVA)* en `supplier_invoice.rs:29`) et « Total HT » sur le total d'une
 * ligne (`line.lineTotal`, documenté *quantity × unit_price (HT)* en `:89`). Deux
 * grandeurs différentes sous une clé unique.
 *
 * ⚠️ **Le défaut était LATENT, et c'est la TRADUCTION qui l'aurait activé.** Tant que la
 * clé manque des quatre catalogues, `i18nMsg` retombe sur le repli du site appelant :
 * chaque écran affiche donc le bon libellé, par accident. Entrer une valeur unique au
 * catalogue l'impose aux trois sites — « TTC » au-dessus d'une colonne de montants hors
 * taxe, sur une facture fournisseur. (Story 23-3.)
 *
 * ⚠️ **Pourquoi cette garde et non le moissonneur** : le moissonneur signale bien les
 * replis divergents, mais il ne voit QUE les clés absentes des catalogues. Une fois la
 * traduction livrée, il cesserait de les voir et se tairait. Une garde qui s'éteint au
 * moment où le risque devient réel n'en est pas une — c'est le mode d'échec du test muet,
 * déjà payé plusieurs fois sur ce dépôt. Celle-ci lit les SOURCES, pas les catalogues.
 *
 * ⚠️ **CE QU'ELLE NE VOIT PAS, et il faut le savoir avant de s'y fier.** Les deux filtres
 * `kind !== 'literal'` ci-dessous écartent, par construction, deux familles :
 *
 *   1. **les clés construites par gabarit** — `i18nMsg(`…-error-${code}`, …)` : la clé n'est
 *      pas connue statiquement, donc deux sites bâtissant la MÊME clé dynamique avec des
 *      replis différents passeraient inaperçus. Au 2026-08-20, un seul site construit
 *      `imported-supplier-invoices-error-*` — `lib/features/imported-supplier-invoices/
 *      error-label.ts`, vérifié au grep. ⚠️ Cette référence a cité `import/+page.svelte:68`
 *      jusqu'à la passe 5, alors que la passe 4 avait déplacé le code : un lecteur suivant
 *      l'invitation à vérifier « au grep » n'aurait rien trouvé là où on l'envoyait —
 *      la divergence est donc impossible aujourd'hui, non parce que la garde l'interdit,
 *      **mais parce qu'il n'y a rien à faire diverger** ;
 *   2. **les replis non littéraux** — un repli calculé (gabarit, ternaire, variable) n'est
 *      pas comparable textuellement et n'entre pas au relevé.
 *
 * C'est la même famille d'angle mort que #255 (chaîne en dur qui n'appelle jamais
 * `i18nMsg`) : une garde qui ne dit pas ce qu'elle ne couvre pas se fait lire comme si elle
 * couvrait tout. Un second site sur une clé dynamique du domaine devra être gardé
 * autrement — par l'énumération explicite des suffixes, comme le fait la carte de
 * `import/+page.svelte`. *(Écrit en passe 2 de revue, story 23-3.)*
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { findCallSites, readFallback, masquerCommentaires } from './i18n-literal-reader.js';
import { dansLePerimetreDeFichier } from './i18n-harvest.js';

const RACINE = 'src';
const PREFIXES = [
	'supplier-invoices-',
	'imported-supplier-invoices-',
	// ⚠️ **Story 23-4** — le domaine que cette garde protège s'élargit avec le rollout, sinon elle
	// reste « un dispositif à domaine unique alors qu'elle prétend protéger l'epic ». Les deux
	// divergences de `payment-batches` ont été trouvées par le MOISSONNEUR, pas par elle.
	'payment-batches-',
	// ⚠️ **`onboarding-` est le domaine qui portait le défaut ACTIF**, et il est le plus instructif :
	// `onboarding-next` sert deux boutons avec deux replis (« Continuer » / « Enregistrer ») alors
	// que la clé est DÉJÀ au catalogue — donc le repli « Enregistrer » est mort et le bouton
	// d'enregistrement affiche « Continuer », dans les quatre langues. ⚠️ **Le moissonneur ne
	// pouvait PAS le voir** : il ne relève que les clés ABSENTES des catalogues. Sur un domaine
	// partiellement traduit, c'est CETTE garde le relevé de référence — elle lit les sources sans
	// filtrer sur le catalogue. (Passe 3 de `validate` de la 23-4.)
	'onboarding-',
	// Story 15-1c-i (#518) — l'écran des postes ouverts : plusieurs composants partagent
	// des clés (`open-items-letter`, `open-items-col-*`, `open-items-group-not-found`), et
	// les trois motifs du délettrage reprennent en repli la valeur ENTIÈRE de leur clé
	// `error-lettering-*` (G13) — un second site qui l'abrégerait doit rougir ici.
	'open-items-',
	'error-lettering-'
];

/**
 * Nombre de clés des domaines relevées dans les sources. **Recompté, jamais ajusté.**
 *
 * ⚠️ **110 → 187 à la story 23-4**, et l'écart se ventile depuis la source :
 *
 * | préfixe | clés |
 * |---|---:|
 * | `supplier-invoices-` | 58 |
 * | `imported-supplier-invoices-` | 52 |
 * | `payment-batches-` | 42 |
 * | `onboarding-` | 34 |
 * | **total** | **186** |
 *
 * ⚠️ **187 → 186 en cours de story, et la BAISSE se recompte comme une hausse** :
 * `onboarding-field-qr-iban` n'est plus appelée — le « (optionnel) » qui la suivait en dur a été
 * remplacé par `bank-accounts-labels-qr-iban`, déjà traduite pour ce champ. Une clé sort du
 * relevé sans que rien ne se perde. *(Une baisse inexpliquée, elle, serait une clé qui a cessé
 * d'être traduite — c'est ce que cette borne existe pour distinguer.)*
 *
 * Les deux premiers font les 110 d'origine ; les deux derniers entrent avec le rollout 23-4,
 * **splits compris** (`payment-batches-line-amount`, `-detail-date`, `onboarding-save`).
 *
 * ⚠️ **197 → 195 à la story 23-6, et c'est une BAISSE — donc à justifier nommément.** La
 * doctrine ci-dessus dit qu'« une baisse est une clé qui a cessé d'être traduite » : ici les
 * deux clés disparues sont `supplier-invoices-back` et `payment-batches-back`, deux libellés
 * « Retour » **migrés vers `common-back`** et retirés des quatre catalogues. Elles n'ont pas
 * cessé d'être traduites — elles ont cessé d'exister, au profit d'une clé unique. Recompté
 * depuis la source : 57 + 52 + 41 + 45, et les deux préfixes qui perdent une unité sont
 * exactement ceux dont on a retiré le doublon.
 *
 * Recompté depuis les sources le 2026-08-22 : 58 + 52 + 42 + 45. Seul `onboarding-` bouge,
 * de 34 à 45 — les onze clés dédiées qui remplacent `error-internal` et `error-validation`
 * dans les `catch` de l'onboarding. ⚠️ **Une hausse ici n'est PAS l'inverse d'une baisse** :
 * la baisse signale une clé qui a cessé d'être demandée (régression), la hausse signale des
 * clés neuves — mais seulement si on peut les nommer. Un +11 dont on ne sait pas dire lesquels
 * se recompte, il ne s'entérine pas.
 *
 * ⚠️ **195 → 201, +6 nommées** (Story 25-3-a-2, #414) — l'annulation d'un règlement
 * fournisseur, toutes au préfixe `supplier-invoices-` : `-settlement-cancel-button`,
 * `-settlement-cancel-confirm`, `-settlement-cancel-batch-warning`,
 * `-settlement-cancelled`, `-settlement-entry-link` et
 * `-settlement-cancel-blocked-not-paid` (recompté : `git diff main` du FTL fr-CH).
 *
 * ⚠️ **201 → 210, +9 nommées** (Story 25-3-c, #454) — l'annulation d'une facture
 * fournisseur, toutes au préfixe `supplier-invoices-` : `-cancel-confirm-paid`,
 * `-cancelled`, `-cancelled-info` et les six `-cancel-blocked-*` (`cancelled`,
 * `fiscal-year-closed`, `bank-match`, `account-archived`, `no-fiscal-year`,
 * `in-payment-batch`) — recompté : `git diff main` du FTL fr-CH, onze lignes dont
 * deux clés existantes réécrites (`-cancel-confirm`,
 * `journal-entries-reverse-blocked-supplier-invoice`).
 *
 * ⚠️ **210 → 213, +3 nommées** (Story 15-6b, #474) — la contrepartie qui serait le compte
 * soldé : `supplier-invoices-pay-no-eligible-bank-account` (liste des comptes bancaires vidée par
 * le filtre du compte créanciers), `payment-batches-failed-counterparty-is-claim-account` et
 * `payment-batches-failed-purchase-entry-malformed` (refus par facture à la création d'un lot) —
 * recompté : `git diff` du FTL fr-CH, préfixes du domaine.
 *
 * ⚠️ **213 → 214, +1 nommée** (Story 15-1a2-0, #518) — le lettrage figé par la période :
 * `supplier-invoices-cancel-blocked-lettering-closed` (repli littéral dans
 * `features/supplier-invoices/invoice-cancel.ts`). Les deux autres clés neuves de la story,
 * `settlement-cancel-blocked-lettering-closed` et `reconciliation-cancel-blocked-lettering-closed`,
 * ne portent aucun des quatre préfixes et n'entrent pas — recompté : `git diff` du FTL fr-CH,
 * préfixes du domaine.
 *
 * ⚠️ **214 → 289, +75 nommées par préfixe** (Story 15-1c-i, #518) — les deux préfixes
 * ajoutés au domaine : les **72** clés `open-items-*` de l'écran des postes ouverts (toutes
 * neuves, toutes demandées — recompté : `grep -c '^open-items-'` du FTL fr-CH) et les **3**
 * clés `error-lettering-*` que le panneau du groupe lit en prévision du délettrage
 * (`-is-document`, `-line-owned-by-document`, `-all-lines-in-closed-periods`) ; les huit
 * autres clés `error-lettering-*` n'ont aucun site frontend.
 *
 * ⚠️ **289 → 291, +2 nommées** (revue de code P1 de la 15-1c-i) : `open-items-accounts-error` et
 * `open-items-no-account` (74 clés `open-items-*` au FTL fr-CH, recompté par `grep -c`).
 *
 * ⚠️ **291 → 302, +11 nommées** (Story 30-2a, #685) — clés `imported-supplier-invoices-*`
 * neuves et demandées : `-imported-on`, `-badge-qr`, `-badge-no-qr`, `-preview`,
 * `-preview-close`, `-report-no-qr`, `-report-qr-unreadable`, `-qr-unreadable-hint` (page
 * « Documents à traiter ») et `-preview-loading`, `-preview-error`, `-preview-download`
 * (`DocumentPreview.svelte`). `-doc-gone`, déjà relevée, gagne un second site au même repli ;
 * `-error-qr-amount-out-of-range` passe par la carte `IMPORT_ERROR_LABELS`, non par un
 * littéral, et n'entre pas.
 *
 * ⚠️ **302 → 328, +50 −24** (Story 30-2b, #685) — la facture se crée à côté du document
 * (`SupplierInvoiceForm`, `SupplierCreatePanel`, `supplier-invoice-form.ts`, page `new`) :
 * **50** clés `supplier-invoices-*` neuves et demandées (titre et états de la page, champs
 * verrouillés du QR, propositions, panneau « Nouveau fournisseur », refus et sept motifs de
 * `INVALID_PAYMENT_DETAILS`) ; **24** retirées du catalogue avec le formulaire de complétion
 * en ligne de la page d'import et celui de la liste — les 23 `imported-supplier-invoices-*`
 * (`-add-line`, `-complete`, `-completed-hint`, `-err-amount`, `-err-currency`,
 * `-err-fiscal-year`, `-err-form`, `-err-generic`, `-err-iban-ref`, `-err-not-pending`, quatre
 * `-field-*`, quatre `-line-*`, `-lines`, `-mismatch`, `-subcentime`, `-sum-ttc`, `-target`) et
 * `supplier-invoices-form-close`. Recompté : `git diff` du FTL fr-CH, préfixes du domaine.
 *
 * ⚠️ **328 → 341, +13 nommées** (Story 30-2c, #685) — le document joint et consulté :
 * `supplier-invoices-paid-info-on`, `-doc-label`, `-doc-attach`, `-doc-attached`, `-doc-detach`,
 * `-doc-detach-confirm`, `-doc-detached` (fiche de la facture) et
 * `imported-supplier-invoices-attach-title`, `-attach-empty`, `-attach-qr-amount`,
 * `-attach-invoice-total`, `-attach-submit`, `-attach-confirm` (`AttachDocumentPicker.svelte`).
 * Les clés `journal-entries-*` neuves de la fiche d'écriture sont d'un autre domaine.
 *
 * ⚠️ **341 → 344, +3 nommées** (Story 31-1b, #503) — restaurer une sauvegarde depuis
 * l'assistant, toutes au préfixe `onboarding-` : `onboarding-restore-hint` et
 * `onboarding-restore-link` (relais `msg` de `routes/onboarding/+page.svelte`),
 * `onboarding-restore-back` (`routes/onboarding/restore/+page.svelte`). Recompté : `git diff`
 * du FTL fr-CH, préfixes du domaine.
 *
 * ⚠️ **344 → 346, +2 nommées** (Story v017-2, #809) — l'assistant affiche le motif d'un
 * refus, deux clés au préfixe `onboarding-`, relais `msg` de `routes/onboarding/+page.svelte` :
 * `onboarding-language-error` (S1, au lieu du littéral) et `onboarding-field-country-hint`
 * (indication sous le champ Pays). Recompté : `git diff` du FTL fr-CH, préfixes du domaine.
 *
 * ⚠️ **344 → 348, +4 nommées** (Story v017-3b, #687, 2026-10-30) — une ligne de facture
 * fournisseur au centime, toutes au préfixe `supplier-invoices-` et appelées par `i18nMsg`
 * littéral : `-errors-line-not-in-centimes` (`supplier-invoice-form.ts`, le texte du refus
 * serveur), `-line-not-in-centimes` et `-err-line-not-in-centimes`
 * (`SupplierInvoiceForm.svelte`), `-subcentime-total-warning` (`SupplierInvoiceTotal.svelte`).
 * Recompté depuis les SOURCES : les appels neufs de ces trois fichiers.
 *
 * ⚠️ **Release 0.17.0** (branche `release/0.17.0`, 2026-10-31) : les deux stories ci-dessus,
 * parties toutes deux de 344, sont réunies par fusion ; la valeur est **mesurée** par ce
 * test sur l'arbre réuni, non additionnée : **344 → 350** (+6 = les 2 de la v017-2 et les 4 de
 * la v017-3b, aucune clé commune ; mesuré après la fusion de
 * `story/v017-3-rapprochement-attente`, bornes `99566298` → arbre réuni).
 *
 * ⚠️ **Story v017-4b** (#849) : **350 → 384** (+34), recompté aux deux bornes (`1d9f81a5` →
 * tête) par extraction des clés littérales des `i18nMsg` des sources hors tests, aux préfixes
 * de ce relevé : 34 clés neuves, toutes `supplier-invoices-` — 24 de l'écran du cycle (liste,
 * fiche, édition, formulaire), 7 `-unvalidate-blocked-*` et `-unvalidate-error` (les refus de
 * la dévalidation), `-status-draft`, et `-cancel-blocked-draft` (posée au catalogue par la 4a,
 * appelée par l'écran depuis la 4b) ; 24 + 7 + 1 + 1 + 1 = 34. Aucune retirée.
 *
 * ⚠️ **Story v017-4b, remédiation de la revue de code P1** (2026-11-03) : **384 → 387** (+3),
 * recompté aux deux bornes (`9a229bd3` → tête) : `supplier-invoices-unvalidate-batch-warning`
 * (E-2), `-unvalidate-blocked-later-fiscal-year-closed-named` (E-4), `-err-invoice-date-plain`
 * (E-6). `fiscal-years-checks-k8-more` (E-10) est hors de ce relevé (préfixe). Aucune retirée.
 *
 * ⚠️ **Revue de code P2** (2026-11-03) : **387 → 389** (+2), aux deux bornes (`f8b119e5` →
 * tête) : `supplier-invoices-unvalidate-batch-warning-undated` (B2-3) et
 * `-unvalidate-batch-warning-action` (B2-5). Aucune retirée (`-batch-warning` change de texte).
 *
 * ⚠️ **Story v0172-annulees** (#868, 2026-11-04) : **389 → 391** (+2), aux deux bornes
 * (`d7ec2ea2` → tête) : `supplier-invoices-unvalidate-confirm-body-cancelled` et
 * `supplier-invoices-unvalidated-cancelled`. Les trois autres clés neuves
 * (`error-supplier-invoice-unvalidate-blocked-*`) sont hors de ce relevé (préfixe). Aucune
 * retirée (dix-huit valeurs récrites, « repasser en brouillon »).
 *
 * ⚠️ **v0172-correctifs** (2026-11-04) : **389 → 395** (+6), aux deux bornes (`1be0f701` →
 * tête) : `supplier-invoices-filter-status`, `-filter-show-all`, `-count-one`, `-count-other`
 * (liste paginée et filtrée, #870), `-date-to-verify`, `-date-confirm` (date « à vérifier »,
 * #885). Aucune retirée.
 *
 * ⚠️ **Remédiation de la revue de code P1 de la v0172-correctifs** (2026-11-04) : **395 → 397**
 * (+2) : `supplier-invoices-empty-filtered`, `-empty-active` (liste vide, B-4 = E-4). Aucune
 * retirée (`-date-to-verify` change de texte).
 *
 * ⚠️ **Fusion de la release 0.17.2** (2026-11-04) : les deux stories réunies, **recompté à la
 * source** par la garde après la fusion (non additionné) : **399**.
 *
 * ⚠️ **v0174-correctifs** (0.17.4, 2026-11-05) : **399 → 401** (+2), aux deux bornes
 * (`7bd4d5c0` → tête) : `supplier-invoices-project-archived-option` (#872) et
 * `supplier-invoices-unvalidate-blocked-period-locked-named` (#869). La troisième clé neuve,
 * `contacts-country-unknown` (#817), n'est pas d'un préfixe relevé. Aucune retirée.
 *
 * ⚠️ **Story 33-1b** (#926) : **401 → 407** (+6) : `supplier-invoices-col-internal-number`,
 * `-search-label`, `-empty-search`, `-internal-number-kept`, `-internal-number-pending`,
 * `-delete-confirm-number`. Aucune retirée.
 *
 * ⚠️ **Story 34-1** (#966) : **407 → 409** (+2) : `onboarding-bank-editable-later` et
 * `onboarding-bank-ledger-load-error` (relais `msg` de `routes/onboarding/+page.svelte`).
 * Les quatre `bank-accounts-*` réemployées ne sont pas d'un préfixe relevé. Aucune retirée.
 *
 * ⚠️ **Story 34-8** (#938) : **407 → 409** (+2) : `supplier-invoices-unknown-outcome` et
 * `-unknown-outcome-reread-failed`, un repli chacune. Aucune retirée. Revue de code P3 :
 * **409 → 410** (+1), `supplier-invoices-reread-failed`.
 *
 * ⚠️ **Story 34-9** (#969, #974) : **407 → 426** (+19) : vingt et une clés neuves du rapport
 * d'import, toutes `imported-supplier-invoices-` (quatre `-report-summary-*`, trois
 * `-report-state-*`, six `-report-duplicate*`, `-report-refused`, `-report-moved-to`, deux
 * `-report-skipped-*`, `-report-truncated`, trois `-notice-*`), et deux retirées
 * (`-report-accepted`, `-report-failed`). Revue de code P1 : **426 → 428** (+2),
 * `-notice-not-imported-truncated` et `-report-duplicate-not-in-list`. Revue P2 : **428 → 429**
 * (+1), `-report-duplicate-not-in-list-reload-failed`.
 *
 * Intégration de la release 0.17.6 (2026-11-12), recompté par la garde après chaque fusion
 * (non additionné) : 412 après la 34-8 (34-1, 34-8), **434** après la 34-9.
 *
 * ⚠️ **Story 37-1** (AC-11) : **434 → 441** (+7), relevé par la garde (`expected 441 to be
 * 434`) : les sept `onboarding-fiscal-year-*` de la section « Premier exercice » (relais `msg`
 * et `i18nMsg` de `routes/onboarding/+page.svelte`), un repli chacune. Aucune retirée.
 *
 * ⚠️ **Story 36-17** (#1187) : **434 → 453** (+19), relevé par la garde (`expected 453 to be
 * 434`) : vingt et une clés `onboarding-` neuves de la fin de l'assistant (`-state-load-error`,
 * `-retry`, `-finalizing`, `-finalizing-desc`, `-finalize-remedy`, dix `-done-*`, `-start`,
 * `-demo-loading`, `-demo-ready`, `-demo-navigate-error`, `-fallback`, `-fallback-reload`), un
 * repli chacune, et deux retirées (`-already-finalized`, `-finalize-incomplete`, mortes, D2).
 * Remédiation de la revue P1 : **453 → 455** (+2, `expected 455 to be 453`),
 * `onboarding-done-credit-card` et `onboarding-finalize-remedy-link`.
 *
 * Intégration de la 0.18.0 (2026-11-16) : **455 → 454** (−1, `expected 454 to be 455`,
 * `kesh-gate-logs/rel0180/releve-compteurs-1.log`), `onboarding-finalize-remedy` retirée (la
 * 36-19 corrige #1200).
 *
 * Story 36-18a (#1159) : **454 → 456** (+2), relevé par la garde au Vitest complet
 * (`expected 456 to be 454`, ligne affichée à la console, non conservée au journal
 * `kesh-gate-logs/e36-18/review-front.log`, qui ne porte que « 1 failed ») —
 * `supplier-invoices-err-line-unit-price-ambiguous` et `-unreadable`, un repli chacune
 * (`SupplierInvoiceForm.svelte`).
 *
 * Intégration de main (v0.18.0) dans l'Epic 37 (2026-11-17) : **463**, relevé par la garde après la
 * fusion (`expected 463 to be 0`, `kesh-gate-logs/integration-main-37/vitest-1.log`), non
 * additionné — 434 + 7 (Story 37-1) + 22 (Epic 36).
 *
 * Story 48-12b (#975, #985) : **463 → 480**, relevé par la garde (`expected 480 to be 463`,
 * `kesh-gate-logs/e4812/dev/vitest-12b-complet-1.log`), non additionné — les dix-sept clés
 * `supplier-invoices-*` neuves de l'écran (avis, boutons, notifications du relevé C).
 *
 * Story 63-1 (#1754) : **480 → 481**, relevé par la garde (`expected 481 to be 480`,
 * `$GATE_LOGS/e63/t4-vitest-1.log`) — `supplier-invoices-cancel-blocked-period-locked`
 * (`invoice-cancel.ts`), le motif de la période verrouillée.
 *
 * Story 73-1c (#986) : **481 → 493**, relevé par la garde (`expected 493 to be 481`,
 * `kesh-gate-logs/e73/73-1c/unit-1.log`), non additionné — les douze clés
 * `supplier-invoices-edit-…` (trois avis et leurs liens, l'intitulé de la liste, cinq libellés
 * courts de champ).
 *
 * Story 73-1b (#1356) : +2 (`payment-batches-unknown-outcome` et `payment-batches-resume-entry`,
 * page des lots) ; fusion dans epic/73 (2026-12-02) : 493 + 2 = **495**, à confirmer par la garde.
 *
 * Story 88-1b : **481 → 482**, relevé par la garde (`expected 482 to be 481`,
 * `logs/1b-final/front-test-unit.log`) — `error-lettering-account-frozen`
 * (`open-items-labels.ts`), la prévision du délettrage d'un groupe gelé. Revue de code P1 de
 * 88-1b : **482 → 483** (`expected 483 to be 482`) —
 * `supplier-invoices-unvalidate-blocked-account-frozen` (`supplier-invoice-unvalidate.ts`).
 *
 * Reprise de `main` par l'Epic 88 (2026-12-05), les deux côtés gardés : 495 (main) + 2 (Epic 88 : 481 → 483)
 * = **497**, à confirmer par la garde.
 *
 * Côté `main` (v0.25.0), de la base commune (495) : Story 89-1 (#1873, #1913) : **495 → 521**, relevé par la garde (`expected 521 to be 495`,
 * `kesh-gate-logs/e89/89-1/logs/front-unit.log`), non additionné — les clés neuves de la fiche
 * et de la liste des lots (état du fichier, marques, avertissement, libération, annulation par un
 * administrateur, motifs, refus affichés) et `supplier-invoices-settlement-cancel-batch-attestation`.
 * Revue de code P1 (MEDIUM-4) : **521 → 522**, relevé par la garde (`expected 522 to be 521`,
 * `logs/r1-front-unit.log`) — `payment-batches-failed-held-by-payment-batch-final`.
 * Revue de code P2 (MEDIUM-1) : **522 → 525**, relevé par la garde (`expected 525 to be 522`,
 * vitest ciblé du 2026-12-05) — `payment-batches-release-warning-unknown`,
 * `payment-batches-release-warning-not-downloaded`, `payment-batches-release-attestation-not-downloaded`.
 * Revue de code P3 (LOW-5) : **525 → 527**, relevé par la garde (`expected 527 to be 525`,
 * `kesh-gate-logs/e89/89-1/p3-remediation/vitest.log`) — `payment-batches-download-warning-confirmed`,
 * `payment-batches-download-warning-confirmed-title`.
 *
 * Fusion de `main` (v0.25.0) dans epic/82-saisie-recodage (2026-12-07), les deux côtés gardés :
 * 497 + 32 (89-1 : 495 → 527) = **529**, relevé par la garde.
 * Story 98-4 (#1976) : **531 → 533**, relevé par la garde (`expected 533 to be 531`) —
 * `supplier-invoices-col-actions`, `supplier-invoices-view-aria`.
 * Story 99-3 (#1584) : **533 → 533**, confirmé par la garde — trois clés retirées
 * (`supplier-invoices-show-cancelled`, `-filter-status`, `-filter-show-all`) et trois neuves
 * (`supplier-invoices-status-filter-legend`, `-status-reset`, `-empty-filtered-several`).
 * L'historique plus haut, qui nomme `-filter-status` et `-filter-show-all`, ne se réécrit pas.
 * Story 98-8 (#2061, #2062) : **533 → 534**, relevé par la garde (`expected 534 to be 533`) —
 * `payment-batches-view-aria`.
 * Fusion de l'Epic 100 dans l'Epic 101 (2026-12-15) : les deux côtés gardés ; base commune 531, la 98-4 (+2) déjà
 * contenue des deux côtés : 533 + 1 (98-8) = **534**, confirmé par la garde.
 * Story 101-3 (#1987) : **534 → 536**, relevé par la garde (`expected 536 to be 534`) —
 * `supplier-invoices-load-error` et `supplier-invoices-retry` (l'avis d'erreur de la liste).
 * Story 105-4 (#2130, #2131) : **536 → 540**, relevé par la garde (`expected 540 to be 536`) —
 * `payment-batches-load-error`, `payment-batches-retry`, `imported-supplier-invoices-load-error` et
 * `imported-supplier-invoices-retry` (les deux autres préfixes de la story ne sont pas relevés).
 *
 * Story 106-4 (#906) : **531 → 533**, relevé par la garde (`expected 533 to be 531`) —
 * `payment-batches-count-one` et `payment-batches-count-other`.
 */
// Fusion de la v0.26.0 dans la release des Epics 81 à 83 : 533, relevé par la garde (529 avant).
// Story tva4b-6 (AC-21, 2026-12-13) : **534**, relevé par la garde (« expected 534 to be 533 ») —
// `open-items-document-vat-return` (`open-items-labels.ts`), la pièce d'une ligne du compte de décompte.
// Fusion de l'Epic 101 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 534 + (536 − 531) = **539**, à confirmer par la garde.
// Fusion de l'Epic 105 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 539 + (540 − 536) = **543**, à confirmer par la garde.
// Fusion de l'Epic 106 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 543 + (533 − 531) = **545**, confirmé par la garde.
// Story 85-7b : **588**, relevé par la garde (« expected 588 to be 533 ») — ligne codée, bascule
// HT / TTC, totaux du miroir, colonnes et refus de la fiche ; `-line-ht` et `-line-total` retirées.
// Revue de code P3 de la Story 85-5 : 534, relevé par la garde (« expected 534 to be 533 ») —
// `supplier-invoices-cancel-blocked-vat-period-filed`.
// Fusion de 85-5 dans l'epic : les deux côtés gardés, recompté par la garde : **589**
// (« expected 589 to be 0 »).
// Reprise de l'Epic 85 (8a8c82df6) dans epic/tva-7-recu, après l'Epic 104 : les deux côtés
// gardés, recompté par la garde : **590** (« expected 590 to be 0 »). (Ligne rétablie par la
// Story 87-6b, effacée par la reprise de l'Epic 85 finale.)
// Reprise de main (v0.27.0) dans epic/tva-5-documents (2026-12-18) : les deux côtés gardés ; 545 + (589 − 533) = **601**, relevé par la garde (« expected 601 to be 0 »).
// Story 108-4 (#2115) : la clé `supplier-invoices-new-forbidden` (avis retiré) sort du domaine : 545 − 1 = **544**, confirmé par la garde.
// Reprise de `main` v0.28.0 (dfe375e20) dans epic/tva-6-tdfn (2026-12-21) : les deux côtés gardés ; 601 + (544 − 545) = **600**, relevé par la garde (« expected 600 to be 0 »).
// Story 86-4b (AC-7) : **605**, relevé par la garde (« expected 605 to be 600 ») — cinq clés
// `supplier-invoices-*` de la facture fournisseur en TDFN (`vat-only-note-tdfn`, `acquisition-note-tdfn`,
// `total-vat-informative`, `sum-gross-charge`, `detail-col-gross-charge`).
// Story 112-5a (#1222) : la clé `onboarding-done-todo-payable` entre au domaine : 544 + 1 = **545**, relevé par la garde.
// Story 113-1 (#2072) : les trois clés de l'écran neutre de l'assistant (`onboarding-admin-only-title`, `-text`, `-logout`) : 544 + 3 = **547**, relevé par la garde (« expected 547 to be 544 »).
// Reprise de `main` v0.29.0 dans epic/tva-6-tdfn (2026-12-24) : les deux côtés gardés ; 605 + (548 − 544) = **609**, à confirmer par la garde.
// Reprise de `main` v0.28.0 (dfe375e20) dans epic/tva-7-recu (2026-12-21) : les deux côtés gardés ; 601 + (544 − 545) = **600**, confirmé par la garde.
// Story 87-2b : `supplier-invoices-cancel-blocked-paid-with-vat-transfer` (le motif d'une facture payée
// en contre-prestations reçues) : **601**, relevé par la garde (« expected 601 to be 600 »).
// Story 87-3b : les deux motifs de la transition TVA à l'annulation (`supplier-invoices-cancel-blocked-vat-
// transition-posted-for-piece`, `…-vat-transition-reversed`, clés de 87-3a lues par l'écran) : **603**,
// relevé par la garde (« expected 603 to be 601 »).
// Fusion de l'Epic 85 (PR #2208) dans la release du 2026-12-23 : les deux côtés gardés ; 548 + (601 − 545) = **604**, relevé par la garde (« expected 604 to be 0 »).
// Story 119-4 (#2139) : `payment-batches-reread-error` ; 604 + 1 = **605**, relevé par la garde.
// Story 119-2 : 604 + 5 (`onboarding-name-disabled-by-person`, `-person-disabled-by-name`,
// `-bank-stored-load-error`, `-bank-loading`, `-bank-ledger-kept`) = **609**, relevé par la garde (« expected 609 to be 604 »).
// Fusion de la 119-2 dans la réunion du lot 2 de l’Epic 119 : les deux côtés gardés ; **610**, confirmé par la garde.
// #2297 : `payment-batches-failed-creditor-name-too-long` et `payment-batches-none-created-name-too-long` : **612**, relevé par la garde.
// Reprise de la v0.29.0 (`reprise/v0.29.0`) dans epic/tva-7-recu (2026-12-24) : les deux côtés gardés ;
// **607**, relevé par la garde (« expected 607 to be 0 »).
// Jonction des Epics 86 et 87 (epic/tva-tdfn-et-recu) : les deux côtés gardés ; 604 + 5 (Epic 86) + 3 (Epic 87) = **612**.
// Story 87-7a : `supplier-invoices-cancel-blocked-vat-transition-reversed` retirée : 612 − 1 = **611**.
// Story 41-7 (#235) : les neuf clés de l'aperçu PDF ; 611 + 9 = **620**, relevé par la garde.
// Réunion de la v0.31.0 (612) et des Epics 41, 86, 87 et 115 (620) : les deux côtés gardés ; **628**, relevé par la
// garde (« expected 628 to be +0 »).
// Story 120-7c : **631**, relevé par la garde (« expected 631 to be 628 ») — trois clés du rapport d'import, qui disent de
// garder le fichier déposé.
const CLES_RELEVEES = 631;

/** Relève, pour chaque clé du domaine, l'ensemble de ses replis littéraux distincts. */
function replisParCle(): Map<string, Map<string, string[]>> {
	/** @type {Map<string, Map<string, string[]>>} */
	const trouves = new Map<string, Map<string, string[]>>();
	const parcourir = (rep: string) => {
		for (const e of readdirSync(rep, { withFileTypes: true })) {
			const chemin = join(rep, e.name);
			if (e.isDirectory()) {
				parcourir(chemin);
				continue;
			}
			if (!dansLePerimetreDeFichier(e.name)) continue;
			const source = masquerCommentaires(readFileSync(chemin, 'utf-8'));
			for (const site of findCallSites(source)) {
				if (site.arg?.kind !== 'literal') continue;
				const cle = site.arg.value;
				if (!PREFIXES.some((p) => cle.startsWith(p))) continue;
				const repli = readFallback(source, site.afterFirstArg);
				if (repli === null || repli.kind !== 'literal') continue;
				if (!trouves.has(cle)) trouves.set(cle, new Map());
				const parTexte = trouves.get(cle)!;
				if (!parTexte.has(repli.value)) parTexte.set(repli.value, []);
				parTexte.get(repli.value)!.push(`${chemin}:${site.line}`);
			}
		}
	};
	parcourir(RACINE);
	return trouves;
}

describe('une clé, un repli — domaine supplier-invoices', () => {
	it('aucune clé ne porte deux replis différents', () => {
		const divergents = [...replisParCle()]
			.filter(([, parTexte]) => parTexte.size > 1)
			.map(([cle, parTexte]) => `${cle} → ${[...parTexte.keys()].map((t) => `« ${t} »`).join(' / ')}`);
		expect(divergents).toEqual([]);
	});

	it('les deux totaux restent DEUX clés — la fusion ne peut pas revenir', () => {
		const releve = replisParCle();
		// ⚠️ L'assertion porte sur les DEUX sens, pas seulement sur l'existence des clés :
		// une fusion qui ferait disparaître la clé de la colonne de brut passerait un simple
		// `toBeDefined`. Story 85-7b (AC-11) : la colonne « Total HT » de la fiche (`-line-total`,
		// fausse pour une pièce en TTC) est remplacée par *Net* et *Brut* ; la garde porte sur la
		// clé neuve du brut d'une ligne (`-detail-col-gross`), jamais fusionnée avec `-col-total`.
		const colTotal = releve.get('supplier-invoices-col-total');
		const colBrut = releve.get('supplier-invoices-detail-col-gross');
		expect([...(colTotal?.keys() ?? [])]).toEqual(['TTC']);
		expect([...(colBrut?.keys() ?? [])]).toEqual(['Brut']);
		expect(releve.get('supplier-invoices-line-total')).toBeUndefined();
	});

	// ⚠️ **La fusion ne peut pas revenir — et la garde générique ci-dessus ne suffirait PAS à
	// l'empêcher** : une clé unique portant un repli unique ne diverge pas, donc « aucune clé ne
	// porte deux replis » resterait VERTE si quelqu'un refusionnait les trois paires. La preuve du
	// run rouge exigée par la story est une preuve d'ALLER, jamais de RETOUR. C'est exactement le
	// raisonnement de la 23-3 (« les deux totaux restent DEUX clés »), étendu aux trois splits de
	// la 23-4. (Passe 3 de `validate`.)
	it('les trois paires scindées restent SIX clés — la fusion ne peut pas revenir', () => {
		const releve = replisParCle();
		const sens = (cle: string) => [...(releve.get(cle)?.keys() ?? [])];
		// `payment-batches-col-total` servait le total du LOT et le montant d'une LIGNE.
		expect(sens('payment-batches-col-total')).toEqual(['Total']);
		expect(sens('payment-batches-line-amount')).toEqual(['Montant']);
		// `-col-date` opposait une colonne étroite à une étiquette de fiche.
		expect(sens('payment-batches-col-date')).toEqual(['Exécution']);
		expect(sens('payment-batches-detail-date')).toEqual(["Date d'exécution"]);
		// ⚠️ `onboarding-next` était le cas le plus grave : DÉJÀ au catalogue, donc le repli
		// « Enregistrer » était mort et le bouton affichait « Continuer » dans les quatre langues.
		expect(sens('onboarding-next')).toEqual(['Continuer']);
		expect(sens('onboarding-save')).toEqual(['Enregistrer']);
	});

	// Borne anti-test-muet : si le relevé rendait un ensemble vide — lecteur cassé, arbre
	// déplacé, préfixes renommés —, les deux preuves ci-dessus seraient vertes à vide.
	//
	// ⚠️ **EXACTE, et non « au moins ».** La première rédaction posait `>= 90` pour un relevé
	// réel d'une centaine : une régression effaçant douze clés serait passée. C'est la doctrine
	// inverse de `i18n-keys.test.ts`, écrit dans le même commit, qui pose un `sitesTotal` exact
	// et dit pourquoi : **un écart se recompte, il ne s'ajuste pas.** Deux disciplines opposées
	// dans un même patch — relevé en passe 4 de revue. Si ce nombre rougit, recompter la cause
	// avant de le changer : une baisse est une clé qui a cessé d'être traduite.
	it('le relevé porte exactement les clés attendues du domaine', () => {
		expect(replisParCle().size).toBe(CLES_RELEVEES);
	});
});
