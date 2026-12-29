#!/usr/bin/env node

/**
 * Lint script for i18n key-ownership validation.
 * Enforces that feature-specific keys are only used within their feature folder.
 * Global namespaces (error-*, tooltip-*, common-*, etc.) are allowed everywhere.
 */

import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const GLOBAL_NAMESPACES = ['error', 'tooltip', 'common', 'mode', 'shortcut', 'demo'];
const FEATURES_PATH = path.join(__dirname, '../src/lib/features');

// Known violations (pre-existing architectural issue #30)
// These components are shared across multiple features but reference feature-specific keys.
// TODO: Refactor to move keys to global namespace or reorganize components.
const KNOWN_VIOLATIONS = new Set([
  // Story 24-3 (#372), Story 116-4a (#2277) — le panneau de règlement et ses refus. Même dette #30
  // (dossier pluriel `invoices/` vs préfixe singulier `invoice-`) : le nombre d'entrées suit le
  // nombre de clés demandées.
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-settled-on-required',
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-settled-on-before-invoice-date',
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-settled-on-before-rent-advance',
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-amount-positive',
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-amount-over-due',
  // Story 25-4-c3-b (#476) — refus d'un montant à plus de deux décimales.
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-amount-scale',
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-bank-account-required',
  'src/lib/features/invoices/settle-invoice-refusal.ts:invoice-error-account-required',
  'src/lib/features/invoices/settle-left-notice.ts:invoice-settle-left-unknown',
  'src/lib/features/invoices/settle-left-notice.ts:invoice-settle-left-conflict',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-panel-open-note',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-dialog-title',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-dialog-body',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-type-label',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-type-bank',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-type-internal',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-bank-label',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-account-label',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-account-placeholder',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-amount-label',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-date-label',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-confirm',
  // Story 116-1 (#223) — un loyer réglé d'avance : même dette #30.
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-rent-advance-hint',
  // Story 120-3 (#2138) — l'avis des comptes non lus et son *Réessayer* (clé commune des listes).
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-settle-lists-load-error',
  'src/lib/features/invoices/SettleInvoicePanel.svelte:invoice-list-retry',
  // Story 20-3b2 — même architecture #30 (dossier pluriel `invoices/` vs
  // préfixe singulier `invoice-`) que MarkPaidDialog ci-dessus.
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-error-empty',
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-title',
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-to-label',
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-to-missing',
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-subject-label',
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-body-label',
  'src/lib/features/invoices/SendEmailDialog.svelte:invoice-send-email-confirm',
  // Story 21-6a — même architecture #30 (dossier pluriel `invoices/` vs
  // préfixe singulier `invoice-`). Le namespace `invoice-paused-*` a été
  // choisi cohérent avec les clés de liste factures déjà présentes dans les
  // FTL (`invoice-col-*`, `invoice-filter-*`) plutôt qu'avec le nom du dossier.
  'src/lib/features/invoices/DunningPausedBadge.svelte:invoice-paused-badge',
  // Story 118-3 (#1358) — *Relire*, le bouton commun des avis d'issue inconnue.
  'src/lib/features/supplier-invoices/SupplierCreatePanel.svelte:invoice-settle-unknown-reread',
  'src/lib/features/journal-entries/AccountAutocomplete.svelte:account-autocomplete-unavailable',
  'src/lib/features/journal-entries/AccountAutocomplete.svelte:account-autocomplete-load-failed',
  'src/lib/features/journal-entries/AccountAutocomplete.svelte:account-autocomplete-value-kept',
  'src/lib/features/journal-entries/AccountAutocomplete.svelte:account-autocomplete-retry',
  'src/lib/features/journal-entries/AccountAutocomplete.svelte:journal-entry-form-col-account',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-saved',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-title',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-date',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-journal',
  // Dynamic journal names (journal-${j.toLowerCase()}) handled per-journal type at runtime.
  // For now, listing all known journals would be fragile. See issue #30 refactoring TODO.
  // Dynamic journal pattern (journal-${j.toLowerCase()}):
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-${j.toLowerCase()}',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-description',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-col-account',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-col-debit',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-col-credit',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-remove-line',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-incomplete-line',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-add-line',
  // Story 36-3 (#1051) — remplacent l'ancien message unique « quatre décimales au plus », retiré.
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-amount-ambiguous',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-amount-unreadable',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-total-debit',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-total-credit',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-diff',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-balanced',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-unbalanced',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-cancel',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-submit',
  // Story 19-2 — tag analytique par-ligne (Epic 19). Même situation #30
  // (dossier `journal-entries` pluriel ne matche pas le préfixe `journal-entry`).
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-form-col-project',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-project-none',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:journal-entry-project-archived',
  // Story 18-1c, puis 82-1b — l'Assistant TVA (`VatAssistant`, qui remplace l'assistant
  // d'achat de la 18-1c) : ses clés propres sont `journal-entries-vat-assistant-*`, dans
  // l'espace de la feature ; il réemploie les deux messages de lecture du montant de
  // l'écriture manuelle (Story 36-3, #1051, D5 ; revue P1 B3, E3), sous le montant et sous
  // la TVA facturée. Même situation #30 (dossier `journal-entries` pluriel).
  'src/lib/features/journal-entries/VatAssistant.svelte:journal-entry-form-amount-ambiguous',
  'src/lib/features/journal-entries/VatAssistant.svelte:journal-entry-form-amount-unreadable',
  // Les trois clés de la modale de remplacement gardent leur nom (C-82-1b-2).
  'src/lib/features/journal-entries/JournalEntryForm.svelte:vat-purchase-replace-title',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:vat-purchase-replace-message',
  'src/lib/features/journal-entries/JournalEntryForm.svelte:vat-purchase-replace-confirm',
  'src/lib/features/contacts/ContactCard.svelte:contact-card-edit',
  'src/lib/features/contacts/ContactCard.svelte:contact-card-archive',
  // #213 — ContactPersonsManager (CRM personnes de contact). Même situation
  // issue #30 : dossier `contacts` pluriel ne matche pas le préfixe `contact-`,
  // + réutilise des clés génériques (`field-*`, `loading`).
  // ⚠️ `delete` ne figure plus dans cette liste : la story 23-1b l'a renommée
  // `contact-persons-delete` avant de la faire entrer au catalogue. Une clé SANS
  // domaine y serait devenue appelable par n'importe quelle feature, et son libellé —
  // traduit dans le contexte « supprimer une personne de contact » — resservi ailleurs
  // sans que rien ne rougisse.
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-load-error',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-name-required',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-add-error',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-delete-error',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-title',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-hint',
  'src/lib/features/contacts/ContactPersonsManager.svelte:loading',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-empty',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-delete',
  'src/lib/features/contacts/ContactPersonsManager.svelte:field-first-name',
  'src/lib/features/contacts/ContactPersonsManager.svelte:field-last-name',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-role',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-form-email',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-form-phone',
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-add',
  // Story 29-9 (#646) — la confirmation de la suppression ; même dette #30 (+1 entrée).
  'src/lib/features/contacts/ContactPersonsManager.svelte:contact-persons-confirm-delete',
  // #2297 — le panneau « Nouveau fournisseur » dit le nom trop long avec les mots de la page des
  // contacts : une clé, un texte. Même dette #30 (préfixe `contact-`, dossier `contacts/`).
  'src/lib/features/supplier-invoices/SupplierCreatePanel.svelte:contact-error-name-too-long',
  'src/lib/features/supplier-invoices/SupplierCreatePanel.svelte:contact-error-person-name-too-long',
]);

function extractFeatureFromPath(filePath) {
  const match = filePath.match(/src\/lib\/features\/([^\/]+)\//);
  return match ? match[1] : null;
}

function extractI18nKeys(content) {
  const keys = [];
  // Match patterns like: i18nMsg('key-name', 'fallback')
  const regex = /i18nMsg\s*\(\s*['"`]([^'"`]+)['"`]\s*,/g;
  let match;
  while ((match = regex.exec(content)) !== null) {
    keys.push({
      key: match[1],
      position: match.index,
    });
  }
  return keys;
}

function getNamespace(key) {
  return key.split('-')[0];
}

function isGlobalNamespace(namespace) {
  return GLOBAL_NAMESPACES.includes(namespace);
}

/**
 * Returns true if `key` is owned by `feature` (multi-segment feature
 * names like `bank-import` are supported by checking that the key
 * starts with `${feature}-`). Single-segment features keep the
 * historical first-token comparison via the caller's fallback.
 */
function keyBelongsToFeature(key, feature) {
  if (!feature) return true;
  // Feature names with multiple segments (e.g. "bank-import",
  // "vat-rates") require prefix-match because `key.split('-')[0]`
  // truncates to the first token only.
  if (feature.includes('-')) {
    return key === feature || key.startsWith(`${feature}-`);
  }
  return getNamespace(key) === feature;
}

function validateKeysInFile(filePath) {
  const content = fs.readFileSync(filePath, 'utf-8');
  const keys = extractI18nKeys(content);
  const feature = extractFeatureFromPath(filePath);

  const violations = [];

  for (const { key } of keys) {
    const namespace = getNamespace(key);

    // Skip global namespaces
    if (isGlobalNamespace(namespace)) {
      continue;
    }

    // For files in features/X, only allow keys belonging to X
    // (supports multi-segment feature names like `bank-import`).
    if (feature && !keyBelongsToFeature(key, feature)) {
      const relPath = path.relative(process.cwd(), filePath);
      // Normalize path separators to forward slashes for cross-platform consistency
      const normalizedPath = relPath.replace(/\\/g, '/');
      const violationKey = `${normalizedPath}:${key}`;

      // Skip known violations (pre-existing issue #30)
      if (KNOWN_VIOLATIONS.has(violationKey)) {
        continue;
      }

      violations.push({
        file: relPath,
        key,
        namespace,
        feature,
        message: `uses key "${key}" (${namespace} namespace) from different feature`,
      });
    }
  }

  return violations;
}

function walkDir(dir, callback) {
  const files = fs.readdirSync(dir);
  for (const file of files) {
    const fullPath = path.join(dir, file);
    const stat = fs.statSync(fullPath);
    if (stat.isDirectory()) {
      if (file !== 'node_modules' && !file.startsWith('.')) {
        walkDir(fullPath, callback);
      }
    } else if ((fullPath.endsWith('.svelte') || fullPath.endsWith('.ts')) && !fullPath.includes('node_modules')) {
      callback(fullPath);
    }
  }
}

function main() {
  const violations = [];

  // Check features folder
  if (fs.existsSync(FEATURES_PATH)) {
    walkDir(FEATURES_PATH, (file) => {
      const fileViolations = validateKeysInFile(file);
      violations.push(...fileViolations);
    });
  }

  // Report results
  if (violations.length === 0) {
    console.log('✅ lint-i18n-ownership: PASS — No cross-feature i18n violations detected');
    process.exit(0);
  } else {
    console.error(`❌ lint-i18n-ownership: FAIL — Found ${violations.length} violation(s):\n`);
    for (const violation of violations) {
      console.error(`  ${violation.file}`);
      console.error(`    ${violation.message}`);
      console.error(`    Recommendation: Move key to global namespace or feature folder\n`);
    }
    process.exit(1);
  }
}

main();
