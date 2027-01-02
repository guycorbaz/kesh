/**
 * **GARDE B — toute clé demandée par le frontend existe au catalogue.**
 *
 * Story 23-1a (#316). Pendant de la garde A (`kesh-i18n/src/loader.rs`,
 * `parity_between_locales`), qui vérifie que les quatre catalogues déclarent le même
 * ensemble de clés.
 *
 * ⚠️ **Le défaut que ces deux gardes ferment est SILENCIEUX.** `i18nMsg(clé, repli)`
 * retombe sur son repli — du français en dur — quand la clé manque, et `loader.rs`
 * charge `fr-CH` comme base de repli des trois autres locales. Un oubli de traduction
 * ne produit donc ni erreur, ni clé brute à l'écran : il produit **du français
 * correct**, servi à un germanophone, tous gates au vert.
 *
 * ⚠️ **L'INVERSION (D4-ter).** Cette garde n'énumère PAS les formes d'appel qui
 * marchent. Cinq passes de revue l'ont tenté, et chacune a trouvé une forme de plus :
 * littéral, gabarit, relais, appel multi-ligne, clé portée par une table, ternaire dans
 * le premier argument, gabarit affecté à une variable, clé fabriquée par une fonction.
 * *Une énumération de formes est ouverte par nature.* La garde inventorie donc le
 * **complément** — les sites qui ne résolvent PAS en littéral — un ensemble clos et
 * comptable, dont l'assertion de cardinalité ne peut pas être défaite par une forme
 * imprévue.
 */

import { describe, it, expect } from 'vitest';

import { IMPORT_ERROR_LABELS } from '$lib/features/imported-supplier-invoices/error-label';
import { CSV_LINE_ERROR_LABELS } from '$lib/features/bank-import/csv-line-error-label';
import { MANUAL_STATEMENT_REASON_LABELS } from '$lib/features/bank-import/manual-statement-reason-label';
import {
	VAT_CODE_KIND_LABELS,
	VAT_CODE_FORM_BOX_LABELS,
} from '$lib/features/vat-codes/vat-codes-labels';
import { VAT_METHOD_LABELS } from '$lib/shared/utils/vat-method-label';
import {
	VAT_SETTINGS_REFUSAL_LABELS,
	VAT_SETTINGS_WARNING_LABELS,
} from '$lib/features/vat-settings/vat-settings-labels';
import { VAT_ENTRY_WARNING_LABELS } from '$lib/features/journal-entries/vat-entry-warnings';
import {
	INVOICE_WARNING_LABELS,
	NOT_CODED_REASON_LABELS,
	UNCOUNTED_LINE_LABELS,
} from '$lib/features/invoices/invoice-warnings';
import { LEASE_BATCH_LABELS } from '$lib/features/leases/lease-batch-labels';
import {
	VAT_RECODING_REASON_LABELS,
	VAT_RECODING_REFUSAL_LABELS,
	VAT_RECODING_REMEDY_LABELS,
} from '$lib/features/vat-recoding/vat-recoding';
import { VAT_PAIRING_REASON_LABELS } from '$lib/features/vat-recoding/vat-pairing';
import {
	VAT_FORM_BOX_LABELS,
	VAT_FORM_PERIOD_LABELS,
	VAT_FORM_UNAVAILABLE_LABELS,
	VAT_FORM_WARNING_LABELS,
} from '$lib/features/vat-form/vat-form-labels';
import {
	CONCORDANCE_KIND_LABELS,
	CONCORDANCE_REASON_LABELS,
	CONCORDANCE_STATUS_LABELS,
} from '$lib/features/vat-form/vat-concordance-labels';
import {
	VAT_DOCUMENT_WARNING_LABELS,
	VAT_RETURN_DOCUMENT_KIND_LABELS,
} from '$lib/features/vat-returns/vat-return-documents';
import {
	VAT_ACTIVITIES_REFUSAL_LABELS,
	VAT_ACTIVITIES_WARNING_LABELS,
} from '$lib/features/vat-activities/vat-activities-labels';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
// Seul import de production autorisé (AC7 / D1-bis) : un utilitaire de lecture, sans
// clé ni catalogue, partagé avec le moissonneur de la story 23-1b.
import { findCallSites, findRelays, masquerCommentaires } from './i18n-literal-reader.js';
// ⚠️ La règle de périmètre vivait ici en DEUX copies inline, à côté de la fonction du module
// partagé — trois exemplaires d'une même règle. Ils coïncidaient au caractère près, ce qui est
// la situation d'avant la dérive, pas une garantie contre elle. (Revue de code 23-1b, passe 3.)
import { dansLePerimetreDeFichier } from './i18n-harvest.js';
import { DETTE_CONNUE } from './i18n-dette-connue.js';

const LOCALES = ['fr-CH', 'de-CH', 'it-CH', 'en-CH'] as const;
const RACINE_FTL = '../crates/kesh-i18n/locales';

/**
 * Valeurs de contrôle, mesurées le 2026-08-19. Un écart se recompte, il ne s'ajuste pas.
 *
 * ⚠️ `sitesTotal` est passé de **1493 à 1497** puis à **1502** à la story 23-3, et chaque
 * changement est DÉLIBÉRÉ : les cinq derniers sites viennent de la passe 4 — trois pour le
 * statut de facture, qui s'affichait en français dans les quatre langues, et deux pour les
 * `placeholder="Qté"` restés en dur. **La borne a rougi la première, avant toute relecture.**
 * quatre chaînes françaises étaient **en dur** dans les écrans de factures fournisseurs — deux
 * « Chargement… », un « Qté », un « TVA » —, invisibles au moissonneur (qui ne lit que les
 * `i18nMsg`) comme à l'allowlist. Les couvrir crée quatre sites d'appel. C'est une **hausse
 * assumée**, pas une dérive : la borne exacte a fait exactement son travail en l'exigeant.
 *
 * ⚠️ **1502 → 1525 à la story 23-3b (#316), et les 23 se ventilent** — ce sont les libellés
 * qui n'appelaient AUCUNE fonction i18n, l'angle mort #255 : 9 pour `payment-batch-helpers`
 * (3 statuts + 6 codes d'échec), 3 pour `credit-note-helpers`, 3 + 4 pour les deux écrans de
 * factures (dont le titre du dialogue de validation), 3 pour le type d'organisation des
 * réglages, 1 pour `getGroupLabel`. **Là encore, la borne a rougi la première.**
 *
 * ⚠️ **1525 → 1529 à la story 23-4 (#316), et les QUATRE se ventilent** : ce sont les libellés
 * français qui étaient **en dur** dans les écrans que ce rollout achève de traduire — deux
 * `Chargement…` (`payment-batches` liste et fiche), un `Chargement...` à points ASCII (onboarding)
 * et le `<title>Paramètres - Kesh</title>` des réglages, dont la clé `settings-title` était
 * **déjà utilisée quatre lignes plus bas**. ⚠️ **Aucune garde ne pouvait les voir** :
 * `i18n-libelle-en-dur.test.ts` écarte les nœuds de texte de balisage, et elle le dit dans son
 * préambule. C'est la borne exacte qui les a fait apparaître — son travail.
 * ⚠️ Un cinquième site a été corrigé sans créer de site : le « (optionnel) » en dur d'onboarding
 * a été remplacé par `bank-accounts-labels-qr-iban`, déjà traduite pour ce champ exact.
 *
 * ⚠️ **1529 → 1556 à la story 23-7 (KF-044, #328), soit +27 sur UN seul écran** —
 * `settings/invoicing`, 306 lignes pour 5 appels `i18nMsg`. Recompté depuis la source aux deux
 * bornes : `git show HEAD:…invoicing/+page.svelte | grep -c 'i18nMsg('` rend **5**, le fichier
 * routé en rend **32**. ⚠️ Le décompte des *remplacements* en annonçait 25 : deux d'entre eux
 * créent **deux** appels chacun (le paragraphe des placeholders, scindé en `format-help` +
 * `seq-range` ; le bouton, scindé en `common-saving` + `settings-invoicing-save`). Compter les
 * gestes n'est pas compter les sites — c'est la borne qui l'a montré.
 *
 * ⚠️ **1556 → 1568, +12 pour le PROLONGEMENT du même écran** : `invoice-number-format.ts`
 * portait douze messages de validation en français en dur — « Le format de numérotation est
 * vide », « Padding {SEQ:11} invalide »… — affichés sous les deux champs de cet écran. Le
 * fichier est un module `.ts` **pur**, hors de portée de toutes les gardes de balisage ; ses
 * treize tests n'assertent que sur `.ok`, jamais sur le texte, donc rien ne les tenait.
 * ⚠️ Sept d'entre eux sont **interpolés** : le repli JS porte lui aussi les `{ $x }`, car
 * `i18nMsg` interpole `raw` — qui vaut le catalogue OU le repli. Un repli déjà rendu
 * afficherait « {30} » le jour où la clé manque.
 *
 * ⚠️ **Ce que cet écran a révélé, et qui vaut plus que le chiffre.** Ses **douze** clés
 * `settings-invoicing-*` **existaient déjà dans les quatre catalogues, traduites**, et
 * **aucune n'était demandée par le code**. C'est le **miroir** de #316 : là, le code réclame
 * des clés absentes ; ici, les clés attendent un code qui ne les appelle pas. Le symptôme à
 * l'écran est identique — du français servi à tous — mais **aucune garde ne voit ce sens-là** :
 * le moissonneur ne relève que les clés *demandées et absentes*, et la parité ne compare que
 * les catalogues entre eux. Une clé traduite que personne n'appelle est invisible des deux.
 *
 * ⚠️ **1568 → 1569, +1 pour un en-tête de tableau qui n'existait pas** : la colonne d'actions
 * de `BankProfileList.svelte` portait un `<th></th>` **vide**, qu'`axe` relève en
 * `empty-table-header` — un lecteur d'écran annonce une colonne sans nom. Le libellé est
 * masqué visuellement (`sr-only`) mais lu, sur le patron de `ReconciliationProposals:238`.
 * ⚠️ **Ce n'est PAS un libellé déplacé : c'est un libellé qui manquait.** Le site est donc neuf,
 * et la clé `bank-import-profile-labels-actions` aussi — relevée et non inventée, les quatre
 * formes étant attestées par `reconciliation-cols-actions`. Trouvé par le scan axe de
 * `bank-csv-import.spec.ts`, qui échouait depuis assez longtemps pour que la violation
 * s'installe (issue #107, KF-030).
 *
 * ⚠️ **33 → 34 sites non résolus, et c'est LÉGITIME** : `getGroupLabel`
 * (`routes/(app)/+layout.svelte`) est le symétrique exact de `getItemLabel`, deux lignes plus
 * haut et déjà de la liste — la clé est portée par la donnée, pas par le site d'appel. Un
 * dispatcher n'est pas une clé manquante.
 *
 * ⚠️ **1569 → 1602, +33 pour le grand livre (Story 24-1)**, et le décompte se ventile —
 * il n'a pas été relevé puis recopié : 19 sites dans `GeneralLedgerView.svelte` (l'écran
 * neuf), 10 dans `routes/(app)/reports/+page.svelte` (contrôles, onglet, export), 3 dans
 * `BalanceSheetView.svelte` et 1 dans `TrialBalanceView.svelte` — ces quatre derniers
 * étant l'infobulle du lien qui mène du solde à son détail. La somme vaut le delta, ce
 * qui est la seule vérification qui distingue un ajout légitime d'un ajout compensant
 * un retrait silencieux ailleurs.
 *
 * ⚠️ **1602 → 1605, +3 pour le filtre par compte (#374)** — les trois sites de
 * `routes/(app)/journal-entries/+page.svelte` : l'étiquette du filtre, et deux fois
 * « Tous » (le déclencheur du select et son option). La ventilation vaut le delta.
 *
 * ⚠️ **1605 → 1607, +2 pour l'écriture d'encaissement (Story 24-2, #371)** — les deux
 * sites de `routes/(app)/invoices/[id]/+page.svelte` : « Déjà réglé » et « Reste dû », les
 * deux lignes qui n'apparaissent au pied de la facture que **si** un règlement existe. Le
 * badge « Partiellement payée », lui, n'ajoute **aucun** site : `PaymentStatusBadge` résout
 * sa clé par une table indexée sur le statut, et ce dispatcher était déjà relevé.
 *
 * ⚠️ **1607 → 1613, +6 pour le règlement hors banque (Story 24-3, #372)**, et la ventilation
 * n'est pas monotone — c'est ce qui la rend informative :
 *
 * | site | delta |
 * |---|---|
 * | `SettleInvoiceDialog.svelte` (18) remplace `MarkPaidDialog.svelte` (7) | **+11** |
 * | `routes/(app)/invoices/[id]/+page.svelte` — le dialogue de dé-marquage disparaît | **−6** |
 * | `routes/(app)/invoices/due-dates/+page.svelte` | **+1** |
 *
 * Le dialogue en demande davantage parce qu'un **règlement a une contrepartie et un
 * montant**, là où un marquage n'avait qu'une date. Et la fiche en perd six parce que
 * « Dé-marquer payée » n'existe plus : annuler un règlement demande une contre-passation
 * (issue #414), pas un retrait de drapeau.
 *
 * ⚠️ **1613 → 1629, +16 pour la contre-passation (Story 24-4a, #380)**, tous sur
 * `routes/(app)/journal-entries/[id]/+page.svelte`, un écran qui n'appelait `i18nMsg`
 * nulle part jusqu'ici :
 *
 * | site | delta |
 * |---|---|
 * | `blockedLabel` — les **huit** codes de blocage rendus par le serveur | **+8** |
 * | le bouton, le succès, l'erreur | **+3** |
 * | les deux renvois croisés (« contre-passe » / « contre-passée par ») | **+2** |
 * | le dialogue : titre, corps, annuler, confirmer | **+4** |
 *
 * Les huit branches de `blockedLabel` comptent chacune pour un site : le serveur rend un
 * **code**, jamais une phrase, et c'est ici que la traduction se fait — un dispatcher
 * indexé par table n'aurait compté que pour un, mais n'aurait pas fait rougir le
 * type-check à l'ajout d'un code.
 *
 * ⚠️ **1629 → 1630, +1 en passe 1 de revue de code** : le huitième code,
 * `ACCOUNT_ARCHIVED`. Il manquait au recensement des empêchements, si bien que la
 * fiche affichait un bouton « Contre-passer » qui échouait une fois cliqué —
 * l'AC 11 exige l'inverse. Le code, le type TypeScript et le `switch` étaient
 * silencieusement alignés sur l'omission, ce qui explique qu'aucun gate ne l'ait vu.
 *
 * ⚠️ **1630 → 1619 à la Story 24-4b (#380), le gel de l'écriture** — une BAISSE, la première
 * depuis longtemps, et elle se ventile exactement :
 *
 * | mouvement | sites |
 * |---|---|
 * | les **onze clés** de l'édition, de la suppression et de la modale de conflit, retirées des quatre catalogues avec les chemins d'écran qui les appelaient | **−11** |
 * | le **troisième site** de `journal-entry-form-cancel`, qui vivait dans le bouton « Annuler » de cette même modale de conflit (il en reste deux) | **−1** |
 * | `journal-entry-open`, le lien de la liste vers la fiche qui remplace les deux boutons ✎ et 🗑 | **+1** |
 * | **total** | **−11** |
 *
 * ⛔ La baisse est **délibérée** : à la 24-4b, le `PUT` et le `DELETE` d'une écriture ne
 * rendaient plus que 409 `ENTRY_IS_POSTED` (jusqu'aux Stories 15-8a et 15-8b, qui les ont
 * rouverts sur la fiche), donc les écrans de la liste qui les appelaient n'existaient plus. Une borne qui
 * rougit sur une baisse fait le même travail que sur une hausse — elle exige qu'on dise
 * pourquoi.
 *
 * ⚠️ **1619 → 1630 à la Story 24-4c (#380), le verrou de période** — une hausse, et elle se
 * ventile exactement :
 *
 * | mouvement | sites |
 * |---|---|
 * | `journal-entries-books-locked-banner` — le bandeau de la liste des écritures | **+1** |
 * | `settings-books-lock-set` — employée **trois** fois (l'étiquette du champ, le bouton de pose, l'étiquette du champ de déverrouillage) | **+3** |
 * | `settings-books-lock-release` — employée **deux** fois (le bouton qui déplie, celui qui soumet) | **+2** |
 * | `settings-books-lock-{title,current,none,motif,motif-required}` — un site chacune | **+5** |
 * | **total** | **+11** |
 *
 * ⚠️ Les deux clés à **plusieurs** sites sont la raison pour laquelle ce compteur ne se déduit
 * pas du nombre de clés ajoutées : neuf clés neuves, onze sites. *Un total doit être cohérent
 * avec sa propre ventilation, et la ventilation se recompte depuis l'écran.*
 *
 * ⚠️ **1630 → 1631 à la Story 25-1a (#377), la piste de contrôle** — une hausse d'un seul
 * site, et elle se ventile :
 *
 * | mouvement | sites |
 * |---|---|
 * | `demo-reset-forbidden` — le toast du `DemoBanner` quand le backend rend 403 | **+1** |
 * | **total** | **+1** |
 *
 * ⛔ Le **masquage** du bouton hors rôle Admin, ajouté par la même story, n'ajoute AUCUN
 * site : `demo-banner-reset` existait déjà et n'est que déplacée sous un `{#if}`. Un
 * `{#if}` change qui voit la clé, jamais combien de fois le code la demande — et c'est
 * bien le second que ce compteur mesure.
 *
 * ⚠️ **1631 → 1638 à la Story 25-2-a ([#382], [#274]), l'avertissement bloquant au
 * retypage d'un compte mouvementé** — sept sites, et ils se ventilent :
 *
 * | mouvement | sites |
 * |---|---|
 * | `accounts-retype-title` — le titre de la modale d'avertissement | **+1** |
 * | `accounts-retype-warning` — sa description, **appel multi-ligne** | **+1** |
 * | `accounts-retype-closed-years` — le bloc des exercices clos, **appel multi-ligne** | **+1** |
 * | `accounts-retype-confirm` — le bouton qui confirme le retypage | **+1** |
 * | `accounts-updating` — l'état « en cours » de ce bouton | **+1** |
 * | `common-cancel` — le bouton d'annulation de la modale | **+1** |
 * | `error-unexpected` — la branche d'échec de `confirmRetype` | **+1** |
 * | **total** | **+7** |
 *
 * ⛔ **Deux de ces sept sites emploient une clé qui EXISTAIT DÉJÀ** — `common-cancel` et
 * `error-unexpected`. Le catalogue, lui, ne gagne que six clés, dont une
 * (`error-account-has-entries`) que le frontend n'emploie nulle part puisqu'elle sert le
 * message du backend. *Le nombre de clés au catalogue et le nombre de sites dans le code
 * sont deux grandeurs distinctes, et c'est la seconde que ce compteur mesure.*
 *
 * ⛔ **`accounts-updated` n'ajoute AUCUN site** : l'appel a été déplacé de `submitEdit`
 * vers `editSucceeded`, extrait pour que la confirmation et la soumission initiale
 * partagent le même chemin de succès. Le diff montre une ligne supprimée et une ajoutée —
 * un déplacement, pas une demande de plus.
 *
 * ⚠️ Cette ventilation a dû être **recomptée deux fois**. Le premier relevé, fait au
 * `grep` sur `i18nMsg\('<clé>'`, en annonçait cinq : il ne captait que les appels dont la
 * clé tient sur la même ligne, et manquait donc les deux appels multi-lignes. *Un
 * détecteur trop étroit sur un compteur qu'on s'apprête à corriger fait écrire un nombre
 * faux avec l'assurance de l'avoir mesuré.*
 */
const ATTENDU = {
	// Story 25-4-b1 (#416) : 1750 → 1751, soit **+1**, recompté depuis la source
	// (`grep -o 'i18nMsg('`, `main` contre l'arbre) — l'en-tête de la colonne
	// « Reste dû » de l'échéancier (`invoices/due-dates/+page.svelte` 29 → 30).
	// Fusion 25-1c-b1 + 25-3-c : 1709 + 31 + 10 = 1750 — les deux hausses portent sur des
	// fichiers disjoints et se cumulent.
	// Story 25-1c-b1 (#378), revue P1 : 1738 → 1740, soit **+2** — le message de plage
	// inversée (`audit-log-error-date-range`) et le « Précédent » de l'état vide.
	// Story 25-1c-b1 (#378) : 1709 → 1738, soit **+29**, recomptés depuis la source
	// (`grep -o 'i18nMsg('`, `main` contre l'arbre) — tous dans
	// `routes/(app)/audit-log/+page.svelte` (0 → 29) : titre ×2 (en-tête et
	// `<h1>`), sous-titre, huit libellés de filtres dont « Tous » / « Toutes » et
	// « Réinitialiser », l'export, six en-têtes de colonnes, « clé API »,
	// Afficher / Masquer, vide, erreur ×2 (liste et vocabulaire), Précédent /
	// Suivant, la plage « X–Y sur N », et les replis `common-loading` /
	// `common-error`. ⚠️ L'entrée de menu ne compte pas ici : c'est une DONNÉE
	// (`i18nKey`), résolue par `FAMILLES_RESOLUES['nav-']`, où `'audit-log'` entre.
	// `sitesNonResolus`, `relais` et `sitesGabarit` ne bougent pas : l'écran
	// n'appelle aucune clé à gabarit (le vocabulaire est traduit par la route).
	// Story 25-3-c (#454) : 1709 → 1719, soit **+10**, recomptés depuis la source
	// (`grep -o 'i18nMsg('`, `main` contre l'arbre) :
	//   • `features/supplier-invoices/invoice-cancel.ts` 0 → 6 : les six motifs ;
	//   • `supplier-invoices/[id]/+page.svelte` 35 → 39 : le complément « payée »
	//     de la confirmation, le toast, l'état « annulée », le repli `common-error`.
	//   ⚠️ `journal-entries/[id]/+page.svelte` ne bouge pas : son repli change de
	//   TEXTE, pas de nombre d'appels.
	// Story 25-3-b (#418) : 1692 → 1709, soit **+17**, recomptés depuis la source
	// (`grep -o 'i18nMsg('`, `main` contre l'arbre) :
	//   • `features/reconciliation/reconciliation-cancel.ts` 0 → 6 : les six motifs ;
	//   • `features/reconciliation/CancelReconciliationDialog.svelte` 0 → 6 : le titre,
	//     la lecture, les deux confirmations, Fermer, Confirmer ;
	//   • `bank-import/[id]/+page.svelte` 0 → 3 : la colonne, le lien, le bouton ;
	//   • `features/invoices/InvoiceSettlements.svelte` 9 → 10 : le bouton du rapprochement ;
	//   • `invoices/[id]/+page.svelte` 68 → 69 : le toast.
	//   ⚠️ `journal-entries/[id]/+page.svelte` (17) et `settlement-cancel-blocked.ts` (4)
	//   ne bougent pas : leur repli change de TEXTE, pas de nombre d'appels.
	// Story 25-3-a-2 (#414) : 1685 → 1692, soit **+7**, recomptés depuis la
	// source (`grep -o 'i18nMsg('`, `main` contre l'arbre) :
	//   • `supplier-invoices/[id]/+page.svelte` 29 → 35 (+6) : le bouton, la
	//     confirmation, l'avertissement de lot, le toast, le lien vers l'écriture
	//     de règlement, le repli `common-error` ;
	//   • `features/supplier-invoices/settlement-cancel.ts` 0 → 1 : la tête
	//     fournisseur. La queue commune, partagée, n'ajoute aucun site.
	//   ⚠️ `journal-entries/[id]/+page.svelte` reste à 17 : le repli
	//   d'`OWNED_BY_SUPPLIER_INVOICE` change de texte, aucun site n'y naît.
	//
	// Story 25-3-a-1 (#414) : 1665 → 1685, soit **+20**, recomptés depuis la
	// source (`grep -o 'i18nMsg('` aux deux bornes, HEAD contre l'arbre) :
	//   • `lib/shared/utils/settlement-cancel-blocked.ts` 0 → 4 : la queue
	//     commune des motifs d'annulation (exercice clos, rapprochement, compte
	//     archivé, pas d'exercice du jour) ;
	//   • `features/invoices/settlement-cancel.ts` 0 → 1 : la tête client
	//     (facture créditée) ;
	//   • `features/invoices/InvoiceSettlements.svelte` 0 → 9 : titre, quatre
	//     en-têtes, deux modes de règlement, lien vers l'écriture, bouton ;
	//   • `invoices/[id]/+page.svelte` 62 → 68 (+6) : le dialogue de
	//     confirmation (titre, corps, « Retour » par `common-back`, bouton), le
	//     toast de succès, et le repli `common-error`.
	//   ⚠️ `journal-entries/[id]/+page.svelte` reste à 17 : deux REPLIS y changent
	//   de texte (`OWNED_BY_SETTLEMENT`, `OWNED_BY_INVOICE`), aucun site n'y naît.
	//
	// Story 25-2-b-2 (#440) : 1638 → 1665, soit **+27**, ventilés — recomptés
	// depuis la source (`grep -c 'i18nMsg('` aux deux bornes), non incrémentés :
	//   • `invoices/[id]/+page.svelte` 41 → 62 (**+21**) : la modale de
	//     dévalidation qui naît — titre, corps, numéro conservé, bouton, plus son
	//     « Annuler » qui passe par `common-cancel`, **déjà en service ailleurs**
	//     et non une clé neuve —, ses deux messages de retour, le bouton de la
	//     barre d'action, `invoice-delete-numbered-warning` (neuve), et **5 sites
	//     qui cessent d'être codés en dur** sur des clés qui dormaient au
	//     catalogue : `invoice-delete-confirm-body` ×2, `invoice-delete-button`,
	//     `invoice-delete-confirm-title`, `invoice-deleted-success` — plus
	//     l'« Annuler » de cette modale-là, resté en dur à vingt-cinq lignes de
	//     sa jumelle —, **plus le bouton « Supprimer » de la barre d'action du
	//     brouillon**, en dur lui aussi et dans le bloc même que cette story
	//     entoure d'une garde de rôle ;
	//   • `invoices/+page.svelte` 7 → 13 (**+6**), sur l'écran de LISTE — le
	//     second chemin de suppression d'un brouillon, que quatre passes de
	//     validation n'avaient pas énuméré : l'avertissement sur le trou de
	//     séquence, le titre de sa modale, son toast de succès, ses deux boutons,
	//     et son corps, qui devient `invoice-delete-confirm-body-context` (clé
	//     **neuve et paramétrée** : la formulation de la liste nomme la date et
	//     le contact, que la clé de la fiche ne porte pas).
	//
	// ⛔ **Et un QUATRIÈME reste, trouvé en passe 3** : la modale de
	// **validation**, dont cette story avait câblé le titre et lui seul. Son
	// corps, ses deux boutons et son toast de succès restaient en français en
	// dur — alors que `invoice-validate-confirm-body`, `invoice-validate-button`
	// et `invoice-validate-success` dormaient, traduites, dans les quatre
	// catalogues. ⚠️ Le toast **invalidait rétroactivement** l'affirmation « plus
	// aucun toast codé en dur » d'un commit précédent : elle était plus large
	// que ce qui avait été vérifié. *(Une clé a dû être créée pour le cas sans
	// numéro : `invoice-validate-success` impose `{ $invoiceNumber }`.)*
	//
	// ⛔ **Ce compteur a donc été corrigé QUATRE FOIS, et chaque correction a
	// laissé un reste** : d'abord une ventilation fausse sous un total juste ; puis deux
	// clés câblées sur **un seul** des deux écrans, alors que la fiche de la
	// story prévenait qu'« un symptôme se grepe sur les DEUX écrans » ; puis les
	// **boutons**, que le contrôle repli/FTL ne voyait pas parce qu'il ne compare
	// que ce qui passe déjà par `i18nMsg` ; puis la modale de validation, qu'aucun
	// des trois contrôles précédents ne regardait parce qu'ils partaient tous
	// des clés `invoice-delete-*` énumérées par la fiche. *Un détecteur ne
	// trouve rien là où l'appel n'existe pas encore : chercher les clés mal
	// traduites ne révèle jamais celles qui ne sont pas appelées du tout — et
	// partir d'une liste de clés ne révèle jamais celles que la liste omet.*
	//
	// Story 25-4-c (#420) : **1751 → 1752**, recompté par ce test et par
	// `grep -c "i18nMsg("` aux deux bornes de `ReconciliationProposals.svelte`
	// (17 → 18) — la mention `reconciliation-labels-amount-due-of` (« reste dû
	// sur … »), clé neuve dans les quatre catalogues.
	//
	// Story 25-4-c3-a1 (#476) : **1752 → 1756**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes de `settings/invoicing/+page.svelte`
	// (+4) — la section « Différences d'arrondi » : titre, aide, libellé du
	// sélecteur (trois clés neuves `settings-invoicing-rounding-*` dans les quatre
	// catalogues) et son option vide, qui réemploie `settings-invoicing-select-none`.
	//
	// Story 25-5-b (#385) : **1756 → 1758**, recompté par ce test et par
	// `grep -c "i18nMsg("` aux deux bornes de `reports/TrialBalanceView.svelte`
	// (11 → 13) — la note « mouvement de la période » retirée (−1, clé supprimée des
	// quatre catalogues), l'en-tête « Solde » remplacé par « Ouverture » et
	// « Clôture » (+1, deux clés neuves `reports-column-opening` / `-closing`), et
	// le libellé de la ligne calculée, qui réemploie les deux clés du bilan (+2).
	//
	// Story 25-6-a (#388, #389) : **1758 → 1765**, recompté par ce test et par
	// `grep -o "i18nMsg(\|msg('"` aux deux bornes. La page d'accueil
	// `routes/(app)/+page.svelte` pesait **17** sites — ses 15 appels par son relais
	// `msg()`, plus la déclaration et le corps du relais —, elle en pèse **24** : 1 dans
	// la page et 23 dans les trois tuiles extraites (`features/homepage/`
	// `RecentEntriesCard` 5, `OpenInvoicesCard` 8, `BankAccountsCard` 10), qui appellent
	// `i18nMsg` directement. Le relais disparaît : `relais` **7 → 6**,
	// `sitesNonResolus` **34 → 32** (sa déclaration et son corps).
	//
	// Story 25-6-a, revue de code P1 : **1765 → 1767** — `BankAccountsCard` passe de 10 à
	// 12 appels (`grep -o "i18nMsg("`) : l'état d'échec de la tuile
	// (`homepage-bank-unavailable`) et l'écart non calculable d'un compte du grand
	// livre partagé (`homepage-bank-gap-unavailable`), deux clés neuves × 4 locales.
	// Story 25-6-b (#387) : **+9** (1758 → 1767 sur sa branche), recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes de `invoices/[id]/+page.svelte`
	// (69 → 78) — la mention « Document figé le », le bouton « Refiger le
	// document » (deux sites : l'en-tête et le pied du dialogue), le titre, le
	// corps et l'avertissement du dialogue, son « Annuler », le succès, et le
	// repli générique du refus — neuf sites. Le bouton PDF, extrait dans un snippet pour servir aussi la facture
	// annulée, n'ajoute aucun site : il n'est écrit qu'une fois.
	//
	// Story 25-6-b, revue P2 : **−2**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes — fiche facture 78 → 76, fiche avoir
	// 16 → 14, et le module partagé `shared/utils/pdf-error.ts` +2. Les deux
	// fiches résolvaient chacune le refus de PDF (`i18nMsg(clé, err.message)` et
	// le générique) ; elles délèguent désormais à `pdfErrorMessage`.
	//
	// Story 25-6-b, revue P3 : **+1** — l'avertissement « refigé, mais la
	// fiche n'a pas pu être relue » de la fiche facture (76 → 77), clé neuve
	// `invoice-pdf-refreeze-reload-failed` dans les 4 catalogues.
	//
	// Fusion de `main` (25-6-a) dans la 25-6-b, 2026-10-05 : les deux branches partaient de
	// 1758 ; 25-6-a +9, 25-6-b +8 (+9 −2 +1) ⇒ **1775**. `sitesNonResolus` : 32 (25-6-a)
	// − 1 (25-6-b, deux sites des fiches devenus un dans `pdf-error.ts`) ⇒ **31**.
	// Story 25-4-c3-b (#476) : **1756 → 1757**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes de `SettleInvoiceDialog.svelte`
	// (18 → 19) — le refus d'un montant à plus de deux décimales,
	// `invoice-error-amount-scale`, clé neuve dans les quatre catalogues.
	//
	// Fusion de `main` dans la 25-4-c3-b, 2026-10-05 : base commune 1756 ; `main` +19
	// (25-5-b, 25-6-a, 25-6-b), 25-4-c3-b +1 ⇒ **1776**. `sitesNonResolus` et `relais`
	// suivent `main` (31, 6) — la c3-b n'y touche pas.
	// Story 25-4-c4-b (#494) : **1757 → 1766**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes — `invoices/[id]/+page.svelte` (69 → 76 :
	// le récapitulatif passé en libellés traduits, sept sites dont la ligne
	// « Arrondi » et ses variantes « estimé ») et `settings/invoicing/+page.svelte`
	// (36 → 38 : la case « Arrondir à 5 centimes » et son aide).
	//
	// Fusion de `main` (via la 25-4-c3-b) dans la 25-4-c4, 2026-10-05 : la c4 ajoute
	// +9 à une base désormais de 1776 ⇒ **1785** ; `sitesNonResolus` et `relais` suivent
	// la fusion (31, 6) — la c4 n'y touche pas.
	// Story 25-4-e (#495) : **1766 → 1769**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes de `settings/invoicing/+page.svelte`
	// (38 → 41) — la section « Montant minimum » : titre, libellé, aide.
	//
	// Fusion dans la 25-4-e, 2026-10-05 : la story ajoute +3 à une base
	// désormais de 1785 ⇒ **1788** ; `sitesNonResolus` et `relais` suivent la fusion (31, 6).
	// Story 25-4-d1 (#384) : **1769 → 1775**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes de `settings/invoicing/+page.svelte`
	// (41 → 47) — la section « Solde du reste » : titre, aide, trois libellés de
	// compte, et le « — Sélectionner — » de son sélecteur.
	//
	// Fusion dans la 25-4-d1, 2026-10-05 : la story ajoute +6 à une base
	// désormais de 1788 ⇒ **1794** ; `sitesNonResolus` et `relais` suivent la fusion (31, 6).
	// Story 25-4-d2a (#384) : **1775 → 1777** — le motif « un solde existe »
	// (`INVOICE_WRITTEN_OFF`), traduit dans les deux tables qui le reçoivent :
	// `features/invoices/settlement-cancel.ts` (1 → 2) et
	// `features/reconciliation/reconciliation-cancel.ts` (6 → 7).
	//
	// Fusion dans la 25-4-d2a, 2026-10-05 : la story ajoute +2 à une base
	// désormais de 1794 ⇒ **1796** ; `sitesNonResolus` et `relais` suivent la fusion (31, 6).
	// Story 25-4-d2b (#490) : **1777 → 1807**, recompté par ce test et par
	// `grep -o "i18nMsg("` aux deux bornes de chaque fichier touché : la fiche
	// facture `invoices/[id]/+page.svelte` (76 → 85 : bouton, notifications et
	// dialogue d'annulation d'un solde, « Soldé »), `InvoiceSettlements.svelte`
	// (10 → 12 : libellé d'un solde, « Annuler le solde »), `WriteOffDialog.svelte`
	// (0 → 13) et `write-off.ts` (0 → 6 : quatre natures, deux aides).
	// Revue de code P1 de la 25-4-d2b : **1807 → 1808** — `WriteOffDialog.svelte`
	// (13 → 14) : « Reste dû en cours de calcul… », le dialogue restant monté
	// quand le reste n'est pas calculé.
	//
	// Fusion dans la 25-4-d2b, 2026-10-05 : la story ajoute +31 à une base
	// désormais de 1796 ⇒ **1827** ; `sitesNonResolus` et `relais` suivent la fusion (31, 6).
	// Story 25-4-d2c (#384) : **1808 → 1811** — `reports/VatReportView.svelte`
	// (9 → 12) : la section des diminutions de contre-prestation (titre, total
	// de la TVA des soldes, TVA due nette).
	//
	// Fusion dans la 25-4-d2c, 2026-10-05 : la story ajoute +3 à une base
	// désormais de 1827 ⇒ **1830** ; `sitesNonResolus` et `relais` suivent la fusion (31, 6).
	// Story 25-7 (#445) : **1830 → 1864** — `settings/opening-balances/+page.svelte`
	// (26 → 60) : totaux actif / passif et montant à porter, avertissement du report
	// à-nouveau (trois variantes), grille de complément (titre, introduction, date,
	// contrepartie, bouton, confirmation, succès) et six raisons d'indisponibilité.
	// Relevé du test, recoupé par `grep -o` sur le fichier aux deux bornes (+34).
	// Revue de code P3 de la 25-7 : **1864 → 1868** — un nom accessible sur les quatre
	// champs de montant (`opening-balances-debit-for` / `-credit-for`, 60 → 64).
	// Story 15-8a (#532) : **1868 → 1876** (+8), la modification d'une écriture
	// depuis sa fiche, ventilée par fichier (recompté par `grep -o` aux deux bornes) :
	//   - `features/journal-entries/JournalEntryForm.svelte` (28 → 31, +3) : le mode
	//     édition rétabli par inversion du gel — exercice clos en édition
	//     (`journal-entries-modify-blocked-fiscal-year-closed`), conflit de version
	//     (`journal-entries-edit-conflict`), compte inutilisable sur une ligne
	//     (`journal-entries-line-account-unusable`). ⛔ La modale de conflit de la 3.3
	//     est ÉCARTÉE de l'inversion : ses trois clés et le troisième site de
	//     `journal-entry-form-cancel` ne reviennent pas (C-15-8-21) ;
	//   - `routes/(app)/journal-entries/[id]/+page.svelte` (17 → 10, −7) : les huit
	//     `journal-entries-reverse-blocked-*` partent dans `blocker-messages.ts` (−8),
	//     le bouton « Modifier » arrive (`journal-entry-edit`, +1) ;
	//   - `features/journal-entries/blocker-messages.ts` (0 → 12, +12) : les huit
	//     motifs de contre-passation déplacés, plus les quatre motifs propres à la
	//     modification (`journal-entries-modify-blocked-*`).
	// Story 15-5c (#492) : **1876 → 1903 (+27 ; 1868 → 1895 avant le rebase sur la 15-8a)** — `reconciliation/failed-proposal-label.ts`
	// (0 → 27) : un site par code de `failed[]` (25 `case`, `FISCAL_YEAR_INVALID` et
	// `RECONCILIATION_FISCAL_YEAR_CLOSED` partageant le leur), plus la variante sans
	// numéros d'`ACCOUNT_NOT_POSTABLE` et le repli des codes inconnus.
	// `ReconciliationProposals.svelte` reste à 18 (compteur et échecs partiels déplacés,
	// non dupliqués). Relevé du test, recoupé par `grep -o "i18nMsg("` aux deux bornes ;
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (aucun site dynamique ajouté).
	// Revue de code P1 de la 15-5c (E1) : **1903 → 1904** (1895 → 1896 avant le rebase sur la 15-8a) — `failed-proposal-label.ts`
	// (27 → 28) : libellé dédié à la raison `payment_date_before_invoice_date` de
	// `RECONCILIATION_INVOICE_NOT_ELIGIBLE`. Recoupé par `grep -c "i18nMsg("` aux deux bornes ;
	// la doublure `ModalSuccessStub.test.svelte` est hors collecte (suffixe `.test.`).
	// Story 15-8b (#532) : **1876 → 1885** (+9 ; **1904 → 1913** sur l'état rebasé après la 15-5c), la suppression depuis la fiche et
	// l'historique, tous dans `routes/(app)/journal-entries/[id]/+page.svelte`
	// (10 → 19, recompté par `grep -o` aux deux bornes) : le bouton « Supprimer »
	// (`journal-entry-delete`), les quatre textes de la confirmation
	// (`journal-entry-delete-confirm-{title,message,cancel,delete}`), le toast
	// (`journal-entry-deleted`), le repli d'erreur du refus (`error-unexpected`),
	// la mention « Modifiée » (`journal-entry-modified`) et le lien « Historique »
	// (`journal-entry-history`).
	// Story 15-5d (#429, choix C34) : **1913 → 1915** (+2), le compte créanciers dans
	// `routes/(app)/settings/invoicing/+page.svelte` (47 → 49, recompté par `grep -o`
	// aux deux bornes) : son libellé (`settings-invoicing-payable-account`) et l'option
	// vide de son sélecteur (`settings-invoicing-select-none`). `sitesNonResolus`,
	// `relais`, `sitesGabarit` inchangés (aucun site dynamique ajouté).
	// Story 15-12a (#543) : **1915 → 1916** (+1), le `title` du bouton « Clôturer »
	// désactivé sous un exercice antérieur ouvert (`fiscal-year-close-blocked-earlier-open`)
	// dans `routes/(app)/settings/fiscal-years/+page.svelte` (56 → 57, recompté par
	// `grep -oE "\b(msg|i18nMsg)\("` aux deux bornes, `5e4bec50` et la branche).
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (un littéral).
	// Story 15-6b (#474) : **1916 → 1922** (+6 ; 1915 → 1921 avant le rebase sur la 15-12a), recompté par `grep -o "i18nMsg("` aux deux
	// bornes, fichier par fichier : `payment-batches/payment-batch-helpers.ts` (9 → 11 : les deux
	// codes neufs de `failedItemLabel`) ; `reconciliation/failed-proposal-label.ts` (28 → 30 :
	// `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, deux cas selon `details.role`) ;
	// `invoices/SettleInvoiceDialog.svelte` (19 → 20) et
	// `routes/(app)/supplier-invoices/[id]/+page.svelte` (39 → 40) : le message de liste vide
	// des comptes bancaires. `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (aucun site
	// dynamique ajouté) ; la doublure `SettleInvoiceDialogHost.test.svelte` est hors collecte.
	// Story 15-12b (#543) : **1922 → 1925** (+3 ; 1916 → 1919 avant le rebase sur la 15-6b) — `failed-proposal-label.ts` (30 → 32 ; 28 → 30 avant le rebase) : le
	// libellé `LATER_FISCAL_YEAR_CLOSED` avec et sans nom d'exercice
	// (`reconciliation-failed-later-fiscal-year-closed{,-generic}`) ;
	// `routes/(app)/settings/fiscal-years/+page.svelte` (57 → 58) : le bandeau de l'état
	// hérité (`fiscal-year-out-of-order-warning`). Recompté par
	// `grep -oE "\b(msg|i18nMsg)\("` aux deux bornes (`012fc430` et la branche).
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (trois littéraux).
	// Story 15-6c (#474) : **1925 → 1919** (−6 ; 1922 → 1916 avant le rebase sur la 15-12b), la suppression de
	// `features/bank-accounts/BankAccountList.svelte` (code mort, choix C-15-6-22), qui
	// portait 6 `i18nMsg(` — recompté par `git show f8b2accd:<fichier> | grep -o "i18nMsg("`.
	// Les écrans touchés par la story n'en ajoutent aucun (filtres seuls). `sitesNonResolus`,
	// `relais`, `sitesGabarit` inchangés (six littéraux).
	// Story 15-1a-ii (#518) : **1919 → 1920** (+1) — `features/journal-entries/blocker-messages.ts`
	// (12 → 13) : le motif `ENTRY_LETTERED` (`journal-entries-modify-blocked-lettered`).
	// Recompté par `grep -o "i18nMsg("` aux deux bornes (`0724904c` et la branche). Les
	// replis réécrits (dialogue de contre-passation, soldes de départ) n'ajoutent aucun site.
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (un littéral).
	// Story 15-1a2-0 (#518) : **1920 → 1923** (+3) — un `i18nMsg(` neuf par famille
	// d'annulation, le motif du rang 2 bis (`*-cancel-blocked-lettering-closed`) :
	// `shared/utils/settlement-cancel-blocked.ts` (4 → 5),
	// `features/reconciliation/reconciliation-cancel.ts` (7 → 8) et
	// `features/supplier-invoices/invoice-cancel.ts` (6 → 7). Recompté par
	// `grep -o "i18nMsg("` aux deux bornes (`f9b6b199` et la branche).
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (trois littéraux).
	// Story 15-1c-i (#518) : **1923 → 2015** (+92) — l'écran des postes ouverts, recompté
	// par `grep -o "i18nMsg("` fichier par fichier aux deux bornes (aucun de ces fichiers
	// n'existait à `230a635d`) : `features/open-items/open-items-labels.ts` (26),
	// `OpenItemsScreen.svelte` (24), `OpenItemsTable.svelte` (19),
	// `LetteringGroupPanel.svelte` (12), `ProposalsPanel.svelte` (10) et
	// `routes/(app)/open-items/+page.svelte` (1, le titre) ; l'entrée de menu
	// (`routes/(app)/+layout.svelte`) est une ligne de table `navGroups`, pas un site.
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (que des littéraux : les
	// motifs et les états passent par des `switch`, jamais par une clé fabriquée).
	// Revue de code P1 de la 15-1c-i : **2015 → 2017** (+2) — `OpenItemsScreen.svelte`
	// (24 → 26) : l'échec du chargement des comptes et l'absence de compte lettrable
	// (`open-items-accounts-error`, `open-items-no-account`). Deux littéraux.
	// Story 15-1c-ii (#518) : **2017 → 2020** (+3) — `features/reports/GeneralLedgerView.svelte`
	// (19 → 21) : les huit en-têtes passent du gabarit à `columnLabel` (un `switch`, un
	// littéral par clé : 8 → 9 avec `reports-ledger-column-lettering`) et le lien
	// « Postes ouverts de ce compte » (`reports-ledger-open-items-link`) ;
	// `routes/(app)/journal-entries/[id]/+page.svelte` (19 → 20) : l'en-tête
	// `journal-entries-column-lettering`. Recompté par `grep -o "i18nMsg("` aux deux bornes
	// (`011ea618` et la branche). `sitesNonResolus`, `relais`, `sitesGabarit` inchangés
	// (que des littéraux).
	// Story 26-3 (#617) : **2020 → 2022** (+2) — l'écran d'import lit ses deux textes en
	// dur par clé : `features/bank-import/BankImportUpload.svelte`, l'`aria-label` de la zone
	// de dépôt (`bank-import-labels-drop-zone`), et `routes/(app)/bank-import/+page.svelte`,
	// le `<title>` (`bank-import-labels-page-title`). Recompté par `grep -o "i18nMsg("` aux
	// deux bornes (`fe162504` et la branche). `sitesNonResolus`, `relais`, `sitesGabarit`
	// inchangés (deux littéraux).
	// Story 26-1 (#620, #621) : **2020 → 2026** (+6), recompté par `grep -o "i18nMsg("` aux
	// deux bornes (`91426149` et la branche), commentaires masqués :
	// `features/bank-import/BankProfileForm.svelte` (11 → 15 : aide des lignes à ignorer,
	// légende et deux boutons du sens des débits) ; `BankImportUpload.svelte` (21 → 22 : la
	// troncature de la liste du refus de signe, clé existante) ; `csv-line-error-label.ts`
	// (neuf, 1 site de gabarit — le second `i18nMsg(` du fichier est dans un commentaire).
	// `sitesNonResolus` (31) et `relais` (6) inchangés, mesurés.
	// Fusion 26-3 + 26-1 (2026-10-11) : 2020 + 2 + 6 = **2028**.
	// Story 26-2a (#622) : **2020 → 2024** (+4) — `routes/(app)/bank-accounts/+page.svelte`
	// (47 → 51) : libellé et aide de la description, dans les formulaires de création et
	// de modification (`bank-accounts-labels-description`, `bank-accounts-help-description`).
	// Recompté par `grep -o "i18nMsg("` aux deux bornes (`9b724027` et la branche).
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (que des littéraux).
	// Fusion de la 26-2a dans la 26-1 (2026-10-11), deltas additionnés depuis la base
	// commune `fe162504` (2020) : 26-3 +2, 26-1 +6, 26-2a +4 = **2032**.
	// Story 27-1 (#632) : **2032 → 2041** (+9), recompté par `grep -o "i18nMsg("` aux deux
	// bornes (`aadace40` et la branche) : `features/bank-import/DeleteBankImportAction.svelte`
	// (neuf, 8 : bouton, motif, titre, corps, *Annuler*, confirmation, deux erreurs) et
	// `routes/(app)/bank-import/[id]/+page.svelte` (3 → 4 : la notification de succès).
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (que des littéraux).
	// Story 27-2 (#624) : **2041 → 2043** (+2) — `lib/features/bank-import/BankProfileForm.svelte`
	// (15 → 17) : libellé et aide de la colonne Devise (`bank-import-profile-labels-col-currency`,
	// `-col-currency-help`). Recompté par `grep -o "i18nMsg("` aux deux bornes (`a2743fd4` et la
	// branche), puis à la fusion sur la 27-1. `sitesNonResolus`, `relais`, `sitesGabarit`
	// inchangés (que des littéraux).
	// Story 27-3 (#626) : **+30** (2032 → 2062 sur sa branche, 2043 → 2073 rebasée sur la 27-2), recompté par `grep -o "i18nMsg("` aux deux
	// bornes (`a2743fd4` et la branche ; aucun `i18nMsg(` en commentaire dans ces fichiers) :
	// `features/bank-import/BankImportUpload.svelte` (23 → 48, +25) — 2 pour le défaut (texte
	// du recalcul, avis du 409) et 23 libellés jusque-là en dur (AC17 : placeholder du compte,
	// compte requis, `error-unexpected` — UN site : les deux `catch` partagent `setError` —,
	// `common-loading`, six en-têtes des deux tables de lignes, six termes de l'aperçu, trois
	// colonnes des doublons, relevés ignorés, trois colonnes des transactions) ;
	// `BankImportList.svelte` (1 → 5, +4 : en-têtes) ; `routes/(app)/bank-import/+page.svelte`
	// (3 → 4, +1 : `common-loading`). La fiche prévoyait +31 : l'écart d'un site est la
	// fusion des deux `catch`. `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (que des
	// littéraux), mesurés. À la fusion sur la 27-2, la garde a confirmé 2073.
	// Story 27-4 (#634) : **+2** (2041 → 2043 sur sa branche, 2073 → 2075 rebasée sur la 27-3),
	// recompté par la collecte de ce test à `f9725c29` puis sur la branche :
	// `features/reconciliation/failed-proposal-label.ts` gagne deux appels
	// (`reconciliation-failed-changed-during-batch`, `reconciliation-failed-already-rejected`).
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (que des littéraux).
	// Story 28-2 (#520) : **2075 → 2079** (+4), mesuré par la collecte de ce test sur la
	// branche (2075 étant la borne verte de `5aad8b35`) : `shared/utils/error-message.ts` (neuf, 1 :
	// `error-unexpected`) et `shared/utils/api-client.ts` (0 → 3 : `error-network`,
	// `error-timeout`, `error-server-status` — un seul site pour les trois messages
	// d'erreur serveur, `serverStatusMessage`). `sitesNonResolus`, `relais`,
	// `sitesGabarit` inchangés (que des littéraux), mesurés.
	// Story 28-6 (#482) : **2079 → 2080** (+1), mesuré par la collecte de ce test sur la
	// branche rebasée sur `eab77cf1` (2079 étant sa borne verte) :
	// `features/reconciliation/failed-proposal-label.ts` gagne un appel
	// (`reconciliation-failed-transaction-not-credit`). `sitesNonResolus`, `relais`,
	// `sitesGabarit` inchangés (un littéral), mesurés.
	// Story 28-5b (#526) : **+4**, mesuré par la collecte de ce test et recompté par
	// `grep -o "i18nMsg("` aux deux bornes : `features/reconciliation/UnrejectTransactionAction.svelte`
	// (neuf, 3 : bouton, mention datée, succès) et `ReconciliationProposals.svelte` (18 → 19 :
	// l'indication des rejetées). La réécriture du repli de `reconciliation-failed-already-rejected`
	// n'ajoute aucun site. Sur sa branche (borne `eab77cf1`, 2079) : 2083 ; fusionnée en SECONDE,
	// après la 28-6 (C-28-5-29), rebasée sur `5629acc2` (2080) : **2084**, recompté par la collecte.
	// `sitesNonResolus`, `relais`, `sitesGabarit` inchangés (que des littéraux), mesurés.
	// Story 28-4b (#642) : **+19**, mesuré par la collecte de ce test sur `story/28-4b`
	// (2080 → 2099 sur la borne `92087366`), recompté par
	// `grep -o "i18nMsg(" <fichier> | wc -l` aux deux bornes :
	// `routes/(app)/bank-accounts/+page.svelte` 51 → 69 (+18 : bascule des clos ×2, badge,
	// « Rouvrir », « Clore », aide du principal, toasts ×3, dialogue de clôture ×6, dialogue
	// de réouverture ×3) et `features/reconciliation/failed-proposal-label.ts` 35 → 36 (+1 :
	// `reconciliation-failed-bank-account-closed`). `sitesNonResolus`, `relais`,
	// `sitesGabarit` inchangés (que des littéraux), mesurés. Rebasée sur `4687af69` (28-4a et
	// 28-5b, 2084) : **2103**, mesuré par la collecte de ce test sur la branche rebasée.
	// Revue de code P1 de la 28-4b (A-L6) : **2103 → 2104** (+1, `bank-accounts/+page.svelte`
	// 69 → 70 : `bank-accounts-labels-empty-hidden`), mesuré par la collecte et par
	// `grep -o "i18nMsg("`. `sitesNonResolus`, `relais`, `sitesGabarit` inchangés.
	// Passe ciblée P2 de la 28-4b (M1, L2) : **2104 → 2107** (+3, `bank-accounts/+page.svelte`
	// 70 → 73 : `bank-accounts-notice-stale`, `-labels-empty-hidden-archived`, `-hidden-closed`),
	// mesuré par la collecte et par `grep -o "i18nMsg("`. Les autres compteurs inchangés.
	// Story 29-3 (#527, AC5) : **2107 → 2108** (+1), mesuré par la collecte de ce test sur
	// `story/29-3` (rebasée sur la 29-2, `d5df4994`, qui ne touche pas le frontend : 2107) et
	// recompté par `grep -o "i18nMsg("` aux deux bornes : `ReconciliationProposals.svelte`
	// 19 → 20 (`reconciliation-labels-priority-hint`). `sitesNonResolus`, `relais`,
	// `sitesGabarit` inchangés (un littéral), mesurés.
	// Story 29-1a (#232, « Préparer la clôture ») : **2107 → 2162** (+55), recompté par
	// `grep -o "i18nMsg("` : `features/fiscal-years/closing-checks-labels.ts` 0 → 20 (neuf),
	// `features/fiscal-years/FiscalYearChecks.svelte` 0 → 26 (neuf),
	// `routes/(app)/settings/fiscal-years/+page.svelte` +9 (bouton ×2, titre du panneau,
	// « Fermer », rappel du dialogue ×5). Que des littéraux : les autres compteurs inchangés.
	// Réunion au rebase de la 29-1a sur la 29-3 (2026-10-14, orchestrateur) : 2107 + 1 + 55 = **2163**.
	// Story 29-6 (#665, AC10) : **2163 → 2164** (+1), recompté le 2026-10-14 par
	// `grep -o "i18nMsg("` aux deux bornes sur `story/29-6` (sur main `b4abae5d` + la 29-5, qui ne
	// touche pas ce compteur) : `ReconciliationProposals.svelte` 20 → 21
	// (`reconciliation-labels-unmatched-not-acceptable-hint`). Un littéral : les autres compteurs
	// inchangés.
	// Story 29-8 (#670, AC4) : **2164 → 2180** (+16), mesuré par la collecte de ce test et
	// recompté le 2026-10-14 par `grep -o "i18nMsg("` aux deux bornes (`4af8f8ca` → HEAD de
	// `story/29-8`) : `ReconciliationProposals.svelte` 21 → 22
	// (`reconciliation-link-button-label`), `LinkSettlementModal.svelte` 0 → 15 (neuf). Que des
	// littéraux : les autres compteurs inchangés.
	// Story 29-9 (#649, #646, #678) : **2180 → 2186** (+6), mesuré par la collecte de ce test et
	// recompté le 2026-10-15 par `grep -o "i18nMsg("` aux deux bornes (`4b358373`, tête de la
	// 29-8, → HEAD de `story/29-9`) : `ReconciliationProposals.svelte` 22 → 27
	// (`reconciliation-labels-more-hidden`, `-actions-show-older`, `-labels-more-capped`,
	// `-labels-select-transaction`, `-select-transaction-no-counterparty`),
	// `ContactPersonsManager.svelte` 15 → 16 (`contact-persons-confirm-delete`). Que des
	// littéraux : les autres compteurs inchangés.
	// Story 29-1b (#232, contre-passer au début de l'exercice suivant) : **+7**, écrit
	// « 2163 → 2170 » sur sa base, mesuré par la collecte de ce test et recompté par
	// `grep -o "i18nMsg("` aux deux bornes : `routes/(app)/journal-entries/[id]/+page.svelte`
	// 20 → 27 (bouton, titre, corps et aide du dialogue, trois motifs). Que des littéraux : les
	// autres compteurs inchangés. Réunion au rebase de la 29-1b sur la v0.13.4 (2026-10-15) :
	// 2186 + 7 = **2193**.
	// Story 30-2a (#685, documents à traiter) : **2193 → 2205** (+12), mesuré par la collecte de
	// ce test et recompté par `grep -o "i18nMsg("` aux deux bornes (`5b566378` → HEAD de
	// `story/30-2`) : `supplier-invoices/import/+page.svelte` 52 → 60 (date d'import, deux
	// badges, aperçu et sa fermeture, deux mentions du rapport, l'aide du QR illisible),
	// `DocumentPreview.svelte` 0 → 4 (chargement, 410, erreur, lien « Télécharger »). Que des
	// littéraux : les autres compteurs inchangés.
	// Story 30-1b (#686, factures fournisseur d'un débit) : **+13**, recompté le 2026-10-15 par
	// `grep -o "i18nMsg("` aux deux bornes (`fecc8566` → HEAD de `story/30-1b`) :
	// `ReconciliationProposals.svelte` 27 → 29 (badge *Facture fournisseur*, `notice` du lot),
	// `CancelReconciliationDialog.svelte` 6 → 7 (texte du règlement fournisseur),
	// `failed-proposal-label.ts` 36 → 46 (dix libellés). Que des littéraux. Réunion au report de
	// la 30-1b sur la 30-2a (2026-10-15) : 2205 + 13 = **2218**, mesuré par la collecte de ce test.
	// Revue de code P1 de la 30-1b (A5/B2) : **2218 → 2219** (+1) — `failed-proposal-label.ts`
	// 46 → 47, la clé `reconciliation-failed-payment-before-invoice-days` (plus d'un jour) à
	// côté de celle d'un jour. Littéral : les autres compteurs inchangés.
	// Story 30-2b (#685, création côte à côte) : **+32**, écrit « 2205 → 2237 » sur sa base, mesuré par la collecte
	// de ce test et recompté par `perl -0ne '…/i18nMsg\s*\(/g'` (appels multi-lignes compris,
	// fichiers `.test.ts` exclus) : **+86** dans les six fichiers neufs
	// (`SupplierInvoiceForm.svelte`, `SupplierCreatePanel.svelte`, `supplier-invoice-form.ts`,
	// `routes/(app)/supplier-invoices/new/+page.svelte` ; `supplier-proposals.ts` et
	// `shared/utils/iban.ts` n'en ont aucun) et **−54** dans les fichiers suivis (les deux
	// formulaires en ligne retirés de la liste et de la page d'import). Que des littéraux : les
	// autres compteurs inchangés. Réunion au report de la 30-2b sur la 30-1b (2026-10-15) :
	// 2219 + 32 = **2251**, mesuré par la collecte de ce test.
	// Story 30-2c (#685, document joint et consulté) : **2251 → 2279** (+28), mesuré par la
	// collecte de ce test et recompté par `perl -0ne '…/i18nMsg\s*\(/g'` aux deux bornes
	// (`1aca02d2` → HEAD de `story/30-2c`) : `routes/(app)/supplier-invoices/[id]/+page.svelte`
	// 40 → 50 (date de règlement, document, joindre, détacher), `routes/(app)/journal-entries/
	// [id]/+page.svelte` 27 → 30 (lien vers la facture, aperçu), `AttachDocumentPicker.svelte`
	// 0 → 15 (fichier neuf) ; `supplier-invoices/import/+page.svelte` 34 → 34 (la date d'import
	// passe à `importDateOf`, sans site i18n). Que des littéraux : les autres compteurs inchangés.
	// Story 31-1b (#503, restaurer une installation neuve) : **2279 → 2289** (+10), mesuré par
	// la collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux deux
	// bornes (`1ee0583e` → HEAD de `story/31-1b`) : `AdminBackupPanel.svelte` 8 → 10 (pièces non
	// incluses, plafond d'import dépassé), `BackupEnvNotice.svelte` 0 → 1 (fichier neuf, avis
	// `.env`), `AdminRestorePanel.svelte` 16 → 20 (+5 : succès, pièces restaurées, pièces
	// manquantes, « Se reconnecter », issue inconnue ; −1 : le toast de succès retiré),
	// `routes/onboarding/+page.svelte` 57 → 59 (relais `msg` : invite et lien),
	// `routes/onboarding/restore/+page.svelte` 0 → 1 (fichier neuf, retour à l'assistant).
	// Que des littéraux : les autres compteurs inchangés.
	// Story 31-1c (#503, sauvegarde automatique) : **2289 → 2332** (+43), mesuré par la
	// collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux deux
	// bornes (`e71cd351` → HEAD de `story/31-1c`) : `AutoBackupSection.svelte` 0 → 40 (fichier
	// neuf : réglage, état, statuts, « Sauvegarder maintenant », sauvegardes du serveur),
	// `BackupScheduleBanner.svelte` 0 → 3 (fichier neuf, bandeau de l'application) ;
	// `AdminBackupPanel.svelte` 10 → 10 et `routes/(app)/+layout.svelte` 6 → 6 (ils rendent les
	// deux composants). Que des littéraux : les autres compteurs inchangés.
	// Story 32-1b (#711, écran de la sauvegarde automatique) : **2332 → 2334** (+2), mesuré
	// par la collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux
	// deux bornes (`b3f52733` → HEAD de `story/32-1b`), périmètre : les fichiers touchés par
	// la branche — `AutoBackupSection.svelte` 40 → 41 (réponse manquante,
	// `admin-backup-auto-run-unknown` ; le texte de `loadError` est partagé par
	// `loadErrorText`, sans site de plus), `BackupScheduleBanner.svelte` 3 → 4 (horloge
	// reculée, `admin-backup-banner-future`), `AdminRestorePanel.svelte` 20 → 20 et
	// `shared/utils/unknown-outcome.ts` 0 → 0 (prédicat extrait, sans texte). Que des
	// littéraux : les autres compteurs inchangés.
	// Story 32-8c (refs #723, écran des envois du serveur MCP) : **2334 → 2393** (+59),
	// mesuré par la collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('`
	// aux deux bornes (`origin/main` `89b9819b` → HEAD de `story/32-8c`), périmètre : les
	// fichiers touchés par la branche — `features/mcp-sends/McpSendDetail.svelte` 0 → 39,
	// `McpSendsList.svelte` 0 → 13, `mcp-sends-format.ts` 0 → 7 (fichiers neufs) ; les deux
	// pages `routes/(app)/admin/mcp/sends/` 0 → 0 et `routes/(app)/+layout.svelte` inchangé
	// (l'entrée de menu passe par `i18nKey`, `FAMILLES_RESOLUES['nav-']`). Que des
	// littéraux : les autres compteurs inchangés.
	// Correctif #777/#778 (revue P1) : **2393 → 2394** (+1), recompté par
	// `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux deux bornes (`origin/main` `782bbc2f` → HEAD
	// de `fix/777-778-grand-livre-exercices`), périmètre : les fichiers touchés par la
	// branche — `features/reports/GeneralLedgerView.svelte` 21 → 22 (compte sans mouvement
	// dont l'ouverture se clôt dans la période, `reports-ledger-no-movement-closed`). Un
	// littéral : les autres compteurs inchangés.
	// Story 32-10b (refs #723, écran des prompts du serveur MCP) : **2394 → 2510** (+116),
	// mesuré par la collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('`
	// aux deux bornes (`f2ac34d2` → HEAD de `story/32-10b`), périmètre : les fichiers touchés
	// par la branche — `features/mcp-prompts/McpPromptDetail.svelte` 0 → 65,
	// `McpPromptsList.svelte` 0 → 25, `mcp-prompts-format.ts` 0 → 11, `McpPromptVersion.svelte`
	// 0 → 8, `McpPromptEditor.svelte` 0 → 7 (fichiers neufs) ; `mcp-prompts.api.ts`,
	// `mcp-prompts.types.ts`, `shared/i18n-repli-catalogue.ts` et les deux pages
	// `routes/(app)/admin/mcp/prompts/` 0 → 0 ; `routes/(app)/+layout.svelte` 6 → 6 (l'entrée
	// de menu passe par `i18nKey`, `FAMILLES_RESOLUES['nav-']`). Que des littéraux : les autres
	// compteurs inchangés.
	// Story 32-10b, remédiation de la revue de code P1 : **2510 → 2513** (+3), recompté par
	// le même `grep` aux deux bornes (`fd6741c6` → HEAD), périmètre : les fichiers touchés —
	// `McpPromptDetail.svelte` 65 → 67 (`mcp-prompts-error-reread`, `mcp-prompts-retry`),
	// `McpPromptsList.svelte` 25 → 26 (`mcp-prompts-created-open`), la page `[id]` 0 → 0.
	// Que des littéraux : les autres compteurs inchangés.
	// Story 32-7 (refs #723, écran « Serveur MCP ») : **2513 → 2617** (+104), mesuré par la
	// collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux deux
	// bornes (`e901a992` → HEAD de `story/32-7`), périmètre : les fichiers touchés par la
	// branche — `features/mcp-server/McpKeysSection.svelte` 0 → 60,
	// `McpSettingsSection.svelte` 0 → 33, `McpKeySecretNotice.svelte` 0 → 7,
	// `McpServerPanel.svelte` 0 → 4 (fichiers neufs) ; `mcp-server.api.ts`,
	// `mcp-server.types.ts`, `mcp-time.ts`, `mcp-reglages.ts`, `secret-unique.svelte.ts` et
	// les deux fichiers de `routes/(app)/admin/mcp/` 0 → 0 ; `routes/(app)/+layout.svelte`
	// 6 → 6 (l'entrée de menu passe par `i18nKey`, `FAMILLES_RESOLUES['nav-']`). Que des
	// littéraux : les autres compteurs inchangés.
	// Story 32-7, remédiation de la revue de code P1 : **2617 → 2619** (+2), recompté par le
	// même `grep` aux deux bornes (`f9b154f8` → HEAD), périmètre : les fichiers touchés —
	// `McpKeysSection.svelte` 60 → 61 (`mcp-server-form-expires-invalid`, B3),
	// `McpSettingsSection.svelte` 33 → 34 (`mcp-server-settings-retry`, E3). Que des littéraux.
	// Story v017-2 (#809, l'assistant affiche le motif d'un refus) : **2619 → 2620** (+1),
	// mesuré par la collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('`
	// aux deux bornes (`c5101b07` → HEAD de `story/v017-2-assistant-motif`), périmètre : les
	// fichiers touchés par la branche — `routes/onboarding/+page.svelte` 59 → 60 (+1 S1,
	// `onboarding-language-error` au lieu du littéral ; +1 indication du pays,
	// `onboarding-field-country-hint` ; −1 `onboarding-finalize-error`, écrit une fois au lieu
	// de deux dans `reportFinalizeError`) ; `shared/utils/error-message.ts` 1 → 1. Que des
	// littéraux : les autres compteurs inchangés.
	// Story v017-3b (#687, 2026-10-30) : **2619 → 2623** (+4), recompté par le même `grep` aux
	// deux bornes (`899f564a` → HEAD de la branche), périmètre : les fichiers touchés —
	// `supplier-invoice-form.ts` 16 → 17 (`-errors-line-not-in-centimes`),
	// `SupplierInvoiceForm.svelte` 42 → 44 (`-err-line-not-in-centimes`,
	// `-line-not-in-centimes`), `SupplierInvoiceTotal.svelte` 0 → 1 (fichier neuf,
	// `-subcentime-total-warning`) ; `[id]/+page.svelte` 50 → 50 et
	// `AttachDocumentPicker.svelte` 15 → 15. Que des littéraux.
	// Release 0.17.0 (branche `release/0.17.0`, 2026-10-31) : les deux stories ci-dessus,
	// réunies par fusion, sont **mesurées** sur l'arbre réuni par la collecte de ce test —
	// non additionnées : **2619 → 2624** (+5 = +1 de la v017-2, +4 de la v017-3b ; mesuré
	// après la fusion de `story/v017-3-rapprochement-attente`, bornes `99566298` → arbre réuni).
	// Story v017-3a (#671, AC-13) : **2619 → 2635** (+16), recompté le 2026-10-30 par
	// `grep -o "i18nMsg("` aux deux bornes (`af560b78` → HEAD de
	// `story/v017-3a-rattacher-ecriture`), périmètre : les fichiers touchés —
	// `LinkSettlementModal.svelte` 15 → 31 (les deux sections, leurs colonnes et listes vides,
	// la phrase du jour, l'introduction datée et sa case), `ReconciliationProposals.svelte`
	// 29 → 29. Que des littéraux. ⚠️ La v016-2b change aussi ce compteur : à **recompter**
	// après réunion, jamais additionner.
	// Release 0.17.0, après la fusion de `story/v017-3a-rattacher-ecriture` (2026-10-31) :
	// mesuré sur l'arbre réuni des trois stories (v017-2, v017-3b, v017-3a) par la collecte de
	// ce test, non additionné : **2619 → 2640** (+21 = +1 v017-2, +4 v017-3b, +16 v017-3a ;
	// bornes `99566298` → arbre réuni). La v016-2b le changera encore : à remesurer.
	// Story v016-2b (refs #816, saisir un relevé à la main) : **2619 → 2711** (+92), mesuré
	// par la collecte de ce test et recompté par `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux
	// deux bornes (`285d2fde` → tête de `story/v016-2b-releve-manuel-ecran`), périmètre : les
	// fichiers touchés hors tests — `features/bank-import/ManualStatementForm.svelte` 0 → 51,
	// `bank-import-display.ts` 0 → 3, `manual-statement-reason-label.ts` 0 → 1 (le gabarit
	// ci-dessous), `DeleteBankImportAction.svelte` 8 → 14, `BankImportList.svelte` 5 → 5 ;
	// `routes/(app)/bank-import/[id]/+page.svelte` 4 → 28, `bank-import/+page.svelte` 4 → 5,
	// `bank-import/manual/+page.svelte` 0 → 6 ; `bank-accounts/+page.svelte` 73 → 73,
	// `fiscal-years/closing-checks-labels.ts` 20 → 20 (replis récrits). `sitesNonResolus`
	// et `relais` inchangés.
	// Story v016-2b, remédiation de la revue de code P1 : **2711 → 2713** (+2), recompté par le
	// même `grep` aux deux bornes (`9f576786` → tête), périmètre : les fichiers touchés —
	// `ManualStatementForm.svelte` 51 → 52 (`bank-import-manual-warning-duplicate-lines-generic`),
	// `bank-import/manual/+page.svelte` 6 → 7 (`bank-import-manual-load-error`). Que des littéraux.
	// Remédiation de la revue de code P2 : **2713 → 2714** (+1), même `grep` aux deux bornes
	// (`c3f9d6e2` → tête) — `ManualStatementForm.svelte` 52 → 53
	// (`bank-import-manual-preview-outdated-server`). Un littéral.
	// Release 0.17.0, après la fusion de `story/v016-2b-releve-manuel-ecran` (2026-10-31) :
	// mesuré sur l'arbre réuni des quatre stories à écran (v017-2, v017-3b, v017-3a, v016-2b ;
	// la v017-1 n'en a pas) par la collecte de ce test, non additionné : **2619 → 2735**
	// (+116 = +1 v017-2, +4 v017-3b, +16 v017-3a, +95 v016-2b, aucun site commun ; bornes
	// `336608f2` et `4cd761ea` → arbre réuni).
	// Story v017-4b (#849) : **2735 → 2790** (+55), recompté par `grep -o 'i18nMsg('` aux
	// deux bornes (`1d9f81a5` → tête), périmètre : les fichiers touchés hors tests —
	// `supplier-invoices/[id]/+page.svelte` 50 → 73, `[id]/edit/+page.svelte` 0 → 9 (neuf),
	// `supplier-invoice-unvalidate.ts` 0 → 11 (neuf), `SupplierInvoiceForm.svelte` 44 → 47,
	// `supplier-invoice-form.ts` 17 → 19, `supplier-invoice-helpers.ts` 3 → 4,
	// `invoice-cancel.ts` 7 → 8, `supplier-invoices/+page.svelte` 11 → 12,
	// `FiscalYearChecks.svelte` 26 → 28, `closing-checks-labels.ts` 20 → 22. Que des
	// littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Story v017-4b, remédiation de la revue de code P1 (2026-11-03) : **2790 → 2794** (+4),
	// recompté par `grep -o 'i18nMsg('` aux deux bornes (`9a229bd3` → tête) :
	// `supplier-invoices/[id]/+page.svelte` 73 → 74 (le lot confirmé, E-2),
	// `SupplierInvoiceForm.svelte` 47 → 48 (date vide sans document, E-6),
	// `supplier-invoice-unvalidate.ts` 11 → 12 (l'exercice postérieur nommé, E-4),
	// `FiscalYearChecks.svelte` 28 → 29 (« … et N autre(s) », E-10). Que des littéraux.
	// Revue de code P2 (2026-11-03) : **2794 → 2796** (+2), `grep -o 'i18nMsg('` aux deux
	// bornes (`f8b119e5` → tête) : `supplier-invoices/[id]/+page.svelte` 74 → 76 — le lot
	// confirmé se dit en trois clés (fait daté, fait sans date, consigne ; B2-1, B2-3, B2-5).
	// Story v0172-annulees (#868, 2026-11-04) : **2796 → 2801** (+5), `grep -o 'i18nMsg('`
	// aux deux bornes (`d7ec2ea2` → tête), périmètre : les fichiers touchés hors tests —
	// `supplier-invoices/[id]/+page.svelte` 76 → 78 (corps de la confirmation d'une annulée,
	// succès d'une annulée), `supplier-invoice-unvalidate.ts` 12 → 15 (payée rapprochée,
	// paiement détaché avec et sans date), `[id]/edit/+page.svelte` 9 → 9 (repli récrit).
	// Que des littéraux ; `sitesNonResolus` et `relais` inchangés.
	// v0172-correctifs (2026-11-04) : **2796 → 2806** (+10), `grep -o 'i18nMsg('` aux deux
	// bornes (`1be0f701` → tête), fichiers touchés hors tests : `supplier-invoices/+page.svelte`
	// 12 → 18 (bandeau du filtre, son lien, compte singulier/pluriel, Précédent, Suivant ; #870),
	// `InvoiceForm.svelte` 14 → 16 (option et refus du taux désactivé ; #882),
	// `SupplierInvoiceForm.svelte` 48 → 50 (avis « à vérifier » et son bouton ; #885).
	// Remédiation de la revue de code P1 (2026-11-04) : **2806 → 2808** (+2),
	// `supplier-invoices/+page.svelte` 18 → 20 (liste vide filtrée, liste vide sans les
	// annulées ; B-4 = E-4).
	// Fusion de la release 0.17.2 (2026-11-04) : les deux stories réunies, **recompté à la
	// source** par la garde elle-même après la fusion (non additionné) : **2813**.
	// v0172-session (0.17.3, 2026-11-04) : **2813 → 2825** (+12), `grep -o 'i18nMsg('` aux
	// deux bornes (`1dc94968` → tête), fichiers touchés hors tests :
	// `SessionIdleSection.svelte` 0 → 11 (neuf), `login/+page.svelte` 0 → 1 (message de
	// fin de session pour inactivité). Que des littéraux.
	// Remédiation de la revue de code P1 de v0172-session (2026-11-04) : **2825 → 2826**
	// (+1), `login/+page.svelte` 1 → 2 (`login-session-idle-one`, le singulier ; N-B4).
	// v0174-session-2 (0.17.4, #895, 2026-11-05) : **2826 → 2829** (+3), `grep -o 'i18nMsg('`
	// sur le fichier neuf `lib/shared/components/SessionIdleWarning.svelte` (0 → 3 :
	// l'annonce, le compte à rebours, le bouton). Que des littéraux.
	// v0174-correctifs (0.17.4, 2026-11-05) : **2826 → 2829** (+3) — le nombre est celui que
	// la garde rend au run ; `grep -oE '(i18nMsg|[^a-zA-Z]msg)\('` aux deux bornes
	// (`7bd4d5c0` → tête, 2845 → 2848, hors tests) ne sert que de contrôle de l'écart.
	// Fichiers touchés hors tests : `contacts/+page.svelte` (`contacts-country-unknown`,
	// #817), `SupplierInvoiceForm.svelte` (`supplier-invoices-project-archived-option`, #872),
	// `supplier-invoice-unvalidate.ts` (`…-period-locked-named`, #869), +1 chacun. Que des
	// littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Fusion de la release 0.17.4 (2026-11-06) : les trois stories réunies, **recompté à la
	// source** par la garde elle-même après la fusion (non additionné) : **2832**.
	// Story 33-1b (#926) : la liste, la fiche, le formulaire, le réglage et le format
	// fournisseur, **recompté** par la garde : **2847** ; `sitesNonResolus` inchangé.
	// Story 33-2 (#915, 2026-11-06) : **2832 → 2839** (+7) — le panneau des lignes incertaines
	// de `BankImportUpload.svelte` : le résumé au singulier et au pluriel, et ses cinq colonnes
	// (trois clés de colonnes réemployées). Que des littéraux ; `sitesNonResolus` et `relais`
	// inchangés.
	// Story 33-3b (#918, 2026-11-06) : **2832 → 2863** (+31), les fichiers neufs de
	// `lib/features/homepage/` : `ExpensePieCard.svelte` 15, `MonthlyBarsCard.svelte` 13,
	// `HomepageCharts.svelte` 3 (2861 jusqu'à la revue P1, B-5, qui ajoute les deux
	// singuliers). Que des littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Story 33-5 (#909) : **2832 → 2846** (+14), tous dans `settings/+page.svelte` — les cinq
	// champs, Modifier, Enregistrer, Annuler, l'avis, l'aide, et les quatre messages de
	// `saveAddress`. Que des littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Story 33-6, revue P1 : **2832 → 2840** (+8) : la fiche facture +3, l'échéancier +3,
	// `mcp-sends-format.ts` +1, `McpSendDetail.svelte` +1. Que des littéraux ;
	// `sitesNonResolus` et `relais` inchangés.
	// Story 33-6, revue P2 : **2840 → 2838** (−2) : le repli `common-error` de la fiche et de
	// l'échéancier, inatteignable depuis `isSettlementOutcomeUnknown`.
	// Story 33-8 (#486) : **2832 → 2849** (+17) : `accounts/+page.svelte` +16 (les dix libellés
	// de réglages, l'intro, l'effet, le lien, « Un administrateur… », « Archiver quand même » et
	// son « Archivage… »), `settings/invoicing/+page.svelte` +1 (« (archivé) »). Que des
	// littéraux ; `sitesNonResolus` et `relais` inchangés. Revue P1 : **2849 → 2857** (+8), les
	// huit effets par réglage de `designatedSettingEffect`. Revue P2 : **2857 → 2850** (−7) :
	// `designatedSettingEffect` retirée (−8), la phrase du décompte TVA posée à part (+1).
	// Revue P4 : **2850 → 2849** (−1), la phrase du décompte TVA retirée.
	// Fusion de la release 0.17.5 (2026-11-07) : les treize branches de l'Epic 33 réunies,
	// **recompté à la source** par la garde elle-même après la fusion (non additionné) : **2922**.
	// Story 34-1 (#966) : **2922 → 2928** (+6), tous dans `routes/onboarding/+page.svelte`
	// (relais `msg`) : `bank-accounts-labels-description`, `-help-description`,
	// `-labels-journal-account-id`, `-labels-not-configured`, `onboarding-bank-editable-later`,
	// `onboarding-bank-ledger-load-error`. Que des littéraux ; `sitesNonResolus` et `relais`
	// inchangés.
	// Story 34-2 (#533) : **2928 → 2942** (+14), tous dans `routes/(app)/bank-accounts/+page.svelte`
	// : le libellé du montant (deux branches, création et ligne), le sens et ses deux options,
	// l'aide, la conséquence, l'action de ligne, le titre et la confirmation du dialogue, le
	// montant requis, les deux avis. Que des littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Revue P1 de la 34-2 : **2942 → 2944** (+2), même fichier : l'aperçu du montant écrit et le
	// refus d'un montant ambigu. Que des littéraux.
	// Story 34-3 (#967) : **2922 → 2924** (+2), les deux avis débiteurs / créanciers de
	// `reconciliation/CounterpartyClaimNotice.svelte`. Que des littéraux ; `sitesNonResolus` et
	// `relais` inchangés.
	// Story 34-4 (#828) : **2924 → 2932** (+8) : `reconciliation/already-booked.ts` +4 (les
	// quatre textes de l'avertissement) et `reconciliation/AlreadyBookedConfirmDialog.svelte` +4
	// (titre, introduction, Annuler, Continuer quand même). Que des littéraux ; `sitesNonResolus`
	// et `relais` inchangés.
	// Story 34-5 (#951) : **2922 → 2928** (+6), l'avis de conflit d'un règlement — fiche et
	// échéancier, deux clés chacun et leur *Relire* (`invoice-settle-unknown-reread`). Que des
	// littéraux. À recompter à la fusion de l'Epic 34. Revue P2 (B2-1) : **2928 → 2930** (+2),
	// l'avis « relecture en cours » de la fiche et de l'échéancier.
	// Story 34-6 (#953) : **2922 → 2928** (+6) : `CompanyConflictNotice.svelte` +5 (« Enregistré
	// entre-temps », « Repris », l'avis de remplacement, l'avis de fusion, « (vide) »),
	// `settings/+page.svelte` +1 (« déjà enregistrées »). Que des littéraux ; `sitesNonResolus`
	// et `relais` inchangés.
	// Story 34-8 (#938) : **2922 → 2925** (+3), `supplier-invoices/[id]/+page.svelte` : les deux
	// avis d'issue inconnue (`supplier-invoices-unknown-outcome`, `-reread-failed`) et le repli
	// `common-error` de `pay()`, qui n'était plus muet hors `ApiError`. Que des littéraux ;
	// `sitesNonResolus` et `relais` inchangés. Revue P1 (B-2) : **2925 → 2924** (−1), ce repli
	// de `pay()` retiré — inatteignable, `isSettlementOutcomeUnknown` prenant toute erreur
	// hors `ApiError`. Revue P2 (B-2 = A-2) : **2924 → 2920** (−4), les replis `common-error`
	// devenus inatteignables de `cancelSettlement()`, `cancel()`, `confirmValidate()` et
	// `detach()`, retirés pour la même raison (`confirmDelete()` garde le sien : il ne passe
	// pas par l'issue inconnue) ; et **+1**, `supplier-invoices-doc-attached` dit au second clic
	// refusé sur son propre document (B-4) : **2921**. Revue P3 (B-3 = E-2) : **2921 → 2922**
	// (+1), `supplier-invoices-reread-failed`, l'avis d'une relecture en échec après un refus.
	// Story 34-9 (#969, #974) : **2922 → 2942** (+20), tous dans
	// `supplier-invoices/import/+page.svelte` — vingt et un sites des clés neuves du rapport,
	// un second site de `imported-supplier-invoices-reload-failed`, moins les deux sites des
	// clés retirées (`-report-accepted`, `-report-failed`). Que des littéraux ;
	// `sitesNonResolus` et `relais` inchangés. Revue de code P1 de la 34-9 : **2942 → 2944**
	// (+2), `-notice-not-imported-truncated` et `-report-duplicate-not-in-list`. Revue P2 :
	// **2944 → 2946** (+2), `-report-duplicate-not-in-list-reload-failed` et un second site de
	// `-report-duplicate-discarded` (document retiré depuis la page).
	// Story 34-10 (#970) : **2922 → 2925** (+3), tous dans `homepage/ExpensePieCard.svelte`
	// (15 → 18, `grep -o 'i18nMsg('` à `cdf13639` et à l'arbre) — « Total des dépenses » au
	// centre de l'anneau, la base des parts au `<desc>` et sous la note. Que des littéraux ;
	// `sitesNonResolus` et `relais` inchangés.
	// Story 34-11a1 (#972) : **2922 → 2924** (+2), `BankImportUpload.svelte` (55 → 57, recompté
	// par `grep -o 'i18nMsg('`) : la zone de dépôt d'un compte sans IBAN, libellé et
	// `aria-label` (`bank-import-labels-drop-zone-csv-only`). Que des littéraux ;
	// `sitesNonResolus` et `relais` inchangés.
	// Story 34-11a2 (#972) : **2924 → 2942** (+18), `bank-accounts/+page.svelte` (73 → 91, recompté
	// par `grep -o 'i18nMsg('`) : type du compte, champs et aides d'une carte, refus d'écran,
	// `kindLabel`. Que des littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Story 34-11b (#972), sur sa branche (qui portait la 34-11a2, la 34-3 et la 34-4 : 2952
	// recompté) : **2952 → 2956** (+4) : `CancelReconciliationDialog.svelte` +1 (la
	// confirmation du retrait seul), `reconciliation-cancel.ts` +2 (les deux messages de succès,
	// `reconciliationCancelDoneMessage`), `LinkSettlementModal.svelte` +1 (le retrait seul d'une
	// écriture de virement) ; `already-booked.ts` inchangé (4 → 4 : deux clés remplacées). Que des
	// littéraux ; `sitesNonResolus` et `relais` inchangés.
	// Remédiation P1 de la 34-11b (B1-1) : **2956 → 2957** (+1), `already-booked.ts` 4 → 5
	// (`-transfer-among` scindée en `-one` et `-other`). Recompté par `grep -o 'i18nMsg('`.
	// Remédiation P2 de la 34-11b (E2-3) : **2957 → 2958** (+1), `already-booked.ts` 5 → 6
	// (`-transfer-other`, (b′) au pluriel).
	// Intégration de la release 0.17.6 (2026-11-12), **recompté à la source** par la garde
	// elle-même après chaque fusion (non additionné) : 2946 après la 34-3 (34-1, 34-2, 34-3),
	// 2954 après la 34-4, 2962 après la 34-5, 2968 après la 34-6, 2968 après la 34-8 (solde
	// nul de la 34-8), 2992 après la 34-9, 2995 après la 34-10, 2997 après la 34-11a1,
	// 3015 après la 34-11a2, 3021 après la 34-11b.
	// Passe de textes de l'intégration (#1037, #1040, #1027) : **3021 → 3026** (+5), tous dans
	// `bank-accounts/+page.svelte` : titre d'une carte, ses deux avis de création, le sens
	// « Dette (solde dû) », l'aperçu d'un montant nul. Que des littéraux ; recompté par la garde.
	// Story 35-1 (#932) : **3026 → 3031** (+5) — `invoices-format-error-no-seq` (miroir de
	// `NoSeq`), et dans `settings/invoicing/+page.svelte` le libellé, l'aide et l'aperçu du champ
	// *Format des avoirs*, et le repli `settings-invoicing-format-invalid` de son refus dans
	// `save()`. Que des littéraux ; recompté par la garde (relevé à 3031 avant d'écrire ce nombre).
	// Revue P1 de la 35-1 (E2) : **3031 → 3032** (+1) — `invoices-format-error-unmatched-brace`,
	// le refus d'une accolade isolée au miroir. Littéral ; relevé à 3032 par la garde avant d'écrire.
	// Story 35-4 (#1023, D4) : **3026 → 3029** (+3) sur sa branche, `AlreadyBookedConfirmDialog.svelte`
	// 4 → 7 (intro de *Rejeter* `-one` et `-other`, bouton *Rejeter quand même*). Que des littéraux.
	// Story 35-6 (#1026) : **3026 → 3027** (+1) sur sa branche, `bank-accounts/+page.svelte` 112 → 113
	// (`bank-accounts-opening-error-amount-unreadable`, montant illisible ; les refus ambigu et
	// « montant positif » restent un site chacun).
	// Union de l'intégration 0.17.7 (C-e350-8) : 35-1 (+6), 35-4 (+3) et 35-6 (+1) sur 3026 ;
	// recompté par la garde après chaque fusion (relevé à la source avant d'écrire ce nombre).
	// Story 36-1 (#1095, D2) : **3036 → 3037** (+1) sur sa branche, `AccountAutocomplete.svelte`
	// (`common-account-no-match`, littéral). Relevé à 3037 par la garde avant d'écrire.
	// Story 36-3 (#1051, D4-D5) : **3036 → 3038** sur sa branche — `JournalEntryForm.svelte`
	// perd l'ancien message des quatre décimales et gagne `-amount-ambiguous` et
	// `-amount-unreadable`, `VatPurchaseAssistant.svelte` gagne `-amount-ambiguous`.
	// Revue P1 de la 36-3 (B3, E3) : **3038 → 3040** — l'assistant gagne
	// `journal-entry-form-amount-unreadable` et `vat-purchase-ht-below-centime`. Que des
	// littéraux ; relevé à 3040 par la garde avant d'écrire ce nombre (à recompter après
	// l'union avec 36-1).
	// Union 36-1 + 36-3 dans la branche de la 36-2 (orchestrateur, 2026-11-14) : 3036 + 1 + 4 =
	// **3041**, à recompter par la garde au premier Vitest de la 36-2 (C-e350-18 : relever, ne pas
	// additionner de confiance).
	// Story 36-3b (#1171, D3, D6) : **3040 → 3044** sur sa branche — `InvoiceForm.svelte`
	// gagne `journal-entry-form-amount-ambiguous` et `-amount-unreadable` sous le champ du
	// prix, `invoice-line-unit-price-ambiguous-error` et `-unreadable-error` au refus. Que
	// des littéraux ; relevé à 3044 par la garde avant d'écrire ce nombre (à recompter
	// après l'union avec 36-1).
	// Union de l'intégration 0.17.8 (36-1, 36-3, 36-3b, puis 36-2, 36-4, 36-5) : relevé par la
	// garde après chaque fusion, jamais additionné (C-e350-18) — **3045** après 36-1 + 36-3 + 36-3b
	// (garde rouge à 3044, « expected 3045 », avant d'écrire ce nombre).
	// Story 36-2 (#1150, D3, D5) : **3041 → 3044**, relevé par la garde avant d'écrire ce nombre
	// (C-e350-18). 3041 n'a pas été relevé seul à la tête fusionnée : la garde a rendu 3044 avec
	// les trois sites neufs de `TransactionSplitModal.svelte` (`-amount-unreadable`,
	// `-amount-ambiguous`, `-amount-cents`) ; l'indicateur et le message de déséquilibre gardent
	// leurs trois sites, sous d'autres clés. Que des littéraux.
	// Remédiation de la revue P1 de la 36-2 (B3) : **3044 → 3046**, relevé par la garde
	// (`expected 3046 to be 3044`) — `reconciliation-split-balance-incomplete` (l'écart non
	// calculable) et `reconciliation-split-error-imbalance` (montant de transaction illisible),
	// deux littéraux.
	// Union de l'intégration 0.17.8 après la 36-2 : **3050**, relevé par la garde
	// (« expected 3050 to be 3046 ») avant d'écrire ce nombre.
	// Note (revue P1 de l'intégration 0.17.8, E9) : le « 3041 » plus haut, écrit dans la branche
	// de la 36-2, a été rejoué par `rerere` à la fusion de la 36-3 dans la branche de release
	// (`0e562af37`) sans y être relevé ; dans cette branche, 3050 = 3036 + 1 (36-1) + 4 (36-3)
	// + 4 (36-3b) + 5 (36-2), relevé par la garde à la fusion de la 36-2.
	// Story 37-1 (AC-7) : **3050 → 3086**, relevé par la garde (`expected 3086 to be 3050`)
	// avant d'écrire ce nombre, et ventilé au code : 23 sites dans
	// `features/settings/CurrencySettingsSection.svelte` (neuf), 11 dans
	// `features/accounts/AccountCurrencyFields.svelte` (neuf), 2 dans
	// `routes/(app)/accounts/+page.svelte` (92 → 94 : la colonne « Devise » et le message
	// des comptes propres incomplets) — 23 + 11 + 2 = 36. Que des littéraux.
	// Story 37-1 (AC-11) : **3086 → 3093**, relevé par la garde (`expected 3093 to be 3086`)
	// avant d'écrire ce nombre, et ventilé au code : 7 sites dans `routes/onboarding/+page.svelte`
	// (section « Premier exercice » : titre, début, fin, résumé, phrase des dates définitives,
	// deux motifs de refus). Que des littéraux.
	// Story 37-2 (AC-6) : **3093 → 3184**, relevé par la garde (`expected 3184 to be 3093`)
	// avant d'écrire ce nombre, et ventilé au code (`findCallSites` par fichier) : dans
	// `features/exchange-rates/` (neuf), 39 sites dans `ExchangeRatesScreen.svelte`, 32 dans
	// `exchange-rates-labels.ts`, 6 dans `RateCell.svelte`, 6 dans `CorrectionDialog.svelte`,
	// 5 dans `ExchangeRateNoticesBanner.svelte` ; 3 dans `routes/(app)/settings/+page.svelte`
	// (86 → 89 : la carte « Cours de change ») — 39 + 32 + 6 + 6 + 5 + 3 = 91. Que des littéraux.
	// Revue de code P2 (37-2-CR-P2-4) : **3184 → 3185**, relevé par la garde : la légende du
	// groupe de choix de `CorrectionDialog.svelte` (6 → 7 sites).
	// Story 37-3b : **3185 → 3289**, relevé par la garde (`expected 3289 to be 3185`) avant
	// d'écrire ce nombre, et ventilé au code (sites `i18nMsg(` par fichier, base de la branche
	// → HEAD) : `ConversionAssistant.svelte` 35 (neuf), `JournalEntryForm.svelte` +34,
	// `settings/opening-balances/+page.svelte` +9, `fx-refusals.ts` 6 (neuf),
	// `VatPurchaseAssistant.svelte` +5, `opening-fx.ts` 5 (neuf), `journal-entries/conversion/
	// +page.svelte` 4 (neuf), `fx-display.ts` 3 (neuf), `blocker-messages.ts` +1,
	// `journal-entries/+page.svelte` +1, `settings/invoicing/+page.svelte` +1 — total 104. Que
	// des littéraux. Puis **3289 → 3292** : `reconciliation/failed-proposal-label.ts` +3 (les
	// codes de lot propres aux devises, reçus de la 37-3a), relevé par la garde. Puis
	// **3292 → 3294** (revue de code P1 de la 37-3b) : la page de l'assistant *Conversion*
	// +2 (`journal-entries-conversion-load-error`, `-retry`, l'état d'erreur de
	// chargement) ; le message des problèmes d'une ligne en devise, déplacé du formulaire
	// vers `fx-refusals.ts`, ne change pas le compte. Relevé par la garde.
	// Fusion de `epic/37-multi-devises` (37-3a et 37-4 terminées) dans la 37-3b : **3294 → 3300**,
	// relevé par la garde (`expected 3300 to be 3294`) : les 6 sites de la 37-4 (rapports), non additionnés
	// à la main. Les commentaires ci-après sont ceux de la 37-4, repris tels quels.
	// Fusion de la 37-3b dans la 37-5 : **3300 → 3350**, relevé par la garde (`expected 3350 to
	// be 3300`) — les 50 sites de la 37-5 (voir plus bas).
	// Revue de code P2 (37-5) : **3350 → 3352**, relevé par la garde (`expected 3352 to be 3350`) — les
	// deux sites de l'avis « compte non imputable » (aperçu, K9).
	// Story 37-4 (AC-6) : **3184 → 3190** sur sa branche (partie de 946aa86a), relevé par la garde
	// (`expected 3190 to be 3184`) et ventilé au code : 3 sites dans
	// `features/reports/GeneralLedgerView.svelte` (`reports-fx-revaluation-balance`,
	// `reports-fx-movement`, `reports-fx-totals`), 1 dans `TrialBalanceView.svelte`
	// (`reports-fx-trial-balance`), 2 dans `JournalReportView.svelte` (`reports-fx-revaluation`,
	// `reports-fx-line`) — 6 littéraux. Fusion de `epic/37-multi-devises` (37-2 terminée,
	// 65b3877f) dans la branche de la 37-4 : **3191**, relevé par la garde après la fusion
	// (non additionné). Fusion de la 37-3a jusqu'à `e89291e6` : **3191**, relevé de nouveau par la
	// garde (Dev Agent Record de la 37-4) ; à recompter à chaque reprise suivante.
	// Story 37-5 : **3191 → 3241** sur sa branche (fusion de `epic/37-multi-devises` à
	// `dd01a3df` comprise, qui n'apporte aucun site), relevé par la garde (`expected 3241 to be
	// 3191`), non additionné : les littéraux de `RevaluationPanel.svelte`, de
	// `revaluation.helpers.ts`, de l'avis de K9 (`FiscalYearChecks.svelte`,
	// `closing-checks-labels.ts`) et de la page des exercices. Fusion de `epic/37-multi-devises`
	// à `03f4599d` (37-3b terminée) dans la 37-5 : **3350**, la valeur ci-dessus, relevée par la
	// garde après cette fusion (non additionnée).
	// Story 36-17 (#1187) : **3050 → 3081** sur sa branche, relevé par la garde
	// (« expected 3081 to be 3050 », `kesh-gate-logs/e36-17/front-test-unit-1.log`) avant d'écrire
	// ce nombre — les cinq écrans neufs de `features/onboarding/` et les textes neufs de
	// `routes/onboarding/+page.svelte`, moins les deux clés mortes de D2. Que des littéraux. À
	// relever de nouveau à l'union de la 0.18.0 (C-e350-18).
	// Remédiation de la revue P1 de la 36-17 : **3081 → 3083**, relevé par la garde (« expected 3083
	// to be 3081 », `kesh-gate-logs/e36-17/rem1-front-test-unit-releve.log`) —
	// `onboarding-done-credit-card` (B7/E7) et `onboarding-finalize-remedy-link` (E10), deux littéraux.
	// Intégration de la 0.18.0 (2026-11-16), après les fusions des 36-10, 36-19, 36-17, 36-9 et
	// 36-12a : **3083 → 3082**, relevé par la garde (« expected 3082 to be 3083 »,
	// `kesh-gate-logs/rel0180/releve-compteurs-1.log`) — `onboarding-finalize-remedy` retirée (la
	// 36-19 corrige #1200) ; les quatre autres stories n'ajoutent aucun site.
	// Story 36-18a (#1050, #1159, #1172, #1174 ; AC8) : **3082 → 3086**, relevé par la garde
	// (« expected 3087 to be 3082 », `kesh-gate-logs/e36-18/vitest-cible-dev.log` ; puis 3086,
	// valeur posée et constatée verte une fois fusionné un doublon d'`invoice-error-amount-positive`
	// du règlement — ce second relevé n'est pas au journal)
	// — `common-amount-ambiguous` et
	// `common-amount-unreadable` (`journal-entries/amount-entry-message.ts`),
	// `supplier-invoices-err-line-unit-price-ambiguous` et `-unreadable`
	// (`SupplierInvoiceForm.svelte`) : quatre littéraux.
	// Story 43-3 (#823, AC6), côté client : **3086 → 3142** — la story entière a été relevée à
	// 3146 par la garde (« expected 3146 to be 3086 », `kesh-gate-logs/e433/vitest-i18n-releve-1.log`),
	// dont quatre sites du côté fournisseur (D6), dans un commit à part : 60 − 4 = 56 sites,
	// 36 dans `reconciliation/GroupSettlementModal.svelte` (neuf) et 20 dans les fichiers touchés
	// (`failed-proposal-label.ts`, `reconciliation-cancel.ts`, `CancelReconciliationDialog.svelte`,
	// `ReconciliationProposals.svelte`), recomptés par `grep -c 'i18nMsg('` ; que des littéraux.
	// À relever de nouveau à l'union de la 0.19.0 (C-e350-18).
	// Story 43-3, côté fournisseur (D6, commit retirable) : **3142 → 3146** — les quatre sites
	// `reconciliation-group-gap-supplier-over`, `-under`, `-col-supplier`
	// (`GroupSettlementModal.svelte`) et `reconciliation-cancel-confirm-group-supplier`
	// (`CancelReconciliationDialog.svelte`) ; la valeur relevée par la garde pour la story entière.
	// Intégration de main (v0.18.0) dans l'Epic 37 (2026-11-17) : **3388**, relevé par la garde après la
	// fusion (`expected 3388 to be 0`, `kesh-gate-logs/integration-main-37/vitest-1.log`), non
	// additionné — il égale 3050 + 302 (Epic 37) + 36 (Epic 36), les deux côtés gardés.
	// Fusion de la 43-2 (`d20095425`, Epic 37 compris) dans la 43-3 (2026-11-18) : relevé par la
	// garde après la fusion (« expected 3450 », `kesh-gate-logs/e433/fusion-432-releve-1.log`), non
	// additionné — il égale 3388 + 60 (Story 43-3) + 2 (le refus `ACCOUNT_IN_FOREIGN_CURRENCY`,
	// libellé global et forme du groupe, `failed-proposal-label.ts`).
	// Story 43-7 (#823), fusionnée avec la tête de l'Epic 43 : **3388 + 6 = 3394** — six littéraux de
	// l'écran *Administration → Facturation* : `settings-invoicing-group-max-{title,label,hint,scale,
	// range,required}` (la garde confirme à la fusion : `kesh-gate-logs/e437/vitest-cloture.log`).
	// Fusion de l'épique (`d54bad428`, 43-7 comprise) dans la 43-3 (2026-11-18) : relevé par la garde
	// après la fusion (`kesh-gate-logs/e433/fusion-epic-releve-1.log`), non additionné : 3456.
	// Puis l'avis `reconciliation-group-held-by-batch` (revue P4 de la 43-2, P4-1), un littéral :
	// **3457**, relevé par la garde (`kesh-gate-logs/e433/front-complet-review.log`, vert à 3457).
	// Remédiation de la revue P1 de la 43-3 : **3466**, relevé par la garde (« expected 3466 to be
	// 3457 », `kesh-gate-logs/e433/rem1-vitest-1.log`) — causes d'Enregistrer inactif, relecture,
	// en-tête des factures imputées, écart sans compte à l'annulation, fin d'un groupe fournisseur.
	// Revue P3 ciblée de la 43-3 (L-A, L-B) : **3468**, relevé par la garde (« expected 3468 to be
	// 3466 », `kesh-gate-logs/e433/rem3-vitest-1.log`) — `reread-retry`, `account-check-retry`.
	// Branche epic/v0190-correction, partie de la 0.18.0 (avant l'Epic 37 et l'Epic 43) :
	// 3086 → 3087 (v0190-correction, #1162, D4) : `invoice-contact-unresolved-error`
	// (`InvoiceForm.svelte`), un littéral — recompté par la garde, non estimé.
	// 3087 → 3095 (v0190-nom-societe, #1097) : le bloc nom de `settings/+page.svelte`, huit
	// littéraux — `settings-company-name-required`, `-saved`, `-conflict`,
	// `-conflict-reload-failed`, `common-save`, `common-cancel`, `common-edit`, `common-error`
	// (« expected 3095 to be 3087 », `kesh-gate-logs/v0190n/vitest-i18n-1.log`).
	// 3095 → 3096 (v0190-nom-societe, revue P1 E3) : `settings-company-name-too-long`, le refus
	// local de la longueur — un littéral, garde verte à 3096 (`vitest-i18n-3.log`).
	// Union de la 0.19.0 (fusion d'epic/v0190-correction) : valeur de HEAD gardée à la
	// résolution, à relever par la garde au raccord qui suit (C-e350-18).
	// Branche epic/42-reimputation-analytique, partie de la 0.18.0 (avant l'Epic 37 et l'Epic 43) :
	// Story 36-16a (#1167) : **3082 → 3098**, relevé par la garde (« expected 3098 to be 3082 »,
	// `kesh-gate-logs/e36-16/vitest-i18n-1.log`) — seize littéraux : treize dans
	// `features/projects/ProjectReassignDialog.svelte` (dont `common-cancel` et `error-unexpected`),
	// trois sur la fiche facture (`projects-reassign-open`, `projects-reassign-done`,
	// `invoice-detail-project-label` comme libellé de la rangée). Sur une base qui porte la 36-15
	// non fusionnée (C-36-16a-1) : à relever de nouveau à l'union de la 0.18.0 (C-e350-18).
	// Puis **3098 → 3099** (« expected 3099 to be 3098 », `kesh-gate-logs/e36-16/vitest-cible-4.log`) :
	// le sélecteur `projects-reassign-warning-entries`, que le dictionnaire du frontend résout
	// sans arguments, scindé en deux clés plates `-one` et `-other` (deux littéraux pour un).
	// Epic 42-1 (ex-36-16a), portée sur `main` après la v0.18.0 : **3086 → 3103**, union des
	// deux relevés ci-dessus (+17 littéraux de la 36-16a), à confirmer par la garde.
	// Union de la 0.19.0 (fusion d'epic/42-reimputation-analytique) : valeur de HEAD gardée à
	// la résolution, à relever par la garde au raccord qui suit (C-e350-18).
	// Raccord de l'intégration de la 0.19.0 (2026-11-18) : **3495**, relevé par la garde après les
	// fusions de l'Epic 43, d'epic/v0190-correction et d'epic/42 (« expected 3495 to be 3468 »,
	// `kesh-gate-logs/rel0190/vitest-compteurs-1.log`), non additionné — il égale 3468 + 10
	// (v0190-correction et v0190-nom-societe) + 17 (36-16a), les côtés gardés.
	// Story 48-10 (#1177, D5) : **3495 → 3496** (« expected 3496 to be 3495 »,
	// `kesh-gate-logs/e4810/check-1.log`), relevé par la garde : le seul site neuf est
	// `journal-entries-filter-amount-not-applied` (liste des écritures). Les messages du prix, des
	// frais et du minimum passent par `amountEntryMessage` (aucun site neuf). Compteur partagé
	// avec les autres stories de l'Epic 48 : à relever de nouveau après la fusion (AC8).
	// Revue P1 de la 48-10 : **3496 → 3502** (« expected 3502 to be 3496 »,
	// `kesh-gate-logs/e4810/remed-p1-front.log`), relevé par la garde : cinq sites dans
	// `nonPriceMessages()` (fiche article : nom, doublon, taux de TVA) et un dans `onFeeInput()`
	// (rappels : le message du délai), tous de clés existantes.
	// Story v0200-corrections-mineures (#1342) : **3502 → 3503** (« expected 3503 to be 3502 »,
	// `kesh-gate-logs/v0200cm/vert-vitest.log`), relevé par la garde : le seul site neuf est
	// `contact-error-address-country-alone` (page des contacts, pays seul). La ligne du motif
	// d'un bouton grisé (#1349) affiche `formValidation` : aucun site neuf.
	// Correctif `fix-api-parent-compte` (2026-11-18) : **3388 → 3392**, relevé par la garde
	// (« expected 3392 to be 3388 », `kesh-gate-logs/fix-api-parent-compte/front-test-unit.log`) —
	// le champ parent du dialogue de modification (`accounts/+page.svelte`) : son libellé
	// `account-field-parent-optional` et trois `accounts-parent-none`, comme à la création.
	// Reprise de `origin/main` (v0.19.0) dans `fix/api-parent-compte` (2026-11-18) : relevé par la
	// garde après la fusion : **3499** (« expected 3499 to be +0 »,
	// `kesh-gate-logs/fix-api-parent-compte/reprise-v0190-i18n-1.log`), non additionné — il égale
	// 3495 (0.19.0) + 4 (le champ parent du dialogue de modification), les deux côtés gardés.
	// Story 46-2 (2026-11-22) : **3499 → 3515**, relevé par la garde (« expected 3515 to be 3499 »,
	// `kesh-gate-logs/s46-2/front-test-unit.log`) — la barre de présentation par groupes
	// (`GroupingControls.svelte`) et les lignes groupées (`GroupedReportRows.svelte`), bloc
	// `reports-groups-*`.
	// Story 46-6b (2026-11-22) : **3515 → 3517**, relevé par la garde (« expected 3517 to be 3515 »,
	// `kesh-gate-logs/s46-6b/front-test-unit.log`) — l'info-bulle du niveau propre à la balance
	// (`reports-groups-level-hint-trial-balance`, `reports/+page.svelte`) et le badge « archivé »
	// des lignes groupées de la balance (`reports-archived-label`, `GroupedReportRows.svelte`).
	// Reprise de main dans epic/48 (2026-11-20, après les fusions de #1346, #1327, #1351) : les deux côtés gardés,
	// total relevé par la garde, non additionné : **3507** (« expected 3507 to be +0 »,
	// `kesh-gate-logs/e48-reprise-main/vitest-compteur.log`).
	// Story 48-14 (#1263, D1) : **3503 → 3504** (« expected 3504 to be 3503 »), relevé par la
	// garde : le seul site neuf est `reconciliation-group-reread-blocked` (règlement groupé,
	// demande de compte après relecture sans sélecteur).
	// Fusion de la 48-14 dans epic/48 (2026-11-20) : les deux côtés gardés, total relevé par la garde,
	// non additionné : **3508** (« expected 3508 to be +0 », `kesh-gate-logs/e4814/fusion-epic-i18n.log`).
	// Story 48-12b (#975, #985) : **3502 → 3523** sur sa branche (+21 net) (« expected 3523 to be 3502 »,
	// `kesh-gate-logs/e4812/dev/vitest-12b-complet-1.log`), relevé par la garde : vingt-trois sites
	// ajoutés et deux retirés (le bouton d'envoi déplacé hors du `<fieldset>`) dans
	// `SupplierInvoiceForm.svelte`, `supplier-invoice-form.ts` et la fiche `[id]/+page.svelte`.
	// Fusion des 48-12a et 48-12b dans epic/50 (2026-11-23) : les deux côtés gardés, 3508 (0.19.1) + 21 = **3529**,
	// total vérifié par la garde (vitest complet vert, 4904/4904, `kesh-gate-logs/e50/fusion-48-12/frontend.log`).
	// Story 49-1c (#1242) : **3495 → 3499** (« expected 3499 to be 3495 »,
	// `kesh-gate-logs/e491c/rouge-T12.log`) — quatre littéraux neufs, tous dans
	// `InvoiceForm.svelte` (21 → 25 occurrences de `i18nMsg(`, `grep -o`) : bouton « Commentaire », aide et `aria-label` du
	// champ, message du commentaire vide. À recompter après la fusion avec la 48-14.
	// Reprise de main (v0.19.1) dans epic/49 (2026-11-23) : les deux côtés gardés, total relevé
	// par la garde, non additionné : **3512** (« expected 3512 to be +0 », `kesh-gate-logs/e49/reprise-main/vitest-compteur.log`) ; il égale 3508 (main) + 4 (49-1c).
	// Story 38-11d : T1 et T2 (paramètres PayPal du compte bancaire, filtres des règles) +21, page
	// PayPal (T3), libellés des refus de la route, remédiation de la revue P1 : +123 sur la base de
	// la 0.19.0 ; relevés par la garde (3521, 3610, 3615, 3618 avant la reprise d'epic/38-paypal).
	// Fusion de la 38-11c2 (epic/38-paypal) dans la 38-11d : total relevé par la garde.
	// Revue P2 de la 38-11d (libellé du refus `COUNTERPARTY_CURRENCY_MISMATCH`, relais de la
	// 38-11c2) : **3632** (« expected 3632 to be 3508 »), relevé par la garde = 3508 + 123 + 1.
	// Story 40-7d (fusion de la 38-11d, page commune des prestataires, écrans Stripe) : **3689**
	// (« expected 3689 to be 3632 »), relevé par la garde, non additionné.
	// Revue P1 de la 40-7d (M1, M3 : badges de la destination archivée ou close, texte du versement
	// vers Wise) : **3692** (« expected 3692 to be 3689 »), relevé par la garde.
	// Revue P2 de la 40-7d (délégation complète de PayPal au module commun, texte du versement Wise
	// raccourci) : **3691** (« expected 3691 to be 3692 »), relevé par la garde.
	// Story 39-11d (fusion d'epic/40-stripe, écrans de l'import Wise, case « Compte Wise ») :
	// **3739** (« expected 3739 to be 3691 »), relevé par la garde, non additionné.
	// Revue P1 de la 39-11d (M1 : phrase du refus de doublon `wise-import-error-duplicate-file`) :
	// **3740** (« expected 3740 to be 3739 »), relevé par la garde.
	// Story 38-12b (dialogue générique de téléchargement, bouton et aide de la page PayPal, code
	// de ligne `STATUS`) : **3671** (« expected 3671 to be 3632 »), relevé par la garde ; recompté
	// au diff hors tests : 42 sites `i18nMsg(` ajoutés, 3 retirés (compte rendu extrait), net +39.
	// Revue P1 de la 38-12b (avis `provider-download-resumed`) : **3672** (« expected 3672 to be
	// 3671 »), relevé par la garde ; au diff : 1 site ajouté, 0 retiré.
	// Revue P2 de la 38-12b (avis au passé, suivi perdu après une reprise) : **3674**, relevé par
	// la garde ; au diff : 2 sites ajoutés, 0 retiré.
	// Fusion d'origin/main (Epic 38 PayPal, 0.19.1 + PayPal = 3674) dans epic/50 (2026-11-24) : les deux côtés gardés ;
	// 3674 + 21 (48-12a/b) = **3695**, provisoire, à confirmer par la garde (relevé au gate).
	// Reprise de main (PayPal, 38-11b/c/d) dans epic/49 (2026-11-24) : les deux côtés gardés ; attendu 3674 (main) + 4 (49-1c) = 3678.
	// Reprise de main (2026-11-25, correctif « une transaction de prestataire n'est écrite qu'une fois », 3 sites ajoutés) : attendu 3678 + 3 = 3681, à confirmer par la garde.
	// Reprise de main (Epic 49, #1560, #1561) dans epic/50 (2026-11-25) : les deux côtés gardés ;
	// 3681 (main) + 21 (48-12a/b) = **3702**, confirmé par la garde (`kesh-gate-logs/e50/reprise-main-r2/vitest-compteur.log`).
	// Fusion d'epic/38-paypal (38-12b) dans epic/40-stripe : **3733** (« expected 3733 to be 0 »),
	// relevé par la garde = 3691 + 42 (les sites de la 38-12b, 3674 − 3632).
	// Fusion d'epic/40-stripe (38-12b) dans epic/39-wise, après la 39-11d : **3782** (« expected 3782 to be 0 »), relevé par la garde = 3740 + 42 (les sites de la 38-12b).
	// Story 39-11d2 (revue Wise à l'écran : genres, actions, motifs, écarts, refus, sous-lignes) :
	// **3814** (« expected 3814 to be 3782 »), relevé par la garde ; recompté au diff hors tests :
	// 32 sites `i18nMsg(` ajoutés (28 `wise-labels.ts`, 1 `provider-labels.ts`, 2 page Wise,
	// 1 `ProviderReviewPage.svelte`), 0 retiré. Puis les colonnes « Nom » et « Identifiant Wise » des
	// lignes « à examiner » de la page Wise : **3816**, 2 sites ajoutés (`wise-col-name`, `wise-col-id`).
	// Correctif de la destination d'un versement Stripe rejugée (revue d'intégration de l'Epic 39,
	// M2 : libellé de `STRIPE_PAYOUT_ACCOUNT_INVALID` dans `stripeFailedLabel`) : **3734**
	// (« expected 3734 to be 3733 »), relevé par la garde ; au diff : 1 site ajouté, 0 retiré.
	// Fusion d'epic/40-stripe (destination d'un versement Stripe rejugée) dans epic/39-wise, après la
	// 39-11d2 : **3817** (« expected 3817 to be 0 »), relevé par la garde = 3816 + 1 (le site du correctif,
	// 3734 − 3733).
	// Story 40-8b (bouton, aide, dialogue et compte rendu du téléchargement Stripe) : +7 net sur
	// 3733 (9 sites `i18nMsg(` ajoutés, 2 retirés), soit **3741** après la fusion dans
	// epic/40-stripe, relevé par la garde (3734 + 7).
	// Story 40-9 (option « Destination actuelle (introuvable) » du compte de versement) :
	// **3742** (« expected 3742 to be 3741 »), relevé par la garde ; au diff : 1 site ajouté,
	// 0 retiré.
	// Fusion du correctif « une transaction de prestataire n'est écrite qu'une fois » (branche
	// fix/prestataires-ecriture-unique, 3674 → 3677 de son côté) dans pr/40-stripe : **3746**
	// (« expected 3746 to be 3742 »), relevé par la garde ; au diff : 4 sites ajoutés, 0 retiré —
	// le refus `provider-failed-already-posted` et le motif `provider-review-already-posted`
	// (communs), le lien `provider-to-review-entry-link` de la page commune, le motif
	// `paypal-to-review-already-posted` de PayPal.
	// Reprise de main à 1e23edb55 (Epics 49 et 50, #1560 déjà portée) dans pr/40-stripe (2026-11-25) : les deux
	// côtés gardés ; 3746 (pr/40, base 3677) + 25 (main, 3677 → 3702) = **3771**, confirmé par la garde (`kesh-gate-logs/s40-m2d/compteurs-3.log`).
	// Story 53-1a (#1355) sur main (3771) : + 8 (entry-submit-state.ts : 1 ; JournalEntryForm.svelte : 7) = **3779**, à confirmer par la garde.
	// Story 53-1b (#1365) sur la 53-1a (3779) : + 7 (ConversionAssistant.svelte : 5 clés neuves —
	// `-probable-duplicate-debit`, `-credit`, `-unknown-outcome`, `-link`, `-resume` —, 3 réemplois des
	// clés de doublon de la 53-1a, 1 site retiré : `journal-entries-conversion-error`) = **3786**, relevé par
	// la garde (« expected 3786 to be 3779 »).
	// Epic 46 reposé sur main à a914c4823 (branche pr/46-rapports-groupes-v2, 2026-11-25) : les deux côtés
	// gardés ; 3771 (main) + 18 (Epic 46 : 3508 → 3526) = **3789**, confirmé par la garde (`kesh-gate-logs/s46-pr/front-vitest-a.log`).
	// Story 55-1a (Epic 55, base epic/55-navigation) : sites ajoutés (sélecteur, en-tête, période invalide) et
	// retirés (invites « cliquez sur Générer », bouton de la balance âgée, en-tête « Période : » des six vues)
	// = **3788**, recompté par la garde (`kesh-gate-logs/s55-dev/55-1a/front-1/front-test-unit.log`).
	// Story 55-2 : le titre `reports-ledger-open-from-balance` des cinq liens de compte passe dans le seul
	// `AccountLink` (−4) ; `reports-nav-vat-accounts` et les deux étiquettes de la ligne des comptes de TVA
	// ajoutés, le Grand livre sur `ReportSelector` (ses libellés « Du », « Au » repris du composant) = **3785**,
	// relevé par la garde (« expected 3785 to be 3788 », `kesh-gate-logs/s55-dev/55-2/front-1/front-test-unit.log`).
	// Story 55-3b : les onze sites des justificatifs (titre, trois genres, document vide, liste, « PDF pas encore
	// émis », chargement, liste vide, « Fermer », colonne du grand livre) = **3796**, relevé par la garde
	// (« expected 3796 to be 3785 »).
	// Story 46-5b (2026-11-22) : **3517 → 3599**, relevé par la garde (« expected 3599 to be 3517 »,
	// `kesh-gate-logs/s46-5b/front-test-unit.log` au gate) — l'écran « Créer des groupes »
	// (`accounts/groups/+page.svelte`, ses messages `accounts/groups/messages.ts`, bloc
	// `accounts-groups-*`) et le bouton de l'écran du plan.
	// Story 46-5 ajoutée à la branche pr/46-rapports-groupes-v2 (2026-11-26) : les deux côtés gardés ;
	// 3789 + 82 (46-5b : 3517 → 3599) = **3871**, provisoire, à confirmer par la garde.
	// Propagation d'epic/40-stripe (38-13, 40-8b, 40-9) dans epic/39-wise : relevé par la garde.
	// **3825** = 3817 + 8 (40-8b + 7, 40-9 + 1 ; la 38-13 ne retire aucun site).
	// Fusion de pr/40-stripe (02d025725, main à 1e23edb55 compris) dans pr/39-wise-v2 (2026-11-25) : les deux côtés
	// gardés ; 3771 (pr/40) + 83 (Epic 39, 3742 → 3825 de son côté, sur l'ancienne pr/40) = **3854**, confirmé par
	// la garde (`kesh-gate-logs/s39-pr/compteurs-1.log`).
	// **3855** (revue P2 de la PR de l'Epic 39, M-1) : + `wise-review-card-group-partly-posted`, relevé par la garde
	// (« expected 3855 to be 3854 »).
	// **3856** (correctif du frais d'un paiement groupé Wise, revue P1) : + `wise-review-card-group-fee-account-missing`.
	// Fusion anticipée de pr/39-wise-v2 (0ce721569) dans pr/46-rapports-groupes-v2 (2026-11-26) : les deux côtés
	// gardés ; total relevé par la garde, non additionné : **3956** (« expected 3956 to be +0 »,
	// `kesh-gate-logs/s46-pr2/compteurs-1.log`) ; il égale 3856 (pr/39) + 18 (Epic 46) + 82 (46-5).
	// Garde de la 46-5 (compte désigné par un compte bancaire, 2026-11-26) : **3958** (« expected 3958 to be 3956 »,
	// `kesh-gate-logs/s46-pr2/garde-vitest-1.log`) — `numberBankLinked` et `parentBankLinked` (`accounts/groups/messages.ts`).
	// Reprise de main à 0e99cd2db dans story/53-6 (2026-11-27) : les deux côtés gardés ; 3958 (main) + 15
	// (53-1a : 8, 53-1b : 7, de 3771 à 3786 de leur côté) = **3973**, confirmé par la garde (`kesh-gate-logs/e53/s536a/fusion-compteurs.log`).
	// Story 53-6a (#1674) : **3973 → 3975**, relevé par la garde (« expected 3975 to be 3973 »,
	// `kesh-gate-logs/e53/s536a/t5-vitest-gardes.log`) — `reconciliation-cancel-blocked-period-locked`
	// (`reconciliation-cancel.ts`) et `reconciliation-cancel-confirm-vat`
	// (`CancelReconciliationDialog.svelte`).
	// Revue P1 de la 53-6a (L1) : **3975 → 3976**, relevé par la garde (« expected 3976 to be 3975 »,
	// `$GATE_LOGS/e53/s536a/remediation/front-vitest-1.log`) — `reconciliation-cancel-blocked-period-locked-through`
	// (`reconciliation-cancel.ts`), la phrase qui nomme la borne du verrou.
	// Story 63-1 (#1752, #1753, #1754) : **3976 → 3979**, relevé par la garde (« expected 3979 to be
	// 3976 », `$GATE_LOGS/e63/t4-vitest-1.log`) — `settlement-cancel-blocked-period-locked` et
	// `settlement-cancel-blocked-period-locked-through` (`settlement-cancel-blocked.ts`),
	// `supplier-invoices-cancel-blocked-period-locked` (`invoice-cancel.ts`).
	// Revue P4 de la 63-1 (M1) : **3979 → 3980**, relevé par la garde (« expected 3980 to be
	// 3979 », `$GATE_LOGS/e63/rem5/vitest-1.log`) — `invoices-write-off-no-vat-cancel-confirm`
	// (`invoices/[id]/+page.svelte`), la confirmation d'un solde en frais ou en arrondi.
	// Story 49-2 (#1756, réordonner les lignes d'une facture) : **3963** (« expected 3963 to be 3958 »,
	// `$GATE_LOGS/e492/rouge-T7.log`) — `invoice-line-move-up` et `invoice-line-move-down` (chacune lue deux fois, `aria-label`
	// et `title`, dans le snippet `actionsDeLigne`) et `invoice-lines-moved-status` : 3958 + 5.
	// Fusion de origin/main (Epic 55, 3958 + 7 = 3965) dans la branche de la 49-2 (2026-11-27) : les deux côtés gardés, soit 3958 + 5 + 7 = 3970 (garde : `$GATE_LOGS/e492/remediation/garde-sites-1.log`).
	// Remédiation de la revue P1 de la 49-2 : **3971** (« expected 3971 to be 3970 ») — `invoice-line-remove`, lue une fois
	// (`aria-label` de la poubelle du snippet `actionsDeLigne`) : 3970 + 1.
	// Story 64-1 (#1178, #1758) : **3965 → 3978** (+13 : six messages de la page des taux de TVA, deux du changement
	// de taux après clôture, cinq de la page de modification d'une facture), relevé par la garde (« expected 3978 to be 3965 »).
	// Revue P1 de la 64-1 (R1-7) : **3978 → 3979** (+1 : le message du changement de taux après une coupure).
	// Fusion de la 0.20.1 (2026-11-28) : 3971 (49-2) + 14 (64-1, 3965 → 3979) = **3985**, relevé par la garde.
	// Fusion de pr/46-rapports-groupes-v2 (ecf6cf835, main avec les Epics 39 et 40, garde de la 46-5) dans
	// epic/55-navigation (2026-11-26) : les deux côtés gardés ; 3958 (pr/46) + 7 (Epic 55, 3789 → 3796 de son côté)
	// = **3965**, confirmé par la garde (`kesh-gate-logs/s55-revue/fusion/gardes-1.log`).
	// Story 56-1 (2026-11-28) : **3970** relevé par la garde (« expected 3970 to be 3965 »,
	// `kesh-gate-logs/s56-1/front-1/front-test-unit.log`) — six appels neufs de l'Epic 56 (titre de l'écriture,
	// avis « absente », deux boutons « Charger », fenêtre, impression), moins l'avis de troncature retiré : +5.
	// Fusion de la 0.20.1 dans epic/56-liens-de-compte-v2 (2026-11-28) : les deux côtés gardés, 3985 (main) + 5 (56-1) = **3990**, à relever par la garde.
	// Story 56-3 (2026-11-28, relevé par la garde, « expected 3993 to be 3990 », `$GATE_LOGS/s56-dev2/56-3/front-1/
	// front-test-unit.log`) — les trois appels du dialogue des modifications non enregistrées (titre, Rester,
	// Quitter) : +3 ; le lien de R7 ne fait aucun site neuf (la clé de l'écart garde son unique appel, D7).
	// Story 56-5 (2026-11-30, relevé par la garde, « expected 3994 to be 3993 », `$GATE_LOGS/s56-dev2/56-5/front-1/
	// front-test-unit.log`) — le texte `sr-only` de l'icône « Grand livre » (`LedgerIconLink`), site d'appel neuf de
	// `reports-ledger-open-from-balance` (D9, aucune clé neuve) : +1.
	// Branche pr/47-comptes-miroirs-v2 (l'Epic 47 reposé sur main à 0c44f7d1a, 2026-11-28) : **3972**, relevé par
	// la garde (« expected 3972 to be 3965 », `kesh-gate-logs/s47-v2/garde-i18n-1.log`) = 3965 + les 7 sites de
	// l'Epic 47 (5 de la 47-2, champ « Compte miroir » ; 2 de la 47-4, `MirrorOfNote.svelte`).
	// **3974** (revue d'intégration P1 de la PR de l'Epic 47, M-2), relevé par la garde (« expected 3974 to be
	// 3972 ») : + `accounts-groups-msg-number-is-mirror` et `accounts-groups-msg-parent-is-mirror` (`groups/messages.ts`).
	// Fusion de la 0.20.1 (origin/main à 287deea33) dans pr/47-comptes-miroirs-v2 (2026-11-28) : les deux côtés gardés,
	// 3985 (main) + 9 (Epic 47 : 3965 → 3974) = **3994**, relevé par la garde (`kesh-gate-logs/s47-v2/v0201/garde-i18n.log`).
	// Reprise de la 0.20.1 (v0.20.1, 287deea33) dans epic/53-ecritures-justes (2026-11-28) : les deux côtés gardés ;
	// 3985 (main) + 22 (Epic 53 et 63, de 3958 à 3980 de leur côté) = **4007**, à confirmer par la garde.
	// Fusion de la 0.21.0 (origin/main à 6510735c1) dans pr/47-comptes-miroirs-v2 (2026-11-29) : les deux côtés gardés,
	// 4007 (main) + 9 (Epic 47 : 3965 → 3974) = **4016**, à confirmer par la garde (`kesh-gate-logs/s47-v2/v0210/`).
	// Story 58-4 (2026-11-28, #324, #861, #339) : **3985 → 4023** (+38, « expected 4023 to be 3985 ») —
	// la coque +3 (placeholder, pied de page de `(app)` et d'onboarding) ; `JournalEntryForm` +1 (un site devient
	// deux appels à clé littérale, `sitesNonResolus` inchangé) ; la liste des factures +32 (`<title>`, `h1`, bouton,
	// cinq libellés de filtre et deux placeholders, quatre options, « Réinitialiser », chargement, liste vide,
	// six en-têtes, trois `aria-label`, deux clés de pluriel, « Précédent » et « Suivant », message de plage,
	// message de suppression) ;
	// `invoices/new` +2 (`<title>`, `h1`) ; 0 pour #873, #908, #1049, #1491, #844.
	// Fusion dans release/2026-12-01 (2026-11-29) : 4007 (main, v0.21.0) + 38 (Epic 65, 3985 → 4023) = **4045**, à confirmer par la garde.
	// Story 66-1b (#1771) : **3985 → 4011** (+26 : `EmailTestSection.svelte` — huit libellés de `kind`, onze textes d'écran,
	// sept messages de résultat et de refus), relevé par la garde (« expected 4011 to be 3985 »).
	// Fusion de l'Epic 66 dans release/2026-12-01 (2026-11-30) : 4045 (main + Epic 65) + 26 (Epic 66, 3985 → 4011) = **4071**, à confirmer par la garde.
	// Reprise de la 0.22.0 (0865ab9f7) dans epic/56-liens-de-compte-v2 (2026-11-30) : les deux côtés gardés ;
	// 4071 (main) + 9 (Epic 56, 3985 → 3994 de son côté) = **4080**, confirmé par la garde avant le commit de la fusion (`$GATE_LOGS/s56-dev2/fusion-022/gardes.log`).
	// Suites 8 et 9 de l'Epic 56 (2026-11-30, passe ciblée, S89-3 ; relevé par la garde, « expected 4081 to be
	// 4080 ») — l'avis du cours vide de la réévaluation, `fiscal-years-revaluation-rate-empty`, clé neuve : +1.
	// Fusion de la 0.22.0 (origin/main à 0865ab9f7) dans pr/47-comptes-miroirs-v2 (2026-11-30) : les deux côtés gardés,
	// 4071 (main) + 9 (Epic 47 : 3965 → 3974) = **4080**, à confirmer par la garde (`kesh-gate-logs/s47-v2/v0220/`).
	// Reprise de main à c9a40abf7 (l'Epic 47 fusionné, #1796) dans epic/56-liens-de-compte-v2 (2026-12-01) : les deux
	// côtés gardés ; 4080 (main, Epic 47 compris) + 10 (Epic 56 : 3985 → 3994, puis l'avis du cours vide) = **4090**,
	// à confirmer par la garde (`$GATE_LOGS/s56-dev2/main-c9a4/`).
	// Story 71-4 (#1232, #1419, #1048) : **4071 → 4074** (+3, un site chacun : le libellé « Contact » de
	// `InvoiceForm` par `invoice-form-contact`, la phrase d'arrondi sans compte désigné
	// `reconciliation-group-rounding-pending`, le refus du solde nul `bank-accounts-opening-preview-zero-row`),
	// relevé par la garde (« expected 4074 to be 4071 ») ; `sitesNonResolus` inchangé.
	// Story 71-2a (#1788, #1585, #1108) : **4074 → 4095** (+21, un site chacun : la coque +8 — trois rôles, le
	// repli « Utilisateur », « Langue », « Mode : », « Se déconnecter », l'`aria-label` de la barre latérale ;
	// onze `<title>` de page, dont `sends/[id]` à deux appels, +12 ; la jointure du rapport de rappels +1),
	// relevé par la garde (« expected 4095 to be 4074 ») ; `sitesNonResolus` inchangé. Périmètre : de
	// la base de la branche (4074) à sa tête.
	// Fusion de l'Epic 71 dans release/2026-12-02 (2026-12-02) : les deux côtés gardés ; 4090 (main, Epics 47 et 56)
	// + 24 (Epic 71 : 4071 → 4095) = **4114**.
	// Story 73-1a (#984) : **4071 → 4078** (+7, « expected 4078 to be 4071 ») — les cinq avis du conflit de version
	// d'un compte bancaire (`bank-accounts-conflict-will-replace`, `-merged`, `-already-saved`, `-reload-failed`,
	// `-reloaded`) et « oui »/« non » (`-yes`, `-no`) de la page `bank-accounts/+page.svelte`, chacun lu une fois.
	// Revue P1 de la 73-1a (lot des LOW) : **4078 → 4079** (+1, « expected 4079 to be 4078 ») — `bank-accounts-labels-account-missing`
	// (« (compte introuvable) », `missingAccountLabel`), qui remplace l'identifiant brut `#<id>`.
	// Story 73-1c (#986) : +16 sur sa base (4080 → 4096, « expected 4096 to be 4080 »), les douze clés
	// `supplier-invoices-edit-…` de l'édition d'un brouillon relu après un refus de version. Fusion dans
	// epic/73 (2026-12-02) : 4079 (73-1a) + 25 = **4104**, relevé par la garde (« expected 4104 to be 4095 »).
	// Story 73-1b (#1356) : +2 (`payment-batches-unknown-outcome` et `payment-batches-resume-entry`,
	// l'avis figé de la page des lots) ; fusion dans epic/73 (2026-12-02) : 4104 + 2 = **4106**,
	// à confirmer par la garde.
	// Fusion de l'Epic 73 dans release/2026-12-04 (2026-12-03) : les deux côtés gardés ; 4114 (main, v0.23.0) + 26 (Epic 73, ses seules stories : 73-1a +8, 73-1c +16, 73-1b +2) = **4140**, relevé par la garde (« expected 4140 to be 4149 » : l'estimation 4149 partait de la base 4071 de la branche d'epic, qui ne portait pas l'Epic 71).
	// Correctif M1 de la revue d'intégration de release/2026-12-04 : **4140 → 4141** (+1, « expected 4141 to be 4140 ») —
	// `bank-accounts-labels-account-archived` (« numéro — nom (archivé) »), lue une fois par `accountLabel`.
	// Story 75-4 (2026-12-02, #1366 ; relevé par la garde, « expected 4099 to be 4090 ») : **4090 → 4099** (+9 :
	// `ManualStatementForm.svelte`, sept clés de l'avis d'issue inconnue — avis, lien, relevé trouvé, lien du
	// relevé, aucun relevé, relecture en échec, reprise — et deux de la ligne D7, texte et lien).
	// Reprise de main (v0.23.0) dans epic/75-corrections-jeudi (2026-12-03) : les deux côtés gardés ; 4114 (main)
	// + 9 (story 75-4) = **4123**, à confirmer par la garde.
	// Fusion de la story 75-2 (#1354) dans epic/75-corrections-jeudi (2026-12-03) : les deux côtés gardés ;
	// 4123 (epic, v0.23.0 et story 75-4) + 3 (story 75-2, 4090 → 4093) = **4126**, à confirmer par la garde.
	// Story 75-2 (#1354, 2026-12-02 ; relevé par la garde, « expected 4093 to be 4090 ») — l'avis d'issue inconnue
	// de la création d'une facture client, trois sites `i18nMsg` de `InvoiceForm.svelte` (`invoice-form-unknown-outcome`,
	// `-link`, `invoice-form-resume-entry`) : +3 = **4093**.
	// Fusion de la story 75-3 (#1357) dans epic/75-corrections-jeudi (2026-12-03) : les deux côtés gardés ;
	// 4126 (epic, 75-4 et 75-2) + 6 (story 75-3, 4090 → 4096) = **4132**, à confirmer par la garde.
	// Story 75-3 (#1357, 2026-12-02) : la fiche d'une facture dit l'issue inconnue d'un avoir : 4 avis + « Relire »
	// (clé existante, nouveau site) = +5 ; 4090 → **4095**, relevé par la garde.
	// Remédiation de la revue (M-1) : « Relecture en cours… » = +1 ; 4095 → **4096**.
	// Fusion de l'Epic 75 dans release/2026-12-04 (2026-12-04) : les deux côtés gardés ; 4141 (release : main v0.23.0 + Epic 73 + correctif M1)
	// + 18 (Epic 75 : 75-4 +9, 75-2 +3, 75-3 +6 ; 4132 − 4114) = **4159**, à confirmer par la garde.
	// Story 67-1b (#401) : **4071 → 4116** (+45, « expected 4116 to be 4071 »,
	// `kesh-gate-logs/e67/67-1b/vitest-1.log`) — quarante-cinq appels `i18nMsg` à clé littérale
	// ajoutés par la story (frais de rappel : dialogue de règlement, fiche de la facture,
	// annulation d'un rappel, champ « frais » des deux dialogues de rappel, réglages des rappels,
	// règlement groupé et son annulation, libellés des refus) ; compté aussi sur le diff
	// (`grep -o "i18nMsg("` des lignes ajoutées hors tests : 45, aucune retirée).
	// D36 (2026-12-02) : **4116 → 4119** (+3 : avertissement du texte retouché et ses deux boutons,
	// `ReminderSendDialog.svelte`), relevé par la garde (« expected 4119 to be 4116 »).
	// Fusion de la 67-1b dans epic/67-ecritures-justes-suite (2026-12-04) : les deux côtés gardés ; 4114 (main 0.23.0,
	// Epics 47, 56 et 71) + 48 (Story 67-1b et D36 : 4071 → 4119) = **4162**.
	// Fusion de l'Epic 67 dans release/2026-12-05 (2026-12-04) : les deux côtés gardés ; 4159 (main, v0.23.1)
	// + 48 (Epic 67 : 4114 → 4162, la 67-1b et sa D36 ; la 76-5 n'en ajoute pas) = **4207**, à confirmer par la garde.
	// Story 74-3 (#1827) : **4114 → 4116** (+2 : les libellés « (comptes seuls) » du pied et du titre d'un groupe
	// des capitaux propres, `GroupedReportRows`), relevé par la garde (« expected 4116 to be 4114 ») ;
	// `sitesNonResolus` inchangé.
	// Story 74-5 (#1718, #1724, #1725) : **4114 → 4118** sur sa branche (+4, un site chacun :
	// `reports-nav-heading-part-named` de `ReportPeriodHeading`, `reports-nav-documents-item` et `-item-file`
	// d'`entryDocumentItemLabel`, `reports-nav-documents-error-generic` d'`entryDocumentErrorMessage`), relevé par la
	// garde (« expected 4118 to be 4114 ») ; `sitesNonResolus` inchangé. Reprise de l'epic (74-3 fusionnée) dans la
	// branche de la 74-5 : les deux côtés gardés, 4114 + 2 + 4 = **4120**, relevé par la garde.
	// Story 74-2 (#1596) : **4116 → 4120** (+4, un site chacun : les deux formes « versement » de
	// l'avertissement, `reconciliation-labels-already-booked-provider` et `-provider-other`
	// (`already-booked.ts`), et les libellés de `failed[]` `reconciliation-failed-already-posted-by-provider`
	// et `reconciliation-failed-bank-account-is-provider` (`failed-proposal-label.ts`)), relevé par la garde
	// (« expected 4120 to be 4116 ») ; `sitesNonResolus` inchangé. Périmètre : de la base de la branche
	// (4116) à sa tête.
	// Reprise de l'epic (74-5 fusionnée) dans la branche de la 74-2 : les deux côtés gardés, 4120 + 4 =
	// **4124**, relevé par la garde.
	// Story 74-4a : **4120 → 4135** (+15 : treize sites `reports-account-info-*` d'`AccountInfo` — dont trois de
	// `-open-generic` : nom accessible, survol, titre de la bulle — et deux `common-link-new-tab`, `AccountLink` et
	// `EntryLink`), relevé par la garde (« expected 4135 to be 4120 ») ; `sitesNonResolus` inchangé.
	// Reprise de l'epic (74-2 fusionnée) dans la branche de la 74-4 : les deux côtés gardés, 4124 + 15 = **4139**,
	// confirmé par la garde (Vitest complet vert après la reprise).
	// Reprise de l'epic (74-2, 74-4a et 74-4b fusionnées) dans la branche de la 74-5, après sa revue de code (qui
	// n'ajoute aucun site : fichiers de test seulement) : le côté de l'epic gardé, **4139**, relevé par la garde.
	// Reprise de l'epic (74-1, 74-2, 74-5 après leur revue) dans la branche de la 74-4, après sa revue : les deux côtés
	// gardés, **4139**, relevé par la garde.
	// Story 74-6 (D2) : le libellé du solde d'ouverture de la bulle passe de deux branches à trois (années, nom saisi,
	// date) : un site de plus, `reports-account-info-opening-named` — **4140**, relevé par la garde.
	// Fusion de l'Epic 74 (PR #1861) dans release/2026-12-05 (2026-12-04) : les deux côtés gardés ; 4207 (main v0.23.1
	// et Epic 67) + 26 (Epic 74 : 4114 → 4140) = **4233**, confirmé par la garde (vitest ciblé, 2026-12-04).
	// Story 94-1 (2026-12-05) : + 9 sites — `common-close` (2), `common-notifications` (1), statuts des transactions
	// d'un relevé (2), champ de fichier de la restauration (2), `dunningFeeIncome` du plan comptable (1), libellé du
	// champ de contrepartie (1) : 4233 + 9 = **4242**, relevé par la garde.
	// Story 89-1 (#1873, #1913) : la fiche et la liste des lots, le dialogue à case et la consigne de
	// la fiche d'une facture fournisseur — **4265**, relevé par la garde (« expected 4265 to be
	// 4233 », `kesh-gate-logs/e89/89-1/logs/front-unit.log`), non additionné. Revue de code P1
	// (MEDIUM-4) : la variante définitive du refus `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH` —
	// **4266**, relevé par la garde (« expected 4266 to be 4265 », `logs/r1-front-unit.log`).
	// Revue de code P2 (MEDIUM-1) : la mise en garde et la case de la libération selon l'état du
	// fichier — **4269**, relevé par la garde (« expected 4269 to be 4266 », vitest ciblé du
	// 2026-12-05). Revue de code P3 (LOW-5) : le titre et le texte de l'avertissement au premier
	// téléchargement d'un lot confirmé — **4271**, relevé par la garde (« expected 4271 to be
	// 4269 », `kesh-gate-logs/e89/89-1/p3-remediation/vitest.log`).
	// Story 89-7 (#1854) : **4233 → 4236** (+3, un site chacun dans `products/+page.svelte` :
	// `product-form-vat-choose`, `product-form-vat-disabled-help`, `product-list-vat-disabled-badge`),
	// relevé par la garde (« expected 4236 to be 4233 ») ; `sitesNonResolus` inchangé.
	// Fusion de la 89-7 dans l'Epic 89 (2026-12-07) : les deux côtés gardés — **4274** (total intermédiaire, non joué seul).
	// Story 89-8 (#1938) : **4236 → 4239** (+3, un site chacun dans `AccountAutocomplete.svelte` :
	// `account-autocomplete-load-failed`, `-value-kept`, `-retry`), relevé par la garde (« expected 4239 to be 4236 ») ;
	// la clé `product-form-revenue-account-load-error` existait, seule sa valeur change.
	// Fusion de la 89-8 dans l'Epic 89 (2026-12-07) : les deux côtés gardés — **4277**, confirmé par la garde (vitest complet, 2026-12-07).
	// Story 90-1 (#1874) : le pied « Total HT » du formulaire de facture (`invoice-form-total-ht`) et la ligne
	// « Total TTC » du détail d'un avoir (`credit-notes-col-total-ttc`) : **4235**, relevé par la garde.
	// Intégration des Epics 89 et 90 (2026-12-07) : les deux côtés gardés ; 4277 + 2 = **4279**, confirmé par la garde.
	// Story 95-5 (#1950, #1951) : **4279 → 4283** (+4 : `homepage-fiscal-year-label`, `-placeholder`,
	// `homepage-fiscal-years-unavailable`, et `homepage-fiscal-year-closed` lu dans `HomepageCharts.svelte` seul ; `homepage-charts-no-open-year` devient `-no-fiscal-year`, net 0), relevé par la garde.
	// Story 95-6 (#1273, #1155) : **4283 → 4286** (+3 : `homepage-charts-total-title`, `-total-desc`, `-month-revenues` et `-month-expenses`, quatre sites neufs, moins `homepage-charts-month-mark-title`, retiré avec le `<title>` des mois), relevé par la garde.
	// Story 95-1 (#1875) : **4279 → 4283** (+4 : `bank-import-manual-blocked-balances-incomplete` dans
	// `ManualStatementForm.svelte`, et la mention `bank-import-manual-optional` posée aux deux champs de solde, et
	// `bank-import-manual-preview-ok-no-balances` de la vérification sans soldes), relevé par la garde.
	// Fusion de la 95-1 dans l'Epic 95 (2026-12-08) : les deux côtés gardés ; 4286 + 4 = **4290**, confirmé par la garde.
	// Story 96-1 (#1844) : le libellé du refus d'une facture au total sous le centime (`payment-batches-failed-supplier-invoice-total-not-at-centime`) : 4279 + 1 = **4280**, relevé par la garde (`expected 4280 to be 4279`).
	// Story 96-6 (#1959) : le bloc IDE de la page Paramètres (`settings-company-ide-saved`, `-help`, `-conflict`, `-conflict-reload-failed`, et `common-edit`, `common-save`, `common-cancel`, `common-error` : huit sites d'appel ; `settings-field-ide` était déjà compté) : 4280 + 8 = **4288**.
	// Story 96-11 (#1878) : l'avis « Créer un avoir » sur une facture réglée — `credit-notes-blocked-settled-body`, son argument `invoices-settlements-title` et le bouton de fermeture `common-back` : 4280 + 3 = **4283**, confirmé par la garde (vitest complet).
	// Branche commune de l'Epic 96 : les deux côtés gardés ; 4288 + 3 = **4291**.
	// Story 96-9 (#1879) : « Déjà dans le lot n° { $batch } » (`payment-batches-invoice-in-batch`) : 4280 + 1 = **4281**, relevé par la garde (`expected 4281 to be 4280`).
	// Branche commune de l'Epic 96 : les deux côtés gardés ; 4291 + 1 = **4292**.
	// Story 96-10 (#1880) : les deux clés de l'avis « facture dans un lot Créé » (`supplier-invoices-pay-in-batch`, `…-link`) : 4280 + 2 = **4282**, relevé par la garde (`expected 4282 to be 4280`).
	// Branche commune de l'Epic 96 : les deux côtés gardés ; 4292 + 2 = **4294**.
	// Intégration de la release du 2026-12-11, Epic 96 : les deux côtés gardés ; 4290 + 15 = **4305**.
	// Reprise de main (v0.25.1) dans l'Epic 94 (2026-12-07) : les deux côtés gardés ; 4279 + 9 = **4288**, confirmé par la garde.
	// Intégration de la release du 2026-12-11, Epic 94 : les deux côtés gardés ; 4305 + 9 = **4314**.
	// Story 101-9a (#2050) : le seuil du compte d'arrondi (`settings-invoicing-rounding-threshold-label`, `-hint`, `-scale`, `-range`, `-required`) : 4315 + 5 = **4320**, relevé par la garde (`expected 4320 to be 4315`).
	// Story 101-9b (#2050) : la fenêtre *Régler des factures* (clés neuves dont `-button-hint`, `-account-proposed`, `-loss-*`, `-unconfirmed`, `-close`) : la garde compte des **sites** d'appel, non des clés ; quinze sites neufs, relevés par elle : 4320 + 15 = **4335** (`expected 4335 to be 4320`) ; revue de code P1 : un site de plus (la cause `fee-account` de la fenêtre, repli de `-block-unreadable`) : **4336** ; revue de code P2 (H1, décision de Guy du 2026-12-13) : la cause `fee-account` retirée, son site avec elle : **4335** (`expected 4335 to be 4336`).
	// Story 101-9c (#2050) : la liste des propositions à écart — `proposal-gap.ts` (mention, ligne traitée), `GapTreatmentPanel.svelte` (panneau) et `ReconciliationProposals.svelte` (marque, boutons, phrase de blocage, bilan des soldes) : vingt-trois sites neufs, relevés par la garde : 4335 + 23 = **4358** (`expected 4358 to be 4335`) ; la phrase de blocage scindée en deux clés plates (`-one`, `-other` : le dictionnaire du frontend ne résout pas un sélecteur Fluent) : un site de plus, **4359** (`expected 4359 to be 4358`) ; revue de code P1 (H1) : la phrase « le reste dû a changé » (`amountChangedText`, `group-settlement.ts`, clé `reconciliation-group-loss-amount-changed`), un site neuf : **4360** (`expected 4360 to be 4359`).
	// Story 99-1 (#1370) : le conflit de version d'un contact — onze clés neuves (`contact-conflict-will-replace`,
	// `-merged`, `-reloaded`, `-reload-failed`, `-type-changed`, `-already-saved`, `-reload`, `-yes`, `-no`, `-days-one`,
	// `-days`) et six sites de clés déjà comptées ailleurs (`contact-type-personne`/`-entreprise`, les trois civilités,
	// `contact-form-language-inherited`, lus pour l'affichage des valeurs relues) : 4314 + 17 = 4331, puis +1 (revue P1, L3 : `error-unexpected` du refus d'un envoi périmé) = **4332**, relevé par la garde.
	// Story 98-4 (#1974, #1976) : **4314 → 4317**, relevé par la garde — `supplier-invoices-col-actions`,
	// `supplier-invoices-view-aria`, et `invoice-delete-button` sur chaque ligne de la liste des factures.
	// Fusion de la 98-4 dans la 99-3 (étape 0) : les deux côtés gardés ; 4332 + 3 = **4335**, confirmé par la garde.
	// Story 99-3 (#1584) : **4335 → 4335** (inchangé, confirmé par la garde) — trois sites retirés (`supplier-invoices-show-cancelled`,
	// `-filter-status`, `-filter-show-all`), trois neufs (`supplier-invoices-status-filter-legend`, `-status-reset`, `-empty-filtered-several`).
	// Story 99-4 (#1984) : +5 = **4340**, relevé par la garde — le contrôle « Paiement » de la
	// liste des factures clients : `invoice-payment-filter-label` et les quatre options
	// `due-dates-filter-all`, `-unpaid`, `-overdue`, `-paid` (appels littéraux, déjà comptés
	// ailleurs par l'échéancier sous forme composée, que le moissonneur ne résout pas).
	// Fusion de la 99-4 dans l'epic 99 : les deux côtés gardés ; 4335 (99-3, neutre) + 5 = **4340**.
	// Fusion de l'Epic 99 dans l'Epic 101 (2026-12-14) : les deux côtés gardés ; base commune 4314, +46 (Epic 101) +26 (Epic 99) = **4386**, à confirmer par la garde.
	// Story 2067a : 4315 + 5 (l'interrupteur, la durée et son aide, de `SessionIdleSection`).
	// Story fix-2069 (#2069), revue P1 : les deux appels `i18nMsg` de `routes/(app)/users/+page.svelte`
	// (`users-password-too-short`, `users-password-blank`) : 4315 + 2 = **4317**, relevé par la garde.
	// Reprise de main dans la 2067a : 4315 + 2 + 5 = **4322**.
	// fix-2071 (#2071) : les deux compteurs du refus de suppression d'un niveau de rappel (`dunning-delete-blocked-templates`, `…-invoices`) : 4317 + 2 = **4319** après la reprise de main (fix-2069), recompté par la garde.
	// Reprise de main (fix-2071, fix-2082) dans la 2067a (2026-12-14) : les deux côtés gardés ; 4322 + 2 = **4324**.
	// Story 2067b (#2073) : + 2 (la case `login-remember-device` et sa phrase `login-remember-device-hint`, de `routes/login/+page.svelte`). Reprise de la 2067a (avec main) : 4322 + 2 = **4324**.
	// Reprise de la 2067a (avec main : fix-2071, fix-2082) dans la 2067b (2026-12-14) : 4324 + 2 (2067b) = **4326**.
	// Story tva1-3 (Epic TVA-1, 2026-12-04) : **4114 → 4198** (+ 84 : l'écran *Paramètres → TVA*,
	// ses libellés et la carte de *Paramètres*), relevé par la garde (« expected 4198 to be
	// 4114 ») ; `sitesNonResolus` et `relais` inchangés. À recompter à la fusion des stories de
	// l'epic. Périmètre : de la base de la branche (4114) à sa tête.
	// Reprise de l'Epic 81 (main v0.24.0, 81-1a, 81-2a) dans la branche de la 81-3 (2026-12-05) : les deux côtés
	// gardés, 4233 + 84 = **4317**, relevé par la garde.
	// Story tva1-1b (#394, AC-2) : **4114 → 4203** (+89 : l'écran *Codes TVA* — page, dialogue,
	// libellés, assistant de catégorie — et la carte de *Paramètres* ; l'assistant partagé remplace
	// `categoryLabel` de la page des taux, net zéro), relevé par la garde (« expected 4203 to be
	// 4114 »). Périmètre : de la base de la branche (`9149042c1`, 4114) au commit du code.
	// Reprise de l'Epic 81 (main v0.24.0, 81-1a, 81-2a, 81-3) dans la branche de la 81-1b
	// (2026-12-05) : les deux côtés gardés, 4317 + 89 = **4406**, relevé par la garde.
	// Story tva1-2b (#395, AC-5) : **4406 → 4409** (+3 : `InvoiceForm` −2 clés « désactivé »
	// retirées, +1 refus à la date ; chargeur daté +1, libellé « (non valide au …) » ;
	// assistant d'achat +1, phrase sans taux à la date ; page des articles +2, « (hors
	// vigueur) » et son refus), relevé par la garde (« expected 4409 to be 4406 »). Périmètre :
	// de la base de la branche (`da489fe9c`, 4406) au commit du code.
	// Story 81-5b (#396, AC-3) : **4409 → 4414** (+5 : `AccountVatDefaultField` +3 — libellé,
	// *Aucun*, phrase du compte de TVA ; `GeneralLedgerView` +1, branche `vat` de `columnLabel` ;
	// `JournalReportView` +1, nom de la cellule du code), relevé par la garde (« expected 4414 to
	// be 4409 »). Périmètre : de la base de la branche (`c5c545b94`, 4409) au commit du code.
	// Story 88-1a (gel de compte) : **4114 → 4147** (+33 : le dialogue de pose +13, celui de la levée +11,
	// la page du plan comptable +9 — deux marques, deux libellés d'action en `aria-label` et `title`, deux
	// confirmations, l'erreur inattendue), relevé par la garde (« expected 4147 to be 4114 ») ;
	// `sitesNonResolus` inchangé.
	// Remédiation de la revue de code P1 de la 88-1a : **4147 → 4150** (+3 : la phrase de date hors
	// limites, deux fois au dialogue de pose — un champ chacun — et une fois au dialogue de la levée),
	// relevé par la garde (« expected 4150 to be 4147 ») ; `sitesNonResolus` inchangé.
	// Story 88-1b : **4150 → 4153** (+3 : le refus `ACCOUNT_FROZEN` d'un lot, avec et sans
	// compte nommé, dans `failed-proposal-label.ts`, et la prévision du délettrage d'un groupe
	// gelé dans `open-items-labels.ts`), relevé par la garde (« expected 4153 to be 4150 ») ;
	// `sitesNonResolus` inchangé. Revue de code P1 de 88-1b : **4153 → 4154** (+1 : le refus
	// `ACCOUNT_FROZEN` du repassage en brouillon d'une facture fournisseur), relevé par la garde
	// (« expected 4154 to be 4153 »).
	// Reprise de `main` (a3edf190c) par l'Epic 88 (2026-12-05) : les deux côtés gardés ; 4233 (main) + 40
	// (Epic 88 : 4114 → 4154) = **4273**, à confirmer par la garde.
	// Story 88-2 : **4273 → 4284** (+11 : le motif `ACCOUNT_FROZEN_FULL` de
	// `blocker-messages.ts`, les neuf phrases des gels de `edit-permission-messages.ts` —
	// six causes, deux « ce qui reste permis », « Aussi : » — et l'explication du formulaire
	// sous gel des montants, `JournalEntryForm.svelte`), relevé par la garde (« expected 4284
	// to be 4273 ») ; `sitesNonResolus` inchangé.
	// Fusion de l'Epic 88 dans epic/82-saisie-recodage (2026-12-05) : les deux côtés gardés ;
	// 4414 (Epic 81) + 51 (Epic 88 : 4233 → 4284) = **4465**, à confirmer par la garde ;
	// `sitesNonResolus` **32** (celui de l'Epic 81, l'Epic 88 n'en ajoute aucun).
	// Story 81-1c (AC-13, AC-14) : **4414 → 4416** (+2 : `formBoxDisplay` — chiffre déduit du
	// jour et chiffre déduit sans valeur — et `codeDescription` dans `vat-codes-labels.ts`, le
	// site « selon le taux » de la page des codes passant à `formBoxDisplay`), relevé par la garde
	// (« expected 4416 to be 4414 »). Périmètre : de la base de la branche (l'epic après la fusion
	// de 81-4b et 81-5b, 4414) au commit du code.
	// Fusion de la 81-1c dans epic/82-saisie-recodage (2026-12-05) : les deux côtés gardés ;
	// 4465 + 2 (81-1c : 4414 → 4416) = **4467**, à confirmer par la garde ; `sitesNonResolus`
	// **33** (celui de la 81-1c).
	// Story 81-1d (AC-6) : **4416 → 4430** (+14 : `vat-code-select.ts` +12 — six gabarits d'option,
	// « Aucune », « (inactif) », « (hors méthode) », « Selon compte », « Selon compte, équivalent »,
	// « (défaut du compte) » ; `VatCodeSelect.svelte` +5 — « Aucune », « Autres codes… », « Masquer
	// les autres codes », « Aucun code ne correspond », texte d'aide ; `AccountVatDefaultField` −1,
	// *Aucun* retiré ; `VatCodeDialog` −2, « Aucune » et « (inactif) » des `<select>` retirés),
	// relevé par la garde (« expected 4430 to be 4416 »). Périmètre : de la base de la branche
	// (`27d124020`, 4416) au commit du code.
	// Fusion de la 81-1d dans epic/82-saisie-recodage (2026-12-05) : 4467 + 14 (81-1d : 4416 → 4430) = **4481**.
	// Story 82-3a (AC-7) : **4481 → 4518** (+37 : la page « Codes TVA par défaut » et ses messages,
	// le bouton du plan comptable), relevé par la garde (« expected 4518 to be 4481 »). Périmètre :
	// de la base de la branche (`eeb4bc518`, 4481) au commit du code ; à recompter après la fusion.
	// Revue de code P1 de la 82-3a : **4518 → 4520** (+2 : le message d'échec de la liste des codes
	// et « Chargement… » de la proposition en vol, `vat-defaults/+page.svelte`), relevé par la garde
	// (« expected 4520 to be 4518 »).
	// Story 81-6 (AC-6) : **4430 → 4427** (−3 : les trois appels littéraux `vat-settings-method-…`
	// de `methodLabel`, `vat-settings-labels.ts`, retirés ; le gabarit `vat-codes-method-` de
	// `vat-codes-labels.ts` remplacé par le gabarit `vat-method-` de l'assistant partagé
	// `vat-method-label.ts`, net zéro), relevé par la garde (« expected 4427 to be 4430 »).
	// Périmètre : de la base de la branche (l'epic après la fusion de 81-1c et 81-1d, 4430) au
	// commit du code.
	// Story 81-5a (AC-11) : **4430 → 4450** sur sa branche (+20 : `JournalEntryForm.svelte` +16 — en-tête et nom
	// accessible du sélecteur de ligne, phrase du compte différé, base déclarée et son avis, TVA
	// attendue sans ligne, bouton « Ajouter la ligne de TVA », écart, quatre avis (illisibles,
	// année non réglée, non assujettie, TDFN), rôle de TVA absent (deux), ligne sans code, phrase
	// sans taux à la date ; `vat-entry-warnings.ts` +1, le gabarit des avertissements ; fiche
	// `[id]/+page.svelte` +3 — en-tête, rôle « TVA », base déclarée), relevé par la garde
	// (« expected 4450 to be 4430 »). Périmètre : de la base de la branche (l'epic après la
	// fusion de 81-1c et 81-1d, 4430) au commit du code. Après la fusion de 81-6 (4427) :
	// 4427 + 20 = **4447**, relevé par la garde.
	// Côté epic/tva-3-xml (Epic 83) : Story 83-4a (AC-16) : **4447 → 4449** (+2 :
	// `formBoxDisplay` d'une acquisition, `vat-codes-form-box-acquisition` et `…-by-rate`), relevé
	// par la garde (« expected 4449 to be 4447 »).
	// Fusion de epic/tva-1-codes (81-5a, 81-6) dans epic/82-saisie-recodage (2026-12-06) : depuis la
	// base commune (4430), +90 côté 82 (4520) et +17 côté TVA-1 (4447) : 4430 + 90 + 17 = **4537**,
	// à confirmer par la garde.
	// Story 82-1b (AC-7) : **4552**, relevé par la garde (« expected 4552 to be 4537 ») sur sa branche,
	// après reprise de l'epic à `554326e1e` — l'ancien assistant d'achat et ses sites `vat-purchase-*`
	// retirés, `VatAssistant.svelte` et `vat-assistant.ts` ajoutés (23 clés neuves, les deux messages
	// de lecture réemployés sous le montant et sous la TVA facturée). La part de la base (4537, « à
	// confirmer ») n'a pas été remesurée séparément.
	// Story 82-1b, revue de code P1 (L-1) : **4553**, relevé par la garde (« expected 4553 to be
	// 4552 ») — un site neuf, le motif « saisissez le cours » du bouton de l'assistant
	// (`journal-entries-vat-assistant-fx-rate-missing`, vingt-quatrième clé de la story).
	// Story 82-2b (AC-1) : **4537 → 4570** (+33 : `LineAttributesDialog.svelte` +30 — titre,
	// introduction, phrases des verdicts et de la pièce, avis des comptes et des codes, libellés des
	// champs, débit et crédit, groupe, rôle « TVA », base déclarée, avertissement d'accusé, refus,
	// boutons ; fiche `[id]/+page.svelte` +2 — bouton « Modifier les attributs » et message
	// d'enregistrement ; `edit-permission-messages.ts` +1 — la phrase `remaining` du bouton), relevé
	// par la garde (« expected 4570 to be 4537 »). Périmètre : de la base de la branche
	// (`7ec063969`, 4537) au commit du code, l'epic repris (`554326e1e`, aucun site du frontend).
	// Fusion de 82-2b dans epic/82-saisie-recodage (2026-12-07) : 4537 + 16 (82-1b) + 33 (82-2b) = **4586**.
	// Story 82-5b (AC-5) : **4601** sur sa branche, relevé par la garde (« expected 4601 to be
	// 4553 ») — 48 sites neufs, un par clé : 24 `provider-vat-*` (`vat-proposal.ts`,
	// `VatAcceptWarnings.svelte`) et 24 `reconciliation-failed-vat-*` (`failed-proposal-label.ts`) ;
	// la réécriture de `reconciliation-cancel-confirm-vat` ne change pas son site. Reprise de
	// l'epic (82-2b, 82-3b) : 4586 + 48 = **4634**, relevé par la garde. Revue de code P1 de 82-5b
	// (M1) : **4636**, relevé par la garde (« expected 4636 to be 4634 ») — deux sites neufs,
	// `provider-vat-proposed-input-tax-no-amount` et `-no-amount-not-offered` (`vat-proposal.ts`).
	// Story 82-3c (AC-8) : **4626**, relevé par la garde (« expected 4626 to be 4553 ») sur sa
	// branche, à `c700434bd` de l'epic : +73 sites, l'écran du recodage (feature `vat-recoding`, dont
	// trois sites de gabarit), le bouton de la liste des écritures et le lien de Paramètres → TVA.
	// Reprise de l'epic (82-2b) dans la branche de 82-3c (2026-12-06) : **4659**, relevé par la garde
	// après la fusion (4586 de l'epic + 73 de la 82-3c).
	// Story 82-3c, revue de code P1 (L4) : **4658**, relevé par la garde (« expected 4658 to be
	// 4659 ») — la ligne d'un refus et le bouton du rejeu deviennent des libellés du compte rendu,
	// fournis par l'onglet : trois sites retirés de `VatRecodingReport.svelte`, deux ajoutés à
	// `VatRecodingLinesTab.svelte`.
	// Fusion de 82-3c dans epic/82-saisie-recodage (2026-12-07) : 4586 + 50 (82-5b) + 72 (82-3c) = **4708**, à confirmer par la garde.
	// Story 82-6 (AC-4) : **4714**, relevé par la garde (« expected 4714 to be 4708 ») — six sites
	// neufs : trois avis du statut d'une proposition non choisie et l'avis « la liste se charge »
	// (`vat-proposal.ts`), deux avis d'une TVA facturée masquée (`VatAssistant.svelte`).
	// Story 82-4b (AC-6) : **4746** sur sa branche, relevé par la garde (« expected 4746 to be
	// 4708 ») à `5aef1ff9c` de l'epic : +38 sites — l'onglet de l'appariement (`VatPairingTab.svelte`
	// 14, `VatPairingEntry.svelte` 20, `vat-pairing.ts` 2, dont le site de gabarit des raisons),
	// la ligne d'onglet de la coque (1) et le lien de la raison `VAT_LINE_TO_PAIR` (1) ; la note
	// de 82-3c déplacée dans son constructeur de phrase ne change pas son site.
	// Fusion de 82-4b dans epic/82-saisie-recodage (2026-12-07) : 4708 + 6 (82-6) + 38 (82-4b) = **4752**, à confirmer par la garde.
	// Côté `main` (v0.25.0), de la base commune (4233) : Story 89-1 (#1873, #1913) — la fiche et la
	// liste des lots, le dialogue à case et la consigne de la fiche d'une facture fournisseur, puis
	// ses revues P1 à P3 : **4271** sur sa branche ; Story 89-7 (#1854) : +3 dans
	// `products/+page.svelte` (`product-form-vat-choose`, `product-form-vat-disabled-help`,
	// `product-list-vat-disabled-badge`) ; Story 89-8 (#1938) : +3 dans `AccountAutocomplete.svelte`
	// (`account-autocomplete-load-failed`, `-value-kept`, `-retry`) ; Story 90-1 (#1874) : +2
	// (`invoice-form-total-ht`, `credit-notes-col-total-ttc`) ; **4279** sur `main`.
	// Fusion de `main` (v0.25.0) dans epic/82-saisie-recodage (2026-12-07) : les deux côtés gardés,
	// moins les deux sites « (hors vigueur) » de la page des articles (tva1-2b), que la présentation
	// de la 89-7 remplace : 4752 + 46 − 2 = **4796**, relevé par la garde (« expected 4796 to be
	// 4752 », Vitest complet du 2026-12-07).
	// Fusion de epic/82-saisie-recodage (4796) dans epic/tva-3-xml (4568) (Epic 83, 2026-12-08) : les
	// deux côtés gardés, puis le lien de la concordance vers le recodage (83-3b L7, +1,
	// `vat-form-concordance-uncoded-link`) : **4918**, relevé par la garde après la fusion (« expected
	// 4918 to be 4917 », 4917 = 4796 + 121, la part de l'Epic 83 depuis 4447), non additionné de
	// confiance.
	// Fusion de la v0.26.0 (`e2a8c9f53`) dans la release des Epics 81 à 83 : **4953**, relevé par la
	// garde (« expected 4953 to be 4918 »), après les reprises (pastille, en-têtes de page, deux-points
	// dans les clés) ; `sitesNonResolus` 33 inchangé.
	// Fusion de la PR #1997 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 4326 (main) et
	// 4953 (PR #1997) ; **4965**, relevé par la garde (vitest ciblé, 2026-12-17).
	// Fusion de epic/82-saisie-recodage dans epic/tva-4-depots (kickoff de l'Epic 84, 2026-12-07) :
	// les deux côtés gardés, **4798**, relevé par la garde.
	// Côté epic/tva-3-xml (Epic 83), depuis 4449 :
	// Story 83-2b (AC-12) : **4449 → 4517** (+68 : `VatFormScreen.svelte` +35, `VatFormLinesTable.svelte`
	// +17, `vat-form-labels.ts` +6 — dont les quatre gabarits —, `VatFormBoxDetail.svelte` +3,
	// `VatFormWarnings.svelte` +3, `VatFormUncounted.svelte` +3, page `/vat` +1 ; l'entrée de menu passe
	// par `i18nKey`, `FAMILLES_RESOLUES['nav-']`), relevé par la garde (« expected 4517 to be 4449 »),
	// ventilé par `grep -o "i18nMsg("`. Périmètre : de la base de la branche (`b98f13f9b`, 4449) au
	// commit du code.
	// Story 83-3b (AC-12) : **4517 → 4574** (+57 : `VatConcordanceSection.svelte` +31,
	// `VatFormNonDeductible.svelte` +12, `VatFormCorrections.svelte` +7, `vat-concordance-labels.ts` +4
	// — dont les trois gabarits —, `VatFormWarningDetail.svelte` +3), relevé par la garde (« expected 4574
	// to be 4517 »), ventilé par `grep -o "i18nMsg("`. Périmètre : de la base de la branche (`77f313f78`,
	// 4517) au commit du code.
	// Revue de code P1 de 83-3b (L2) : **4574 → 4575** (+1 : `VatFormWarningDetail.svelte`, variante
	// sans taux attendu), ventilé par `grep -o "i18nMsg("`.
	// Story 83-5b (AC-13, 2026-12-07) : **4517 → 4524** (+7 : `VatFormXmlExport.svelte` — case et aide
	// du décompte rectificatif, bouton XML, raison de l'inactivité, titre du compte rendu, message
	// générique d'un message omis, renvoi aux lignes non comptées), relevé par la garde (« expected
	// 4524 to be 4517 »), sur sa propre branche. Périmètre : de la base de la branche (`77f313f78`,
	// 4517) au commit du code.
	// Fusion de 83-5b dans l'epic (après 83-3b, 4575) : **4582**, relevé par la garde après la
	// fusion (« expected 4582 to be +0 »), non additionné — il égale 4575 + 7.
	// Fusion de epic/tva-3-xml (83-5b) dans epic/tva-4-depots (2026-12-08) : les deux côtés
	// gardés, **4931**, relevé par la garde (« expected 4931 to be +0 »).
	// Story 84-2 (AC-10, AC-12) : +7 — `edit-permission-messages.ts` (la cause renommée
	// `…-vat-return-frozen` remplace `…-vat-return-filed`, + `…-vat-period-filed`,
	// + `…-remaining-other-attributes`, + un second site de `…-remaining-read-only`) et
	// `failed-proposal-label.ts` (les quatre `reconciliation-failed-vat-*`) : 4798 → 4805 sur sa
	// branche. Fusion de 84-2 dans epic/tva-4-depots : **4938**, relevé par la garde après la
	// fusion. Story 84-3a : aucun site neuf ; fusion dans l'epic relevée par la garde.
	// Story 84-3b (AC-12, 2026-12-09) : **4938 → 5019** — les sites `vat-returns-*` du dossier
	// `vat-returns/` et `journal-entries-form-vat-frozen(-no-cause)` du formulaire d'écriture ;
	// l'extraction de `VatFormFigures.svelte` et de `VatXmlReport.svelte` déplace des sites sans en
	// ajouter. Relevé par la garde (« expected 5019 to be 4938 »), sur la branche de la story.
	// Revue de code P1 de 84-3b : **5021** (+2 : `vat-returns-stale-reason-other`,
	// `vat-returns-prepare-form-error`), relevé par la garde (« expected 5021 to be 5019 »).
	// Fusion de story/84-3b dans story/84-5 (2026-12-09) : relevé par la garde après la fusion.
	// Story 84-5 (AC-25, 2026-12-09) : **5021 → 5104** sur sa branche, relevé par la garde
	// (« expected 5104 to be 5021 ») — `VatAnnualReconciliation.svelte` +61, `vat-annual.ts` +21,
	// `vat-returns-labels.ts` +1 (`vat-returns-notice-period-reopened`).
	// Story 84-4a : aucun site frontend neuf ; fusion de 84-3b dans l'epic relevée par la garde.
	// Story 84-4b (AC-17, 2026-12-09) : **5021 → 5087** — les sites `vat-returns-*` du dialogue de
	// réouverture, de l'écart, de l'historique, des notices et de la vue d'une version,
	// `journal-entries-freeze-vat-return-*` de la fiche d'écriture. Relevé par la garde
	// (« expected 5087 to be 5021 »), sur la branche de la story ; aucun site de gabarit neuf.
	// Revue de code P1 de 84-4b : **5090** (+3 : `vat-returns-reopen-description`,
	// `vat-returns-delta-sign-change`, `vat-returns-stale-later-correction`), relevé par la garde
	// (« expected 5090 to be 5087 »).
	// Fusion de epic/tva-4-depots (84-4b) dans story/84-5 (2026-12-09) : relevé par la garde après
	// la fusion (5173).
	// Côté release des Epics 81 à 83 : Story 83-6 (AC-2) −14 (la vue de l'onglet TVA des Rapports,
	// l'ancien rapport par taux, supprimée) ; fusion de l'Epic 82 dans l'Epic 83, puis le lien
	// `vat-form-concordance-uncoded-link` (83-3b L7) : 4918 ; fusion de la v0.26.0 : 4953.
	// Fusion de release/tva-81-83 (v0.26.0) dans epic/tva-4-depots (2026-12-10) : les deux côtés
	// gardés, **5195**, relevé par la garde (« expected 5195 to be 5173 »), non additionné.
	// Revue du code d'intégration (M1) : **5196** (+1 : `journal-entries-freeze-remaining-other-attributes`
	// dans `JournalEntryForm.svelte`, sous gel des montants et de TVA), relevé par la garde.
	// Passe ciblée PI2 (MEDIUM-1) : **5197** (+1 : `journal-entries-freeze-remaining-read-only`
	// dans `JournalEntryForm.svelte`, sous gel complet d'un compte), relevé par la garde.
	// Story 84-6b (AC-13, 2026-12-09) : **5173 → 5201** sur sa branche, relevé par la garde
	// (« expected 5201 to be 5173 ») — `VatReturnDocumentsPanel.svelte` +26,
	// `vat-return-documents.ts` +2 (les deux sites de gabarit).
	// Revue de code P1 de 84-6b : **5203** (+2 : `vat-returns-documents-file-chosen`,
	// `vat-returns-documents-retry`), relevé par la garde (« expected 5203 to be 5201 »).
	// Fusion de epic/tva-4-depots (84-6a, release v0.26.0) dans story/84-6b (2026-12-10) : les deux
	// côtés gardés, **5226** (5196 + les 30 sites de 84-6b), relevé par la garde (« expected 5226 to
	// be 5196 »), non additionné.
	// Fusion de 84-6b dans l'epic (après la PI2) : 5197 + 30 = **5227**, à relever par la garde.
	// Story 84-7 : **5229** (`vat-returns-notice-correction-draft-orphaned`,
	// `vat-returns-notice-draft-link`), relevé par la garde (« expected 5229 to be 5227 »).
	// Fusion de la PR #2157 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 4965 et
	// 5229 (PR #2157) ; **5241** (5229 + les 12 sites de main), relevé par la garde (vitest ciblé).
	// Fusion de `main` (v0.26.1 et deux PR, `0ebc8d919`) dans epic/tva-4b-comptabiliser
	// (2026-12-12) : les deux côtés gardés ; `main` passe de 4314 à 4315 (+1 :
	// `demo-reset-not-enabled`, `DemoBanner.svelte`, #1961) — **5230**, relevé par la garde.
	// Story tva4b-5 (AC-15, 2026-12-12) : **5315**, relevé par la garde (« expected 5315 to be
	// 5230 ») — les panneaux de comptabilisation et de paiement, leurs deux dialogues et les
	// libellés de `vat-returns-labels.ts` (69 clés neuves, plus les sites des clés réemployées).
	// Story tva4b-6 (AC-15, 2026-12-13) : **5374**, relevé par la garde (« expected 5374 to be
	// 5315 ») — le paiement d'un décompte au rapprochement (`vat-liability-label.ts`, la ligne, le
	// bilan, sept refus de `failed-proposal-label.ts`), la fiche de l'écriture de décompte, ses
	// justificatifs, la concordance et les postes ouverts : 59 sites = 51 clés neuves (quatre
	// catalogues, un site chacune) + 4 sites de clés réemployées de sœurs
	// (`error-vat-return-not-found`, `error-vat-settlement-account-missing`,
	// `vat-returns-annual-title`, `journal-entries-reverse-blocked-vat-return`) + 4 en-têtes de
	// colonne de la concordance réemployés par le bloc des écritures écartées.
	// Revue de code P1 de tva4b-6 (2026-12-13) : **5380**, relevé par la garde (« expected 5380 to
	// be 5374 ») — six clés neuves, un site chacune : la ligne au montant seul sans référence, le
	// décompte non comptabilisé (phrase et lien) de la ligne et du panneau de paiement, la candidate
	// incomplète.
	// Fusion de la PR #2158 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 5241 et
	// 5380 (PR #2158, qui avait repris main à 0ebc8d919) ; **5391** (5380 + 11 sites de main venus
	// depuis), relevé par la garde (vitest ciblé).
	// Story 107-2 (#1891) : 4326 + 3 clés neuves − 1 retirée (`journal-entries-fx-amount-label`) = **4328**, recomptée par la garde.
	// Fusion de l'Epic 107 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 5391 + 2 (107-2)
	// = **5393**, relevé par la garde (vitest ciblé).
	// Reprise de main (2067a, 2067b, fix-2069, fix-2071) dans l'Epic 101 (2026-12-15) : les deux côtés gardés ; base commune 4315, 4386 + (4326 − 4315) = **4397**, à confirmer par la garde.
	// Story 98-5 (#1977) : **4317 → 4323**, relevé par la garde — les six clés neuves (`projects-err-code-too-long`,
	// `projects-err-name-too-long`, `projects-err-dates`, `projects-help-code`, `projects-help-name`,
	// `common-optional`) ; les deux messages « requis » ont changé de fichier (`project-form.ts`), non de nombre.
	// Story 98-7 (#1893) : **4317 → 4320**, relevé par la garde (`expected 4320 to be 4319`) —
	// `common-close` et `common-error-label` au `<Toaster>` de `routes/+layout.svelte` (+2), et
	// `common-error-label` dans l'alerte du dialogue d'archivage de `routes/(app)/accounts` (+1).
	// Fusion de la 98-7 dans l'Epic 100 (2026-12-11) : les deux côtés gardés ; 4317 + 6 + 3 = **4326**, recompté par la garde.
	// Story 100-1 (#2056) : **4326 → 4332**, relevé par la garde (`expected 4332 to be 4326`) — six sites dans
	// `routes/(app)/accounts` : `accounts-print-include-archived`, `accounts-print-pdf-button`,
	// `accounts-export-csv-button`, `accounts-export-error`, et `reports-export-loading` aux deux boutons.
	// Story 98-6 (#1978) : **4326 → 4331**, relevé par la garde (`expected 4331 to be 4326`) — `date-input-placeholder`
	// au composant `DateInput` (+1), `common-err-date-format` à `project-form.ts` (Début et Fin, +2) et aux deux
	// filtres de la page des Factures (+2).
	// Fusion de la 98-6 dans l'Epic 100 (2026-12-12) : les deux côtés gardés ; 4326 + 6 + 5 = **4337**, recompté par la garde.
	// Story 98-8 (#2060, #2061, #2062) : **4337 → 4343**, relevé par la garde (`expected 4343 to be 4337`) —
	// `common-actions` (échéancier, Avoirs, lots : +3), `credit-notes-view-aria` et `payment-batches-view-aria` (+2),
	// `common-loading` aux Avoirs (+1).
	// Fusion de l'Epic 100 dans l'Epic 101 (2026-12-15) : les deux côtés gardés ; base commune 4314, Epic 100 +29 (dont +3 de la 98-4, déjà contenue dans l'Epic 101 par l'Epic 99) : 4397 + 26 = **4423**, confirmé par la garde.
	// Story 101-3 (#1987) : **4423 → 4427**, relevé par la garde (`expected 4427 to be 4423`) — `invoice-list-load-error`
	// et `supplier-invoices-load-error` (repli de `errorMessageOf`), `invoice-list-retry` et `supplier-invoices-retry` (+4).
	// Fusion de la 101-2 (#1986, `invoice-edit-forbidden` retirée, −2 sites) dans l'Epic 101 : **4427 → 4425**.
	// Fusion de l'Epic 101 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 5393 + (4425 − 4326) = **5492**, à confirmer par la garde.
	// Story 105-2 (#2122, #2123, #2121) : **4425 → 4429**, relevé par la garde (`expected 4429 to be 4425`) —
	// six sites neufs (message et bouton des contacts, des produits, des utilisateurs), moins les deux appels
	// `error-unexpected` retirés de `loadContacts` et `loadProducts` (+6 −2 = +4).
	// Story 105-3 (#2119, #2120, #2127, #2124) : **4429 → 4434**, relevé par la garde (`expected 4434 to be 4429`) —
	// huit sites neufs (message et bouton des écritures, du plan, des groupes, des exercices), moins les trois appels
	// `error-unexpected` retirés de `loadAccounts` (plan, groupes) et de `loadFiscalYears` (+8 −3 = +5).
	// Story 105-4 (#2117, #2118, #2129, #2130, #2131) : **4429 → 4439**, relevé par la garde (`expected 4439 to be 4429`) —
	// dix sites neufs (message et bouton de l'échéancier, des rappels, des avoirs, des lots de paiement, des documents à traiter).
	// Fusion de la 105-4 dans l'Epic 105 (2026-12-17), qui porte la 105-3 : 4429 + 5 (105-3) + 10 (105-4) = **4444**, à confirmer par la garde.
	// Story 105-5 (#2125, #2128, #2126) : **4444 → 4452**, relevé par la garde (`expected 4452 to be 4444`) —
	// message et bouton de la réconciliation (+2), de l'avis des comptes et de celui des imports précédents de
	// l'import bancaire (+4) avec un second `common-loading` (+1), des Paramètres (+2), moins `settings-no-company`
	// retirée (−1) : +8.
	// Fusion de l'Epic 105 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 5492 + (4452 − 4425) = **5519**, à confirmer par la garde.
	// Story 106-5 (#1369) : **4327 → 4334** (+7 : les six clés `projects-conflict-*` de `settings/projects/+page.svelte`
	// — `will-replace`, `merged`, `already-saved`, `reload-failed`, `reloaded`, `parent-missing` — et un second site
	// d'appel de `projects-parent-none`, le libellé de l'option vide du parent pour l'avis), relevé par la garde
	// (`expected 4334 to be 4327`). À recompter depuis la source à la fusion avec la 106-4 et l'Epic 101.
	// Fusion de la 106-5 dans l'Epic 106 (2026-12-16), qui porte la 106-4 (+2, 4327 → 4329) : 4327 + 2 + 7 = **4336**.
	// Story 106-1 (#2049) : + 13 (le bandeau des numéros de client à corriger : 3 ; sa page de liste : 10), recomptés par la garde : 4327 + 13 = **4340**.
	// Fusion de la 106-1 dans l'Epic 106 (2026-12-16), qui porte les 106-4 et 106-5 : 4336 + 13 = **4349**.
	// Story 106-6 (#950) : **4336 → 4337** (+1 : `statusMessage` d'`api-client.ts` porte deux appels littéraux,
	// `error-unprocessable` et `error-server-status`, au lieu d'un), relevé par la garde (`expected 4337 to be 4336`).
	// Fusion de la 106-6 dans l'Epic 106 (2026-12-17), qui porte les 106-1, 106-2, 106-4 et 106-5 : 4349 + 1 = **4350**, à confirmer par la garde.
	// Fusion de l'Epic 106 dans release/2026-12-18 (2026-12-17) : les deux côtés gardés ; 5519 + (4350 − 4326) = **5543**, confirmé par la garde.
	// Remédiation M3 (lots de paiement, avis d'échec de changement de page) : deux sites de plus (`payment-batches-load-error`, `payment-batches-retry`), 5543 + 2 = **5545**, confirmé par la garde.
	// Reprise de `main` (v0.26.1 et suivantes, tête 81a90d2a5) dans epic/tva-5-documents
	// (2026-12-12) : bloc de la branche gardé, `main` 4314 → 4315 (`demo-reset-not-enabled`) ;
	// **5230**, confirmé par la garde après la fusion (Vitest complet, 508 fichiers, 8928 tests).
	// Story 85-4b : **5256**, relevé par la garde (« expected 5256 to be 5230 ») — colonne et
	// proposition du formulaire de facture, pied commun, avertissements, fiche, panneaux de
	// l'article et du contact, numéro TVA, type de prix ; « Total HT » retiré.
	// Revue de code P1 de 85-4b : **5257**, relevé par la garde (« expected 5257 to be 5256 ») —
	// `invoices-footer-total-estimated` (L8).
	// Story 85-7b : **5320**, relevé par la garde (« expected 5320 to be 5256 ») — ligne codée de la
	// facture fournisseur, bascule HT / TTC, totaux, fiche codée et refus de validation ; **5321**
	// au gate final (libellé de la colonne *Code TVA* de la ligne), relevé par la garde. Fusion de la
	// tête de l'epic (85-4b remédiée, `ad7b04a40`) : les deux côtés gardés, recompté par la garde.
	// Story 85-5 : **5261**, relevé par la garde (« expected 5261 to be 5257 ») — phrase du code
	// TVA des dialogues de l'avoir et du solde, colonne *Code TVA* de la fiche de l'avoir, TVA
	// corrigée d'une part de solde.
	// Revue de code P3 de 85-5 : **5265**, relevé par la garde (« expected 5265 to be 5261 ») —
	// motif `VAT_PERIOD_FILED` de l'annulation : règlement, période nommée, rapprochement,
	// facture fournisseur.
	// Fusion de 85-5 dans l'epic (85-7b et 85-4b déjà présentes) : les deux côtés gardés, recompté
	// par la garde : **5330** (« expected 5330 to be 0 »).
	// Story 85-6b2 : **5340**, relevé par la garde (« expected 5340 to be 5330 ») — la case
	// d'autoliquidation du formulaire (libellé, note, lien), la ligne de la fiche (libellé, oui,
	// oui (proposée), non), la case et l'aide du dialogue des codes, la ligne de la liste.
	// Story 86-2 : 5340 → **5469**, relevé par la garde (« expected 5469 to be 5340 ») — la section
	// des activités TVA (liste, fenêtre, confirmations, panneaux du taux et de la proposition,
	// compte rendu), le champ et la colonne *Activité* des codes, le libellé d'un code d'activité
	// au sélecteur et les erreurs du code d'activité.
	// Revue de code P1 de 86-2 : **5471**, relevé par la garde (« expected 5471 to be 5469 ») — le
	// signal des activités non chargées (sélecteur et libellé en lecture seule) ; le « Fermer » de la
	// proposition vide remplace un « Annuler » (un site pour un site, net zéro).
	// Correctif d'intégration de 86-2 : **5475**, relevé par la garde (« expected 5475 to be 5471 »)
	// — les lignes « codes restreints » et « anciens codes désactivés » du compte rendu du jeu
	// suisse, chacune son titre et son « aucun ».
	// Reprise de l'Epic 85 (8a8c82df6) dans epic/tva-7-recu, après l'Epic 104 : les deux côtés
	// gardés, recompté par la garde : **5490** (« expected 5490 to be 0 »).
	// Story 87-4 : **5548**, relevé par la garde (« expected 5548 to be 5490 ») — l'écran de
	// l'échéancier (colonnes, sept statuts, intérêt, acomptes, seuil) et son entrée de menu ; puis
	// **5545** (« expected 5545 to be 5548 ») : les trois phrases du retard de paiement, écrites
	// deux fois (panneau Paiement et échéancier), réunies dans `vatPaymentOverduePhrase` ;
	// revue de code P1 de 87-4 : **5551** (« expected 5551 to be 5545 ») — société non inscrite,
	// corrections vides, « Réessayer », sens du montant, colonne Montant des périodes.
	// Story 87-1b : **5568**, relevé par la garde (« expected 5568 to be 5551 ») — les comptes
	// différés des réglages, la mention des pièces en contre-prestations reçues (trois textes), les
	// liens de remède d'un refus de compte différé.
	// Story 87-5b : **5643**, relevé par la garde (« expected 5643 to be 5568 ») — l'écran des
	// acomptes (liste, résumé, panneau de saisie, confirmations), le bras `vat_instalment` du
	// rapprochement, ses deux refus, le panneau du décompte annuel et les liens de l'échéancier ;
	// revue de code P1 de 87-5b : **5647** (« expected 5647 to be 5643 ») — les intitulés en lecture d'un
	// acompte payé ou modifié (L-1), écrits à part du `<label>` de leur champ.
	// Story 87-2a : **5557** sur sa branche (5551 + 6) — les libellés `failed[]` du transfert d'un
	// règlement en contre-prestations reçues : différé incohérent, compte de TVA du transfert (TVA
	// due, impôt préalable), compte désigné retypé (type, rôle), TVA due égale à la créance ; reprise
	// de l'epic (87-1b, 87-5b) : 5647 + 6 = **5653**, recompté par la garde.
	// Reprise de main (v0.27.0) dans epic/tva-5-documents (2026-12-18) : les deux côtés gardés ; **5655**, relevé par la garde (« expected 5655 to be 0 »).
	// Reprise de l'Epic 85 repris (v0.27.0) dans epic/tva-6-tdfn : les deux côtés gardés ; **5790**, relevé par la garde.
	// Correctif de la reprise (LOW de la passe ciblée, `b52fb19fe`) : **5791**, relevé par la garde
	// (« expected 5791 to be 5790 ») — le message d'une date illisible du panneau du taux net.
	// Story 86-3 : **5813** dans sa branche, relevé par la garde (« expected 5813 to be 5790 ») — le panneau
	// des parts, les textes de taux net de la saisie et les deux avertissements annuels.
	// Fusion de 86-3 dans l'epic : les deux côtés gardés ; **5814**, relevé par la garde (« expected 5814 to be 0 »).
	// Story 108-2 (#2109, #2110) : deux sites de plus (`common-empty` des listes vides des contacts et des articles au rôle Consultation), 5545 + 2 = **5547**, confirmé par la garde.
	// Story 108-4 (#2115) : trois sites de moins (l'avis de refus des pages de saisie et de modification d'une facture fournisseur, deux appels de `supplier-invoices-new-forbidden`, et celui des rappels, `reminders-forbidden`), 5547 − 3 = **5544**, confirmé par la garde.
	// Story 110-7 (lot Société et réglages) : quatorze sites de plus (5545 → 5559 sur sa base), 5544 + 14 = **5558** après la fusion de l'Epic 108 (somme, à confirmer par la garde au gate de l'epic).
	// Story 110-8 (#1890) : un site de plus (`reports-total-liabilities-and-equity`), 5558 + 1 = **5559** (relevé par la garde).
	// Story 110-4 (ligne à pastille bleue, SameAmountReceivedLine) : deux sites de plus, 5559 + 2 = **5561** après la fusion avec la 110-8, confirmé par la garde.
	// Story 72-6a (#2083) : les deux clés de la phrase sous la case « Client » (`contact-form-is-client-locked-hint`, `…-one`) : 4315 + 2 = **4317**, relevé par la garde.
	// Story 72-6b (#2083) : `invoice-validate-contact-marked-client` (seconde notification de la validation) : 4317 + 1 = **4318**, relevé par la garde.
	// Fusion de l'Epic 72 dans la release du 2026-12-22 (72-6a, 72-6b : trois sites) : les deux côtés gardés, 5561 + 3 = **5564**, à confirmer par la garde.
	// Reprise de `main` v0.28.0 (dfe375e20) dans epic/tva-6-tdfn (2026-12-21) : les deux côtés gardés ; **5833** (5814 + (5564 − 5545)), relevé par la garde (« expected 5833 to be 0 »).
	// Story 86-3b : **5836**, relevé par la garde (« expected 5836 to be 5833 ») — le champ « Activité »
	// d'une ligne d'exportation : son libellé, « Non ventilée » et « inactive ».
	// Revue de code P1 de 86-3b (M1) : **5837**, relevé par la garde (« expected 5837 to be 5836 ») —
	// la phrase d'une activité posée qui n'est plus admise.
	// Story 86-4b, temps A : **5849**, relevé par la garde (« expected 5849 to be 5837 ») — l'avis de
	// méthode (trois), le refus de méthode à la validation (trois, et le chemin), la facture fournisseur
	// en TDFN (cinq).
	// Story 86-4b, temps B : **5851**, relevé par la garde (« expected 5851 to be 5849 ») — la phrase
	// et l'aide du solde d'une vente en TDFN.
	// Story 86-5b : **5877**, relevé par la garde (« expected 5877 to be 5851 ») — l'écran du décompte
	// en TDFN (en-têtes, 415 et 479 de la méthode simple, activité, taux net manquant, détail,
	// avertissements, parts, impôt calculé, delta, brouillon périmé, raison du dépôt).
	// Story 86-5b, passe ciblée P2 : **5882**, relevé par la garde (« expected 5882 to be 5877 ») — la
	// période du formulaire, l'année entière de la concordance annuelle, et les libellés du crédit
	// d'impôt des deux concordances en méthode simple.
	// Story 86-5b, passe ciblée P3 : **5883**, relevé par la garde (« expected 5883 to be 5882 ») — la
	// mention des lignes non comptées d'une méthode simple.
	// Story 86-5b, passe ciblée P4 : **5888**, relevé par la garde (« expected 5883 to be 5888 ») — les
	// quatre avis du compte de TVA due d'une méthode simple et le titre court des corrections.
	// Story 86-5b, revue P5 : **5891**, relevé par la garde (« expected 5891 to be 5888 ») — l'écart et le
	// panneau de comptabilisation d'une méthode simple (deux clés neuves, l'indication réemployée).
	// Story 86-5b, passe ciblée P6 : **5892**, relevé par la garde (« expected 5892 to be 5891 ») — la phrase
	// de l'écriture manuelle d'un décompte en méthode simple, une seule clé (`vatReturnSimpleManualEntry`).
	// Story 86-5b, revue P7 : **5893**, relevé par la garde (« expected 5893 to be 5892 ») — « seulement
	// l'écart » (`vatReturnSimpleManualEntryDelta`) ; la phrase de l'écriture n'est plus répétée à l'écart.
	// Story 111-4 (#2180) : `homepage-bank-balance-unavailable-readonly` : 5564 + 1 = **5565**, relevé par la garde.
	// Story 111-6 (#1813) : `admin-backup-auto-retention-error`, fusionnée dans l'Epic 111 après la 111-4 : 5565 + 1 = **5566**, relevé par la garde.
	// Story 111-8 (#1826) : deux sites neufs (`reminders-cancel-collected-by`, `…-row`), fusionnée dans l'Epic 111 après la 111-6 : 5566 + 2 = **5568**, recompté par la garde.
	// Story 111-9 (#1033) : `reconciliation-failed-settlement-account-is-credit-card`, fusionnée dans l'Epic 111 après la 111-8 : 5568 + 1 = **5569**, relevé par la garde.
	// Story 111-10 (#2198, #2199, #2200) : `reconciliation-rules-error-priority-invalid`, `bank-import-profile-errors-integer-required`, `vat-settings-year-invalid`, fusionnée dans l'Epic 111 après la 111-9 : 5569 + 3 = **5572**, relevé par la garde.
	// Story 112-5a (#1775, #1222) : écrans de facture câblés (30 sites de plus, dont la ligne créanciers de l'assistant), 5564 + 30 = **5594**, relevé par la garde.
	// Revue P1 de la 112-5a (R1-1) : 19 sites de plus (formulaire 6, fiche 5, ContactPicker 2, ProductPicker 6 et « TVA » ; relevé par la garde), 5594 + 19 = **5613**.
	// Story 112-5b (#1925) : `dunning-fee-account-archived` (marque « (archivé) » du compte de frais de rappel) : 5564 + 1 = **5565**, relevé par la garde.
	// Fusion de la 112-5b dans l'Epic 112 : 5613 + 1 = **5614**, relevé par la garde.
	// Fusion des Epics 111 et 112 dans la release du 2026-12-23 : les deux côtés gardés, 5564 + 8 (Epic 111) + 50 (Epic 112) = **5622**, à confirmer par la garde.
	// Story 113-1 (#2072) : quatre sites de plus (l'écran neutre de l'assistant : titre, phrase, bouton de déconnexion ; la bannière du non-administrateur : 1), 5564 + 4 = **5568**, relevé par la garde (`expected 5568 to be 5564`).
	// Fusion de l'Epic 113 dans la release du 2026-12-23 : les deux côtés gardés, 5622 + 4 (113-1) = **5626**, à confirmer par la garde.
	// Reprise de `main` v0.29.0 dans epic/tva-6-tdfn (2026-12-24) : les deux côtés gardés ; **5955** (5893 + (5626 − 5564)), à confirmer par la garde.
	// Story 86-9 (C-9-19) : huit sites neufs, un par raison et origine (`vat-form-line-not-served-…`), 5955 + 8 = **5963**, relevé par la garde.
	// Story 86-9 (C-9-20) : ce qu'est la ligne puis le geste (`vat-form-line-not-served-what-…`, `-gesture-…`), et les lignes
	// à confirmer au dépôt (`vat-returns-line(s)-not-counted-…`) : 5963 + 17 = **5980**, relevé par la garde.
	// Relevé le 2026-12-25 (Story 86-9, revue Pt2p2) : empêchements nommés, montants omis et confirmation du fichier
	// XML, moins le geste « code au chiffre 415 » retiré : 5980 + 27 = **6007**, relevé par la garde.
	// Revue Pt2p3 (L2, L3) : l'empêchement d'un règlement multiple ou groupé et les deux totaux de la méthode
	// effective : 6007 + 3 = **6010**, relevé par la garde.
	// Revue Pt2p4 : l'empêchement d'une facture fournisseur annulée qui se compense, et sa phrase : 6010 + 2 = **6012**.
	// Reprise de l'Epic 85 finale (32c3fe515) dans epic/tva-7-recu : les deux côtés gardés ; **5818**, relevé par la garde (« expected 5818 to be 0 »).
	// Reprise de l'Epic 85 finale, `DateInput` du panneau des acomptes (#1897) : **5819**, relevé par la garde
	// (« expected 5819 to be 5818 ») — le refus d'une échéance illisible (`common-err-date-format`) ;
	// revue P1 de la reprise (M-1) : **5820** (« expected 5820 to be 5819 ») — le refus d'une échéance vide
	// (`vat-instalments-due-date-required`).
	// Reprise de `main` v0.28.0 (dfe375e20) dans epic/tva-7-recu (2026-12-21) : les deux côtés gardés ;
	// 5820 + (5564 − 5545) = **5839**, confirmé par la garde.
	// Story 87-2b : trois sites de plus — le motif d'annulation d'une facture fournisseur payée en
	// contre-prestations reçues (`supplier-invoices-cancel-blocked-paid-with-vat-transfer`) et les deux
	// libellés `failed[]` d'un compte de TVA du transfert égal au compte créanciers
	// (`reconciliation-failed-vat-recoverable-account-is-payable-account`, `…-vat-payable-…`) :
	// **5842**, relevé par la garde (« expected 5842 to be 5839 »).
	// Revue d'intégration de 87-2b (M-1) : le libellé `failed[]` d'un différé incohérent d'une facture
	// fournisseur (`reconciliation-failed-supplier-vat-deferred-inconsistent`) : **5843**, relevé par la
	// garde (« expected 5843 to be 5842 »).
	// Story 87-3b : les sites de l'écran de la transition convenu ↔ reçu (`vat-mode-transition/`), du bloc des
	// comptes différés de la concordance, des réglages et des motifs de la fiche fournisseur et du verrou
	// d'une écriture : **5951**, relevé par la garde ; revue P1 de 87-3b (numéros des écritures, blocages) : **5955** ; revue P2 (motif des codes
	// TVA d'une écriture de transition) : **5956**, relevés par la garde.
	// Fusion de l'Epic 85 (PR #2208) dans la release du 2026-12-23 : les deux côtés gardés ; 5626 + (5655 − 5545) = **5736**, relevé par la garde (« expected 5736 to be 0 »).
	// Reprise de la v0.29.0 (`reprise/v0.29.0`) dans epic/tva-7-recu (2026-12-24) : les deux côtés
	// gardés ; **6018**, relevé par la garde (« expected 6018 to be 0 »).
	// Story 87-6a2 : dix libellés `failed[]` par motif du différé incohérent, six de la pièce à re-différer
	// (motif, texte, signal, deux côtés, ligne), l'en-tête d'une écriture de transition, la mention du
	// rectificatif ; deux sites « TVA » du rôle remplacés par `lineRoleLabel` : **6034**, relevé par la
	// garde (« expected 6034 to be 6018 »).
	// Fusion du contrat de la revue P1 de 87-6a1 (`3abe6f4f5`, 6018 → 6019 de son côté) : les deux côtés gardés ;
	// **6035**, relevé par la garde après la remédiation P1 de 87-6a2 (« expected 6035 to be 0 »).
	// Jonction des Epics 86 et 87 (epic/tva-tdfn-et-recu) : les deux côtés gardés ; 5736 + 276 (Epic 86) + 299 (Epic 87) = **6311**.
	// Remédiation P1 de la jonction : le refus d'une pièce en attente dans une année en TDFN
	// (`reconciliation-failed-vat-deferred-document`) : **6312**, relevé par la garde.
	// Stories 87-7a et 87-7c : les textes de la contre-passation d'une transition et du paiement daté d'avant :
	// **6329**, relevé par la garde (« expected 6329 to be 6312 »).
	// Story 87-7b1 (signalement retiré du panneau de transition) : **6323**, relevé par la garde.
	// Story 87-8 (« Valider quand même », le lien vers Paramètres → TVA) : **6325**, relevé par la garde.
	// Revues P1 et P2 de 87-8 et 87-9 (à qui demander, dans la fenêtre et au bandeau ; la facture modifiée
	// pendant un rapprochement, seule ou en groupe) : **6329**, relevé par la garde.
	// Story 41-5 (#235) : le bloc des pièces d'une écriture, le bandeau, les dialogues *Rattacher* et *Effacer*,
	// la fiche, la saisie, la clôture, le libellé (5736 → 5801 de son côté).
	// Base commune des Epics 86, 87 et 41 (epic/115-base-tva) : les deux côtés gardés ; 6329 + 65 = **6394**.
	// Story 115-3a (#1609) : + 1, la phrase de l’original manquant (`entry-documents.ts`) = **6395**.
	// Story 115-2b (#1609) : + 28, le PDF d’origine sur la fiche (dialogue, états, gestes), relevé par la garde = **6423**.
	// Story 115-4 (#1609) : + 50, la facture émise ailleurs (formulaire, brouillon, fiche, liste), relevé par la garde = **6473** ; + 1, la proposition du nom de fichier, + 1, la TVA au-dessus du total, + 4, les annonces et le PDF reçu entre-temps = **6479** ; + 22, les
	// messages d'`InvoiceForm.svelte` restés en français, relevé par la garde (« expected 6501 to be 6479 ») = **6501**.
	// Story 41-7 (#235) : + 11, l'aperçu PDF (neuf clés neuves, un second site de *Chargement* et de *Télécharger*), relevé par la garde = **6512**.
	// Story 80-1b (fiche de bail, écran) : **4314 → 4417** (+103 sites d'appel, `features/leases/` et `routes/(app)/leases/`, la ligne de menu comprise), relevés par la garde (« expected 4417 to be 4314 »). `sitesNonResolus` **31 → 32** : le libellé du taux de TVA de `LeaseForm.svelte` passe par la clé dynamique du patron de l'article (`i18nMsg(opt.labelKey, opt.fallback)`, clés `product-vat-*`) — **angle mort assumé**, comme celui de `products/+page.svelte`.
	// Story 80-1b, remédiation de la revue P1 (2026-12-10) : **4417 → 4423** (+6 sites : les refus « préavis non entier », « garantie négative » et « taux illisibles », l'avis des taux de TVA de la fiche et de la liste, l'avis de la liste), relevés par la garde (« expected 4423 to be 4417 »).
	// Reprise de main (v0.29.0) dans epic/80-baux-loyers (2026-12-24) : les deux côtés gardés ; 5736 + (4423 − 4314) = **5845**, relevé par la garde (Vitest vert le 2026-12-24).
	// Story 80-1c (code TVA du bail) : **5845 → 5846** (+1 : le taux, son sélecteur, ses avis et ses refus sortent ; le champ du code, ses deux aides, les cinq avertissements, la ligne « TVA comprise » et la marque de la liste entrent), relevé par la garde (« expected 5846 to be 5845 »). `sitesNonResolus` **34 → 33** : la clé dynamique du libellé du taux de `LeaseForm.svelte` disparaît avec le sélecteur.
	// Story 80-1d (baux à la charte, 2026-12-25) : **5846 → 5848** (+2 : sortent la fenêtre d'archivage (titre, texte, Annuler, Enregistrement…, Archiver), le bouton du bandeau et « Valeur illisible » ; entrent les messages de format (montant, taux, date), « Créer le bail », *Réessayer* de la liste, la bulle d'*Archiver* désactivé, ce second *Archiver*, *Recharger* de l'avis et le libellé du compte du loyer passé en nom accessible), relevé par la garde (« expected 5848 to be 5846 »).
	// Story 114-3 (#1845) : **5738**, relevé par la garde (« expected 5738 to be 5736 ») — les deux textes du refus de dévalidation sous un exercice clôturé.
	// Story 114-4 : **5824**, relevé par la garde (« expected 5824 to be 5736 ») — profil bancaire CSV
	// (séparateurs, encodage, légendes des colonnes, erreur), page Utilisateurs (balisage et messages
	// du script, ternaires en deux appels), page Carnet d'adresses (filtres, onglet, pagination).
	// Fusion de 114-4 dans l'Epic 114 (114-3 déjà présente) : les deux côtés gardés ; **5826**, relevé par la garde (« expected 5826 to be 0 »).
	// Story 114-5 (#1170) : **5737** — « Chargement… » (`common-loading`) au placeholder du champ de compte dont la liste est vide.
	// Fusion de 114-5 dans l'Epic 114 (114-3 et 114-4 déjà présentes) : les deux côtés gardés ; **5827**, relevé par la garde (« expected 5827 to be 0 »).
	// Story 114-6 : **5747**, relevé par la garde (« expected 5747 to be 5736 ») — + 11 sites, clés existantes : quatre en-têtes et cinq voisins de la fiche d'écriture (#1778), deux `aria-label` des Paramètres (#2194).
	// Fusion de 114-6 dans l'Epic 114 (114-3, 114-4 et 114-5 déjà présentes) : les deux côtés gardés ; **5838**, relevé par la garde (« expected 5838 to be 0 »).
	// Story 119-6 : #2091, + 1 (relecture des niveaux hérités en échec). #2096, + 3 (titre, texte et message de la restauration d’un niveau). #2135, + 2 (avis des comptes bancaires non lus et son *Réessayer*). #1931, + 1 (lien vers les réglages des rappels). #2177, + 1 (lien *Voir* ; le titre se calcule une fois pour ses deux emplois).
	// Story 119-3 : #2137, + 4 (l’avis du contact de filtre non lu et son bouton, sur deux pages) : 5842.
	// #2136, + 2 (le nombre d’avoirs, au singulier et au pluriel) : **5844**.
	// Fusion du premier lot (119-6, 119-1) et de la 119-3 : les deux côtés gardés ; **5852**, confirmé par la garde.
	// Story 119-4 (#2139) : `payment-batches-reread-error`, la relecture des lots en échec après une réponse perdue ; 5838 + 1 = **5839**, relevé par la garde.
	// Réunion du lot 2 de l’Epic 119, entrée de la 119-4 : les deux côtés gardés ; **5853**, relevé par la garde (« expected 5853 to be +0 »).
	// Story 119-5 : **5836** — l'invite `reports-ledger-period-incomplete` (+ 1, #1721), et les quatre messages
	// d'export en échec réunis dans `exportFailed` (− 3, #1717).
	// Réunion du lot 2 de l’Epic 119, entrée de la 119-5 : les deux côtés gardés ; **5851**, relevé par la garde (« expected 5851 to be +0 »).
	// Réunion du lot 2 (119-4, revue P2, L3) : l’`aria-label` du tableau des lots, clé existante ; **5852**, relevé par la garde (« expected 5852 to be 5851 »).
	// Story 119-2 : **5861**, relevé par la garde (« expected 5861 to be 5852 ») — #1344, + 2 (les
	// deux motifs d’un champ grisé) ; #1004, + 3 (lecture du compte enregistré en échec, son
	// *Réessayer*, le lien gardé) ; #1006, + 1 (chargement) ; #1361, + 1 (compte relu) ; #1359, + 2 (issue inconnue).
	// Fusion de la 119-2 dans la réunion du lot 2 de l’Epic 119 : les deux côtés gardés ; **5861**, confirmé par la garde.
	// #2304 : **5842**, relevé par la garde (« expected 5842 to be 5838 ») — *Réactiver*, son nom accessible, son message et l'erreur inattendue.
	// Release du 29.12 : Epic 119 et #2304 réunis, les deux côtés gardés ; recompté par la garde.
	// Story 118-1 (#2270) : **5840**, relevé par la garde (« expected 5840 to be 5838 ») — l'avis d'un envoi dont la réponse s'est perdue, et son bouton *Relire* (clé existante).
	// Story 118-7 (#2271) : **5843**, relevé par la garde (« expected 5843 to be 5840 ») — l'avis d'un envoi de facture dont la réponse s'est perdue ; son bouton *Relire*, son message de réussite et l'erreur de sa relecture (clés existantes) ; un repli de moins dans le `catch` de l'envoi.
	// Story 118-8 (#2272) : **5844**, relevé par la garde (« expected 5844 to be 5843 ») — l'échec d'un rappel en lot pas encore dû, avec sa date.
	// Story 118-3 (#1358) : **5845**, relevé par la garde (« expected 5845 to be 5838 ») — l'avis d'une création de contact sans réponse, trois sites au carnet (deux textes neufs, *Relire*) et quatre au panneau « Nouveau fournisseur » (les mêmes, et *Retenir*, clés existantes).
	// Story 118-3, revue P1 : **5846** — le message d'une création sans réponse dont le formulaire n'est plus à l'écran.
	// Réunion des 118-1, 118-7 et 118-8 avec la 118-3 : les deux côtés gardés ; **5852** (5844, plus les huit sites de la 118-3), contrôlé par la garde.
	// Release du 29.12 : Epic 118 réunie, les deux côtés gardés ; recompté par la garde.
	// #2297 : **5881**, relevé par la garde (« expected 5881 to be 5879 ») — le refus d’un nom de fournisseur trop long, et « Aucun lot n’a été créé ».
	// #2297, saisie d’un contact : **5884**, relevé par la garde (« expected 5884 to be 5881 ») — le nom trop long, deux textes à la page et deux au panneau « Nouveau fournisseur », un repli de moins.
	// Reprise de main (v0.30.0) : les deux côtés gardés ; 6512 + 102 = **6614**.
	// Epic 41, relecture d'intégration : **6615** — + 1 site, clé existante : `common-loading` au dialogue *Rattacher*.
	// Avis des factures sans code TVA au décompte (`VatFormUncodedDocuments.svelte`, 7 sites, dont deux pour le reste
	// de la liste au-delà de vingt) et transitions tardives (`VatModeTransitionPanel.svelte`) : **6454** sur la branche
	// de la TVA ; **6638** ici, relevé par la garde.
	// Réunion de la v0.31.0 (avec #2297 et #2309) et des Epics 41, 86, 87 et 115 : les deux côtés gardés ;
	// **6684**, relevé par la garde (« expected 6684 to be +0 »), soit 5838 + 46 + 800.
	// Reprise de main (Epic 114) dans epic/80-baux-loyers (2026-12-26) : les deux côtés gardés ; 5848 + (5838 − 5736) = **5950**, relevé par la garde.
	// Story 80-6, lot A (menu « Loyers et baux ») : **5950 → 5949** (−1 : le titre de section de la liste des baux, retiré ; les entrées du menu passent par `i18nKey`), relevé par la garde.
	// Story 80-4c (immeubles et objets) : **5949 → 6045** (+96 : la liste, la fiche, le panneau de l'objet et les fenêtres de `features/buildings`), relevé par la garde (« expected 6045 to be 5949 »).
	// Story 80-4c-bis (fiche et liste de bail) : **6045 → 6091** (+46 : objet, périodicité, charges, filtres de la liste, liens entre objet et bail, moins les champs retirés), relevé par la garde (« expected 6091 to be 6045 »).
	// **6102** (Story 80-6, lot B, 2026-12-27) : 6091 + 11, la section « Loyers et baux » des Paramètres
	// (dix dans le composant, son titre dans la page).
	// Story 116-5 (#223) : **5950 → 5951** — la communication du virement (`TransactionDetails.svelte`), relevé par la garde.
	// Story 116-6 (#223) : **5951 → 5963** — la ligne en attente d'un geste (`ReconciliationProposals.svelte`, 8) et le panneau de choix (`InvoiceChoicePanel.svelte`, 4), relevé par la garde.
	// Réunion de l'Epic 116 dans story/80-lot-loyers (2026-12-27) : les deux côtés gardés ; 6102 + (5963 − 5950) = **6115**.
	// Story 116-3 (2026-12-27) : dix-huit appels à `LeaseForm.svelte`, quatre rôles à `partyRoleLabel` ; 6115 + 22 = **6137**.
	// Story 80-5c (loyers du mois) : **6115 → 6206** (+91 : l'écran, son compte rendu, la note et la remarque du brouillon), relevé par la garde (« expected 6206 to be 6115 »).
	// Story 80-5c, revue passe 1 : **6206 → 6209** (+3 : bouton sans brouillon, cause du PDF éteint, relecture en échec), relevé par la garde (« expected 6209 to be 6206 »).
	// Story 80-5c, revue passe 2 : **6209 → 6212** (+3 : aucun brouillon préparé, aucune facture validée, facture annulée), relevé par la garde (« expected 6212 to be 6209 »).
	// Réunion des loyers (116-3 et 80-5c, 2026-12-27) : les deux côtés gardés ; **6234**, vérifié par la garde.
	// Story 80-7 (recto verso des loyers) : **6234 → 6237** (+3 : la case, son indication, le texte d'étape), relevé par la garde (« expected 6237 to be 6234 »).
	// Réunion des loyers (Epics 80 et 116) et de la v0.32.0 (2026-12-28) : les deux côtés gardés ;
	// 6684 + (6234 − 5838) = **7080**, vérifié par la garde ; avec la 80-7, **7083**.
	// Lot de corrections de l'Epic 115 : + 3, comme sur la branche de la 0.32.0 (6684 → 6687) ; **7086**, vérifié par la garde.
	// Story 116-1 (#223) : **7086 → 7088** — la phrase et l'erreur d'un loyer réglé d'avance (`SettleInvoiceDialog.svelte`), relevé par la garde.
	// Story 116-2a (#223) : **7088 → 7102** — la question d'un loyer payé en moins (`RentRestQuestion.svelte`, 6), son panneau
	// (`RentRestPanel.svelte`, 2), la fenêtre (3), la liste (2) et la phrase du reste (`proposal-gap.ts`, 1), relevé par la garde.
	// Story 116-2b (#223) : **7103 → 7116** — les loyers ambigus : la liste (12) et l'option d'un loyer (`InvoiceChoicePanel.svelte`, 1).
	// — Côté 0.32.0, à partir de 6687 (Epic 120) :
	// Story 120-7c : **6688**. Deux sites de moins (l'aperçu retiré de la page d'une écriture), trois de plus
	// (l'import du dossier dit de garder le fichier déposé) ; relevé par `findCallSites` hors de la garde.
	// Story 120-5a : **6686** — − 2 sites (le champ de recherche retiré), + 1 (`nav-bank-statements`).
	// Story 120-4b : + 11. La fiche d'une écriture, + 5 (titre et titre sans numéro, identifiant invalide, échec de
	// lecture, ligne des sommes ; #2224, #2231) ; la société non lue aux écritures, à la fiche d'une écriture et au plan
	// comptable, + 6 (trois avis, trois *Réessayer* ; #2134). **6698** par le calcul, à confirmer par le relevé de la garde.
	// Story 120-4a : + 7 (avis « modifiée entre-temps », compte de charge de la fiche, « Sans TVA »,
	// description trop longue ×2, recherche et motif trop longs) ; recompté par lecture = **6694**.
	// Story 120-1 (#2092) : +6, l'avis d'une facture désignée par la référence QR (quatre états et un lien) et le
	// libellé du refus = **6693**.
	// Story 120-6a : + 3 = **6690** — *Réessayer* des propositions de réconciliation (#2279, clé existante), l'avis
	// d'un rappel manuel sans réponse et son *Relire* (#2274, clé existante).
	// Réunion des quatorze stories de l'Epic 120 : 6687 + 47 = **6734**, relevé par la garde ; les appels du code montent d'autant.
	// Story 120-1 : + 1 = **6735** — le texte explicatif sous l'avis d'une facture désignée par la référence QR.
	// Réunion des loyers (Epics 80 et 116) et de la 0.32.0 : les deux côtés gardés ; 7116 + (6735 − 6687) = **7164**, relevé par la garde.
	// Story 80-3 (#2236) : **7164 → 7165** — le retour de la fiche d'un bail (clé existante `leases-notfound-back`), relevé par la garde.
	// Story 80-3, revue passe 1 (L2) : **7165 → 7166** — *Réessayer* sur la fiche d'un bail illisible (clé existante `leases-list-retry`).
	// Correctif 1828 : **7164 → 7177** — `InvoiceForm.svelte` : les trois avis d'une modification et leur lien (4), les
	// champs que nomme la fenêtre de conflit (10), moins « Erreur inattendue », devenue inatteignable ; relevé par la garde.
	// Correctif 1828, passe 1 : + 1 = **7178** — la réponse perdue après le départ de la page ; relevé par la garde.
	// Réunion de la 80-3 et du correctif 1828 : 7166 + 14 = **7180**, relevé par la garde.
	// Story 116-4a (#2277) : **7166 → 7169** — le panneau de règlement : la phrase des boutons éteints,
	// « Enregistrement… » et le second emploi du libellé *Compte*. Relevé par la garde.
	// Revue P1 : **7169 → 7171** — les deux notifications de la page quittée pendant l’envoi.
	// Réunion de la 116-4a : 7180 + 5 = **7185**, relevé par la garde.
	// Story 116-4b (#2278) : + 1 — le nom de la colonne de sélection des propositions = **7165**, relevé par la garde.
	// Réunion de la 116-4b : 7185 + 1 = **7186**, relevé par la garde.
	// Story 116-2c (#223) : 7186 + 2 = **7188** — la phrase et la case du loyer payé par un autre client.
	// Prix datés (Epic 70, #1832) réunis aux loyers : la fiche d'un article, le dialogue « Prix », l'étiquette « prix au
	// <date> » et le bouton « Prix du catalogue à cette date » ; relevé par la garde.
	// Recette 0.34.0 : 7240 − 1 = **7239**, relevé par la garde — + 1 (la note d'un bail archivé pour qui lit seulement),
	// − 1 (l'aide d'impression, inatteignable), − 1 (« Brouillon » répété au sous-titre d'une facture).
	// Story 121-3 : 5879 + 17 = **5896** — destination non admise, enregistrée ou choisie (+ 2, #1543), quatorze catégories Stripe et
	// le remboursement en devise (+ 15, #1537), lignes d'un paiement par carte Wise (+ 1, #1624), le lien « Comptes
	// bancaires » réuni en une fonction (− 1, #1545).
	// 5884 (Story 121-5, 2026-12-28 : relevé par la garde après les corrections des écrans en devise ;
	// le dialogue de correction retiré, #1930, en ôte 7).
	// Relecture P1 de la Story 121-5 : **5887**, relevé par la garde — le dialogue de sortie quand l'issue est inconnue.
	// Réunion des Stories 121-3 et 121-5 : les deux côtés gardés, recompté par la garde.
	// Reprise de la 0.32.0 dans l'Epic 121 : les deux côtés gardés ; **6759**, relevé par la garde (« expected 6759 to be 1 »), soit 6734 + 25.
	// + 1, le conflit de version à l'acceptation d'une revue (#1541) = **6760**.
	// Reprise de la 120-10 dans l'Epic 121 : les deux côtés gardés, 6760 + 1 = **6761**, relevé par la garde.
	// Réunion des loyers (0.34.0) et de la 0.33.0 : les deux côtés gardés ; 7239 + (6761 − 6735) = **7265**, relevé par la garde.
	// + 1, le refus d'une écriture semblable (#2370) = **7266**, relevé par la garde.
	// Story 70-1b-4 (#1832) : 7265 + 7 = **7272** — « Remplacer » (la ligne et le panneau), le titre du panneau,
	// « Nouveau prix », « Annuler », « Prix remplacé », le conflit au remplacement ; relevé par la garde.
	// Réunion des deux (#2370 et 70-1b-4) : 7265 + 1 + 7 = **7273**, relevé par la garde.
	// #2371 : + 5 = **6766**, relevé par la garde — la colonne Frais du profil et l'avertissement de l'aperçu.
	// #2372 : + 12 = **6778**, relevé par la garde — la colonne État, les opérations écartées et leur compte rendu.
	// #2372, reprise : + 5 = **6783**, relevé par la garde — colonne d'état non lue, opération qui semble déjà importée.
	// #2371, relecture : + 1 = **6784**, relevé par la garde — des frais tous négatifs.
	// Réunion des loyers (0.34.0) et de l'import CSV (#2371, #2372) : 7273 + (6784 − 6761) = **7296**, relevé par la garde.
	// Opération importée autrement par une version antérieure : + 3 = **7299**.
	// Écritures CAMT.053 non comptabilisées : + 7 = **7306**.
	// Rang de l'écriture d'un CAMT.053 à l'aperçu : + 1 = **7307**.
	sitesTotal: 7307,
	// Story tva1-1b : **31 → 32** — le libellé d'un code (`codeLabel`, `vat-codes-labels.ts`), clé
	// portée par la colonne `vat_codes.label` : quatrième ensemble ouvert, nommé ci-dessous.
	// Story 81-1c : **32 → 33** — la description d'un code du jeu (`codeDescription`), clé composée
	// depuis la même colonne : cinquième ensemble ouvert, nommé ci-dessous.
	// Story 87-1b : **33 → 34** — le libellé d'un rôle différé (`VatDeferredAccounts.svelte`, par
	// `accountRoleKey`, la même forme que les trois sites déjà comptés : plan comptable, bilan,
	// soldes d'ouverture). Famille close (`account-role-*`, quatorze rôles de `ACCOUNT_ROLES`),
	// réemployée sans clé neuve (fiche 87-1b, AC-1) ; une clé littérale y violerait la règle de
	// propriété des clés (`account-` hors de `features/vat-settings/`).
	// Story 80-1b : **33 → 34** à la reprise de main (v0.29.0) — l'ensemble ouvert de la fiche de bail (31 → 32 sur la branche de l'Epic 80).
	// Story 80-1c : **34 → 33** — l'ensemble ouvert de la fiche de bail (le libellé du taux) disparaît avec le sélecteur de taux.
	sitesNonResolus: 34,
	relais: 6,
	// Story 26-1 (#620, AC3-bis) : **10 → 11** — `lib/features/bank-import/
	// csv-line-error-label.ts` (`bank-import-csv-errors-`), table littérale des codes
	// d'erreur de ligne CSV, patron d'`imported-supplier-invoices/error-label.ts`.
	// Story v016-2b (#816, AC-24) : **11 → 12** — `lib/features/bank-import/
	// manual-statement-reason-label.ts` (`bank-import-manual-reason-`), table littérale des
	// `reason` d'un refus `BANK_STATEMENT_INVALID`, même patron.
	// Story tva1-3 (AC-16, C-3-27) : **12 → 14** — `lib/features/vat-settings/
	// vat-settings-labels.ts` (`vat-settings-warning-`, `vat-settings-refusal-`), les deux tables
	// littérales des avertissements et des refus des réglages TVA, même patron.
	// Story tva1-1b (#394, AC-2) : **12 → 15** sur sa branche — `lib/features/vat-codes/
	// vat-codes-labels.ts` (`vat-codes-kind-`, `vat-codes-method-`, `vat-codes-box-`), trois tables
	// littérales gardées par G32 ; l'entrée `vat-category-` de la page des taux passe à l'assistant
	// partagé `lib/shared/utils/vat-category-label.ts` (net zéro). Reprise de l'Epic 81 (2026-12-05) :
	// 14 + 3 = **17**, relevé par la garde.
	// Story 81-6 (AC-6) : **17**, inchangé — le gabarit `vat-codes-method-` de
	// `vat-codes-labels.ts` est remplacé par `vat-method-` de l'assistant partagé
	// `lib/shared/utils/vat-method-label.ts`, commun aux réglages et aux codes (net zéro).
	// Story 81-5a (AC-6, AC-11) : **17 → 18** — `lib/features/journal-entries/
	// vat-entry-warnings.ts` (`journal-entries-vat-warning-`), table littérale des avertissements
	// TVA de la réponse d'une écriture, patron de `vat-settings-labels.ts`.
	// Story 82-1b (AC-7) : **18 → 17** — l'entrée `vat-category-` de l'ancien assistant d'achat
	// (`rateLabel`) part avec lui ; le préfixe reste déclaré (page des taux, assistant partagé).
	// Story 82-3c (AC-8) : **17 → 20** — `lib/features/vat-recoding/vat-recoding.ts`, un site par
	// table close (`vat-recoding-refusal-`, `vat-recoding-reason-`, `vat-recoding-remedy-`).
	// Story 82-4b (AC-6) : **20 → 21** — `lib/features/vat-recoding/vat-pairing.ts`
	// (`vat-recoding-pairing-reason-`), la table close des raisons à rattacher.
	// Côté epic/tva-3-xml, depuis la même base (18) :
	// Story 83-2b (AC-12) : **18 → 22** — `lib/features/vat-form/vat-form-labels.ts`, quatre tables
	// à clé composée, un site chacune : `vat-form-box-`, `vat-form-warning-`, `vat-form-unavailable-`
	// et `vat-form-period-` (seul site du libellé d'une période, `vatFormPeriodLabel`), relevé par
	// la garde.
	// Story 83-3b (AC-12) : **22 → 25** — `lib/features/vat-form/vat-concordance-labels.ts`, trois
	// tables à clé composée, un site chacune : `vat-form-concordance-kind-`, `…-reason-` et
	// `…-status-`, liées au serveur par G33 (g).
	// Fusion de epic/tva-3-xml (83-5b) dans epic/tva-4-depots (2026-12-08) : les deux côtés
	// gardés (21 côté 82, 25 côté 83, base 18), **28**, relevé par la garde.
	// Story 84-6b (AC-13) : **28 → 30** — `lib/features/vat-returns/vat-return-documents.ts`, deux
	// tables à clé composée, un site chacune : `vat-returns-documents-kind-` (les genres d'une pièce)
	// et `vat-returns-documents-` (les deux avertissements connus de l'ajout d'une pièce).
	// Story 85-4b (AC-8) : **30 → 32** — `lib/features/invoices/invoice-warnings.ts`, deux tables
	// closes, un site chacune : `invoices-warning-` (les avertissements d'une écriture de document)
	// et `invoices-not-coded-` (les raisons de `VAT_DOCUMENT_NOT_CODED`).
	// Story 85-7b (AC-12) : **32 → 33** — même fichier, `invoices-uncounted-` (les lignes
	// d'acquisition et de TVA seule qu'une année non servie ne compte pas).
	// Story 86-2 (AC-12) : **33 → 35** — `lib/features/vat-activities/vat-activities-labels.ts`, deux
	// tables closes, un site chacune : `vat-activities-refusal-` et `vat-activities-warning-`.
	// Story 86-3 : **35 → 36** — `vatActivityWarningText`, second site de `vat-activities-warning-`.
	// Story 80-5c : **33 → 34** — la table des loyers du mois (`lease-batch-labels.ts`).
	// Réunion des loyers et de la v0.32.0 : les deux côtés gardés, **37**.
	// Story 70-1b-1 (#1832) : + 1, `product-type-` (`routes/(app)/products/+page.svelte`), le type d'article : **38**.
	sitesGabarit: 38,
	litterauxMin: 1050,
	clesDepuisTsMin: 5
} as const;

/**
 * Les 35 préfixes dynamiques et leurs valeurs, **écrites en dur**.
 *
 * (Story 70-1b-1, #1832 : + 1, `product-type-`, les six types d'article.)
 * (Story 86-2 : 32 → 34, avec `vat-activities-refusal-` et `vat-activities-warning-` — les refus et
 * les avertissements de l'écran des activités TVA ; recompté sur la table le 2026-12-18 — le « 29 »
 * écrit ici avant cette story était déjà en retard de trois entrées.)
 *
 * (Story 84-6b : 27 → 29, avec `vat-returns-documents-kind-` et `vat-returns-documents-` — les
 * genres d'une pièce d'un dépôt et les avertissements connus de son ajout ; recompté sur la table.)
 *
 * (Fusion de epic/tva-3-xml dans epic/tva-4-depots, 2026-12-08 : 23 côté 83, plus les quatre
 * tables du recodage et de l'appariement de l'Epic 82, `vat-recoding-refusal-`, `-reason-`,
 * `-remedy-` et `vat-recoding-pairing-reason-` ; recompté sur la table : **27**.)
 *
 * (Story 83-3b : 20 → 23, avec `vat-form-concordance-kind-`, `vat-form-concordance-reason-` et
 * `vat-form-concordance-status-` — les listes fermées de la concordance ; ce qui les lie au
 * serveur est G33 (g) de `crates/kesh-api/tests/textes_coherents.rs`.)
 *
 * (Story 83-2b : 16 → 20, avec `vat-form-box-`, `vat-form-warning-`, `vat-form-unavailable-` et
 * `vat-form-period-` — les tables de l'écran *Décompte TVA* ; ce qui lie les trois premières au
 * serveur est G33 (e) et (f) de `crates/kesh-api/tests/textes_coherents.rs`, la quatrième G33 (b).)
 *
 * (Story 81-5a : 15 → 16, avec `journal-entries-vat-warning-` — les deux avertissements TVA de
 * la réponse d'une écriture (81-4b). ⚠️ Aucune garde Rust ne les lie à `AvertissementTva`
 * (`kesh-core`) : la cardinalité en dur ci-dessous et l'affichage par son code d'un
 * avertissement inconnu en tiennent lieu, limite écrite, C-5-20.)
 *
 * (Story tva1-3 : 10 → 12, avec `vat-settings-warning-` et `vat-settings-refusal-` — les
 * codes d'avertissement et de refus des réglages TVA ; ce qui les lie au serveur est G28 de
 * `crates/kesh-api/tests/textes_coherents.rs`.)
 *
 * (Story 26-1 : 8 → 9, avec `bank-import-csv-errors-` — les six codes d'erreur de ligne
 * de l'import CSV, dont `amount-sign-mismatch`.)
 *
 * (Story v016-2b, #816 : 9 → 10, avec `bank-import-manual-reason-` — les onze `reason`
 * d'un refus `BANK_STATEMENT_INVALID`. ⚠️ Cette liste recopie l'ensemble fermé ; ce qui le
 * lie au serveur est le test Rust croisé de `crates/kesh-api/tests/textes_coherents.rs`,
 * qui égale la table de production à `ManualStatementReason::ALL`.)
 *
 * (Story tva1-1b, #394 : 10 → 13 sur sa branche, avec `vat-codes-kind-`, `vat-codes-method-` et
 * `vat-codes-box-` — les genres, les méthodes et les chiffres du formulaire des codes TVA,
 * liés au serveur par G32 de `textes_coherents.rs` : `VatCodeKind::ALL`, `VatMethod::ALL`,
 * `form_boxes()`, 200 compris. Reprise de l'Epic 81, 2026-12-05 : avec la tva1-3, 15.)
 *
 * (Story 81-6 : 15, inchangé — `vat-codes-method-` remplacée par `vat-method-`, la famille de
 * l'assistant partagé `lib/shared/utils/vat-method-label.ts`, liée à `VatMethod::ALL` par G32 ;
 * `vat-codes-box-` perd 200, total que le décompte calcule, qui n'est le chiffre d'aucun code.)
 *
 * ⚠️ Les lire depuis le code de production ferait qu'une carte vidée par erreur rendrait
 * le test vert à vide — le mode d'échec du test muet. La contrepartie est l'assertion de
 * cardinalité : elle rougit dès que la carte de production évolue sans le test.
 *
 * ⚠️ **Deux exceptions à cette contrepartie, et elles sont ASSUMÉES** :
 *  - `vat-category-*` : la colonne `vat_rates.category` n'a **aucune contrainte CHECK**
 *    (décision de la story 11-1, migration `20260613000001`). Un administrateur qui crée
 *    un taux étend l'espace des clés **sans toucher au code** : aucune assertion ne peut
 *    rougir. Les 5 catégories seedées sont déclarées, les catégories créées ne sont
 *    couvertes par aucune garde.
 *  - `bank-import-info-*` : les valeurs sont poussées par le BACKEND Rust
 *    (`kesh-api/src/routes/bank_imports.rs:693` et `:1668`), le frontend ne recevant
 *    qu'un `informational: string[]`. Il n'existe aucune carte à confronter. Un
 *    troisième code informationnel s'afficherait en `snake_case` brut, dans les quatre
 *    langues, sans qu'aucune garde ne bouge.
 */
const MOTIFS_DYNAMIQUES: Record<string, readonly string[]> = {
	'journal-': ['achats', 'ventes', 'banque', 'caisse', 'od'],
	'account-type-': ['asset', 'liability', 'revenue', 'expense'],
	'due-dates-filter-': ['all', 'unpaid', 'overdue', 'paid'],
	'reports-filename-': ['balance-sheet', 'income-statement', 'trial-balance', 'journals'],
	// ⚠️ angle mort assumé — colonne libre, cf. le commentaire ci-dessus
	'vat-category-': ['normal', 'reduced', 'special', 'exempt', 'custom'],
	'reminders-error-': [
		'invoice-not-found', 'invoice-not-validated', 'invoice-already-paid', 'dunning-paused',
		'no-next-level', 'contact-archived', 'contact-email-missing', 'content-empty',
		'content-too-long', 'not-pdf-ready', 'rate-limited', 'database-error', 'smtp-failed',
		'sent-but-gone', 'sent-not-recorded'
	],
	'imported-supplier-invoices-error-': [
		'unsupported-file-type', 'file-too-large', 'symlink-rejected', 'duplicate',
		// Story 30-2a : `no-qr-code-found` retiré (un document sans QR est accepté),
		// `qr-amount-out-of-range` ajouté (code `qrError` du contrôle du montant).
		'invalid-spc-payload', 'invalid-iban', 'pdf-render-error',
		'file-read-error', 'field-too-long', 'qr-amount-out-of-range'
	],
	// ⚠️ angle mort assumé — valeurs produites par le backend Rust, déclarées APRÈS
	// transformation (`info.replace(/_/g, '-')`), donc en tirets et non en snake_case.
	// Story 27-2 (#624) : + `bank-csv-currency-assumed` (profil sans colonne Devise).
	'bank-import-info-': [
		'bank-csv-profile-auto-matched', 'bank-csv-multiple-profile-matches',
		'bank-csv-currency-assumed'
	],
	// Story 26-1 (#620, AC3-bis) — `lib/features/bank-import/csv-line-error-label.ts`.
	'bank-import-csv-errors-': [
		'invalid-date', 'invalid-amount', 'ambiguous-debit-credit', 'empty-mandatory-field',
		'row-too-short', 'amount-sign-mismatch',
		// Story 27-2 (#624) — cellule Devise illisible.
		'invalid-currency',
		// #2372 — état de l'opération vide ou inconnu.
		'unknown-state'
	],
	// Story v016-2b (#816, AC-24) — `lib/features/bank-import/manual-statement-reason-label.ts`.
	'bank-import-manual-reason-': [
		'required', 'invalid-date', 'invalid-number', 'period-inverted', 'too-many-lines',
		'out-of-period', 'too-long', 'not-positive', 'too-many-decimals', 'too-many-digits',
		'unknown-direction',
		'balances-incomplete'
	],
	// Story tva1-1b (#394, AC-2) — `lib/features/vat-codes/vat-codes-labels.ts`, trois tables
	// gardées par G32 (`textes_coherents.rs`) ; suffixes à tirets pour les valeurs à trait bas.
	'vat-codes-kind-': ['sale', 'purchase', 'acquisition', 'outside', 'correction'],
	// Story 81-6 (AC-5, AC-6) — `lib/shared/utils/vat-method-label.ts`, l'assistant partagé des
	// méthodes de décompte (réglages et codes), gardé par G32 ; remplace `vat-codes-method-`.
	'vat-method-': ['effective', 'net-tax-rate', 'flat-rate'],
	// Story 81-5a (AC-6) — `lib/features/journal-entries/vat-entry-warnings.ts`.
	// Story 85-8a1 (AC-5) : le code d'achat sur un compte de produit.
	'journal-entries-vat-warning-': [
		'amount-deviation',
		'rate-missing-at-date',
		'purchase-code-on-revenue',
		'net-rate-missing',
		'net-rate-missing-other',
		'net-rate-method-mismatch',
		// Story 86-9 (R-10) : la ligne que le formulaire de la période ne comptera pas.
		'line-not-served-by-method'
	],
	// Story 85-4b (AC-8) — `lib/features/invoices/invoice-warnings.ts`, deux tables closes : les
	// avertissements d'une écriture de document (variantes de pays et de taux comprises), et les
	// raisons de `VAT_DOCUMENT_NOT_CODED` (86-4b y ajoute les siennes, 87-1b reformule `received`
	// (TDFN et forfait en reçu)).
	'invoices-warning-': [
		'rate-from-code', 'rate-missing-at-date', 'amount-deviation', 'proposal-not-applied',
		'proposal-not-applied-no-rate', 'country-domestic', 'country-foreign-vat-number',
		// Revue de code P1 de 85-4b (L2) : les variantes sans ligne (avertissements d'un article).
		'rate-from-code-no-line', 'rate-missing-at-date-no-line',
		// Story 85-7b (AC-12) : le fournisseur étranger d'un achat sans impôt préalable.
		'foreign-supplier-no-input-tax',
		// Story 85-7b (revue P1 M6) : les avertissements de groupe sur la fiche d'une facture fournisseur.
		'amount-deviation-group', 'rate-missing-at-date-group',
		// Story 85-6b2 (AC-4) : les avertissements de la case d'autoliquidation (trois cas du client).
		'reverse-charge-country-unknown', 'reverse-charge-country-not-eu', 'reverse-charge-no-vat-number',
		'reverse-charge-code-unchecked', 'reverse-charge-with-swiss-vat',
		// Story 87-6a1 (revue P1, M-3) : l'annulation d'un règlement après la transition reçu → convenu.
		'deferred-restored-after-transition',
		// Story 87-6c (AC-11) : le côté de cet avertissement, pour une facture fournisseur.
		'deferred-restored-side-purchase', 'deferred-restored-side-sale',
		// La régularisation de transition contre-passée avec son règlement.
		'transition-regularization-reversed', 'transition-to-reconfirm',
		// Story 87-8 : la facture validée hors inscription, ou dans une année non réglée.
		'vat-status-not-registered', 'vat-status-year-not-set',
		// Story 115-3b (#1609) — la facture émise ailleurs, créée par l'API.
		'external-vat-difference', 'original-pdf-missing'
	],
	// Story 85-5 : les raisons d'une diminution (avoir, solde).
	// Story 86-4b (AC-4) : `net-tax-rate` et `flat-rate` retirées (TDFN et taux forfaitaire convenus
	// sont servis) ; les raisons neuves de la vente d'une autre forme et du compte de charge.
	'invoices-not-coded-': [
		'received',
		'sale-method-differs',
		'sale-method-differs-tdfn',
		'sale-method-differs-separate-vat',
		'expense-nature-account',
		'origin-not-coded',
		// Story 85-8a1 (AC-1) : le repli d'une vente codée d'un code d'achat.
		'purchase-code-on-sale',
		'code-unusable-code',
		'code-unusable-expense',
		'code-unusable-account',
		'untaxed-part',
	],
	// Story 85-7b (AC-12) : les lignes qu'une année non servie ne compte pas, par forme.
	'invoices-uncounted-': ['acquisition', 'vat-only'],
	// Story 80-5c (AC-11) — les refus et les avertissements des loyers du mois.
	'leases-code-': [
		'period-already-invoiced', 'period-overlap', 'tenant-archived', 'charges-regime-not-available',
		'vat-year-not-set', 'vat-multi-month-unsupported', 'vat-code-not-found', 'vat-code-inactive',
		'vat-code-not-registered', 'vat-code-not-valid-for-method', 'vat-rate-missing-at-date', 'vat-code-required',
		'vat-status-to-confirm', 'invoice-not-found', 'invoice-not-from-lease', 'invoice-set-aside', 'optimistic-lock-conflict',
		'illegal-state-transition', 'fiscal-year-invalid', 'database-error', 'tenant-address-incomplete',
		'other-invoice-in-period'
	],
	// Story 81-1c (AC-13) : 235 ajouté, 383 retiré (le chiffre de la dette d'une acquisition se
	// déduit du taux ; celui de sa déduction, 400 ou 405, a déjà son libellé — Story 83-4a).
	// Story 81-6 (AC-2) : 200 retiré (total que le décompte calcule, chiffre d'aucun code).
	'vat-codes-box-': [
		'205', '220', '221', '225', '230', '235', '280', '400', '405', '410', '415', '420', '900',
		'910'
	],
	// Story tva1-3 (AC-16, C-3-27) — `lib/features/vat-settings/vat-settings-labels.ts`.
	'vat-settings-warning-': [
		'net-tax-rate-too-early', 'net-tax-rate-thresholds', 'effective-too-early',
		'flat-rate-too-short', 'flat-rate-periodicity-unconfirmed', 'new-registrant-net-tax-rate',
		'announcement-deadline-passed', 'yearly-too-short', 'yearly-return-too-early',
		'yearly-conditions', 'monthly-conditions', 'consideration-too-short',
		'received-not-authorized', 'mid-year-change', 'transition-entries-not-proposed',
		'year-not-registered', 'year-partially-registered', 'registration-years-not-set',
		'exemption-threshold'
	],
	'vat-settings-refusal-': [
		'periodicity-incompatible', 'flat-rate-not-allowed', 'registration-overlap', 'year-filed',
		'reason-required'
	],
	// Story 82-3c (AC-6, AC-8) — `lib/features/vat-recoding/vat-recoding.ts`, trois tables closes :
	// les motifs de refus (ensemble clos des `errorCode` de 82-3b, deux variantes comprises), les
	// sept raisons sans proposition, les remèdes aux gels.
	'vat-recoding-refusal-': [
		'not-found', 'optimistic-lock-conflict', 'fiscal-year-closed', 'later-fiscal-year-closed',
		'account-frozen', 'fx-revaluation', 'owned-by-vat-return', 'closed-period', 'closed-period-admin-only', 'unknown-line',
		'code-not-found', 'code-inactive', 'code-not-registered', 'code-not-registered-year-not-set',
		'code-not-valid-for-method', 'tax-line-not-allowed', 'tax-line-not-on-vat-account',
		'tax-line-jurisdiction-mismatch', 'base-line-on-vat-account', 'sale-code-on-expense-debit',
		'group-mixed-codes', 'tax-line-without-base', 'role-deferred-not-supported', 'before-first-year',
		'before-first-year-no-year', 'line-already-coded', 'received-mode', 'net-rate-vat-line',
		// Story 82-4b (AC-4, AC-6) — le code d'élément de l'appariement (82-4a) et sa variante sans rang.
		'pairing-no-longer-matches', 'pairing-no-longer-matches-no-line'
	],
	'vat-recoding-reason-': [
		'no-default', 'not-assessed', 'default-not-valid', 'received-mode', 'net-rate-vat-line',
		'vat-line-to-pair', 'entry-partly-coded'
	],
	// Story 84-4b (AC-15) : + les deux gels d'un décompte de TVA déposé ; Epic 84 (décision du
	// mainteneur) : + le verrou de période, qui fige le code TVA.
	'vat-recoding-remedy-': [
		'fiscal-year-closed',
		'later-fiscal-year-closed',
		'account-frozen-full',
		'vat-return-frozen',
		'vat-period-filed',
		'period-locked'
	],
	// Story 82-4b (AC-6) — `lib/features/vat-recoding/vat-pairing.ts`, table close des sept raisons
	// « à rattacher » propres à l'appariement (les deux partagées délèguent à `vat-recoding-reason-`).
	'vat-recoding-pairing-reason-': [
		'ambiguous', 'no-match', 'no-base', 'several-codes', 'rate-missing', 'deferred-vat-account',
		'not-assessed'
	],
	// Story 83-2b (AC-12) — `lib/features/vat-form/vat-form-labels.ts` ; les neuf codes de
	// `CodeAvertissementFormulaire::ALL` (dont les trois de 83-4a, développée avant : C-0-9).
	'vat-form-box-': ['200', '289', '299', '399', '479', '500', '510'],
	'vat-form-warning-': [
		'foreign-line-ignored', 'declared-base-ignored', 'box-unresolved', 'rate-missing-at-date',
		'tax-on-untaxed-code', 'line-outside-registration', 'non-deductible-not-split',
		'correction-negative', 'rate-of-other-period',
		// Story 85-8a1 (AC-6) : le dixième code.
		'purchase-code-on-revenue',
		// Story 86-5a1 (AC-29) : les trois codes de la méthode simple.
		'line-not-served-by-method', 'net-rate-missing', 'net-rate-method-mismatch'
	],
	'vat-form-unavailable-': ['year-not-set', 'not-registered', 'method-not-served', 'consideration-not-served'],
	'vat-form-period-': ['monthly', 'quarterly', 'half-yearly', 'yearly'],
	// Story 83-3b (AC-12) — `lib/features/vat-form/vat-concordance-labels.ts`.
	'vat-form-concordance-kind-': [
		'uncoded-line-on-vat-account', 'coded-line-not-counted', 'tax-line-off-vat-account',
		'tax-line-on-other-side', 'tax-amount-deviation',
		// Story tva4b-2 (AC-6).
		'settlement-entry-of-other-period'
	],
	'vat-form-concordance-reason-': ['foreign-code', 'deferred-role', 'base-role', 'form-warning'],
	'vat-form-concordance-status-': ['balanced', 'amount-deviations-only', 'discrepancies'],
	// Story 84-6b (AC-13) — `lib/features/vat-returns/vat-return-documents.ts` : les genres d'une
	// pièce (`xml_sent`, `portal_pdf`, `other`) et les deux avertissements connus de l'ajout
	// (`VAT_DOCUMENT_ALREADY_ATTACHED`, `VAT_XML_SENT_DIFFERS`) ; un code inconnu s'affiche par le
	// message du serveur.
	'vat-returns-documents-kind-': ['xml-sent', 'portal-pdf', 'other'],
	'vat-returns-documents-': ['already-attached', 'xml-differs'],
	// Story 86-2 (AC-12) — `lib/features/vat-activities/vat-activities-labels.ts`.
	'vat-activities-refusal-': [
		'activity-duplicate', 'activity-not-found', 'activity-in-use', 'net-rate-technical-mismatch'
	],
	'vat-activities-warning-': [
		'net-rate-method-mismatch', 'share-above-threshold', 'net-rate-lapsed', 'net-rate-changed-after-filing'
	],
	// Story 70-1b-1 (#1832) — `routes/(app)/products/+page.svelte`, `typeLabel` : les six codes de
	// `kesh_core::products::ProductType::ALL`. Un code hors des six se lit « Autre (type non
	// reconnu) » (`product-form-type-unknown`, hors de ce préfixe).
	'product-type-': ['goods', 'service', 'rent', 'subscription', 'membership', 'other']
};

/**
 * ⚠️ **TROISIÈME ensemble ouvert, et il n'a pas de préfixe** : `vat-rates/+page.svelte:52`
 * écrit `i18nMsg(r.label, r.label)` — **la clé elle-même vient de la colonne
 * `vat_rates.label`**, un `VARCHAR` libre sans contrainte `CHECK`. Aucune énumération
 * n'est possible : ce site figure à l'inventaire des non résolus et y restera.
 *
 * Les trois ensembles ouverts de cette story sont donc `vat-category-*`,
 * `bank-import-info-*` et celui-ci. *Aucune garde ne les borne, et c'est écrit plutôt
 * que découvert.*
 *
 * (`:52` → `:54` le 2026-11-04, v0172-correctifs : deux lignes d'import de
 * `formatSwissDate` ajoutées au-dessus, #880 ; `:54` → `:62` le 2026-11-27, 64-1 : huit
 * lignes d'import et de type du validateur ajoutées au-dessus, #1178 ; `:62` → `:63` le
 * 2026-11-27, revue P1 de la 64-1 : import d'`isUnknownOutcome`, R1-7 ; `:63` → `:60` le
 * 2026-12-04, tva1-1b : `categoryLabel` (cinq lignes) retiré au profit de l'assistant partagé,
 * deux lignes d'import ajoutées, relevé par la garde après le retrait ; `:60` → `:64` le
 * 2026-12-05, tva1-2b : import de `resetVatRatesCache` et son commentaire, quatre lignes ;
 * `:64` → `:65` le 2026-12-07, fusion de la v0.25.0 : l'import unique de la 89-7 (#1933), par
 * `$lib/features/vat-rates`, garde le commentaire de la tva1-2b, une ligne de plus ; `:65` →
 * `:70` le 2026-12-13, Story 85-4b (AC-18) : import de `formatSwissRate` et commentaire du taux
 * passé au gabarit `product-vat-*`, relevé par la garde.)
 */
const ANGLE_MORT_CLE_EN_COLONNE = 'routes/(app)/settings/vat-rates/+page.svelte:70';

/**
 * ⚠️ **QUATRIÈME ensemble ouvert, de la même sorte que le troisième** (Story tva1-1b, #394) :
 * le libellé d'un code TVA, `codeLabel`, écrit `i18nMsg(c.label, c.label)` — la clé vient de
 * la colonne `vat_codes.label` (une clé `vat-code-std-…` pour un code du jeu suisse, un texte
 * libre sinon). Site unique de l'écran des codes, épinglé à la ligne comme le précédent.
 * (`:86` → `:72` le 2026-12-05, Story 81-6 : la table des méthodes et `methodLabel`, quatorze
 * lignes, retirées au profit de l'assistant partagé `vat-method-label.ts`.) (`:72` → `:73` le
 * 2026-12-07, Story 83-4a : l'import de `isFormBoxAllowed` pour `formBoxDisplay`.)
 */
const ANGLE_MORT_LIBELLE_DE_CODE = 'lib/features/vat-codes/vat-codes-labels.ts:73';

/**
 * ⚠️ **CINQUIÈME ensemble ouvert, de la même sorte** (Story 81-1c, AC-13) : la description d'un
 * code du jeu, `codeDescription`, écrit `i18nMsg(cle, '')` où `cle` est le libellé du code
 * (colonne `vat_codes.label`) suivi de `-description`. Second site non résolu de l'écran des
 * codes, épinglé à la ligne. (`:104` → `:90` le 2026-12-05, Story 81-6, même retrait ; `:90` →
 * `:91` le 2026-12-07, Story 83-4a, même import.)
 */
const ANGLE_MORT_DESCRIPTION_DE_CODE = 'lib/features/vat-codes/vat-codes-labels.ts:91';

/**
 * Cardinalité attendue de chaque préfixe dynamique — **la contrepartie des valeurs
 * écrites en dur**, et elle manquait.
 *
 * ⚠️ Sans elle, `MOTIFS_DYNAMIQUES` peut **rétrécir en silence** : un « nettoyage » qui
 * retire deux valeurs de `journal-` sort deux clés de couverture sans qu'un seul test
 * rougisse — mutation exécutée en passe 3 de revue, **neuf tests verts**. Le docstring
 * de ce fichier promettait pourtant cette protection depuis le premier jet.
 *
 * L'invariant est **à deux places** : pour rétrécir une famille sans bruit, il faudrait
 * éditer la table ET ce compteur. C'est peu, mais c'est exactement ce qui sépare une
 * garde d'une déclaration d'intention.
 *
 * ⚠️ **QUATRIÈME angle mort, écrit ici faute de pouvoir le fermer** : `findRelays`
 * travaille **par fichier**. Un relais qui serait *importé* d'un module partagé ne
 * serait recensé nulle part — et, contrairement aux autres trous, **aucun compteur ne
 * bougerait**. La règle DRY du dépôt pousse vers cette extraction : les six relais
 * actuels sont six copies de la même fonction de trois lignes (sept jusqu'à la 25-6-a,
 * qui a retiré celui de la page d'accueil). À traiter en 23-2.
 */
// ⚠️ La carte des codes d'erreur d'import est LUE depuis la production, plus recopiée :
// tant qu'elle vivait dans le composant, une entrée ajoutée passait tous les gates au vert
// (mutation exécutée en passe 4 de la 23-3 : 111 tests verts sur une 11e entrée fantôme).
// Les six autres motifs restent énumérés — même dette, à extraire de la même façon.
const CARDINALITES: Record<string, number> = {
	'journal-': 5,
	'account-type-': 4,
	'due-dates-filter-': 4,
	'reports-filename-': 4,
	'vat-category-': 5,
	'reminders-error-': 15,
	'imported-supplier-invoices-error-': Object.keys(IMPORT_ERROR_LABELS).length,
	'bank-import-info-': 3,
	// Story 26-1 : LUE depuis la production, comme la carte des erreurs d'import.
	'bank-import-csv-errors-': Object.keys(CSV_LINE_ERROR_LABELS).length,
	// Story v016-2b (#816) : LUE depuis la production, comme les deux précédentes.
	'bank-import-manual-reason-': Object.keys(MANUAL_STATEMENT_REASON_LABELS).length,
	// Story tva1-1b (#394) : LUES depuis la production, comme les trois précédentes.
	'vat-codes-kind-': Object.keys(VAT_CODE_KIND_LABELS).length,
	// Story 81-6 (AC-6) : l'assistant partagé des méthodes, LU depuis la production.
	'vat-method-': Object.keys(VAT_METHOD_LABELS).length,
	'vat-codes-box-': Object.keys(VAT_CODE_FORM_BOX_LABELS).length,
	// Story tva1-3 (AC-16) : LUES depuis la production, comme les trois précédentes.
	'vat-settings-warning-': Object.keys(VAT_SETTINGS_WARNING_LABELS).length,
	'vat-settings-refusal-': Object.keys(VAT_SETTINGS_REFUSAL_LABELS).length,
	// Story 81-5a (AC-6) : LUE depuis la production, comme les précédentes.
	'journal-entries-vat-warning-': Object.keys(VAT_ENTRY_WARNING_LABELS).length,
	// Story 85-4b (AC-8) : LUES depuis la production, comme les précédentes.
	'invoices-warning-': Object.keys(INVOICE_WARNING_LABELS).length,
	'invoices-not-coded-': Object.keys(NOT_CODED_REASON_LABELS).length,
	// Story 85-7b (AC-12) : LUE depuis la production, comme les précédentes.
	'invoices-uncounted-': Object.keys(UNCOUNTED_LINE_LABELS).length,
	// Story 80-5c (AC-11) : LUE depuis la production, comme les précédentes.
	'leases-code-': Object.keys(LEASE_BATCH_LABELS).length,
	// Story 82-3c (AC-8) : LUES depuis la production, comme les précédentes.
	'vat-recoding-refusal-': Object.keys(VAT_RECODING_REFUSAL_LABELS).length,
	'vat-recoding-reason-': Object.keys(VAT_RECODING_REASON_LABELS).length,
	'vat-recoding-remedy-': Object.keys(VAT_RECODING_REMEDY_LABELS).length,
	// Story 82-4b (AC-6) : LUE depuis la production, comme les précédentes.
	'vat-recoding-pairing-reason-': Object.keys(VAT_PAIRING_REASON_LABELS).length,
	// Story 83-2b (AC-12) : LUES depuis la production, comme les précédentes.
	'vat-form-box-': Object.keys(VAT_FORM_BOX_LABELS).length,
	'vat-form-warning-': Object.keys(VAT_FORM_WARNING_LABELS).length,
	'vat-form-unavailable-': Object.keys(VAT_FORM_UNAVAILABLE_LABELS).length,
	'vat-form-period-': Object.keys(VAT_FORM_PERIOD_LABELS).length,
	// Story 83-3b (AC-12) : LUES depuis la production, comme les précédentes.
	'vat-form-concordance-kind-': Object.keys(CONCORDANCE_KIND_LABELS).length,
	'vat-form-concordance-reason-': Object.keys(CONCORDANCE_REASON_LABELS).length,
	'vat-form-concordance-status-': Object.keys(CONCORDANCE_STATUS_LABELS).length,
	// Story 84-6b (AC-13) : LUES depuis la production, comme les précédentes.
	'vat-returns-documents-kind-': Object.keys(VAT_RETURN_DOCUMENT_KIND_LABELS).length,
	'vat-returns-documents-': Object.keys(VAT_DOCUMENT_WARNING_LABELS).length,
	// Story 86-2 (AC-12) : LUES depuis la production, comme les précédentes.
	'vat-activities-refusal-': Object.keys(VAT_ACTIVITIES_REFUSAL_LABELS).length,
	'vat-activities-warning-': Object.keys(VAT_ACTIVITIES_WARNING_LABELS).length,
	// Story 70-1b-1 : les six types d'article, écrits en dur comme `reminders-error-`.
	'product-type-': 6
};

/**
 * **Les familles résolues de l'inventaire (D4-ter, étape 4).**
 *
 * Ces clés atteignent `i18nMsg` sans jamais s'écrire comme littéral au site d'appel :
 * elles vivent dans une table de données (`i18nKey`, `labelKey`), dans un index
 * (`LABEL_KEY[status]`), dans un ternaire, ou sont fabriquées par une fonction
 * (`accountRoleKey`) ou par un gabarit affecté à une variable (`AccountingTooltip`).
 *
 * ⚠️ **C'est ce trou qui a laissé QUATRE ENTRÉES DE LA BARRE DE NAVIGATION** —
 * `nav-credit-notes`, `nav-email-templates`, `nav-projects`,
 * `nav-supplier-invoices-import` — s'afficher en français dans les quatre langues,
 * hors de tout décompte, jusqu'à la passe 3 de revue de cette story.
 *
 * ⚠️ **Valeurs EN DUR**, comme celles de `MOTIFS_DYNAMIQUES` et pour la même raison :
 * les lire depuis la production rendrait le test vert à vide si la table se vidait.
 */
const FAMILLES_RESOLUES: Record<string, readonly string[]> = {
	// table `navGroups` de routes/(app)/+layout.svelte (champ `i18nKey`) — menu principal
	'nav-': [
		'home', 'contacts', 'products', 'invoices', 'invoicing-due-dates', 'invoicing-reminders',
		'credit-notes', 'supplier-invoices', 'supplier-invoices-import', 'payment-batches',
		'accounts', 'fiscal-years', 'bank-accounts', 'bank-profiles', 'reconciliation-rules',
		'projects', 'export-global', 'settings', 'opening-balances', 'email-templates',
		'admin-backup', 'admin-restore',
		// Story 25-1c-b1 (#378) — l'écran du journal d'audit.
		'audit-log',
		// Story 32-7 (refs #723, 2026-10-27) — l'écran du serveur MCP. ⚠️ Cette famille
		// exige que la clé existe au catalogue fr-CH, non que son repli `'Serveur MCP'` égale
		// la valeur fr-CH ; et `'nav-'` n'est pas à couverture close : un oubli ici ne rougit
		// pas (angle mort de #758, C-32-7-23).
		'admin-mcp',
		// Story 32-8c (refs #723) — l'écran des envois du serveur MCP.
		'admin-mcp-sends',
		// Story 32-10b (refs #723, 2026-10-27) — l'écran des prompts du serveur MCP.
		'admin-mcp-prompts',
		// Story 83-2b (AC-1) — l'écran Mensuel → Décompte TVA.
		'vat-form',
		// Story 80-6, lot A (refs #223) — le groupe « Loyers et baux » et son entrée « Baux » ;
		// Story 80-4c — son entrée « Immeubles ».
		// Story 80-5c — son entrée « Loyers du mois ».
		'loyers-baux', 'leases', 'leases-month', 'buildings'
	],
	// routes/(app)/reports/+page.svelte:628 — table `labelKey` des onglets (Story 83-6 :
	// l'onglet TVA retiré, sa clé de libellé avec lui)
	'reports-': [
		'balance-sheet', 'income-statement', 'trial-balance', 'journals',
		'project-expenses', 'project-return', 'aged-balance'
	],
	// lib/features/invoices/PaymentStatusBadge.svelte:33 — index `LABEL_KEY[status]`
	'payment-status-': ['paid', 'unpaid', 'overdue'],
	// accounts/+page.svelte:62, opening-balances:133, BalanceSheetView:205 —
	// clé FABRIQUÉE par `accountRoleKey()` depuis `ACCOUNT_ROLES`
	'account-role-': [
		'receivable', 'default-revenue', 'payable', 'vat-recoverable', 'vat-payable',
		'vat-settlement', 'equity-capital', 'equity-other', 'retained-earnings',
		'current-year-result', 'none', 'archived-hint',
		// Story 81-5b (AC-1) — les deux rôles différés.
		'vat-payable-deferred', 'vat-recoverable-deferred'
	],
	// routes/(app)/contacts/+page.svelte:646, :732, :829 — ternaire de littéraux
	'contact-type-': ['personne', 'entreprise'],
	// lib/features/bank-import/BankProfileForm.svelte:256 — ternaire de littéraux
	'bank-import-profile-labels-': [
		'bank-name', 'filename-pattern', 'filename-pattern-help', 'date-format',
		'field-separator', 'decimal-separator', 'encoding', 'header-row-count',
		'column-mapping', 'use-debit-credit-split', 'update', 'create'
	],
	// lib/shared/components/AccountingTooltip.svelte:49, :51 — gabarit affecté à une
	// variable (`const naturalKey = $derived(...)`), invisible en position d'argument
	'tooltip-': [
		'balanced-natural', 'balanced-technical', 'credit-natural', 'credit-technical',
		'debit-natural', 'debit-technical', 'journal-natural', 'journal-technical'
	]
};

/**
 * Les 34 sites de gabarit, **confrontés et non produits**.
 *
 * (Story 70-1b-1, #1832, reprise de main v0.29.0 dans l'Epic 70 : 33 → 34, le libellé du type
 * d'article de `routes/(app)/products/+page.svelte`.)
 *
 * (Story 84-6b : 28 → 30, les deux tables de `vat-return-documents.ts`.)
 *
 * (Fusion de epic/tva-3-xml dans epic/tva-4-depots, 2026-12-08 : les quatre sites de
 * `vat-recoding.ts` et `vat-pairing.ts` (82-3c, 82-4b) et les sept de `vat-form-labels.ts` et
 * `vat-concordance-labels.ts` (83-2b, 83-3b), depuis la base commune 18 moins l'entrée
 * retirée par 82-1b. Ce commentaire disait « 17 » côté 82, recompté sur la liste.)
 *
 * (Story 83-3b : 22 → 25, les trois tables de `vat-concordance-labels.ts`.)
 *
 * (Story 83-2b : 18 → 22, les quatre tables de `vat-form-labels.ts`.)
 *
 * (Story 26-1 : 10 → 11, `csv-line-error-label.ts`. Story v016-2b, #816 : 11 → 12,
 * `manual-statement-reason-label.ts`. Story tva1-1b, #394 : 12 → 15, les trois tables de
 * `vat-codes-labels.ts` ; l'entrée `vat-category-` de la page des taux remplacée par
 * l'assistant partagé `vat-category-label.ts`. Story tva1-3 : les deux tables de
 * `vat-settings-labels.ts` (17 à la reprise de l'Epic 81). Story 81-6 : l'entrée
 * `vat-codes-method-` de `vat-codes-labels.ts` remplacée par l'assistant partagé
 * `vat-method-label.ts`. Story 81-5a : 17 → 18, `vat-entry-warnings.ts` ; ce commentaire disait
 * « 15 » depuis la reprise de l'Epic 81, recompté sur la liste. Story 82-1b : 18 → 17,
 * l'entrée `vat-category-` de l'ancien assistant d'achat retirée avec lui.)
 *
 * ⚠️ Le développeur ne doit pas *fabriquer* cette liste par l'extraction — c'est elle
 * qui a déjà échoué cinq fois. Il la *compare*. Un simple compte laisserait d'ailleurs
 * passer un ajout compensant un retrait.
 */
const SITES_GABARIT_ATTENDUS: readonly string[] = [
	'lib/features/bank-import/BankImportUpload.svelte  bank-import-info-',
	'lib/features/journal-entries/JournalEntryForm.svelte  journal-',
	'lib/features/reminders/reminder-error-label.ts  reminders-error-',
	'lib/features/reports/reports.api.ts  reports-filename-',
	'routes/(app)/accounts/+page.svelte  account-type-',
	'routes/(app)/invoices/due-dates/+page.svelte  due-dates-filter-',
	'routes/(app)/journal-entries/+page.svelte  journal-',
	'lib/shared/utils/vat-category-label.ts  vat-category-',
	'lib/features/imported-supplier-invoices/error-label.ts  imported-supplier-invoices-error-',
	'lib/features/bank-import/csv-line-error-label.ts  bank-import-csv-errors-',
	'lib/features/bank-import/manual-statement-reason-label.ts  bank-import-manual-reason-',
	'lib/features/vat-codes/vat-codes-labels.ts  vat-codes-kind-',
	'lib/shared/utils/vat-method-label.ts  vat-method-',
	'lib/features/vat-codes/vat-codes-labels.ts  vat-codes-box-',
	'lib/features/vat-settings/vat-settings-labels.ts  vat-settings-warning-',
	'lib/features/vat-settings/vat-settings-labels.ts  vat-settings-refusal-',
	'lib/features/journal-entries/vat-entry-warnings.ts  journal-entries-vat-warning-',
	// Story 85-4b (AC-8) — les deux tables des avertissements d'une écriture de document.
	'lib/features/invoices/invoice-warnings.ts  invoices-warning-',
	'lib/features/invoices/invoice-warnings.ts  invoices-not-coded-',
	'lib/features/invoices/invoice-warnings.ts  invoices-uncounted-',
	// Story 80-5c (AC-11) — la table des loyers du mois.
	'lib/features/leases/lease-batch-labels.ts  leases-code-',
	// Story 82-3c (AC-8) — un site de gabarit par table close de l'écran du recodage.
	'lib/features/vat-recoding/vat-recoding.ts  vat-recoding-refusal-',
	'lib/features/vat-recoding/vat-recoding.ts  vat-recoding-reason-',
	'lib/features/vat-recoding/vat-recoding.ts  vat-recoding-remedy-',
	// Story 82-4b (AC-6) — le site de gabarit de `raisonARattacher`.
	'lib/features/vat-recoding/vat-pairing.ts  vat-recoding-pairing-reason-',
	// Stories 83-2b et 83-3b — les tables de l'écran *Décompte TVA* et de la concordance.
	'lib/features/vat-form/vat-form-labels.ts  vat-form-box-',
	'lib/features/vat-form/vat-form-labels.ts  vat-form-warning-',
	'lib/features/vat-form/vat-form-labels.ts  vat-form-unavailable-',
	'lib/features/vat-form/vat-form-labels.ts  vat-form-period-',
	'lib/features/vat-form/vat-concordance-labels.ts  vat-form-concordance-kind-',
	'lib/features/vat-form/vat-concordance-labels.ts  vat-form-concordance-reason-',
	'lib/features/vat-form/vat-concordance-labels.ts  vat-form-concordance-status-',
	// Story 84-6b — les genres d'une pièce et les avertissements de son ajout.
	'lib/features/vat-returns/vat-return-documents.ts  vat-returns-documents-kind-',
	'lib/features/vat-returns/vat-return-documents.ts  vat-returns-documents-',
	// Story 86-2 (AC-12) — les deux tables de l'écran des activités.
	'lib/features/vat-activities/vat-activities-labels.ts  vat-activities-refusal-',
	'lib/features/vat-activities/vat-activities-labels.ts  vat-activities-warning-',
	'routes/(app)/products/+page.svelte  product-type-'
];

/**
 * Préfixes dont **toutes** les clés du catalogue sont demandées par le frontend, donc
 * pour lesquels une clé orpheline est un défaut. Repris du second contrôle de
 * `duplicate-i18n-keys.test.ts` (story 22-2b), que cette garde remplace.
 *
 * ⚠️ **Ne se généralise PAS** : le catalogue sert aussi `kesh-qrbill` et `kesh-report`
 * pour les PDF, si bien qu'une clé sans demandeur côté frontend n'est pas orpheline pour
 * autant — `reports-filename-*` en donne le contre-exemple, avec 7 clés déclarées pour
 * 4 valeurs de `ReportType` (5 jusqu'à la Story 83-6, qui retire `vat`). La liste s'étend story par story, jamais par défaut.
 */
const PREFIXES_A_COUVERTURE_CLOSE: readonly string[] = ['contact-duplicate-', 'settings-invoicing-'];

// ⚠️ **`settings-invoicing-` entre ici à la story 23-7 (#328), et son cas est INSTRUCTIF.**
// Ses douze clés existaient dans les quatre catalogues, **traduites**, et le code n'en
// demandait aucune : l'écran affichait du français en dur pendant que ses traductions
// dormaient au catalogue. C'est le **miroir** de #316 — là, le code réclame des clés
// absentes ; ici, des clés attendent un code qui ne les appelle pas — et **aucune garde ne
// voyait ce sens-là** : le moissonneur ne relève que les clés *demandées et absentes*, la
// parité ne compare que les catalogues entre eux. La couverture close est le seul dispositif
// du dépôt qui ferme ce sens, et elle ne vaut que par préfixe déclaré.
//
// ⚠️ Le préfixe n'est devenu clos qu'après retrait de `settings-invoicing-format-too-long`,
// dernière orpheline : son message est désormais servi par `invoices-format-error-too-long`
// (le validateur ayant migré dans `features/invoices/`, où le lint d'ownership impose ce
// préfixe). La garder aurait été garder un doublon **traduit quatre fois** et jamais lu.

// ─────────────────────────────────────────────────────────────────────────────

function clesDuCatalogue(locale: string): Set<string> {
	const texte = readFileSync(join(RACINE_FTL, locale, 'messages.ftl'), 'utf-8');
	const cles = new Set<string>();
	for (const ligne of texte.split('\n')) {
		const m = /^([a-zA-Z][\w-]*)\s*=/.exec(ligne);
		if (m) cles.add(m[1]);
	}
	return cles;
}

type Releve = {
	litteraux: Map<string, string>;
	gabarits: string[];
	nonResolus: string[];
	sitesTotal: number;
	clesDepuisTs: Set<string>;
};

/** Parcourt `src` et classe chaque site d'appel. */
function relever(): Releve {
	const litteraux = new Map<string, string>();
	const gabarits: string[] = [];
	const nonResolus: string[] = [];
	const clesDepuisTs = new Set<string>();
	let sitesTotal = 0;

	const parcourir = (rep: string) => {
		for (const e of readdirSync(rep, { withFileTypes: true })) {
			const chemin = join(rep, e.name);
			if (e.isDirectory()) {
				parcourir(chemin);
				continue;
			}
			// ⚠️ Les fichiers `.test.*` sont hors collecte (D5-bis) : `i18n.svelte.test.ts`
			// demande `une-cle` et `compteur`, clés FICTIVES qui doivent le rester.
			if (!dansLePerimetreDeFichier(e.name)) continue;

			const texte = readFileSync(chemin, 'utf-8');
			const relatif = chemin.replace(/^src\//, '');
			for (const site of findCallSites(texte)) {
				sitesTotal += 1;
				if (site.arg === null) {
					nonResolus.push(`${relatif}:${site.line}`);
				} else if (site.arg.kind === 'template') {
					const prefixe = site.arg.value.slice(0, site.arg.value.indexOf('${'));
					gabarits.push(`${relatif}  ${prefixe}`);
				} else {
					if (!litteraux.has(site.arg.value)) litteraux.set(site.arg.value, relatif);
					if (chemin.endsWith('.ts')) clesDepuisTs.add(site.arg.value);
				}
			}
		}
	};
	parcourir('src');
	return { litteraux, gabarits, nonResolus, sitesTotal, clesDepuisTs };
}

/** Les clés que le frontend demande RÉELLEMENT : littéraux ∪ expansions des motifs. */
function clesDemandees(r: Releve): Set<string> {
	const toutes = new Set(r.litteraux.keys());
	for (const table of [MOTIFS_DYNAMIQUES, FAMILLES_RESOLUES]) {
		for (const [prefixe, valeurs] of Object.entries(table)) {
			for (const v of valeurs) toutes.add(prefixe + v);
		}
	}
	return toutes;
}

// ─────────────────────────────────────────────────────────────────────────────

describe('garde i18n — les clés demandées existent au catalogue', () => {
	const releve = relever();
	const catalogues = Object.fromEntries(LOCALES.map((l) => [l, clesDuCatalogue(l)]));
	const fr = catalogues['fr-CH'];
	const dette = new Set(DETTE_CONNUE);

	it('la collecte ne passe pas à vide', () => {
		// Bornes anti-test-muet : un motif d'extraction cassé rendrait tout ce qui suit
		// vert sans rien vérifier.
		expect(releve.litteraux.size).toBeGreaterThanOrEqual(ATTENDU.litterauxMin);
		// ⚠️ Borne par EXTENSION, posée à la valeur mesurée et non « mesuré moins une
		// marge » : deux des cinq clés `.ts` viennent d'appels multi-lignes en TypeScript
		// pur (`notify.ts`). Une borne à 3 serait verte sur leur perte.
		expect(releve.clesDepuisTs.size).toBeGreaterThanOrEqual(ATTENDU.clesDepuisTsMin);
		expect(releve.sitesTotal).toBe(ATTENDU.sitesTotal);
	});

	it('toute clé demandée existe au catalogue, ou figure à la dette connue', () => {
		const absentes: string[] = [];
		for (const cle of clesDemandees(releve)) {
			if (fr.has(cle) || dette.has(cle)) continue;
			absentes.push(`${cle}  (${releve.litteraux.get(cle) ?? 'expansion de motif'})`);
		}
		expect(absentes, `clés demandées et absentes des catalogues :\n  ${absentes.join('\n  ')}`)
			.toEqual([]);
	});

	it("l'allowlist de dette ne se fossilise pas", () => {
		const demandees = clesDemandees(releve);
		const obsoletes: string[] = [];
		for (const cle of DETTE_CONNUE) {
			if (fr.has(cle)) obsoletes.push(`${cle} : désormais au catalogue — retirer la ligne`);
			else if (!demandees.has(cle))
				// ⚠️ DEUX causes, et la seconde se vérifie d'abord : la feature a été
				// retirée (retirer la ligne), ou l'extracteur ne la voit plus (le réparer).
				obsoletes.push(`${cle} : plus demandée — feature retirée, OU extracteur cassé`);
		}
		expect(obsoletes, `entrées de dette obsolètes :\n  ${obsoletes.join('\n  ')}`).toEqual([]);
	});

	// ⚠️ **LE VERROU DE CLÔTURE DE L'EPIC 23 (story 23-6, 2026-08-22).** Les deux tests
	// ci-dessus tiennent la liste *cohérente* ; celui-ci la tient **vide**. Sans lui, rien
	// n'empêcherait d'y rajouter une ligne pour faire passer un gate — et le seul usage que
	// cette liste ne doit jamais avoir est précisément celui-là.
	//
	// ⚠️ **Ce n'est pas un test de forme : c'est ce qui rend la garde INCONDITIONNELLE.**
	// Tant que la liste pouvait accueillir une entrée, une clé manquante avait une issue
	// silencieuse ; désormais elle n'en a plus qu'une, écrire la valeur dans les quatre
	// catalogues. La liste a compté **317 clés** au kickoff de l'epic.
	//
	// ⚠️ **Si ce test rougit, la réparation n'est JAMAIS de le modifier.** Le message
	// d'échec nomme les clés : elles se traduisent, elles ne se tolèrent pas. Rouvrir
	// l'allowlist demanderait une décision de projet écrite — pas un patch de gate.
	it("l'allowlist de dette est VIDE — la garde i18n est inconditionnelle", () => {
		expect(
			[...DETTE_CONNUE],
			`la dette i18n est close depuis la story 23-6 : ces clés se TRADUISENT dans les ` +
				`quatre catalogues, elles ne se réinscrivent pas ici`,
		).toEqual([]);
	});

	it('les 6 relais locaux sont recensés — cardinalité assertée', () => {
		// ⚠️ **Ce garde-fou manquait au premier jet, alors que la tâche le déclarait fait.**
		// Sans lui, un huitième relais ajouté sans que le test le sache rendrait TOUTES
		// ses clés invisibles, en silence — le défaut que le recensement des relais avait
		// été créé pour clore, et qui avait déjà coûté 29 clés et un dossier entier.
		const trouves = new Set<string>();
		const parcourir = (rep: string) => {
			for (const e of readdirSync(rep, { withFileTypes: true })) {
				const chemin = join(rep, e.name);
				if (e.isDirectory()) {
					parcourir(chemin);
					continue;
				}
				if (!dansLePerimetreDeFichier(e.name)) continue;
				for (const nom of findRelays(masquerCommentaires(readFileSync(chemin, 'utf-8')))) {
					trouves.add(`${chemin}:${nom}`);
				}
			}
		};
		parcourir('src');
		expect(trouves.size, `relais recensés :\n  ${[...trouves].join('\n  ')}`).toBe(ATTENDU.relais);
	});

	it('le troisième ensemble ouvert est nommé, pas seulement compté', () => {
		// AC7-ter : les trois ensembles ouverts portent un commentaire. Les deux premiers
		// ont un préfixe et vivent dans MOTIFS_DYNAMIQUES ; le troisième n'en a pas — sa
		// clé vient d'une colonne libre —, il est donc nommé par son site.
		expect(releve.nonResolus).toContain(ANGLE_MORT_CLE_EN_COLONNE);
		// Story tva1-1b : le quatrième, le libellé d'un code TVA, de la même sorte.
		expect(releve.nonResolus).toContain(ANGLE_MORT_LIBELLE_DE_CODE);
		// Story 81-1c : le cinquième, la description d'un code du jeu.
		expect(releve.nonResolus).toContain(ANGLE_MORT_DESCRIPTION_DE_CODE);
	});

	it('chaque préfixe dynamique porte sa cardinalité — la table ne rétrécit pas en silence', () => {
		expect(Object.keys(CARDINALITES).sort()).toEqual(Object.keys(MOTIFS_DYNAMIQUES).sort());
		for (const [prefixe, valeurs] of Object.entries(MOTIFS_DYNAMIQUES)) {
			expect(valeurs.length, `${prefixe} : ${valeurs.length} valeurs déclarées`).toBe(
				CARDINALITES[prefixe]
			);
		}
	});

	it('les 30 préfixes dynamiques sont déclarés, et leurs 34 sites confrontés', () => {
		expect([...new Set(releve.gabarits)].sort()).toEqual([...SITES_GABARIT_ATTENDUS].sort());
		expect(releve.gabarits.length).toBe(ATTENDU.sitesGabarit);
		const prefixesVus = new Set(releve.gabarits.map((g) => g.split('  ')[1]));
		expect([...prefixesVus].sort()).toEqual(Object.keys(MOTIFS_DYNAMIQUES).sort());
	});

	it('les familles résolues de l\'inventaire couvrent bien leurs clés du catalogue', () => {
		// Chaque famille déclarée doit correspondre à des clés réelles : une famille dont
		// aucune valeur n'existerait au catalogue signalerait une table renommée ou vidée.
		for (const [prefixe, valeurs] of Object.entries(FAMILLES_RESOLUES)) {
			const auCatalogue = valeurs.filter((v) => fr.has(prefixe + v)).length;
			expect(auCatalogue, `${prefixe} : aucune de ses ${valeurs.length} valeurs au catalogue`)
				.toBeGreaterThan(0);
		}
	});

	it("l'inventaire des sites non résolus est borné", () => {
		// ⚠️ **L'assertion qui porte la garantie.** Elle ne dépend d'aucune énumération de
		// formes : un site d'une forme inconnue y tombe automatiquement. Si elle rougit,
		// un nouveau site d'indirection est apparu — il doit être RÉSOLU (ses clés
		// déclarées) ou ÉCRIT comme angle mort, jamais simplement recompté.
		expect(
			releve.nonResolus.length,
			`sites dont le premier argument n'est ni littéral ni gabarit :\n  ${releve.nonResolus.join('\n  ')}`
		).toBe(ATTENDU.sitesNonResolus);
		// ⚠️ **8 de ces 33 sont des DÉCLARATIONS de fonction**, pas des sites d'appel :
		// `function msg(key: string, …)` et la déclaration d'`i18nMsg` elle-même sont
		// capturées par le motif `nom(`. Avec les 7 corps `return i18nMsg(key, fallback)`,
		// **15 des 33 sont du boilerplate de relais**. Vérifié en passe 3 de revue contre
		// les parseurs TypeScript et Svelte : 1485 sites d'appel réels, tous concordants.
	});

	it('aucune clé orpheline sur les préfixes à couverture close', () => {
		expect(PREFIXES_A_COUVERTURE_CLOSE.length).toBeGreaterThanOrEqual(1);
		const demandees = clesDemandees(releve);
		const couvertes = [...fr].filter((k) =>
			PREFIXES_A_COUVERTURE_CLOSE.some((p) => k.startsWith(p))
		);
		expect(couvertes.length).toBeGreaterThanOrEqual(5);
		const orphelines = couvertes.filter((k) => !demandees.has(k));
		expect(orphelines, `clés au catalogue que personne ne demande :\n  ${orphelines.join('\n  ')}`)
			.toEqual([]);
	});
});
