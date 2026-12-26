/**
 * Les motifs qui empêchent d'annuler une **facture** fournisseur — Story 25-3-c (#454).
 *
 * ⛔ **Une famille de textes PROPRE**, et non la queue partagée
 * `settlement-cancel-blocked-*` : celle-ci dit « ce règlement », faux pour une
 * facture (même raison que la famille `reconciliation-cancel-blocked-*` de la
 * 25-3-b). Les codes sont ceux du serveur
 * (`supplier_invoices::supplier_invoice_cancel_blocker`), dans son ordre de
 * précédence ; l'union ne porte que ce qu'il **peut** rendre — le rang
 * `MATCHED_BANK_TRANSACTION`, inatteignable pour une écriture d'achat, y est
 * parce que le serveur ne le suppose pas.
 *
 * ⚠️ Les replis en dur disent **mot pour mot** le FTL fr-CH — le serveur rend
 * les mêmes clés quand il refuse (`crates/kesh-api/src/errors.rs`).
 *
 * Story 63-1 (#1754) : l'annulation est datée de l'écriture d'achat ; sous la
 * borne du verrou, le serveur rend `PERIOD_LOCKED` (borne en étiquette), et
 * `FISCAL_YEAR_INVALID` n'est plus produit (variante gardée, issue #1759).
 */
import { i18nMsg } from "$lib/shared/utils/i18n.svelte";
import {
  periodLockedThrough,
  vatPeriodFiledPeriod,
} from "$lib/shared/utils/settlement-cancel-blocked";

export type SupplierInvoiceCancelCode =
  // Story v017-4b (#849, AC-25) — rang 1 du serveur (AC-13 de la 4a) : un brouillon
  // ne s'annule pas. Le GET d'un brouillon le rend (AC-5 (7)) ; la fiche n'affiche pas
  // le bloc d'annulation d'un brouillon (AC-22), mais le type reste vrai.
  | "SUPPLIER_INVOICE_DRAFT"
  | "SUPPLIER_INVOICE_CANCELLED"
  // Story 87-2b (AC-9) — payée en contre-prestations reçues, son paiement a
  // déduit l'impôt préalable : le paiement s'annule d'abord.
  | "SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER"
  | "FISCAL_YEAR_CLOSED"
  // Story 15-1a2-0 (#518) — rang 2 bis : le lettrage de pièce figé par la période.
  | "LETTERING_ALL_LINES_IN_CLOSED_PERIODS"
  | "MATCHED_BANK_TRANSACTION"
  | "ACCOUNT_ARCHIVED"
  // Story 63-1 — l'écriture d'achat est sous la borne du verrou de période.
  | "PERIOD_LOCKED"
  // Story 85-5 (revue de code P3, M1) — écriture d'achat codée dans une période de TVA déposée.
  | "VAT_PERIOD_FILED"
  // Inatteignable depuis la Story 63-1 ; gardé (issue #1759).
  | "FISCAL_YEAR_INVALID"
  | "SUPPLIER_INVOICE_IN_PAYMENT_BATCH"
  // Story 87-3b (AC-5, sites 7 et 7 bis) — une écriture de transition TVA (art. 106 OTVA) porte sur
  // la facture (87-3a, AC-11), ou sa transition a été contre-passée (87-3a, D-19) ; codes de
  // `supplier_invoice_cancel_blocker`, après le lot de paiement.
  | "VAT_TRANSITION_POSTED_FOR_PIECE"
  | "VAT_TRANSITION_REVERSED_FOR_PIECE";

/**
 * Le texte affiché à la place du bouton « Annuler la facture ». `label`
 * porte le **numéro du compte** archivé, ou la **borne** du verrou de période
 * (`PERIOD_LOCKED`), ajoutée en date suisse.
 */
export function supplierInvoiceCancelMessage(
  code: SupplierInvoiceCancelCode,
  label: string | null,
): string {
  switch (code) {
    case "SUPPLIER_INVOICE_DRAFT":
      // La clé et le texte posés par la 4a (AC-13, C-v017-4-42) : un seul texte par
      // motif, partagé avec le serveur (`errors.rs`).
      return i18nMsg(
        "supplier-invoices-cancel-blocked-draft",
        "Cette facture est un brouillon : elle ne s'annule pas, car rien n'a été passé au journal.",
      );
    case "SUPPLIER_INVOICE_CANCELLED":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-cancelled",
        "Cette facture fournisseur est déjà annulée.",
      );
    case "SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-paid-with-vat-transfer",
        "Cette facture payée porte de l'impôt préalable déduit par son paiement, ou encore en attente : annulez d'abord ce paiement — ou, s'il est rapproché d'une transaction bancaire, ce rapprochement, et celui du paiement groupé en entier pour un paiement groupé — puis la facture.",
      );
    case "FISCAL_YEAR_CLOSED":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-fiscal-year-closed",
        "Cette facture appartient à un exercice clôturé : pour pouvoir l'annuler, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
      );
    case "LETTERING_ALL_LINES_IN_CLOSED_PERIODS":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-lettering-closed",
        "Cette facture est lettrée avec son paiement, et toutes les lignes de ce lettrage sont dans une période close : il est figé. Pour pouvoir l'annuler, prenez la date la plus récente du lettrage (en général celle du paiement) : si elle est sous le verrou de période, un administrateur doit faire reculer le verrou avant elle ; et si son exercice est suivi d'un exercice clôturé, ou clôturé lui-même, il doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
      );
    case "MATCHED_BANK_TRANSACTION":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-bank-match",
        "L'écriture d'achat de cette facture est rapprochée d'une transaction bancaire : annulez d'abord ce rapprochement.",
      );
    case "ACCOUNT_ARCHIVED": {
      const base = i18nMsg(
        "supplier-invoices-cancel-blocked-account-archived",
        "Un compte de l'écriture d'achat de cette facture a été archivé : réactivez-le pour pouvoir annuler la facture.",
      );
      return label ? `${base} (${label})` : base;
    }
    case "PERIOD_LOCKED":
      return periodLockedThrough(
        i18nMsg(
          "supplier-invoices-cancel-blocked-period-locked",
          "L'écriture d'achat de cette facture est dans une période verrouillée : pour pouvoir l'annuler, un administrateur doit faire reculer le verrou avant sa date.",
        ),
        label,
      );
    case "VAT_PERIOD_FILED":
      return vatPeriodFiledPeriod(
        i18nMsg(
          "supplier-invoices-cancel-blocked-vat-period-filed",
          "L'écriture d'achat de cette facture porte de la TVA codée dans une période de TVA déposée : elle ne s'annule pas. Corrigez par une écriture datée d'une période ouverte, ou demandez à un administrateur de rouvrir le décompte.",
        ),
        label,
      );
    // Inatteignable depuis la Story 63-1 (datée de l'achat) ; clé et repli gardés.
    case "FISCAL_YEAR_INVALID":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-no-fiscal-year",
        "Aucun exercice ouvert ne couvre la date du jour : créez-le pour pouvoir annuler cette facture.",
      );
    case "SUPPLIER_INVOICE_IN_PAYMENT_BATCH":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-in-payment-batch",
        "Cette facture figure dans un lot de paiement en cours : annulez d'abord le lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture du lot.",
      );
    // Story 87-3b — les clés posées par 87-3a (AC-16, D-19), partagées avec le serveur.
    case "VAT_TRANSITION_POSTED_FOR_PIECE":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-vat-transition-posted-for-piece",
        "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord. Une facture écrite en contre-prestations convenues ne s'annulera pas pour autant, car ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la contre-passation. Fermez-la alors en deux gestes, datés au plus tôt du jour de la contre-passation et faits avant de reconfirmer la transition : réglez-la par compte interne sur son compte de charge, puis corrigez l'impôt préalable par une écriture au code TVA de chaque ligne (charge au débit, impôt préalable au crédit, base sur la charge). Pour un achat réparti sur plusieurs comptes de charge, ou qui porte de l'impôt sur les acquisitions, faites vérifier ce point.",
      );
    case "VAT_TRANSITION_REVERSED_FOR_PIECE":
      return i18nMsg(
        "supplier-invoices-cancel-blocked-vat-transition-reversed",
        "La transition TVA (art. 106 OTVA) de cette facture a été contre-passée : elle ne s'annule plus, car ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la contre-passation. Fermez-la en deux gestes, datés au plus tôt du jour de la contre-passation et faits avant de reconfirmer la transition : réglez-la par compte interne sur son compte de charge, puis corrigez l'impôt préalable par une écriture au code TVA de chaque ligne (charge au débit, impôt préalable au crédit, base sur la charge). Pour un achat réparti sur plusieurs comptes de charge, ou qui porte de l'impôt sur les acquisitions, faites vérifier ce point.",
      );
    default: {
      const exhaustive: never = code;
      return exhaustive;
    }
  }
}
