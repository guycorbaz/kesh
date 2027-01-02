/**
 * Garde contre les **libellés en dur** — l'angle mort #255, story 23-3b (#316).
 *
 * ⚠️ **Une fonction de libellé qui n'appelle jamais `i18nMsg` est invisible de TOUT
 * l'appareil de contrôle de l'epic 23.** Le moissonneur (`i18n-harvest.js`), l'allowlist
 * (`i18n-dette-connue.ts`) et les trois gardes existantes — `loader.rs::parity_between_locales`,
 * `i18n-keys.test.ts`, `i18n-un-repli-par-cle.test.ts` — ne relèvent que les **sites
 * `i18nMsg`**. Ce qui n'appelle pas n'existe pour aucune d'elles.
 *
 * Le défaut a été trouvé **à l'écran**, en passe 4 de revue de la 23-3 :
 * `supplierInvoiceStatusLabel()` retournait `'Ouverte'` / `'Payée'` / `'Annulée'` en dur
 * **sous un en-tête de colonne que la story venait de traduire** — un germanophone lisait
 * « Status » au-dessus de « Payée ». Et ce n'était pas un accident : le même doc-comment
 * *« Libellé FR du statut d'un X (fallback i18n côté composant) »* était copié trois fois.
 *
 * ⚠️ **Elle lit les SOURCES, jamais les catalogues.** Une garde qui s'appuierait sur les
 * catalogues s'éteindrait au moment où la traduction est livrée — c'est-à-dire quand le
 * risque devient réel. C'est le mode d'échec du test muet, déjà payé plusieurs fois ici.
 *
 * ## Ce qu'elle voit, et ce qu'elle NE PEUT PAS voir
 *
 * Elle vise **un patron précis** : *une fonction dont la valeur est affichée retourne un
 * littéral sans passer par `i18nMsg`*. Elle le détecte **par le nom** de la déclaration
 * (`*Label`, `*Text`, `*Display`), puis par l'inspection de son corps.
 *
 * | forme du défaut | vue ? | pourquoi |
 * |---|---|---|
 * | fonction `*Label` → `return '<littéral>'` | ✅ **oui** — c'est son objet | |
 * | valeur affichée sans aucun appel (`{data.company.orgType}`) | ❌ non | ni fonction ni littéral : le défaut est l'*absence* d'appel |
 * | littéraux dans un **tableau de données** (`navGroups`) | ❌ non | pas un corps de fonction, et **indiscernable** d'une table de replis légitime sans analyse de flot |
 * | **nœud de texte** de balisage (`<Dialog.Title>Valider la facture</Dialog.Title>`) | ❌ non | ni fonction, ni littéral JS |
 * | texte réservé aux lecteurs d'écran (`class="sr-only"`) écrit en dur dans le balisage | ❌ non | nœud de texte de balisage, comme `<Dialog.Title>` : « Close » est resté en anglais dans tous les dialogues jusqu'à la v0.26.0 (#1727) ; au 2026-12-21, aucun des 37 éléments `sr-only` du frontend ne porte de texte littéral (valeurs liées par `{…}`, relevé de #1995) |
 *
 * ⚠️ **Ces trois formes ont été corrigées À LA MAIN par la story 23-3b** (sites 4, 6 et 8
 * de son tableau). **Ne pas élargir la garde pour les attraper** : l'élargissement « par le
 * contenu » — détecter tout littéral qui *ressemble à du français* — a été **chiffré** sur
 * le dépôt : 1035 littéraux bruts, dont 860 replis légitimes en 2ᵉ argument d'`i18nMsg`,
 * soit **175 à trier** dont ~160 sans rapport ; et cet angle **rate quand même** `Brouillon`
 * et 7 des 9 libellés de navigation, qui n'ont ni accent ni mot-outil. Il coûte 160
 * exemptions pour ne rien gagner, c'est-à-dire une garde qu'on désactive au premier gate
 * bruyant.
 *
 * ## Les trois classes de littéraux légitimes sont des CRITÈRES, jamais des entrées
 *
 * Une **forme** de littéral ne s'énumère pas — sinon la liste enfle à chaque cas et perd son
 * sens. Sont donc écartés par critère : le **cadratin et assimilés** (`'—'`, `'N/A'`), la
 * **chaîne vide** `''`, et les **gabarits interpolés** (`` `${a} — ${b}` `` n'est pas un
 * libellé en dur ; le lecteur les distingue déjà par `kind: 'template'`).
 *
 * ## Pourquoi l'allowlist est VIDE, et ce que ça ne veut pas dire
 *
 * La spec annonçait quatre « faux amis » connus d'avance — `LABEL_FALLBACK`,
 * `FILTER_FALLBACK_FR`, `TYPE_FALLBACK`, `ROLE_FALLBACK`, des `Record` de littéraux passés
 * en 2ᵉ argument d'`i18nMsg`. ⚠️ **Cette garde ne les atteint pas** : ce sont des tables, pas
 * des corps de fonction, et les fonctions qui les consomment (`typeLabel`, `roleLabel`)
 * appellent `i18nMsg` — donc conformes. Les inscrire ici produirait des **entrées mortes qui
 * paraissent fonctionner**, c'est-à-dire l'affirmation d'un contrôle qui n'a pas lieu.
 *
 * ⚠️ Le critère de discrimination reste écrit pour le jour où quelqu'un voudra les exempter :
 * *un `Record` de littéraux est légitime si et seulement si chacun de ses accès apparaît en
 * 2ᵉ argument d'`i18nMsg` ou d'un relais.* Sans lui, on exempte au nom — et `navGroups`, qui
 * a exactement la même forme et porte un vrai défaut, deviendrait légitime par accident.
 */
import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { corpsDeFonction, masquerCommentaires, readLiteral } from './i18n-literal-reader.js';
import { dansLePerimetreDeFichier } from './i18n-harvest.js';

const RACINE = 'src';

/** Les suffixes qui désignent une fonction dont la valeur est **affichée**. */
const SUFFIXES = ['Label', 'Text', 'Display'];

/**
 * Nombre de **déclarations candidates** relevées sur `src/` — conformes, exemptées et en
 * violation confondues.
 *
 * ⚠️ **La borne porte sur une grandeur STABLE, jamais sur le nombre de violations** : un
 * compteur de violations tombe à zéro dès le premier correctif et n'atteste plus rien —
 * c'est un test muet en puissance. Le nombre de fonctions dont le nom promet un libellé,
 * lui, ne descend pas tout seul.
 *
 * ⚠️ **Un écart se recompte, il ne s'ajuste pas.** Si ce nombre rougit : ouvrir le relevé,
 * regarder QUELLES déclarations sont apparues ou ont disparu, et ne changer le chiffre
 * qu'après. Une baisse peut être un libellé qui a cessé d'être une fonction.
 *
 * ⚠️ **41 → 42, et la déclaration a été NOMMÉE avant d'ajuster le chiffre** :
 * `accountFilterLabel` (`routes/(app)/journal-entries/+page.svelte`), née du filtre par
 * compte (#374). Elle rend `« 1020 — Banque »` ou, à défaut, l'identifiant — c'est-à-dire
 * de la **donnée**, jamais du libellé traduisible : classe `conforme`, qui passe donc de
 * 35 à 36. Le patron est celui de `journalLabel`, quelques lignes plus haut, qui délègue à
 * `i18nMsg` parce que « Banque » y est, lui, un mot de la langue.
 *
 * ⚠️ **42 → 43, et la déclaration est NOMMÉE avant que le chiffre ne bouge** :
 * `blockedLabel` (`routes/(app)/journal-entries/[id]/+page.svelte`), née de la
 * contre-passation (#380). Elle traduit le **code** de blocage rendu par le serveur —
 * `OWNED_BY_INVOICE`, `ALREADY_REVERSED`… — et ses huit branches délèguent toutes à
 * `i18nMsg`. Un `switch` exhaustif plutôt qu'une table indexée, pour qu'un code neuf
 * fasse rougir le type-check au lieu d'afficher du vide.
 *
 * ⚠️ **Elle a changé de classe TROIS FOIS en une journée, et l'oscillation dit quelque
 * chose de juste** : cette ventilation ne mesure pas une qualité, elle mesure un fait —
 * *la fonction rend-elle un littéral ?* Livrée avec `default: return ''`, elle tombait en
 * `ecartee`. La passe 2 de revue a remplacé ce `default` par une affectation à `never` et
 * `return _exhaustif` : plus aucun littéral, donc `conforme`. La passe 3 a montré que
 * `return _exhaustif` rend, **à l'exécution**, le code brut non traduit — `never` n'étant
 * qu'une fiction de compilation. La forme finale garde les deux protections
 * (`void _exhaustif; return '';`), et le littéral revient : `ecartee` **7**, `conforme`
 * **36**. Le total, lui, n'a jamais bougé.
 *
 * ⚠️ **43 → 42, et la déclaration est NOMMÉE avant que le chiffre ne bouge** :
 * `deleteConfirmText` (`routes/(app)/invoices/[id]/+page.svelte`) a **disparu** avec la
 * Story 25-2-b-2 (#440). Elle portait la confirmation forte — retaper le numéro de
 * facture — exigée avant de supprimer une facture validée ; ce chemin n'existe plus, une
 * facture validée se **dévalide** désormais, et la friction qui le remplace est une
 * confirmation simple, la facture restant en place. Elle était `ecartee` (son littéral
 * était `''`, neutre), d'où `ecartee` **7 → 6** ; `conforme` ne bouge pas.
 *
 * ⚠️ *Elle n'a été trouvée qu'en lisant `SUFFIXES` : le relevé ne porte que sur les noms
 * finissant par `Label`, `Text` ou `Display`, et rien dans le diff ne signalait qu'un
 * `let …Text` retiré ferait bouger ce compteur.* C'est le prix d'un détecteur par
 * convention de nommage — et la raison pour laquelle ce chiffre se recompte au lieu de
 * s'ajuster au jugé.
 *
 * *(Chacune des écritures de ce paragraphe a suivi la lecture de la ventilation
 * réelle, jamais l'inverse : ce garde-fou interdit d'ajuster un chiffre sans le
 * recompter, et sa toute première rédaction annonçait `conforme` sans l'avoir vérifié.)*
 *
 * ⚠️ **42 → 43, et la déclaration est NOMMÉE** : `typeLabel`
 * (`lib/features/invoices/InvoiceSettlements.svelte`), née avec la liste des
 * règlements de la Story 25-3-a-1 (#414). Ses deux branches délèguent à `i18nMsg`
 * (`invoices-settlements-type-bank` / `-internal`) : aucun littéral, donc
 * `conforme` **36 → 37** ; `ecartee` ne bouge pas. *Identifiée en cherchant les
 * suffixes `Label`, `Text`, `Display` dans les fichiers de la story — la seule
 * déclaration neuve qui en porte un.*
 *
 * ⚠️ **43 → 44, et la déclaration est NOMMÉE** : `confirmText`
 * (`lib/features/reconciliation/CancelReconciliationDialog.svelte`), né avec le dialogue
 * d'annulation d'un rapprochement de la Story 25-3-b (#418). Ses deux branches délèguent
 * à `i18nMsg` (`reconciliation-cancel-confirm-invoice` / `-entry`) : aucun littéral, donc
 * `conforme` **37 → 38** ; `ecartee` ne bouge pas. *Identifiée par la même recherche des
 * trois suffixes dans les fichiers de la story — la seule déclaration neuve qui en porte un.*
 *
 * ⚠️ **44 → 45, et la déclaration est NOMMÉE** : `retainedLabel`
 * (`lib/features/reports/TrialBalanceView.svelte`), né avec la ligne calculée du résultat
 * reporté de la Story 25-5-b (#385). Ses deux branches délèguent à `i18nMsg`
 * (`reports-retained-earnings-loss` / `-calculated`) : aucun littéral, donc `conforme`
 * **38 → 39** ; `ecartee` ne bouge pas. *Identifiée par la même recherche des trois
 * suffixes dans les fichiers de la story — la seule déclaration neuve qui en porte un.*
 * ⚠️ **45 → 46, et la déclaration est NOMMÉE** : `writeOffNatureLabel`
 * (`lib/features/invoices/write-off.ts`), né avec le solde du reste de la Story
 * 25-4-d2b (#490). Ses quatre branches délèguent à `i18nMsg`
 * (`invoices-write-off-nature-*`) : aucun littéral, donc `conforme` **39 → 40** ;
 * `ecartee` ne bouge pas. *Identifiée en cherchant les suffixes `Label`, `Text`,
 * `Display` dans les fichiers de la story — la seule déclaration neuve qui en porte
 * un (`typeLabel`, modifié, existait déjà).*
 *
 * ⚠️ **46 → 47, et les trois mouvements sont NOMMÉS** (Story 15-8a, #532) :
 * `blockedLabel` (`routes/(app)/journal-entries/[id]/+page.svelte`, `ecartee`) a
 * **disparu** de la fiche — extraite, pour être partagée avec le motif de
 * modification, dans `lib/features/journal-entries/blocker-messages.ts` sous le nom
 * `reversalBlockerLabel` (même corps, même `default: return ''` : `ecartee`) ; à côté
 * naît `modificationBlockerLabel`, les douze codes de modification (le douzième,
 * `ENTRY_LETTERED`, Story 15-1a-ii) — cinq branches
 * propres déléguant à `i18nMsg`, sept qui délèguent à `reversalBlockerLabel`, et le
 * même `default` exhaustif rendant `''` : `ecartee`. D'où `ecartee` **6 → 7**,
 * `conforme` inchangé. ⚠️ Les noms gardent le suffixe `Label` **à dessein** : un nom
 * en `…Message` aurait fait sortir les deux fonctions du relevé — un compteur qui
 * baisse parce que le détecteur ne voit plus, pas parce que le défaut a disparu.
 *
 * ⚠️ **47 → 48 (46 → 47 avant le rebase sur la 15-8a), et la déclaration est NOMMÉE** : `failedProposalLabel`
 * (`lib/features/reconciliation/failed-proposal-label.ts`), né avec les libellés des refus
 * par lot de la Story 15-5c (#492). Toutes ses branches délèguent à `i18nMsg`
 * (`reconciliation-failed-*`, ou une clé `error-*` / `reconciliation-*` réutilisée) :
 * aucun littéral, donc `conforme` **40 → 41** ; `ecartee` ne bouge pas. *Identifiée en
 * cherchant les suffixes `Label`, `Text`, `Display` dans les fichiers de la story — la
 * seule déclaration neuve qui en porte un (`describeTx`, `snapshotSelected`,
 * `rejectedAccountNumbers` n'en portent pas).*
 *
 * ⚠️ **48 → 47, et la déclaration est NOMMÉE** : `accountLabel` de
 * `lib/features/bank-accounts/BankAccountList.svelte`, composant **supprimé** par la Story
 * 15-6c (#474, choix C-15-6-22) — code mort, importé nulle part. Sa seule branche littérale
 * déléguait à `i18nMsg` (les deux autres rendent un numéro de compte) : `conforme`
 * **41 → 40** ; `ecartee` ne bouge pas. La même fonction vit encore, inchangée, dans
 * `routes/(app)/bank-accounts/+page.svelte`, toujours relevée.
 *
 * ⚠️ **47 → 60, et les treize déclarations sont NOMMÉES** (Story 15-1c-i, #518, l'écran des
 * postes ouverts). Douze dans `lib/features/open-items/open-items-labels.ts`, une dans
 * `lib/features/open-items/OpenItemsScreen.svelte` (`refusalText`). **Sept `ecartee`** — leur
 * `default` exhaustif rend `''`, et `documentLabel` rend aussi `'—'` pour une pièce sans
 * numéro : `reasonLabel`, `documentStateLabel`, `noCheckboxLabel`, `letterBlockerLabel`,
 * `documentLabel`, `dissolutionBlockerLabel`, `originLabel` (`ecartee` **7 → 14**). **Six
 * `conforme`** — toutes leurs branches délèguent à `i18nMsg` ou rendent un gabarit :
 * `entryRefLabel`, `letteredOnLabel`, `nothingDueLabel`, `sideLabel`, `amountWithSideLabel`,
 * `refusalText` (`conforme` **40 → 46**). *Identifiées en cherchant les suffixes `Label`,
 * `Text`, `Display` dans les fichiers de la story.*
 *
 * ⚠️ **60 → 61, et la déclaration est NOMMÉE** : `columnLabel`
 * (`lib/features/reports/GeneralLedgerView.svelte`), née avec la colonne « Lettrage » du
 * Grand livre (Story 15-1c-ii, #518) : les en-têtes sont désormais rendus depuis une seule
 * table de colonnes, d'où se calculent les `colspan`. Ses neuf branches délèguent à
 * `i18nMsg` (les huit clés d'en-tête existantes et `reports-ledger-column-lettering`) :
 * aucun littéral, donc `conforme` **46 → 47** ; `ecartee` ne bouge pas. *Identifiée en
 * cherchant les suffixes `Label`, `Text`, `Display` dans les fichiers de la story — la
 * seule déclaration neuve qui en porte un (`letteredBy`, sur la fiche d'écriture, n'en
 * porte pas).*
 *
 * ⚠️ **61 → 62, et la déclaration est NOMMÉE** : `bankAccountOptionLabel`
 * (`lib/features/bank-accounts/format.ts`, Story 26-2a, #622) — le libellé d'option d'un
 * sélecteur de compte bancaire, banque, description et IBAN. Il ne rend que des **gabarits
 * interpolés** (données de l'utilisateur, aucun mot de l'interface) : `conforme` **47 → 48** ;
 * `ecartee` ne bouge pas. *Identifiée en cherchant les suffixes dans les fichiers de la
 * story ; sa voisine `bankAccountName` n'en porte pas.*
 *
 * ⚠️ **62 → 63, et la déclaration est NOMMÉE** : `csvLineErrorLabel`
 * (`lib/features/bank-import/csv-line-error-label.ts`, Story 26-1, #620) — le libellé
 * traduit des codes d'erreur de ligne de l'import CSV. Sa branche connue délègue à
 * `i18nMsg` par la table `CSV_LINE_ERROR_LABELS`, l'autre rend le code brut : aucun
 * littéral, donc `conforme` **48 → 49** ; `ecartee` ne bouge pas.
 *
 * *(Fusion du 2026-10-11 : les deux déclarations — `bankAccountOptionLabel` de la 26-2a et
 * `csvLineErrorLabel` de la 26-1 — ont été ajoutées chacune sur 61 ; elles s'additionnent :
 * 63 candidates, `conforme` 49.)*
 *
 * ⚠️ **63 → 68, et les cinq déclarations sont NOMMÉES** (Story 29-1a, #232 — « Préparer la
 * clôture ») : `notCheckableText` et `entryReasonText` (`lib/features/fiscal-years/
 * closing-checks-labels.ts`), `severityLabel`, `statementText` et `pendingText`
 * (`lib/features/fiscal-years/FiscalYearChecks.svelte`). Chaque branche délègue à `i18nMsg`
 * (clés `fiscal-years-checks-*`) : aucun littéral, donc `conforme` **49 → 54** ; `ecartee` ne
 * bouge pas. *Identifiées en cherchant les suffixes `Label`, `Text`, `Display` dans les
 * fichiers de la story ; `checkTitle` et `checkHelp` n'en portent pas.*
 *
 * ⚠️ **68 → 70, et les deux déclarations sont NOMMÉES** (Story 31-1c, #503 — la sauvegarde
 * automatique) : `errorText` et `frequencyLabel` (`lib/features/admin-backup/
 * AutoBackupSection.svelte`). `frequencyLabel` délègue chaque branche à `i18nMsg` (clés
 * `admin-backup-auto-frequency-*`) ; `errorText` rend le message de l'`ApiError` ou le repli
 * reçu en paramètre, lui-même traduit à l'appel : aucun littéral, donc `conforme` **54 → 56** ;
 * `ecartee` ne bouge pas. *Identifiées en cherchant les suffixes `Label`, `Text`, `Display`
 * dans les fichiers de la story ; `failureMessage` n'en porte pas.*
 *
 * ⚠️ **70 → 71, et la déclaration est NOMMÉE** (Story 32-1b, #711 — l'écran de la sauvegarde
 * automatique) : `loadErrorText` (`lib/features/admin-backup/AutoBackupSection.svelte`),
 * extraite pour que le premier chargement et la relecture après un run partagent le texte
 * de `loadError`. Elle délègue à `errorText` avec un repli traduit à l'appel
 * (`admin-backup-auto-load-error`) : aucun littéral, donc `conforme` **56 → 57** ; `ecartee`
 * ne bouge pas. *Identifiée en cherchant les suffixes `Label`, `Text`, `Display` dans le
 * diff de la story (`b3f52733` → tête) ; `formUnchanged`, `resetForm`, `applyState`,
 * `reread` et `isUnknownOutcome` n'en portent pas.*
 *
 * ⚠️ **71 → 76, et les cinq déclarations sont NOMMÉES** (Story v016-2b, #816 — saisir un
 * relevé à la main) : `manualStatementReasonLabel` (`lib/features/bank-import/
 * manual-statement-reason-label.ts`), `sourceFormatLabel` (`bank-import-display.ts`),
 * `fieldLabel`, `blockReasonText` et `errorText` (`ManualStatementForm.svelte`). Chaque
 * branche délègue à `i18nMsg` ou rend une donnée (code inconnu, message déjà traduit par le
 * serveur, nom de champ inconnu) : aucun littéral, donc `conforme` **57 → 62** ; `ecartee`
 * ne bouge pas. *Identifiées en cherchant les suffixes `Label`, `Text`, `Display` dans le
 * diff de la story (`285d2fde` → tête) ; `importDisplayName`, `isManualImport`,
 * `screenLines` et `swiss` n'en portent pas.*
 *
 * ⚠️ **76 → 77, et la déclaration est NOMMÉE** (Story v017-4b, #849) : `withLabel`
 * (`lib/features/supplier-invoices/supplier-invoice-unvalidate.ts`), qui suffixe un message
 * déjà traduit du numéro de la pièce — aucun littéral, donc `conforme` **62 → 63** ;
 * `ecartee` ne bouge pas. *Identifiée en cherchant les suffixes `Label`, `Text`, `Display`
 * dans le diff de la story (`1d9f81a5` → tête) ; `supplierInvoiceUnvalidateMessage`,
 * `dueBeforeInvoiceDateMessage`, `formatLiveTotal` et `badgeClass` n'en portent pas.*
 *
 * ⚠️ **77 → 76, et la déclaration est NOMMÉE** (Story v0172-annulees, #868) : `withLabel`
 * disparaît de `supplier-invoice-unvalidate.ts` — le message ne se suffixe plus du numéro
 * de la facture, il nomme l'objet à défaire (AC-8) — donc `conforme` **63 → 62** ;
 * `ecartee` ne bouge pas. *Recompté en cherchant les suffixes `Label`, `Text`, `Display`
 * dans le diff de la story (`d7ec2ea2` → tête) : aucune déclaration neuve ne les porte
 * (`swissDate`, `requestUnvalidate`, `supplierInvoiceUnvalidateMessage`).*
 *
 * ⚠️ **76 → 77, et la déclaration est NOMMÉE** (Story v0174-correctifs-3, #872) :
 * `projectOptionLabel` (`lib/features/supplier-invoices/SupplierInvoiceForm.svelte`), le
 * libellé d'une option de projet — le code et le nom du projet (des données), suffixés
 * « (archivé) » par `i18nMsg` (`supplier-invoices-project-archived-option`) : aucun littéral,
 * donc `conforme` **62 → 63** ; `ecartee` ne bouge pas. *Identifiée en cherchant les suffixes
 * `Label`, `Text`, `Display` dans le diff de la story (`7bd4d5c0` → tête) ; `orphanProjects`,
 * `todayLocal`, `loadOpenInvoices`, `importDateOf`, `formatDate`, `computeMinDate` et
 * `countryUnknownNotice` n'en portent pas.*
 *
 * ⚠️ **77 → 79** (Story 33-1b, #926) : `supplierInvoiceShortLabel` et
 * `supplierInvoiceLongLabel` (`supplier-invoice-label.ts`), nommées avant que le chiffre ne
 * bouge. Elles rendent des numéros (des données) et `#id`, sans littéral à traduire :
 * `conforme` **63 → 65** ; `ecartee` ne bouge pas.
 *
 * ⚠️ **77 → 81, et les quatre déclarations sont NOMMÉES** (Story 33-3b, #918) : `tickLabel`,
 * `monthLabel`, `monthYearLabel` (`lib/features/homepage/homepage-charts.ts`), un montant ou
 * une date mis en forme par `formatSwissAmount` et `Intl` ; `othersLabel`
 * (`lib/features/homepage/ExpensePieCard.svelte`), par `i18nMsg`
 * (`homepage-charts-others-label`) : aucun littéral, donc `conforme` **63 → 67** ; `ecartee`
 * ne bouge pas. *Identifiées en cherchant les suffixes `Label`, `Text`, `Display` dans le
 * diff de la story (`97162a47` → tête).*
 *
 * **77 → 79** (Story 33-8, #486) : `designatedSettingLabel` (`accounts/+page.svelte`, tout par
 * `i18nMsg`, repli sur le code du réglage) et `accountOptionLabel` (`settings/invoicing/+page.svelte`,
 * numéro et nom du compte, « (archivé) » par `i18nMsg`) : aucun littéral affiché, donc `conforme`
 * **63 → 65** ; `ecartee` ne bouge pas.
 *
 * Fusion de la release 0.17.5 (2026-11-07) : les trois stories réunies, **85** candidates,
 * `conforme` **71**, recomptés par la garde après la fusion (non additionnés).
 *
 * **85 → 86** (Story 34-1, #966, remédiation de la revue P1) : `bankLedgerLoadErrorText`
 * (`routes/onboarding/+page.svelte`, tout par le relais `msg` de `i18nMsg`, clé
 * `onboarding-bank-ledger-load-error`) : aucun littéral rendu, donc `conforme` **71 → 72** ;
 * `ecartee` ne bouge pas.
 *
 * **85 → 86** (Story 34-8, #938) : `unknownOutcomeText` (`supplier-invoices/[id]/+page.svelte`),
 * les deux avis d'issue inconnue, tout par `i18nMsg` : aucun littéral affiché, donc `conforme`
 * **71 → 72** ; `ecartee` ne bouge pas.
 *
 * **85 → 86** (Story 34-10, #970) : `totalLabel` (`lib/features/homepage/ExpensePieCard.svelte`),
 * « Total des dépenses » au centre de l'anneau, par `i18nMsg` (`homepage-charts-pie-total-label`) :
 * aucun littéral, donc `conforme` **71 → 72** ; `ecartee` ne bouge pas.
 *
 * Intégration de la release 0.17.6 (2026-11-12), recomptés par la garde après chaque fusion
 * (non additionnés) : 87 candidates et `conforme` 73 après la 34-8 (34-1, 34-8), **88**
 * candidates et `conforme` 74 après la 34-10, **89** candidates et `conforme` **75** après la
 * 34-11a1.
 *
 * **85 → 86** (Story 34-11a1, #972) : `cardLast4Label` (`bank-accounts/format.ts`), la forme
 * « •••• 1234 » des quatre derniers chiffres d'une carte — une donnée, aucun littéral à
 * traduire : `conforme` **71 → 72** ; `ecartee` ne bouge pas.
 *
 * **86 → 87** (Story 34-11a2, #972) : `kindLabel` (`bank-accounts/+page.svelte`), le libellé du
 * type d'un compte, tout par `i18nMsg` : `conforme` **72 → 73** ; `ecartee` ne bouge pas.
 *
 * Intégration de la 34-11a2 dans la 0.17.6 (2026-11-12), recomptés par la garde après la
 * fusion (non additionnés) : **90** candidates, `conforme` **76**.
 *
 * **90 → 91, et la déclaration est NOMMÉE** (Story 35-2b, #955) : `reminderFailureText`
 * (`lib/features/reminders/reminder-error-label.ts`), la ligne d'un échec du lot de rappels —
 * le libellé de `reminderErrorLabel` (tout par `i18nMsg`), suivi, pour un PDF refusé, de la
 * phrase du serveur par un gabarit : aucun littéral rendu, donc `conforme` **76 → 77** ;
 * `ecartee` ne bouge pas. *Identifiée en cherchant les suffixes `Label`, `Text`, `Display`
 * dans le diff de la story (`50623755` → tête) — la seule déclaration neuve qui en porte un.*
 *
 * **91 → 92, et la déclaration est NOMMÉE** (Story 36-2, #1150, C-36-2-19) : `expectedLabel`
 * (`lib/features/reconciliation/TransactionSplitModal.svelte`), le montant attendu affiché à
 * deux décimales (`Big(…).toFixed(2)`) — une donnée, aucun littéral rendu : `conforme`
 * **77 → 78** ; `ecartee` ne bouge pas. Relevé par la garde (`expected 92 to be 91`), non
 * additionné ; seule déclaration neuve du diff de la story à porter un suffixe `Label`, `Text`
 * ou `Display`.
 *
 * **92 → 93, et la déclaration est NOMMÉE** (Story 37-1, AC-7) : `accountOptionLabel`
 * (`lib/features/settings/CurrencySettingsSection.svelte`), numéro et nom du compte,
 * « (archivé) » par `i18nMsg` (`settings-invoicing-account-archived`) — aucun littéral rendu :
 * `conforme` **78 → 79** ; `ecartee` ne bouge pas. Relevé par la garde (`expected 93 to be
 * 92`), non additionné ; seule déclaration neuve du diff de la phase écrans de la story à
 * porter un suffixe `Label`, `Text` ou `Display`.
 *
 * **93 → 94, et la déclaration est NOMMÉE** (Story 37-1, AC-11) : `fyProblemText`
 * (`routes/onboarding/+page.svelte`), le motif qui désactive les boutons de la dernière page
 * de l'assistant — ses deux branches passent par `msg` (relais d'`i18nMsg`) : aucun littéral
 * rendu, `conforme` **79 → 80** ; `ecartee` ne bouge pas. Relevé par la garde (`expected 94 to
 * be 93`), non additionné ; seule déclaration neuve de la phase C à porter un suffixe `Label`,
 * `Text` ou `Display`.
 *
 * **94 → 106, et les douze déclarations sont NOMMÉES** (Story 37-2, AC-6, écran *Cours de
 * change*) : dans `lib/features/exchange-rates/exchange-rates-labels.ts`, `mentionText`,
 * `arrowLabel`, `notFetchableText`, `fetchFailureText`, `fetchErrorCodeText`, `kindText`,
 * `unitLongText`, `statusText` (textes par `i18nMsg`, ou le message du serveur par
 * `errorMessageOf`, ou une donnée : le code brut inconnu) ; dans `exchange-rates-grid.ts`,
 * `monthLabel`, `monthLongLabel`, `unitLabel` (`Intl.DateTimeFormat` ou `formatSwissDate` :
 * des données) ; dans `ExchangeRatesScreen.svelte`, `linkedLabel` (une donnée ou `null`).
 * Aucun littéral rendu : `conforme` **80 → 92** ; `ecartee` ne bouge pas. Relevé par la garde
 * (`expected 106 to be 94`), non additionné.
 *
 * **106 → 112, et les six déclarations sont NOMMÉES** (Story 37-3b, écritures en devise à
 * l'écran) : `rateSourceLabel` et `foreignLineLabel` (`lib/features/journal-entries/fx-display.ts`,
 * textes par `i18nMsg` et données), `monthLabel` (`fx-refusals.ts`, une donnée reformatée),
 * `openingProvenanceLabel` (`lib/features/opening-balances/opening-fx.ts`, textes par
 * `i18nMsg`), `accountLabel` (`ConversionAssistant.svelte`, numéro et nom du compte : des
 * données) — `conforme` **92 → 97** — et `indicatorLabel` (`JournalEntryForm.svelte`,
 * textes par `i18nMsg`, et `''` pour une ligne sans devise, neutre) — `ecartee` **14 → 15**.
 * Relevé par la garde (`expected 112 to be 106`), non additionné.
 *
 * **112 → 116, et les quatre déclarations sont NOMMÉES** (Story 37-5, réévaluation de fin
 * d'exercice ; 106 → 110 sur sa branche avant la fusion de la 37-3b) : dans
 * `lib/features/fiscal-years/revaluation.helpers.ts`, `sourceLabel`, `kindLabel` et
 * `originLabel` (textes par `i18nMsg`, et la chaîne vide neutre quand il n'y a rien à dire :
 * `ecartee` **15 → 18**) ; dans `closing-checks-labels.ts`, `notRevaluedText` (textes par
 * `i18nMsg` seulement : `conforme` **97 → 98**). Relevé par la garde après la fusion, non
 * additionné.
 *
 * **92 → 95, et les déclarations sont NOMMÉES** (Story 36-17, #1187) : dans
 * `lib/features/onboarding/OnboardingDone.svelte`, `orgTypeLabel` (le type d'organisation du
 * récapitulatif : chaque branche par `i18nMsg`, la valeur inconnue rendue telle quelle) et
 * `summaryErrorText` (par `i18nMsg`) ; dans `lib/features/onboarding/onboarding-screens.ts`,
 * `onboardingLanguageLabel` (le nom d'une langue lu dans la table `ONBOARDING_LANGUAGES`, nom
 * de chaque langue dans sa propre langue, qui ne se traduit pas — aucun `return` d'un
 * littéral). `conforme` **78 → 81** ; `ecartee` ne bouge pas. Relevé par la garde
 * (`expected 95 to be 92`, `kesh-gate-logs/e36-17/front-test-unit-1.log`), non additionné.
 *
 * **95 → 104, et les déclarations sont NOMMÉES** (Story 43-3, #823) : dans
 * `lib/features/reconciliation/GroupSettlementModal.svelte`, `gapText`, `totalText`,
 * `blockText` (vides tant que rien n'est calculé ou retenu, sinon par `i18nMsg` ou un montant
 * mis en forme), `accountLabel` (`'—'` sans compte, sinon un gabarit) et `refusalText` (par
 * `i18nMsg`) ; dans `CancelReconciliationDialog.svelte`, `pieceLabel` (un numéro ou `#id`) et
 * `groupGapText` (par `i18nMsg`) ; dans `failed-proposal-label.ts`, `groupAccountLabel` (par
 * `i18nMsg`) et `groupLabel` (son résultat). `ecartee` **14 → 18** (des retours neutres, `''`
 * ou `'—'`, aucun libellé), `conforme` **81 → 86**, relevés par la garde et non attribués un à
 * un. Relevé par la garde (« expected 104
 * to be 95 », `kesh-gate-logs/e433/vitest-i18n-releve-2.log`), non additionné ; les neuf sont
 * les seules déclarations neuves du diff de la story à porter un suffixe `Label`, `Text` ou
 * `Display`.
 *
 * **Intégration de main (v0.18.0) dans l'Epic 37** (2026-11-17) : **119**, relevé par la garde après
 * la fusion (`expected 119 to be 0`, `kesh-gate-logs/integration-main-37/vitest-1.log`), non
 * additionné — 92 + 24 (Epic 37) + 3 (Story 36-17) ; `ecartee` **18**, `conforme` **101**.
 *
 * **Fusion de la 43-2 (Epic 37 compris) dans la 43-3** (2026-11-18) : relevé par la garde après la
 * fusion (`kesh-gate-logs/e433/fusion-432-releve-1.log`, verte à 128), non additionné — 119 + 9
 * (Story 43-3) ; `ecartee` **22**, `conforme` **106**.
 *
 * **128 → 129** (remédiation de la revue P1 de la 43-3) : `gapSenseLabel`
 * (`reconciliation/gap-label.ts`, tout par `i18nMsg`) ; `blockText` devient `blockTexts` (hors
 * suffixe) ; `ecartee` **22 → 21**, `conforme` **106 → 108**, relevés par la garde
 * (`kesh-gate-logs/e433/rem1-vitest-1.log`), non additionnés.
 *
 * **129 → 130** (remédiation de la revue P2 de la 43-3) : `senseLabel`
 * (`reconciliation/gap-label.ts`, tout par `i18nMsg`), séparé de `gapSenseLabel` pour la
 * minuscule en milieu de phrase ; `ecartee` **21**, `conforme` **108 → 109**, relevés par la
 * garde (`kesh-gate-logs/e433/rem2-vitest-1.log`), non additionnés.
 *
 * **130 → 132** (Story 48-12b, #975) : `citedInvoiceLabel` et `duplicateRefusalText`
 * (`supplier-invoices/supplier-invoice-form.ts`, tout par `i18nMsg`) ; `ecartee` **21**, `conforme`
 * **109 → 111**, relevés par la garde (`kesh-gate-logs/e4812/dev/vitest-12b-complet-1.log`), non
 * additionnés.
 *
 * **130 → 137** (Story 38-11d, écran PayPal) : `paypalFailedLabel`, `paypalLineErrorLabel`,
 * `proposalKindLabel`, `gapKindLabel`, `toReviewReasonLabel` (`paypal/paypal-labels.ts`),
 * `proposalActionLabel` (`paypal/paypal-review.ts`) et `failedLabel` (page PayPal), tous par
 * `i18nMsg` ou par délégation ; `ecartee` **21**, `conforme` **109 → 116**, relevés par la garde
 * (« expected 137 to be 130 »), non additionnés.
 *
 * **137 → 138** (revue P1 de la 38-11d, M3) : `findingGapLabel` (`paypal/paypal-labels.ts`, par
 * `i18nMsg`) ; `conforme` **116 → 117**, relevé par la garde (« expected 138 to be 137 »).
 *
 * **138 → 140** (Story 38-12b, dialogue de téléchargement) : `periodRefusalLabel` et
 * `progressLabel` (`provider-download/provider-download.ts`, tout par `i18nMsg`) ; `conforme`
 * **117 → 119**, relevés par la garde (« expected 140 to be 138 »).
 *
 * **Fusion d'origin/main dans epic/50 (2026-11-24)** : 140 (PayPal) + 2 (48-12b) = **142**, `conforme`
 * 119 + 2 = **121**, provisoires, confirmés par la garde.
 *
 * **142 → 143** (Story 53-1a, #1355) : `entryDuplicateText` (`journal-entries/entry-submit-state.ts`, par
 * `i18nMsg`) ; `conforme` **121 → 122**, relevés par la garde (« expected 143 to be 142 »).
 *
 * **130 → 131** (Story 46-2) : `toggleLabel` (`reports/GroupedReportRows.svelte`, tout par
 * `i18nMsg`) ; `ecartee` **21**, `conforme` **109 → 110**, relevés par la garde
 * (`kesh-gate-logs/s46-2/front-test-unit.log`), non additionnés.
 *
 * **131 → 132** (Story 46-6b) : `fxText` (`reports/TrialBalanceView.svelte`, tout par
 * `i18nMsg`), la seconde ligne en devise d'un compte ou d'un groupe de la balance, sortie du
 * gabarit pour servir les deux vues ; `ecartee` **21**, `conforme` **110 → 111**, relevés par
 * la garde (`kesh-gate-logs/s46-6b/front-test-unit.log`), non additionnés.
 *
 * **132 → 135** (Story 46-5b) : `typeLabel` et `proposalMessageText`
 * (`routes/(app)/accounts/groups/messages.ts`), `kindLabel` (`accounts/groups/+page.svelte`),
 * tout par `i18nMsg` ; `ecartee` **21**, `conforme` **111 → 114**, relevés par la garde
 * (« expected 135 to be 132 »), non additionnés.
 */
// **138 → 145** (Story 40-7d) : les libellés de l'écran Stripe (`stripe/stripe-labels.ts`) et les
// libellés communs aux prestataires (`provider/provider-labels.ts`), tous par `i18nMsg` ;
// `conforme` **117 → 124**, relevé par la garde (« expected 145 to be 138 »).
// **145 → 147** (Story 39-11d) : les libellés de l'écran Wise (`wise/wise-labels.ts`), par
// `i18nMsg` ; `conforme` **124 → 126**, relevé par la garde (« expected 147 to be 145 »).
// **145 → 147** (fusion d'epic/38-paypal, 38-12b, dans epic/40-stripe) : `periodRefusalLabel` et
// `progressLabel` de la 38-12b ; `conforme` **124 → 126**, relevés par la garde (« expected 147 to be 0 »).
// **147 → 149** (reprise de main à 1e23edb55, Epics 49 et 50 : 140 → 142 de son côté) ; `conforme`
// **126 → 128**, confirmés par la garde (`kesh-gate-logs/s40-m2d/compteurs-3.log`).
// **149 → 150** (Story 53-1a, #1355) : `entryDuplicateText` ; `conforme` **128 → 129**, confirmés par la garde.
// **147 → 149** (fusion d'epic/40-stripe, 38-12b, dans epic/39-wise, après la 39-11d) : les libellés Wise de la
// 39-11d et ceux de la 38-12b ensemble ; `conforme` **126 → 128**, relevé par la garde (« expected 149 to be 147 »).
// **149 → 159** (Story 39-11d2, revue Wise à l'écran) : `wiseProposalKindLabel`,
// `wiseProposalActionLabel`, `wiseCardGroupReasonLabel`, `wiseToReviewLabel`, `wiseGapLabel`,
// `wiseFailedLabel`, `wiseLineLabel`, `statementsMissingLabel`, `partlyReconciledLabel`
// (`wise/wise-labels.ts`, par `i18nMsg` ou par délégation) : `conforme` **128 → 137** ; et
// `detailText` (même fichier, `''` pour une valeur absente) : `ecartee` **21 → 22** ; relevés par la
// garde (« expected 159 to be 149 »), chaque candidate nommée par un relevé du chemin et du nom.
// **161** (fusion de pr/40-stripe dans pr/39-wise-v2, 2026-11-25) : 149 (pr/40) + 12 (Epic 39, 147 → 159 de son
// côté) ; `conforme` **139** (128 + 11), `ecartee` **22** (21 + 1) ; confirmés par la garde
// (`kesh-gate-logs/s39-pr/compteurs-1.log`).
// **161 → 162** (revue P2 de la PR de l'Epic 39, M-1) : `partlyPostedLabel` (`wise/wise-labels.ts`, par `i18nMsg`) ;
// `conforme` **139 → 140**, relevés par la garde (« expected 162 to be 161 »).
// **162 → 163** (correctif du frais d'un paiement groupé Wise) : `cardGroupFeeAccountMissingLabel`
// (`wise/wise-labels.ts`, par `i18nMsg`) ; `conforme` **140 → 141**, relevés par la garde (« expected 163 to be 162 »).

// **149 → 151** (Epic 46 reposé sur main à a914c4823, branche pr/46-rapports-groupes-v2) : `toggleLabel`
// (46-2) et `fxText` (46-6b) ; `conforme` **128 → 130**, confirmés par la garde (`kesh-gate-logs/s46-pr/front-vitest-a.log`).
// **151 → 152** (Story 55-1a) : `keepDisplay` (`routes/(app)/reports/+page.svelte`, une constante
// booléenne de `generate()` que le nom fait relever, aucun texte) ; `conforme` **130 → 131**, relevés par
// la garde (`kesh-gate-logs/s55-dev/55-1a/front-1/front-test-unit.log`), non additionnés.
// **152 → 154** (Story 55-3b) : `entryDocumentKindLabel` et `entryDocumentItemLabel`
// (`features/reports/entry-documents.ts`), par `i18nMsg` et un gabarit ; `conforme` **131 → 133**, relevés par
// la garde (« expected 154 to be 152 »), non additionnés.
// **151 → 154** (Story 46-5 ajoutée à la branche pr/46-rapports-groupes-v2, 2026-11-26) : `typeLabel`,
// `proposalMessageText` et `kindLabel` (46-5b) ; `conforme` **130 → 133**, confirmés par la garde.
// **168** (fusion anticipée de pr/39-wise-v2 dans pr/46-rapports-groupes-v2, 2026-11-26) : 163 (pr/39) + 5
// (Epic 46 : `toggleLabel`, `fxText`, `typeLabel`, `proposalMessageText`, `kindLabel`) ; `conforme` **146**
// (141 + 5), `ecartee` **22** ; confirmés par la garde (`kesh-gate-logs/s46-pr2/compteurs-1.log`).
// **169** (reprise de main à 0e99cd2db dans story/53-6, 2026-11-27) : 168 (main) + 1 (53-1a, `entryDuplicateText`) ;
// `conforme` **147** (146 + 1), `ecartee` **22** ; confirmés par la garde (`kesh-gate-logs/e53/s536a/fusion-compteurs.log`).
// **169 → 170** (Story 53-6a, #1674) : `vatText` (`reconciliation/CancelReconciliationDialog.svelte`,
// par `i18nMsg`) ; `conforme` **147 → 148**, relevés par la garde (« expected 170 to be 169 »,
// `kesh-gate-logs/e53/s536a/t5-vitest-gardes.log`).
// **171** (fusion de pr/46-rapports-groupes-v2, ecf6cf835, dans epic/55-navigation, 2026-11-26) : 168 (pr/46)
// + 3 (Epic 55 : `keepDisplay`, `entryDocumentKindLabel`, `entryDocumentItemLabel`) ; `conforme` **149** (146 + 3),
// `ecartee` **22**, confirmés par la garde (`kesh-gate-logs/s55-revue/fusion/gardes-1.log`).
// **172** (story 64-1, revue P2, lot L2-1/L2-4, 2026-11-28) : 171 + 1 (`hasOwnLabel` de
// `vat-rates.distinct.ts`, booléen, aucun texte rendu) ; `conforme` **150** (149 + 1), `ecartee` **22**,
// confirmés par la garde (`$GATE_LOGS/e64/rem/garde-libelles-1.log`).
// **173** (story 56-3, 2026-11-28) : 172 + 1 (`gapAccountLabel` de `CancelReconciliationDialog.svelte`, le compte
// de l'écart « numéro nom », chaîne vide sans compte : `ecartee`) ; `conforme` **150**, `ecartee` **23**, relevés
// par la garde (« expected 173 to be 172 », `$GATE_LOGS/s56-dev2/56-3/front-1/front-test-unit.log`).
// **173**, ventilation déplacée (story 56-2, revue P2, R2-2, 2026-11-30) : `invoiceRevenueAccountLabel` et
// `creditNoteRevenueAccountLabel` rendent la constante `NO_ACCOUNT_LABEL` au lieu du littéral « — » ; `ecartee`
// **21** (23 − 2), `conforme` **152** (150 + 2), relevés par la garde (`$GATE_LOGS/s56-dev2/56-3/vitest-libelle.log`).
// **174** (reprise de la 0.20.1 dans epic/53-ecritures-justes, 2026-11-28) : 172 (main) + 2 (53-1a `entryDuplicateText`,
// 53-6a `vatText`) ; `conforme` **152** (150 + 2), `ecartee` **22** ; confirmés par la garde.
// **174** (story 66-1b, 2026-11-29) : 172 + 2 (`smtpFailureLabel` et `detailText` de `EmailTestSection.svelte`,
// l'un par sept appels `i18nMsg` littéraux, l'autre sans texte à traduire) ; `conforme` **152** (150 + 2), `ecartee` **22**,
// relevés par la garde.
// **175** (revue P1 de la 66-1b, lot des LOW, 2026-11-29) : 174 + 1 (`sendingText`, l'appel `i18nMsg` unique de
// l'état « Envoi… », partagé par le bouton et la région vivante) ; `conforme` **153**, `ecartee` **22**, relevés par la garde.
// **178** (reprise de la 0.22.0, 0865ab9f7, dans epic/56-liens-de-compte-v2, 2026-11-30) : 177 (main) + 1 (Epic 56,
// `gapAccountLabel`) ; `conforme` **157** (155 + 2, `NO_ACCOUNT_LABEL`), `ecartee` **21** (22 + 1 − 2), confirmés par la garde avant le commit de la fusion
// (`$GATE_LOGS/s56-dev2/fusion-022/gardes.log`).
// **177 → 178** (Story 73-1a, #984, 2026-12-01) : `payoutLabel` (`bank-accounts/+page.svelte`, `conflictDisplayValues`),
// le nom du compte de versement d'un compte Stripe relu, par `bankAccountName` (donnée) ou `#<id>` ; `conforme`
// **155 → 156**, `ecartee` **22**, relevés par la garde (« expected 178 to be 177 », `e73/73-1a/vitest-complet.log`).
// **178 → 179** (revue P1 de la 73-1a, lot des LOW) : `missingAccountLabel`, l'appel `i18nMsg` unique du libellé d'un compte
// introuvable, qui remplace `#<id>` ; `conforme` **156 → 157**, `ecartee` **22**, relevés par la garde (« expected 179 to be 178 »).
// **+1** (Story 73-1c, #986, 2026-12-01) : `changedFieldLabel` (`SupplierInvoiceForm.svelte` : chaque branche délègue
// à `i18nMsg`, aucun littéral). Fusion dans epic/73 (2026-12-02) : 179 + 1, valeur recomptée par la garde.
// **181** (fusion de l'Epic 73 dans release/2026-12-04, 2026-12-03) : 178 (main, v0.23.0) + 3 (Epic 73 : 177 → 180) ; `conforme` **160** (157 + 3), `ecartee` **21**, confirmés par la garde.
// **179** (story 76-1, #1818, 2026-12-03) : 178 + 1 (la fonction exportée `userRoleLabel` de `shared/utils/role-label.ts`, dont le nom
// finit en `Label` ; `ROLE_OPTIONS` n'est pas retenue : la garde ne prend que les suffixes `Label`, `Text` ou `Display`) ; `conforme` **158**, `ecartee` **21**, relevés par la garde.
// **182** (fusion de l'Epic 76 dans release/2026-12-04, 2026-12-03) : 181 + 1 (Epic 76 : 178 → 179, `userRoleLabel`) ; `conforme` **161**, `ecartee` **21**, confirmés par la garde.
// **177 → 179** (Story 67-1b, #401) : deux déclarations neuves, classées conformes par la garde ; `conforme`
// **155 → 157**, `ecartee` **22**, relevés par la garde (« expected 179 to be 177 »,
// `kesh-gate-logs/e67/67-1b/vitest-1.log`).
// **180** (D36, 2026-12-02) : 179 + 1 (déclaration neuve de `ReminderSendDialog.svelte`, classée conforme) ;
// `conforme` **158**, `ecartee` **22**, relevés par la garde (« expected 180 to be 179 »).
// **181** (fusion de la 67-1b dans epic/67-ecritures-justes-suite, 2026-12-04) : 178 (main 0.23.0) + 3 (Story 67-1b et D36,
// 177 → 180) ; `conforme` **160** (157 + 3), `ecartee` **21**.
// **185** (fusion de l'Epic 67 dans release/2026-12-05, 2026-12-04) : 182 (main, v0.23.1) + 3 (Epic 67 : 178 → 181) ;
// `conforme` **164** (161 + 3), `ecartee` **21**, confirmés par la garde.
// **179** (Story 74-4a) : 178 + 1 (`buttonLabel` d'`AccountInfo.svelte`, deux appels `i18nMsg` littéraux) ;
// `conforme` **158**, `ecartee` **21**, relevés par la garde (« expected 179 to be 178 »).
// **186** (fusion de l'Epic 74, PR #1861, dans release/2026-12-05, 2026-12-04) : 185 (main v0.23.1 et Epic 67) + 1
// (Epic 74 : 178 → 179) ; `conforme` **165** (164 + 1), `ecartee` **21**, confirmés par la garde (vitest ciblé, 2026-12-04).
// **187** (story tva1-3, 2026-12-04) : 178 + 9 (`warningText`, `refusalText`, `methodLabel`,
// `periodicityLabel`, `considerationLabel`, `natureLabel`, `coverageLabel`, `vatNumberDisplay` de
// `vat-settings-labels.ts`, `statusText` de `VatSettingsScreen.svelte`, tous par `i18nMsg`) ;
// `conforme` **166** (157 + 9), `ecartee` **21**, relevés par la garde (« expected 187 to be 178 »).
// **195** (reprise de l'Epic 81 dans la branche de la 81-3, 2026-12-05) : 186 (epic) + 9 (81-3) ;
// `conforme` **174** (165 + 9), `ecartee` **21**, relevés par la garde.
// **178 → 186** (Story tva1-1b, #394, 2026-12-04) : l'écran *Codes TVA* (`kindLabel`, `methodLabel`,
// `formBoxLabel`, `codeLabel`, `skipReasonLabel` de `vat-codes-labels.ts`, `optionText` du dialogue,
// `rateText` de la page) et l'assistant partagé `vatCategoryLabel`, qui remplace `categoryLabel` de la
// page des taux ; `conforme` **157 → 164**, `ecartee` **21 → 22**, relevés par la garde (« expected 186
// to be 178 »).
// **203** (reprise de l'Epic 81 dans la branche de la 81-1b, 2026-12-05) : 195 (epic) + 8 (81-1b) ;
// `conforme` **181** (174 + 7), `ecartee` **22** (21 + 1), relevés par la garde.
// **204** (Story tva1-2b, #395, 2026-12-05) : 203 + 1 (`keptRateLabel` de
// `VatPurchaseAssistant.svelte`, par `libelleTauxHorsDate`, donc `i18nMsg`) ; `conforme` **182**,
// `ecartee` **22**, relevés par la garde (« expected 204 to be 203 »).
// **180** (Story 88-1a, gel de compte) : 178 + 2 (`freezeMarkLabel` de la page du plan comptable et `modeLabel`
// du dialogue de levée, chacune par des appels `i18nMsg` littéraux) ; `conforme` **159** (157 + 2), `ecartee`
// **21**, relevés par la garde (« expected 180 to be 178 »).
// **188** (reprise de `main` par l'Epic 88, 2026-12-05) : 186 (main) + 2 (Epic 88 : 178 → 180) ; `conforme` **167**
// (165 + 2), `ecartee` **21**, à confirmer par la garde.
// **189** (Story 88-2) : 188 + 1 (`freezeCauseLabel` d'`edit-permission-messages.ts`, appels `i18nMsg`
// littéraux et un `return ''` pour une cause inconnue) ; `conforme` **167**, `ecartee` **22** (167 + 22 = 189),
// relevés par la garde (« expected 189 to be 188 »).
// **207** (fusion de l'Epic 88 dans epic/82-saisie-recodage, 2026-12-05) : 204 (Epic 81) + 3 (Epic 88 :
// 186 → 189) ; `conforme` **184** (182 + 2), `ecartee` **23** (22 + 1), à confirmer par la garde.
// **205** (Story 81-1c, AC-13, 2026-12-05) : 204 + 1 (`formBoxDisplay` de `vat-codes-labels.ts`,
// chiffre posé ou déduit du taux, par `i18nMsg`) ; `conforme` **183**, `ecartee` **22**, relevés
// par la garde (« expected 205 to be 204 »).
// **208** (fusion de la 81-1c dans epic/82-saisie-recodage, 2026-12-05) : 207 + 1 (81-1c : 204 → 205) ;
// `conforme` **185** (184 + 1), `ecartee` **23**, à confirmer par la garde.
// **204** (Story 81-1d, AC-4, 2026-12-05) : 205 − 1 (`optionText` du dialogue des codes, retiré : les
// équivalences passent au sélecteur de code TVA, dont les fonctions de libellé — `libelleOption`,
// `libelleMarque`, `texteDeValeur` — ne portent aucun des suffixes relevés et rendent par `i18nMsg`) ;
// `conforme` **182**, `ecartee` **22**, relevés par la garde (« expected 204 to be 205 »).
// **207** (fusion de la 81-1d dans epic/82-saisie-recodage, 2026-12-05) : 208 − 1 (81-1d : 205 → 204) ;
// `conforme` **184** (185 − 1), `ecartee` **23**.
// **210** (Story 82-3a, AC-7, 2026-12-05) : 207 + 3 (`reasonText`, `sourceText`, `refusalText` de
// `routes/(app)/accounts/vat-defaults/messages.ts`, par `i18nMsg` ; `reasonText` rend `''` pour une
// raison absente) ; `conforme` **186**, `ecartee` **24**, relevés par la garde (« expected 210 to be
// 207 »). Périmètre : de la base de la branche (`eeb4bc518`, 207) au commit du code.
// **203** (Story 81-6, AC-6, 2026-12-05) : 204 − 2 + 1 (les deux `methodLabel`, de
// `vat-settings-labels.ts` et de `vat-codes-labels.ts`, retirés ; `vatMethodLabel` de l'assistant
// partagé `lib/shared/utils/vat-method-label.ts`, par `i18nMsg`, ajouté) ; `conforme` **181**,
// `ecartee` **22**, relevés par la garde (« expected 203 to be 204 »).
// **205** (Story 81-5a, AC-11, 2026-12-05) : 203 + 2 (`vatWarningText` de `vat-entry-warnings.ts`,
// texte d'un avertissement TVA après l'envoi, et `notSubjectText` de `JournalEntryForm.svelte`, avis
// « non assujettie » selon le motif du statut — tous deux par `i18nMsg`) ; `conforme` **183**,
// `ecartee` **22** ; 206 et 184 sur la branche avant la fusion de 81-6, relevés par la garde.
// **211** (fusion de epic/tva-1-codes — 81-5a, 81-6 — dans epic/82-saisie-recodage, 2026-12-06) :
// depuis la base commune (204, `conforme` 182, `ecartee` 22), +6 côté 82 (210 ; +4 conformes,
// +2 écartées) et +1 côté TVA-1 (205 ; +1 conforme) : **211**, `conforme` **187**, `ecartee` **24**,
// à confirmer par la garde.
// **211** (Story 82-1b, AC-7, 2026-12-06, ligne écrite à la revue de code P1, L-9) : 211 − 2 + 2 —
// `rateLabel` et `keptRateLabel` de `VatPurchaseAssistant.svelte` disparaissent avec le composant ;
// `amountLabel` et `kindLabel` de `vat-assistant.ts` (libellé du montant selon la convention, nom
// du genre Achat/Vente), tous deux par `i18nMsg`, apparaissent ; total et partition inchangés,
// relevés par la garde.
// **213** (Story 82-2b, AC-1, 2026-12-06) : 211 + 2 (`accountText` et `amountText` de
// `LineAttributesDialog.svelte`, qui rendent une donnée — « numéro — nom » du compte ou `#id`, montant
// au format suisse ou `''` —, sans texte à traduire) ; `conforme` **188**, `ecartee` **25**, relevés
// par la garde (« expected 213 to be 211 »). Périmètre : de la base de la branche (`7ec063969`, 211)
// au commit du code.
// **217** (Story 82-5b, AC-5, 2026-12-06) : + 4 — `vatLineText`, `cardGroupNoteText` et
// `vatSelectLabelText` de `provider/vat-proposal.ts` (la ligne du code TVA d'une proposition), et
// `vatAccountLabel` de `failed-proposal-label.ts` (le refus d'un compte de TVA par côté et par
// motif), tous par `i18nMsg` ; 215 (`conforme` 191, `ecartee` 24) sur sa branche avant la reprise de
// l'epic, 213 + 4 = **217** après (`conforme` **192**, `ecartee` **25**), relevés par la garde.
// Côté `main` (v0.25.0), de la base commune (186, `conforme` 165, `ecartee` 21) :
// **187** (Story 94-1, #1894, 2026-12-05) : 186 + 1 (`transactionStatusLabel` de `bank-import-display.ts`, deux
// appels `i18nMsg` littéraux et un repli brut) ; `conforme` **166** (165 + 1), `ecartee` **21**, relevés par la garde.
// **189** (Story 89-1, #1873) : + 3 — `declarationLabel` (fiche d'un lot), `settlementCancelBaseText`
// et `settlementCancelBatchWarning` (fiche d'une facture fournisseur), chacune un appel `i18nMsg`
// littéral ; `conforme` **168**, `ecartee` **21**, relevés par la garde (« expected 189 to be 186 »,
// `kesh-gate-logs/e89/89-1/logs/front-unit.log`).
// **191** (Story 89-1, revue de code P2, MEDIUM-1) : + 2 — `releaseWarningText` et
// `releaseAttestationLabel` (fiche d'un lot) ; `conforme` **169**, `ecartee` **22**, relevés par
// la garde (« expected 191 to be 189 », vitest ciblé du 2026-12-05).
// **222** (fusion de `main` — v0.25.0 — dans epic/82-saisie-recodage, 2026-12-07) : 217 + 5
// (89-1 : 186 → 191, +4 conformes, +1 écartée) ; `conforme` **196**, `ecartee` **26**, relevés
// par la garde.
// Côté epic/tva-3-xml (Epic 83), depuis 205 :
// **209** (Story 83-2b, AC-12, 2026-12-07) : 205 + 4 (`vatFormBoxLabel`, `vatFormRateLineLabel`,
// `vatFormUnavailableLabel`, `vatFormPeriodLabel` de `vat-form-labels.ts`, toutes par `i18nMsg`) ;
// `conforme` **187**, `ecartee` **22**, relevés par la garde (« expected 209 to be 205 »).
// **212** (Story 83-3b, AC-12, 2026-12-07) : 209 + 3 (`concordanceKindLabel`, `concordanceReasonLabel`,
// `concordanceStatusLabel` de `vat-concordance-labels.ts`, toutes par `i18nMsg`, le code brut d'une
// valeur inconnue n'étant pas un littéral) ; `conforme` **190**, `ecartee` **22**, relevés par la garde
// (« expected 212 to be 209 »).
// **229** (fusion de epic/tva-3-xml — 83-2b à 83-5b — dans epic/tva-4-depots, 2026-12-08) : depuis
// la base commune (205, `conforme` 183, `ecartee` 22), +17 côté 82 et `main` (222) et +7 côté 83
// (212) ; `conforme` **203**, `ecartee` **26**, relevés par la garde.
// **232** (Story 84-3b, AC-12, 2026-12-09) : 229 + 3 déclarations de `vat-returns-labels.ts`, toutes
// par `i18nMsg` (le statut ou le genre inconnu brut n'étant pas un littéral) ; `conforme` **206**,
// `ecartee` **26**, relevés par la garde (« expected 232 to be 229 »).
// **237** (Story 84-5, 2026-12-09, sur sa branche) : 232 + 5 déclarations de `vat-annual.ts` et de
// la section « Concordance annuelle », toutes conformes ; `conforme` **211**, `ecartee` **26**,
// relevés par la garde (« expected 237 to be 232 »).
// **233** (Story 84-4b, AC-17, 2026-12-09) : 232 + 1 — `periodLabel` de `VatFilingSection.svelte`
// (le libellé de période du dialogue de réouverture, par `vatFormPeriodLabel`, `''` sans période,
// neutre) ; `conforme` **206**, `ecartee` **27**, relevés par la garde (« expected 233 to be 232 »).
// Fusion de epic/tva-4-depots (84-4b) dans story/84-5 (2026-12-09) : relevé par la garde après la
// fusion.
// **241** (Story 84-6b, AC-13, 2026-12-09) : 238 + 3 — deux déclarations de
// `vat-return-documents.ts` (`vatReturnDocumentKindLabel`, `vatDocumentWarningLabel` : le genre brut
// et le message du serveur ne sont pas des littéraux) et `dropZoneLabel` de
// `VatReturnDocumentsPanel.svelte`, toutes conformes ; `conforme` **214**, `ecartee` **27**,
// relevés par la garde (« expected 241 to be 238 »).
// Côté release des Epics 81 à 83 : 229 à la fusion de epic/82-saisie-recodage dans epic/tva-3-xml,
// puis 230 à la fusion de la v0.26.0 (229 + 1, conforme).
// Fusion de release/tva-81-83 (v0.26.0) dans epic/tva-4-depots (2026-12-10) : les deux côtés gardés,
// relevé par la garde après la fusion.
// Fusion de epic/tva-4-depots (84-6a, release v0.26.0) dans story/84-6b (2026-12-10) : les deux
// côtés gardés, **242** (239 + les trois de 84-6b), `conforme` **215**, relevés par la garde
// (« expected 242 to be 239 »).
// **245** (Story tva4b-5, AC-15, 2026-12-12) : 242 + 3 déclarations de `vat-returns-labels.ts`
// (`vatReturnPaymentStatusLabel`, `vatReturnServedNoticeLabel`, `vatSettlementCancelBlockedLabel`),
// toutes conformes (le statut ou la raison inconnus bruts et le message du serveur ne sont pas des
// littéraux) ; `conforme` **218**, `ecartee` **27**, relevés par la garde (« expected 245 to be 242 »).
// **249** (Story tva4b-6, AC-15, 2026-12-13) : 245 + 4 déclarations — `vatReturnRefLabel`
// (`vat-returns-labels.ts`), `vatLiabilityTargetLabel` (`reconciliation/vat-liability-label.ts`),
// `vatReturnDocumentPreciseLabel` (`reports/entry-documents.ts`) et `settlementStateLabel`
// (`VatConcordanceSection.svelte`), toutes conformes (un état inconnu brut n'est pas un littéral) ;
// `conforme` **222**, `ecartee` **27**, relevés par la garde (« expected 249 to be 245 »).
// **192** (reprise de main v0.25.1 dans l'Epic 94, 2026-12-07) : 191 + 1 ; `conforme` **170**, `ecartee` **22**, confirmés par la garde.
// **194** (Story 107-2, #1891) : 192 + 2 (`colDebitLabel` et `colCreditLabel` de `JournalEntryForm.svelte`, un appel
// `i18nMsg` littéral chacun) ; `conforme` **172**, `ecartee` **22**, confirmés par la garde.
// **251** (fusion de l'Epic 107 dans release/2026-12-18, 2026-12-17) : 249 + 2 (les deux de la 107-2) ;
// `conforme` **224**, `ecartee` **27**, relevés par la garde.
// Story 101-9b : 192 + 2 = 194 (relevé par la garde ; les deux déclarations neuves sont conformes).
// Story 101-9c (#2050) : 194 + 5 = 199 — `gapNoticeText`, `treatedText`, `amountText` (`proposal-gap.ts`),
// `accountLabel` et `blockText` (`GapTreatmentPanel.svelte`) ; `conforme` **176**, `ecartee` **23**,
// relevés par la garde (« expected 199 to be 194 »).
// Story 101-9c, revue de code P1 (H1) : 199 + 1 = 200 — `amountChangedText` (`group-settlement.ts`),
// un appel `i18nMsg` littéral ; et les deux `accountLabel` (`GapTreatmentPanel.svelte`,
// `GroupSettlementModal.svelte`), écartées tant qu'elles portaient le gabarit, délèguent à
// `accountLabelOf` (L6) et passent conformes : `conforme` **179**, `ecartee` **21**, relevés par la
// garde (« expected 200 to be 199 », `kesh-gate-logs/s1019c/p1-vert-1.log` et `p1-vert-2.log`).
// **259** (fusion de l'Epic 101 dans release/2026-12-18, 2026-12-17) : 251 + 8 (les candidates de la branche de l'Epic 101, 192 → 200) ;
// `conforme` **233**, `ecartee` **26**, à confirmer par la garde.
// **193** (Story 106-5, #1369) : 192 + 1 (`projectConflictDisplay` de `features/projects/project-conflict.ts`, nom en
// `*Display`, qui ne rend aucun littéral : les libellés lui viennent de l'écran) ; `conforme` **171**, `ecartee` **22**,
// relevés par la garde (« expected 193 to be 192 »). À recompter à la fusion avec la 106-4 et l'Epic 101.
// **260** (fusion de l'Epic 106 dans release/2026-12-18, 2026-12-17) : 259 + 1 (la candidate de la 106-5) ;
// `conforme` **234**, `ecartee` **26**, confirmés par la garde.
// **243** (Story 85-7a, revue de code P2, registre C-0-17, 2026-12-13) : 242 + 1 (`absentFormBoxLabel` de
// `vat-codes-labels.ts`, le chiffre absent d'un code — « aucun chiffre » pour un achat, « déduit du
// taux » sinon —, conforme : `i18nMsg`), `conforme` **216**, relevés par la garde (« expected 243 to be 242 »).
// **245** (Story 86-2, 2026-12-19) : 243 + 2 (`refusalText` et `warningText` de
// `vat-activities/vat-activities-labels.ts`, conformes : `i18nMsg`), `conforme` **218** ; le champ
// `fLabel` de la section, une troisième candidate écartée relevée par la garde (« expected 246 to be
// 243 »), est renommé `fLibelle` (variable d'état, non une fonction de libellé).
// **250** (reprise de l'Epic 85 dans epic/tva-7-recu, après l'Epic 104) : les deux côtés
// gardés ; `conforme` **223**, `ecartee` **27**, relevés par la garde (« expected 250 to be 0 »).
// **255** (Story 87-4, 2026-12-17) : 250 + 5 déclarations de `vat-calendar-labels.ts`
// (`vatDeadlineStatusLabel`, `vatCorrectionStatusLabel`, `vatTurnoverBasisLabel`,
// `vatInstalmentShareLabel`, `vatInstalmentExpectedLabel`), toutes conformes (`i18nMsg`, valeur
// inconnue brute) ; `conforme` **228**, `ecartee` **27**, relevés par la garde (« expected 255 to be 250 »).
// **257** (Story 87-5b, 2026-12-19) : 255 + 2 déclarations — `vatInstalmentRefLabel`
// (`vat-instalments-labels.ts`) et `vatPaymentEntryLinkLabel` (`vat-returns-labels.ts`, la clé du lien
// vers l'écriture de paiement, réemployée par l'écran des acomptes), toutes deux conformes
// (`i18nMsg`) ; `conforme` **230**, `ecartee` **27**, relevés par la garde (« expected 257 to be 255 »).
// Reprise de main (v0.27.0) dans epic/tva-5-documents (2026-12-18) : les deux côtés gardés ; 260 + 1 (85-7a) = **261**, `conforme` **235**, `ecartee` **26**, relevés par la garde.
// Story 119-4 (revue P1) : 261 + 1 (`rereadErrorText` de la page des lots, conforme : `i18nMsg`) = **262**, `conforme` **236**,
// relevés par la garde (« expected 262 to be 261 »).
// **262** (Story 119-5, #1717) : 261 + 1, `tabLabel` (`routes/(app)/reports/+page.svelte`, le nom d'un onglet, par `i18nMsg`) ; `conforme` **236**.
// Réunion du lot 2 de l’Epic 119 (119-4 et 119-5, 262 chacune) : les deux côtés gardés ; **263**, `conforme` **237**, relevés par la garde.
// Story 119-2 (#1004) : 261 + 1 (`bankStoredLoadErrorText` de `routes/onboarding/+page.svelte`, par le
// relais `msg` de `i18nMsg`, aucun littéral rendu) = **262**, `conforme` **236**, relevés par la garde.
// Fusion de la 119-2 dans la réunion du lot 2 de l’Epic 119 : les deux côtés gardés ; **264**, `conforme` **238**, confirmés par la garde.
// Reprise de l'Epic 85 repris (v0.27.0) dans epic/tva-6-tdfn : les deux côtés gardés ; 263 (261 + 2 de 86-2), `conforme` **237**, `ecartee` **26**, relevés par la garde.
// Story 86-3 : 264 (263 + 1 : `vatActivityWarningText` de `vat-activities-labels.ts`, conforme : `i18nMsg`), `conforme` **238**, relevés par la garde.
// Story 86-5b : 267 (264 + 3 : `vatFormRateColumnLabels`, `vatFormBoxLabelFor` et
// `vatFormActivityLineLabel` de `vat-form-labels.ts`, conformes : `i18nMsg`), `conforme` **241**,
// relevés par la garde (« expected 267 to be 264 »).
// Story 86-9 : 268 (267 + 1 : `lineNotServedText` de `line-not-served.ts`, conforme : `i18nMsg`), `conforme` **242**, relevés par la garde.
// Story 86-9 (C-9-20) : 269 (268 + 1 : `lineNotServedAtEntryText` de `line-not-served.ts`, conforme : `i18nMsg`), `conforme` **243**, relevés par la garde.
// Reprise de l'Epic 85 finale (32c3fe515) dans epic/tva-7-recu : les deux côtés gardés ; 261 + 7 (87-4, 87-5b) = **268**, `conforme` **242**, `ecartee` **26**, relevés par la garde.
// Story 87-3b : 268 + 7 déclarations de `vat-mode-transition-labels.ts` (`inconnu`, `directionLabel`,
// `reasonLabel`, `pieceKindLabel`, `ignoredReasonLabel`, `lineRoleLabel`, `blockerLabel`), toutes
// conformes (`i18nMsg`) = **275**, `conforme` **249**, `ecartee` **26**, relevés par la garde (« expected 275 to be 268 »).
// Revue P1 de 87-3b : + `ecritureLabel` (`VatDeferredConcordance.svelte`, conforme) = **276**, `conforme` **250**, relevés par la garde.
// Revue P2 de 87-3b : + `pieceLabel` (`VatDeferredConcordance.svelte`, conforme) = **277**, `conforme` **251**, relevés par la garde.
// **280** (Story 87-6a2) : 277 + 3 — `invoiceVatDeferredInconsistentLabel` et `supplierVatDeferredInconsistentLabel`
// (`failed-proposal-label.ts`), `sideLabel` (`vat-mode-transition-labels.ts`), conformes (`i18nMsg`) ;
// `conforme` **254**, `ecartee` **26**, relevés par la garde (« expected 280 to be 277 »).
// Jonction des Epics 86 et 87 (epic/tva-tdfn-et-recu) : les deux côtés gardés ; 261 + 8 (Epic 86) + 19 (Epic 87) = **288**, `conforme` **262**, `ecartee` **26**.
// Story 87-7a : + `kindLabel` (`SettledTransitionNotice.svelte`, conforme) = **289**, `conforme` **263**, relevés par la garde.
// Story 87-7b1 : − `sideLabel` (`vat-mode-transition-labels.ts`, retiré avec le signalement) = **288**, `conforme` **262**.
// Story 41-5 : + 3 (libellés et phrases des pièces d'une écriture, tous par `i18nMsg`). Base commune des Epics 86,
// 87 et 41 (epic/115-base-tva) : les deux côtés gardés ; 288 + 3 = **291**, `conforme` **265**, `ecartee` **26**.
// Stories 115-2a et 115-3a (#1609) : + `notIssuedInvoiceText` et `missingOriginalText` (`i18nMsg`) = **293**, `conforme` **267**,
// relevés par la garde (« expected 293 to be 291 »).
// Story 115-2b (#1609) : + 2, les libellés du PDF d'origine et du refus d'un fichier = **295**, `conforme` **269**.
// Story 115-4 (#1609) : + 10 dans `external-invoice.ts`, dont une écartée (`comparedText`, le cadratin d'un montant
// absent), puis + 3 à ses revues (`chooseLabel`, `pdfLabel`, `filledText`) = **308**, `conforme` **281**, `ecartee` **27**, relevés par la garde.
// Réunion de la v0.31.0 (264) et des Epics 41, 86, 87 et 115 (308) : les deux côtés gardés ; **311**, `conforme` **284**,
// `ecartee` **27**, relevés par la garde (« expected 311 to be +0 »).
// Relecture de l'Epic 115 : + `tooLongText` et `sendingText` = **310** sur sa branche ; **313**, `conforme` **286** ici, relevés par la garde.
// **194** (Story 80-1b, fiche de bail) : + 2 — `leaseStateLabel` (`lease-helpers.ts`) et `clientMessage` (`LeaseForm.svelte`), chacune un `switch` d'appels `i18nMsg` littéraux ; `conforme` **172**, `ecartee` **22**, relevés par la garde.
// Reprise de main (v0.29.0) dans epic/80-baux-loyers (2026-12-24) : les deux côtés gardés ; 261 + 2 (80-1b) = **263**, `conforme` **237**, `ecartee` **26**, relevés par la garde (Vitest vert le 2026-12-24).
// **264** (Story 80-1c, code TVA du bail) : + 1 — `vatCodeIssueText` (`lease-helpers.ts`), un `switch` exhaustif d'appels `i18nMsg` littéraux ; `conforme` **238**, `ecartee` **26**, relevés par la garde (« expected 264 to be 263 »).
// **270** (Story 80-4c, immeubles et objets) : + 6 — `unitUsageLabel` et `unknownOutcomeText` (`building-helpers.ts`), `countLabel` des deux pages, `changedText` et `unitGoneText` de la fiche, tous en appels `i18nMsg` ; `conforme` **244**, `ecartee` **26**, relevés par la garde (« expected 270 to be 264 »).
// **275** (Story 80-4c-bis, fiche et liste de bail) : + 5 fonctions de libellés des baux et des filtres, toutes en appels `i18nMsg` ; `conforme` **249**, `ecartee` **26**, relevés par la garde (« expected 275 to be 270 »).
// **265** (Story 116-6, #223) : + 1 — `reviewReasonText` (`ReconciliationProposals.svelte`), des appels `i18nMsg` littéraux ; `conforme` **239**, `ecartee` **26**, relevés par la garde (« expected 265 to be 264 »).
// **266** (Story 116-6, #223) : + 1 — `clientLabel` (`row-review.ts`), le nom d'un client, son numéro et sa localité : des données, aucun libellé ; `conforme` **240**, `ecartee` **26**, relevés par la garde (« expected 266 to be 265 »).
// Réunion de l'Epic 116 dans story/80-lot-loyers (2026-12-27) : les deux côtés gardés ; 275 + (266 − 264) = **277**, `conforme` **251**, `ecartee` **26**.
// Story 116-3 (2026-12-27) : `partyRoleLabel`, conforme ; **278**, `conforme` **252**.
// **280** (Story 80-5c, loyers du mois) : + 3 — `prepareLabel`, `validateLabel` et `countLabel` de l'écran, en appels `i18nMsg` ; `conforme` **254**, `ecartee` **26**, relevés par la garde (« expected 280 to be 277 »).
// Réunion des loyers (116-3 et 80-5c, 2026-12-27) : les deux côtés gardés ; **281**, `conforme` **255**, `ecartee` **26**, vérifiés par la garde.
// Réunion des loyers et de la v0.32.0 (2026-12-28) : les deux côtés gardés ; 311 + (281 − 261) = **331**,
// `conforme` **304**, `ecartee` **27**.
// Lot de corrections de l'Epic 115 : + `tooLongText` et `sendingText` = **333**, `conforme` **306**, vérifiés par la garde.
// Story 116-2a (#223) : + `rentPartialText` (`proposal-gap.ts`) et `rentLabel` (`ReconciliationProposals.svelte`), conformes =
// **335** ; `treatedText` rend `''` si la marque manque (neutre) : `conforme` **307**, `ecartee` **28**, relevés par la garde.
// Story 116-2a, revue P1 : + `outcomeText` (`GroupSettlementModal.svelte`), en appels `i18nMsg` = **336**, `conforme` **308**.
// Revue P2 : + `unconfirmedText` (même fichier), en appel `i18nMsg` = **337**, `conforme` **309**.
// Story 116-2b (#223) : + `optionText` (`InvoiceChoicePanel.svelte`), en appels `i18nMsg` = **338**, `conforme` **310**.
// Correctif 1828 : + `differenceLabel` (`InvoiceForm.svelte`), en appels `i18nMsg` = **339**, `conforme` **311**.
// Story 70-1b-1 (#1832) : + `typeLabel` (`routes/(app)/products/+page.svelte`), en appels `i18nMsg` = **340**, `conforme` **312**.
// Story 121-3 : 264 + 2 = **266** — `stripeCategoryLabel` (`stripe-labels.ts`, rend `''` sans catégorie :
// `ecartee` **27**) et `bankAccountsLinkLabel` (`provider-labels.ts`, par `i18nMsg` : `conforme` **239**).
// Story 121-5 (2026-12-28, écrans en devise) : **267**, `conforme` **241**, relevés par la garde (« expected 267 to be 264 »).
// Réunion des Stories 121-3 et 121-5 : les deux côtés gardés, relevé par la garde.
// Reprise de la 0.32.0 dans l'Epic 121 : les deux côtés gardés ; 313 + 5 = **318**, `conforme` **290**, `ecartee` **28**, relevés par la garde.
// Réunion des loyers (0.34.0) et de la 0.33.0 : les deux côtés gardés ; 340 + (318 − 313) = **345**, `conforme` **316**,
// `ecartee` **29**, relevés par la garde.
const CANDIDATES_ATTENDUES = 345;

/** Les trois délimiteurs de littéral en JS/TS. */
const QUOTES = ["'", '"', '`'];

/**
 * Littéraux qui ne sont **pas** des libellés, écartés par CRITÈRE et non par exemption :
 * le cadratin et ses assimilés, et la chaîne vide.
 */
const NEUTRES = new Set(['', '—', '–', '-', '…', 'N/A']);

/**
 * Exemptions nominatives — **vide, et cf. le préambule**. Toute entrée porte un motif écrit ;
 * ⚠️ *« ce site n'était pas prévu »* n'en est pas un : un site relevé et non prévu se corrige
 * ou s'ouvre en issue, il ne s'inscrit pas ici.
 */
const EXEMPTEES: { nom: string; chemin: string; motif: string }[] = [];

type Retour = { texte: string; ligne: number };
/**
 * `analysee: false` ⇒ **la déclaration a un corps que la garde n'a PAS su lire.**
 *
 * ⚠️ **C'est le correctif de fond de la passe 1 de revue, et il vaut plus que les formes
 * syntaxiques qu'il a fallu ajouter par ailleurs.** Auparavant, toute forme non reconnue
 * ressortait avec `retours: []` — c'est-à-dire **comptée parmi les conformes**. Une fonction
 * jamais inspectée était donc déclarée saine, ce qui est exactement le mode d'échec que cette
 * garde existe pour fermer. Désormais elle rougit : mieux vaut un faux positif bruyant qu'un
 * faux négatif muet.
 *
 * ⚠️ **Une déclaration SANS corps de fonction reste `analysee: true`** — `let x = $state('')`,
 * `$derived(expr)` : il n'y a pas de corps à lire, et l'analyse « littéral en tête » a bien eu
 * lieu. Les classer « non analysées » ferait rougir la garde sur du code conforme.
 */
type Candidate = {
	nom: string;
	chemin: string;
	ligne: number;
	retours: Retour[];
	analysee: boolean;
};

/** Saute espaces et sauts de ligne. Les commentaires sont déjà masqués en amont. */
function sauterBlancs(source: string, i: number): number {
	let j = i;
	while (j < source.length && ' \t\r\n'.includes(source[j])) j += 1;
	return j;
}

/**
 * Apparie la parenthèse ouvrante en `ouvrante` et rend la position de sa fermante, en
 * sautant les littéraux — sans quoi une parenthèse dans une chaîne fausserait le compte.
 */
function fermeParenthese(source: string, ouvrante: number): number | null {
	let profondeur = 0;
	let j = ouvrante;
	while (j < source.length) {
		const c = source[j];
		if (QUOTES.includes(c)) {
			const lu = readLiteral(source, j);
			if (lu) {
				j = lu.end;
				continue;
			}
		}
		if (c === '(') profondeur += 1;
		else if (c === ')') {
			profondeur -= 1;
			if (profondeur === 0) return j;
		}
		j += 1;
	}
	return null;
}

/**
 * Rend la position de l'accolade **du corps** d'une `function`, à partir de la position
 * qui suit son nom.
 *
 * ⚠️ **Le piège, et il est la raison d'être de cette fonction** : chercher « le premier `{`
 * après le nom » casse sur un type inline — `function fooLabel(opts: { x: number }): string {`
 * rendrait le `{` du type. Il faut le `{` qui suit la **fermeture de la signature**, d'où
 * l'appariement de parenthèses. Aucune des déclarations du dépôt n'a ce cas aujourd'hui :
 * il est verrouillé par un test synthétique plutôt que laissé à la chance.
 *
 * ⚠️ Second piège, symétrique : un **type de retour objet** — `function fooLabel(): { a: string } {`
 * — place encore un `{` avant le corps. Il est reconnu à ce qu'un autre `{` le suit.
 */
function accoladeDeCorps(source: string, apresNom: number): number | null {
	const ouvrante = sauterBlancs(source, apresNom);
	if (source[ouvrante] !== '(') return null;
	const fermante = fermeParenthese(source, ouvrante);
	if (fermante === null) return null;
	// Avancer jusqu'à la première accolade, en traversant l'annotation de type de retour
	// (`: string`, `: { a: string }`, `: Promise<{…}>`) et en sautant les littéraux.
	// ⚠️ **Sans cette traversée, la garde est MUETTE** : presque toutes les déclarations du
	// dépôt s'écrivent `function xLabel(…): string {`, le caractère qui suit la signature
	// est donc `:` et non `{`. Une première rédaction rendait `null` sur toutes — le relevé
	// était vide, les violations aussi, et le gate VERT. Attrapé par les cas synthétiques
	// ci-dessous, jamais par le relevé du dépôt : c'est précisément ce qu'ils sont là pour
	// faire, un test muet ne se signale pas lui-même.
	let j = fermante + 1;
	while (j < source.length) {
		const c = source[j];
		if (QUOTES.includes(c)) {
			const lu = readLiteral(source, j);
			if (lu) {
				j = lu.end;
				continue;
			}
		}
		if (c === '{') break;
		// Ni corps ni type : signature de surcharge, ou déclaration sans implémentation.
		if (c === ';' || c === ')' || c === '}') return null;
		j += 1;
	}
	while (j < source.length && source[j] === '{') {
		const corps = corpsDeFonction(source, j);
		if (corps === null) return null;
		const apres = sauterBlancs(source, j + corps.length + 2);
		// Un `{` suivi d'un autre `{` était l'annotation de type de retour, pas le corps.
		if (source[apres] !== '{') return j;
		j = apres;
	}
	return null;
}

/**
 * Runes Svelte **transparentes** : elles enveloppent une expression sans la traduire, donc les
 * littéraux qu'elles contiennent restent des valeurs de la déclaration.
 *
 * ⚠️ Sans cette liste, `let statusLabel = $derived(s === 'paid' ? 'Payée' : 'Ouverte')` serait
 * traité comme un appel de fonction et ses libellés écartés — or c'est **la forme d'écriture
 * Svelte 5 du dépôt**, et la spec avait justement signalé ce risque. (Passe 3 de revue.)
 */
const RUNES_TRANSPARENTES = ['$derived', '$derived.by', '$state'];

/**
 * Relève les littéraux en **position de valeur** dans l'expression qui commence en `depart`.
 *
 * ⚠️ **Deux règles, et elles se contredisent en apparence** :
 *
 *   1. on ne relève qu'en **position de valeur** — après `return`, `=`, `?`, `:`, `||`, `&&`,
 *      `??`, ou une parenthèse de **groupement** ;
 *   2. **rien n'est relevé à l'intérieur d'un APPEL** : les arguments d'une fonction ne sont pas
 *      des valeurs retournées. C'est ce qui distingue `i18nMsg('cle', 'repli')` d'un libellé nu.
 *
 * ⚠️ **La distinction appel / groupement exige une PILE, pas deux compteurs.** Deux compteurs
 * décrémentaient l'appel en priorité à la fermante, si bien qu'un groupement ouvert *dans* un
 * appel — `i18nMsg('cle', (n > 1) ? 'jours' : 'jour')` — refermait le mauvais, faisait croire
 * qu'on était sorti de l'appel, et relevait le repli d'`i18nMsg` **comme une violation**. Un
 * faux positif sur du code parfaitement conforme. (Passe 3 de revue.)
 */
function litterauxEnPositionDeValeur(
	texte: string,
	depart: number,
	ligneDeBase: number
): { retours: Retour[]; fin: number } {
	const out: Retour[] = [];
	/** Chaque ouverture empile sa NATURE ; la fermante dépile celle qui lui correspond. */
	const pile: ('appel' | 'groupe' | 'structure')[] = [];
	const dansUnAppel = () => pile.includes('appel');
	const dansUneStructure = () => pile.includes('structure');
	let attendValeur = true;
	let precedent = '';
	let j = depart;
	while (j < texte.length) {
		const c = texte[j];
		if (c === '\n') {
			// ⚠️ **Insertion automatique de point-virgule.** Sans cette borne, le balayage
			// débordait sur l'instruction suivante et poussait `lastIndex` au-delà : le `return`
			// d'après n'était jamais rebalayé — un faux négatif MUET. (Passe 3 de revue.)
			if (pile.length === 0 && !attendValeur) break;
			j += 1;
			continue;
		}
		if (' \t\r'.includes(c)) {
			j += 1;
			continue;
		}
		if (QUOTES.includes(c)) {
			const lu = readLiteral(texte, j);
			if (!lu) break;
			if (attendValeur && !dansUnAppel() && !dansUneStructure() && lu.kind === 'literal') {
				out.push({
					texte: lu.value,
					ligne: ligneDeBase + texte.slice(0, j).split('\n').length - 1
				});
			}
			j = lu.end;
			attendValeur = false;
			precedent = 'x';
			continue;
		}
		if (c === ';' && pile.length === 0) break;
		if (c === '(') {
			// Un `(` collé à un identifiant ouvre un APPEL — sauf s'il s'agit d'une rune, qui
			// enveloppe sans traduire. Sinon c'est un groupement, et `return ('Dur')` reste un
			// retour de littéral.
			const avant = texte.slice(0, j).match(/[\w$.]+$/)?.[0] ?? '';
			const estAppel = /[\w$)\]]/.test(precedent) && !RUNES_TRANSPARENTES.includes(avant);
			pile.push(estAppel ? 'appel' : 'groupe');
			if (!estAppel) attendValeur = true;
			precedent = '(';
			j += 1;
			continue;
		}
		if (c === '{' || c === '[') {
			// ⚠️ Une STRUCTURE retournée n'est pas un libellé : `return { open: 'Ouverte' }[s]`
			// est une table de dispatch, que la doctrine de cette garde écarte déjà.
			pile.push('structure');
			attendValeur = false;
			precedent = c;
			j += 1;
			continue;
		}
		if (c === ')' || c === '}' || c === ']') {
			if (pile.length === 0) break;
			pile.pop();
			attendValeur = false;
			precedent = ')';
			j += 1;
			continue;
		}
		if (c === '?' || c === ':' || c === '|' || c === '&' || c === ',') {
			// La virgule n'ouvre une position de valeur qu'HORS appel — sinon le 2ᵉ argument
			// d'`i18nMsg` deviendrait une violation.
			// ⚠️ **`=` n'est PAS dans cette liste, et c'est délibéré** : l'ajouter fait relever
			// le code technique d'une comparaison (`s === 'paid'`), c'est-à-dire crier sur toutes
			// les fonctions conformes. L'initialisateur d'une déclaration n'en a pas besoin —
			// son balayage DÉMARRE après le `=`. (Régression introduite puis retirée en passe 3.)
			attendValeur = c !== ',' || !dansUnAppel();
			precedent = c;
			j += 1;
			continue;
		}
		attendValeur = false;
		precedent = c;
		j += 1;
	}
	return { retours: out, fin: j };
}

/**
 * Relève les littéraux retournés par un corps de fonction.
 *
 * ⚠️ **La première rédaction n'examinait que le token collé à `return`**, si bien que
 * `return cond ? 'Payée' : 'Ouverte'` — *le patron même du domaine* — passait inaperçu.
 * (Passe 1 de revue.)
 */
function retoursLitteraux(corps: string, ligneDeBase: number): Retour[] {
	const out: Retour[] = [];
	const motif = /\breturn\b/g;
	let m: RegExpExecArray | null;
	while ((m = motif.exec(corps)) !== null) {
		const lu = litterauxEnPositionDeValeur(corps, m.index + m[0].length, ligneDeBase);
		out.push(...lu.retours);
		// ⚠️ Reprendre APRÈS ce que le balayage a consommé : un `return` niché dans un gabarit
		// serait sinon attribué une seconde fois à la fonction englobante. La borne d'ASI
		// ci-dessus garantit qu'on ne saute pas le `return` suivant. (Passes 1 et 3.)
		motif.lastIndex = Math.max(motif.lastIndex, lu.fin);
	}
	return out;
}

/**
 * Relève toutes les déclarations candidates d'une source et, pour chacune, les littéraux
 * qu'elle retourne.
 *
 * Formes reconnues — `function nom(…) {…}` (génératrice comprise), `const nom = (…) => {…}`,
 * `const nom = (…) => <expression>`, `const nom = function (…) {…}`, et `const nom = <expression>`
 * (dont `$derived`, `$derived.by(() => {…})`). L'annotation de type est tolérée entre le nom et
 * le `=`. ⚠️ **La dernière forme compte** : `const statusLabel = 'Ouvert'` doit rougir comme le
 * ferait un `return`.
 *
 * ⚠️ **Ce qui n'est PAS reconnu doit être BRUYANT, jamais silencieux** — cf. `analysee`. Restent
 * hors de portée, et c'est écrit plutôt que découvert : les **méthodes de classe**
 * (`class Foo { statusLabel() {…} }`) — aucune classe TypeScript dans `src/` à ce jour —, les
 * propriétés d'objet (`{ label: 'x' }`), indiscernables d'une table de replis légitime, et la
 * **seconde déclaration d'une liste** (`const a = 1, bLabel = '…'`). ⚠️ Cette dernière n'est pas
 * un oubli : élargir le motif à la virgule ferait entrer les paramètres à valeur par défaut
 * comme candidates — un faux négatif échangé contre un faux positif, et c'est le mauvais sens.
 */
export function candidatesDe(source: string, chemin = '<mémoire>'): Candidate[] {
	const out: Candidate[] = [];
	// ⚠️ `function\s*\*?\s*` capte les génératrices ; `(?::[^;{}]*?)?=(?![=>])` tolère une
	// annotation de type sans se laisser arrêter par la flèche d'un type fonction
	// (`const x: () => string = …`). Sans elle, `const statusLabel: string = 'Ouvert'` n'était
	// même pas COMPTÉE — ni conforme, ni en violation, simplement hors radar.
	// ⚠️ **`[^;{}]` et non `[^;\n]`** : une annotation peut tenir sur plusieurs lignes
	// (`Record<\n string,\n string\n>`), et `\n` la coupait. Les trois caractères exclus sont
	// des bornes d'instruction ou de bloc — le motif ne peut donc pas déborder sur la
	// déclaration suivante, y compris pour un `const x: string;` sans initialisateur.
	// (Passe 3 de revue.)
	const decl = /(?:function\s*\*?\s*(\w+)|(?:const|let|var)\s+(\w+)\s*(?::[^;{}]*?)?=(?![=>]))/g;
	let m: RegExpExecArray | null;
	while ((m = decl.exec(source)) !== null) {
		const nom = m[1] ?? m[2];
		if (!SUFFIXES.some((s) => nom.endsWith(s))) continue;
		const ligne = source.slice(0, m.index).split('\n').length;
		const apres = m.index + m[0].length;
		const candidate: Candidate = { nom, chemin, ligne, retours: [], analysee: true };
		out.push(candidate);

		/** Lit le corps ouvert en `ouvrante` ; marque la candidate NON ANALYSÉE si c'est illisible. */
		const lireCorps = (ouvrante: number) => {
			const corps = corpsDeFonction(source, ouvrante);
			if (corps === null) {
				candidate.analysee = false;
				return;
			}
			candidate.retours = retoursLitteraux(corps, source.slice(0, ouvrante).split('\n').length);
		};

		// (a) `function nom(…) {…}` — l'accolade du corps, jamais celle d'un type.
		if (m[1] !== undefined) {
			const ouvrante = accoladeDeCorps(source, apres);
			if (ouvrante === null) candidate.analysee = false;
			else lireCorps(ouvrante);
			continue;
		}

		// (b) `const nom = <expression>` — le libellé posé sur la déclaration elle-même.
		// ⚠️ **La première rédaction ne lisait qu'un littéral COLLÉ au `=`.** Un ternaire ou un
		// `??` y ressortait `analysee: true` et sans retour — donc CONFORME, en silence, alors
		// que le préambule promet cette forme. (Passe 3 de revue.)
		const debut = sauterBlancs(source, apres);
		const fin = finInstruction(source, debut);
		const region = source.slice(debut, fin);

		// (c) `const nom = function (…) {…}` — une expression de fonction, anonyme ou nommée.
		//     Elle ressortait « conforme » sans que son corps ait jamais été lu.
		const motFunction = /\bfunction\b/.exec(region);
		const fleche = flecheDeCorps(region);
		if (motFunction !== null && (fleche === -1 || motFunction.index < fleche)) {
			const nomOuParen = sauterBlancs(source, debut + motFunction.index + 'function'.length);
			// `function (…)` anonyme ou `function inner(…)` : sauter le nom s'il y en a un.
			let k = nomOuParen;
			while (k < source.length && /[\w$]/.test(source[k])) k += 1;
			const ouvrante = accoladeDeCorps(source, k);
			if (ouvrante === null) candidate.analysee = false;
			else lireCorps(ouvrante);
			continue;
		}

		// (d) une flèche de corps — `(…) => {…}` ou `() => <expr>`, ce qui couvre `$derived.by`.
		if (fleche === -1) {
			// Pas de corps de fonction : l'initialisateur EST l'expression. On la balaie en
			// position de valeur, ce qui couvre `cond ? 'A' : 'B'`, `MAP[s] ?? 'X'` et les runes.
			candidate.retours = litterauxEnPositionDeValeur(source, debut, ligne).retours;
			continue;
		}
		const apresFleche = sauterBlancs(source, debut + fleche + 2);
		if (source[apresFleche] === '{') {
			lireCorps(apresFleche);
		} else if (QUOTES.includes(source[apresFleche])) {
			// Corps d'expression : `const xLabel = (s) => 'Ouvert'`.
			const lu = readLiteral(source, apresFleche);
			if (lu && lu.kind === 'literal') {
				candidate.retours.push({
					texte: lu.value,
					ligne: source.slice(0, apresFleche).split('\n').length
				});
			}
		}
	}
	return out;
}

/**
 * Position de la flèche qui ouvre un CORPS de fonction dans `region`, ou `-1`.
 *
 * ⚠️ **La première occurrence textuelle de `=>` ne convient pas** : dans
 * `const xLabel = (cb: () => void) => 'Ouvert'`, c'est la flèche du TYPE de `cb` qu'on trouve
 * d'abord.
 *
 * ⚠️ **Et exiger la profondeur ZÉRO ne convient pas non plus** — première rédaction du correctif,
 * qui a cassé `$derived.by(() => {…})`, dont la flèche vit à l'intérieur des parenthèses de
 * l'appel. Le critère juste est la profondeur **MINIMALE** rencontrée : elle vaut 0 pour une
 * fléchée nue, 1 pour un `$derived.by`, et écarte dans les deux cas la flèche d'un type de
 * paramètre, qui est toujours plus profonde que le corps qu'elle précède.
 */
function flecheDeCorps(region: string): number {
	let profondeur = 0;
	let meilleure = -1;
	let profondeurMeilleure = Infinity;
	let j = 0;
	while (j < region.length) {
		const c = region[j];
		if (QUOTES.includes(c)) {
			const lu = readLiteral(region, j);
			if (lu) {
				j = lu.end;
				continue;
			}
		}
		if (c === '(' || c === '[' || c === '{') profondeur += 1;
		else if (c === ')' || c === ']' || c === '}') profondeur -= 1;
		else if (c === '=' && region[j + 1] === '>' && profondeur < profondeurMeilleure) {
			meilleure = j;
			profondeurMeilleure = profondeur;
		}
		j += 1;
	}
	return meilleure;
}

/** Les candidates dont le corps existe mais n'a PAS pu être lu — cf. `Candidate.analysee`. */
function nonAnalyseesDe(candidates: Candidate[]): string[] {
	return candidates.filter((c) => !c.analysee).map((c) => `${c.chemin}:${c.ligne} ${c.nom}()`);
}

/**
 * Rend la position de fin de l'instruction commencée en `i` — le `;` de niveau 0, ou la
 * sortie du bloc englobant. ⚠️ **Par appariement, jamais par un nombre de caractères** :
 * une borne en caractères rendrait invisible toute déclaration au corps plus long, et
 * l'invisibilité ne fait rougir personne.
 */
function finInstruction(source: string, i: number): number {
	let profondeur = 0;
	let j = i;
	while (j < source.length) {
		const c = source[j];
		if (QUOTES.includes(c)) {
			const lu = readLiteral(source, j);
			if (lu) {
				j = lu.end;
				continue;
			}
		}
		if ('([{'.includes(c)) profondeur += 1;
		else if (')]}'.includes(c)) {
			profondeur -= 1;
			if (profondeur < 0) return j;
		} else if (c === ';' && profondeur === 0) return j;
		j += 1;
	}
	return source.length;
}

/** Rend les fichiers du périmètre, commentaires masqués — la lecture que partagent les gardes. */
function releverLesFichiers(): { chemin: string; source: string }[] {
	const out: { chemin: string; source: string }[] = [];
	const parcourir = (rep: string) => {
		for (const e of readdirSync(rep, { withFileTypes: true })) {
			const chemin = join(rep, e.name);
			if (e.isDirectory()) {
				parcourir(chemin);
				continue;
			}
			if (!dansLePerimetreDeFichier(e.name)) continue;
			out.push({ chemin, source: masquerCommentaires(readFileSync(chemin, 'utf-8')) });
		}
	};
	parcourir(RACINE);
	return out;
}

/** Parcourt `src/` et rend toutes les déclarations candidates du dépôt. */
function releverLeDepot(): Candidate[] {
	const out: Candidate[] = [];
	const parcourir = (rep: string) => {
		for (const e of readdirSync(rep, { withFileTypes: true })) {
			const chemin = join(rep, e.name);
			if (e.isDirectory()) {
				parcourir(chemin);
				continue;
			}
			if (!dansLePerimetreDeFichier(e.name)) continue;
			const source = masquerCommentaires(readFileSync(chemin, 'utf-8'));
			out.push(...candidatesDe(source, chemin));
		}
	};
	parcourir(RACINE);
	return out;
}

/** Les retours en dur qui ne sont écartés ni par critère ni par exemption. */
function violationsDe(candidates: Candidate[]): string[] {
	return candidates
		.filter((c) => !EXEMPTEES.some((e) => e.nom === c.nom && e.chemin === c.chemin))
		.flatMap((c) =>
			c.retours
				.filter((r) => !NEUTRES.has(r.texte.trim()))
				.map((r) => `${c.chemin}:${r.ligne} ${c.nom}() → « ${r.texte} »`)
		);
}

describe('libellés en dur — l’angle mort #255', () => {
	it('aucune fonction de libellé ne retourne un littéral sans passer par i18nMsg', () => {
		expect(violationsDe(releverLeDepot())).toEqual([]);
	});

	// Borne anti-test-muet : si le relevé rendait un ensemble vide — lecteur cassé, arbre
	// déplacé, suffixes renommés —, la preuve ci-dessus serait verte à vide.
	it('le relevé porte exactement le nombre attendu de déclarations candidates', () => {
		expect(releverLeDepot().length).toBe(CANDIDATES_ATTENDUES);
	});

	it('toute exemption porte un motif écrit', () => {
		expect(EXEMPTEES.filter((e) => e.motif.trim().length === 0)).toEqual([]);
	});

	// ⚠️ **La rédaction précédente de ce test était une TAUTOLOGIE, et elle a été relevée en
	// passe 1 de revue** : `conformes` et `ecartees` y étaient définis par SOUSTRACTION à partir
	// du total, si bien que `conformes + ecartees + violations === total` se réduisait à `N = N`.
	// Elle ne pouvait pas rougir — un test muet, écrit dans le test qui dénonce les tests muets.
	// Chaque candidate est désormais classée **une seule fois**, et c'est la partition qui est
	// vérifiée : une régression de la logique de classification la casse pour de bon.
	it('la ventilation partitionne le relevé — chaque candidate dans une classe et une seule', () => {
		const candidates = releverLeDepot();
		const classes = { nonAnalysee: 0, enViolation: 0, ecartee: 0, conforme: 0 };
		for (const c of candidates) {
			if (!c.analysee) classes.nonAnalysee += 1;
			else if (c.retours.some((r) => !NEUTRES.has(r.texte.trim()))) classes.enViolation += 1;
			else if (c.retours.length > 0) classes.ecartee += 1;
			else classes.conforme += 1;
		}
		expect(classes).toEqual({ nonAnalysee: 0, enViolation: 0, ecartee: 29, conforme: 316 });
		// La somme est recalculée depuis les classes, jamais depuis le total qu'elle contrôle.
		const somme = Object.values(classes).reduce((a, b) => a + b, 0);
		expect(somme).toBe(CANDIDATES_ATTENDUES);
	});

	// ⚠️ **Le garde-fou le plus important de cette garde, et il est né d'une revue.** Une
	// déclaration dont le corps existe et n'a pas pu être lu ressortait auparavant « conforme » :
	// la garde déclarait saine une fonction qu'elle n'avait jamais inspectée. Ce test rend cet
	// état IMPOSSIBLE à ignorer — si une forme syntaxique nouvelle entre dans le dépôt, elle
	// rougit ici plutôt que de disparaître dans le compte des conformes.
	it('aucune déclaration candidate n’échappe à l’analyse de son corps', () => {
		expect(nonAnalyseesDe(releverLeDepot())).toEqual([]);
	});
});

describe('ce que la garde reconnaît — cas synthétiques', () => {
	it('voit un `return` de littéral dans une fonction candidate', () => {
		const src = "function statusLabel(s) {\n\tif (s) return 'Ouverte';\n\treturn s;\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 statusLabel() → « Ouverte »']);
	});

	it('ne dit rien d’une fonction qui passe par i18nMsg', () => {
		const src =
			"function statusLabel(s) {\n\tswitch (s) {\n\t\tcase 'open':\n\t\t\treturn i18nMsg('x-open', 'Ouverte');\n\t}\n\treturn s;\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('un littéral de comparaison placé AVANT le `return` est hors du balayage', () => {
		// ⚠️ Le titre disait « un `case` » alors que le cas porte un `if`, et que le littéral y
		// précède le `return` — l'automate ne pouvait structurellement pas le voir, quelle que
		// soit sa logique. Un titre qui promet une borne que le cas n'éprouve pas est pire qu'un
		// test absent : il fait croire la borne tenue. (Passe 3 de revue.) Le vrai cas du `case`
		// est éprouvé ci-dessous, dans un `switch`.
		const src = "function typeLabel(t) {\n\tif (t === 'open') return i18nMsg('k', 'Ouverte');\n\treturn t;\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('⚠️ un `case` de code technique n’est PAS un retour — sinon la garde crie sur les conformes', () => {
		const src =
			"function typeLabel(t) {\n\tswitch (t) {\n\t\tcase 'open':\n\t\t\treturn i18nMsg('k', 'Ouverte');\n\t}\n\treturn t;\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('⚠️ le `{` d’un TYPE INLINE dans la signature ne passe pas pour le corps', () => {
		const src = "function fooLabel(opts: { x: number }): string {\n\treturn 'Dur';\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 fooLabel() → « Dur »']);
	});

	it('⚠️ un TYPE DE RETOUR objet ne passe pas non plus pour le corps', () => {
		const src = "function fooLabel(): { a: string } {\n\treturn 'Dur';\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 fooLabel() → « Dur »']);
	});

	it('voit un libellé posé directement sur la déclaration', () => {
		expect(violationsDe(candidatesDe("const statusLabel = 'Ouvert';"))).toEqual([
			'<mémoire>:1 statusLabel() → « Ouvert »'
		]);
	});

	it('voit une flèche à corps de bloc, `$derived.by` comprise', () => {
		const src = "const statusLabel = $derived.by(() => {\n\treturn 'Ouvert';\n});";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 statusLabel() → « Ouvert »']);
	});

	it('voit une flèche à corps d’expression', () => {
		const src = "const statusLabel = (s) => 'Ouvert';";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:1 statusLabel() → « Ouvert »']);
	});

	it('écarte par CRITÈRE le cadratin et la chaîne vide — ils sont relevés, puis triés', () => {
		const src = "function aLabel() {\n\treturn '—';\n}\nfunction bLabel() {\n\treturn '';\n}";
		expect(candidatesDe(src).flatMap((c) => c.retours).length).toBe(2);
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('écarte par CRITÈRE un gabarit interpolé — ce n’est pas un libellé en dur', () => {
		const src = 'function aLabel(a, b) {\n\treturn `${a} — ${b}`;\n}';
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('une accolade dans une chaîne du corps ne tronque pas l’inspection', () => {
		const src = "function aLabel() {\n\tconst x = '}';\n\treturn 'Dur';\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:3 aLabel() → « Dur »']);
	});

	it('ne relève que les noms qui promettent un libellé', () => {
		expect(candidatesDe("function total() {\n\treturn 'Dur';\n}")).toEqual([]);
	});
});

describe('régressions trouvées en passe 1 de revue (Sonnet ×3, 2026-08-21)', () => {
	// ⚠️ **Les deux premiers cas disent la même chose** : la garde comptait comme CONFORMES des
	// fonctions dont elle n'avait jamais lu le corps. C'est le mode d'échec que cette garde
	// existe pour fermer, reproduit dans la garde elle-même.
	it('voit un littéral retourné par un TERNAIRE — le patron même du domaine', () => {
		const src = "function statusLabel(s) {\n\treturn s === 'paid' ? 'Payée' : 'Ouverte';\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([
			'<mémoire>:2 statusLabel() → « Payée »',
			'<mémoire>:2 statusLabel() → « Ouverte »'
		]);
	});

	it('⚠️ mais un littéral de COMPARAISON reste un code technique, pas un libellé', () => {
		// Sans cette borne, `i18nMsg('cle', 'repli')` deviendrait une violation dans TOUTES les
		// fonctions conformes : le correctif du ternaire se retournerait contre son objet.
		const src =
			"function statusLabel(s) {\n\treturn s === 'paid' ? i18nMsg('k-paid', 'Payée') : i18nMsg('k-open', 'Ouverte');\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('voit un littéral retourné entre PARENTHÈSES', () => {
		const src = "function aLabel() {\n\treturn ('Dur');\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 aLabel() → « Dur »']);
	});

	it('voit un repli littéral derrière `||` ou `??`', () => {
		// ⚠️ Les DEUX opérateurs sont éprouvés : le titre n'en couvrait qu'un, et `|` seul ouvre
		// aussi une position de valeur dans l'automate. (Passe 3 de revue.)
		expect(violationsDe(candidatesDe("function aLabel(x) {\n\treturn x ?? 'Aucun';\n}"))).toEqual([
			'<mémoire>:2 aLabel() → « Aucun »'
		]);
		expect(violationsDe(candidatesDe("function bLabel(x) {\n\treturn x || 'Aucun';\n}"))).toEqual([
			'<mémoire>:2 bLabel() → « Aucun »'
		]);
	});

	it('analyse une EXPRESSION DE FONCTION assignée', () => {
		const src = "const statusLabel = function (s) {\n\treturn 'Ouvert';\n};";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 statusLabel() → « Ouvert »']);
	});

	it('relève une déclaration portant une ANNOTATION DE TYPE', () => {
		// Le motif exigeait `=` juste après le nom : `const x: string = …` n'était même pas
		// comptée — ni conforme, ni en violation, simplement hors radar.
		expect(candidatesDe("const statusLabel: string = 'Ouvert';").length).toBe(1);
		expect(violationsDe(candidatesDe("const statusLabel: string = 'Ouvert';"))).toEqual([
			'<mémoire>:1 statusLabel() → « Ouvert »'
		]);
	});

	it('relève une fonction GÉNÉRATRICE', () => {
		expect(candidatesDe("function* aLabel() {\n\treturn 'Dur';\n}").length).toBe(1);
	});

	// ⚠️ **Le correctif de FOND, et il vaut plus que les cas ci-dessus** : plutôt que de courir
	// après chaque forme syntaxique, ce qui n'a pas pu être lu doit être BRUYANT. Une candidate
	// dont le corps existe et n'a pas été analysé fait rougir la garde au lieu de gonfler le
	// compte des conformes.
	it('⚠️ une fonction dont le corps n’a PAS pu être lu fait rougir — jamais « conforme »', () => {
		const tronque = 'function aLabel(): string {\n\treturn 1;';
		const c = candidatesDe(tronque);
		expect(c.length).toBe(1);
		expect(c[0].analysee).toBe(false);
		expect(nonAnalyseesDe(c)).toEqual(['<mémoire>:1 aLabel()']);
	});

	it('une déclaration SANS corps de fonction reste analysée — elle n’a pas de corps à lire', () => {
		// `let x = $state('')` ou `$derived(expr)` : l'analyse « littéral en tête » a bien eu
		// lieu. Les classer « non analysées » ferait rougir la garde sur du code conforme.
		for (const src of ["let fLabel = $state('');", 'let equityLabel = $derived(cond ? a : b);']) {
			expect(candidatesDe(src)[0].analysee).toBe(true);
		}
	});

	// ⚠️ **Passe 2 : les FAUX POSITIFS, et ils sont plus dangereux que les faux négatifs.** Un
	// faux négatif laisse passer un défaut ; un faux positif fait rougir le gate sur du code sain,
	// et la réaction naturelle devant un gate bruyant est de DÉSACTIVER la garde. Les trois cas
	// ci-dessous crient à tort dans la rédaction de la passe 1.
	it('⚠️ une table de dispatch retournée ne crie PAS — c’est un objet, pas un libellé', () => {
		// Forme réelle et légitime : `return { open: 'Ouverte' }[s]`. La doctrine de cette garde
		// écarte déjà les tables de littéraux, « indiscernables d'une table de replis légitime ».
		const src = "function statusLabel(s) {\n\treturn { open: 'Ouverte', paid: 'Payée' }[s];\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('⚠️ un tableau retourné ne crie pas non plus', () => {
		const src = "function aLabel() {\n\treturn ['A', 'B'];\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('mais le littéral qui SUIT la structure reste vu', () => {
		const src = "function aLabel(s) {\n\treturn { a: 'x' }[s] ?? 'Aucun';\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:2 aLabel() → « Aucun »']);
	});

	// ⚠️ **Limite CONNUE et assumée, verrouillée par ce test plutôt que découverte plus tard.**
	// `const a = 1, statusLabel = 'Ouvert';` — la seconde déclaration d'une liste n'est pas
	// relevée : le motif exige `const`/`let`/`var` en tête. L'élargir à la virgule ferait entrer
	// les paramètres à valeur par défaut (`function f(x, yLabel = 'a')`) comme candidates, donc
	// échangerait un faux négatif contre un faux positif — mauvais marché, cf. le préambule.
	// Aucune occurrence dans `src/` au 2026-08-21. Si ce test rougit, c'est que la forme est
	// apparue : la traiter alors pour de bon. (Passe 2 de revue.)
	// ⚠️ **Passe 3 — les BORDS de l'automate cèdent, et dans les deux sens.**
	it('⚠️ un GROUPEMENT ouvert dans un appel ne fait pas crier la garde', () => {
		// `profondeurAppel` et `profondeurGroupe` étaient deux COMPTEURS, non une pile : la
		// fermante décrémentait l'appel en priorité, quel que soit ce qui avait été ouvert en
		// dernier. La suite de l'expression était alors lue comme si l'on était HORS appel, et
		// le repli d'`i18nMsg` — du code parfaitement conforme — ressortait en violation.
		const src = "function aLabel(n) {\n\treturn i18nMsg('cle', (n > 1) ? 'jours' : 'jour');\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('⚠️ un cast parenthésé dans un appel non plus', () => {
		const src = "function aLabel(v) {\n\treturn i18nMsg('k', (v as string) || 'Aucun');\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});

	it('⚠️ un ternaire posé sur la DÉCLARATION rougit — le préambule le promettait', () => {
		// Le cas (b) ne lisait qu'un littéral COLLÉ au `=`. Sans flèche ni `function`, la
		// candidate ressortait `analysee: true` et sans retour : conforme, en silence.
		expect(violationsDe(candidatesDe("const statusLabel = cond ? 'Ouverte' : 'Payée';"))).toEqual([
			'<mémoire>:1 statusLabel() → « Ouverte »',
			'<mémoire>:1 statusLabel() → « Payée »'
		]);
	});

	it('⚠️ `$derived` est TRANSPARENT — une rune n’est pas un appel qui traduit', () => {
		const src = "let statusLabel = $derived(s === 'paid' ? 'Payée' : 'Ouverte');";
		expect(violationsDe(candidatesDe(src))).toEqual([
			'<mémoire>:1 statusLabel() → « Payée »',
			'<mémoire>:1 statusLabel() → « Ouverte »'
		]);
	});

	it('un repli littéral derrière `??` sur la déclaration rougit aussi', () => {
		expect(violationsDe(candidatesDe("const statusLabel = MAP[s] ?? 'Inconnu';"))).toEqual([
			'<mémoire>:1 statusLabel() → « Inconnu »'
		]);
	});

	it('⚠️ une annotation de type MULTI-LIGNE reste comptée', () => {
		// `[^;\n]` interdisait le saut de ligne : la déclaration n'était ni conforme, ni en
		// violation, ni non analysée — hors radar, et même la borne ne la voyait pas passer.
		const src = "const statusLabel: Record<\n\tstring,\n\tstring\n> = { draft: 'Brouillon' };";
		expect(candidatesDe(src).length).toBe(1);
	});

	it('⚠️ sans point-virgule, le `return` SUIVANT reste vu', () => {
		// Le balayage débordait sur l'instruction suivante et poussait `lastIndex` au-delà : le
		// `return` d'après n'était jamais rebalayé. Faux négatif MUET — la classe que `analysee`
		// existe pour rendre impossible.
		const src = "function aLabel(x) {\n\treturn i18nMsg('k', 'A')\n\treturn 'Dur'\n}";
		expect(violationsDe(candidatesDe(src))).toEqual(['<mémoire>:3 aLabel() → « Dur »']);
	});

	// ⚠️ **Limite ASSUMÉE, et le correctif serait pire que le mal.** La règle « rien à
	// l'intérieur d'un appel » ne regarde pas le NOM de l'appelé : `String('Dur')` blanchit donc
	// un libellé. Nommer explicitement `i18nMsg` rendrait la garde aveugle à l'alias `msg(`,
	// réellement employé (`settings/+page.svelte`) et reconnu par `findRelays`. Aucune occurrence
	// dans `src/` au 2026-08-21. (Passe 3 de revue, trouvé par mutation.)
	// ⚠️ **La limite « méthodes de classe » reposait sur une prémisse NON TESTÉE.** Le préambule
	// dit « aucune classe TypeScript dans `src/` à ce jour » — mais rien ne le vérifiait, et une
	// méthode de classe n'est jamais candidate : elle ne rougit ni ne se compte, contrairement
	// aux formes couvertes par `analysee`. Ce test rougira le jour où la prémisse tombe, ce qui
	// est exactement ce que la limite jumelle (2ᵉ déclaration d'une liste) obtient déjà.
	// (Passe 3 de revue.)
	// Story 32-7 (refs #723, C-32-7-29) : la prémisse tombe pour UNE classe, `SecretUnique`,
	// prescrite par la fiche 32-7 (AC-11 : une instance par composant, garde G-b sur
	// `new SecretUnique`). Ses trois méthodes (`montrer`, `lire`, `oublier`) ne rendent aucun
	// libellé — elles tiennent un nom et un secret reçus. Elle est donc admise, nommément ;
	// toute autre classe fait toujours rougir ce test.
	// Story tva1-2b (#395, AC-1, C-2-16) : `TauxALaDate`, le chargeur daté des taux (une
	// instance par formulaire daté). Ses méthodes (`charger`, `chargerParDefaut`, `#lancer`) ne
	// rendent aucun libellé ; le libellé d'option est la fonction libre `libelleTauxHorsDate`,
	// hors de la classe, que la garde voit.
	// Story 81-1d (#394, AC-2, C-1d-4) : `CodesALaDate`, le chargeur daté des codes TVA, au patron
	// de `TauxALaDate`. Ses méthodes (`charger`, `chargerParDefaut`, `recharger`, `#lancer`) ne
	// rendent aucun libellé ; les libellés sont les fonctions libres de `vat-code-select.ts`.
	// Story 81-5a (T3) : `VatEntry`, l'orchestration TVA du formulaire d'écriture (une instance par
	// formulaire, patron de `TauxALaDate`). Ses méthodes (`loadStatus`, `loadCodes`, `propose`,
	// `cancel`, `reset`, l'accesseur `registration`) ne rendent aucun libellé — un état
	// d'inscription, jamais un texte ; les avis sont écrits par le formulaire.
	// Story 82-3c (AC-1 bis, C-82-3c-14) : `CodesParDate`, la table des chargeurs `CodesALaDate` par
	// date d'écriture. Ses méthodes (`pour`, `reessayer`, l'accesseur `taille`) rendent un chargeur,
	// rien ou un nombre — jamais un libellé.
	// Story 118-3 (#1358) : `CreationInconnue`, l'état de l'avis d'une création de contact sans
	// réponse (une instance par écran). Ses méthodes (`signaler`, `relire`, `effacer`, `#chercher`)
	// ne rendent rien ; les textes de l'avis sont écrits par les deux écrans. Le seul libellé du
	// fichier est passé à `notifyError` par une fonction, hors de la classe.
	// Story 80-4c : `BuildingFormSubmit`, l'envoi commun aux formulaires de l'immeuble et de l'objet.
	// `run` rend un booléen ou rien ; les textes d'erreur viennent du serveur ou d'`i18nMsg`.
	// Story 80-5c : `RemarqueDeLoyer`, l'état d'une lecture ; elle ne rend rien et n'écrit aucun texte.
	const CLASSES_ADMISES: readonly string[] = [
		'src/lib/features/buildings/building-form.svelte.ts',
		'src/lib/features/contacts/creation-inconnue.svelte.ts',
		'src/lib/features/journal-entries/vat-entry.svelte.ts',
		'src/lib/features/leases/lease-other-invoices.svelte.ts',
		'src/lib/features/mcp-server/secret-unique.svelte.ts',
		'src/lib/features/vat-codes/vat-codes-at-date.svelte.ts',
		'src/lib/features/vat-rates/vat-rates-at-date.svelte.ts',
		'src/lib/features/vat-recoding/vat-recoding-codes.svelte.ts',
	];
	it('la prémisse de la limite « méthodes de classe » tient encore — aucune classe dans src/, hors admises', () => {
		const avecClasse = releverLesFichiers()
			.filter(({ source }) => /(^|\n)\s*(export\s+)?(abstract\s+)?class\s+\w/.test(source))
			.map(({ chemin }) => chemin);
		expect(avecClasse).toEqual(CLASSES_ADMISES);
	});

	it('limite assumée — un appel quelconque blanchit son littéral', () => {
		expect(violationsDe(candidatesDe("function aLabel() {\n\treturn String('Dur');\n}"))).toEqual([]);
	});

	it('limite assumée — la 2ᵉ déclaration d’une liste échappe au relevé', () => {
		expect(candidatesDe("const a = 1, statusLabel = 'Ouvert';")).toEqual([]);
	});

	it('un `return` imbriqué dans un gabarit n’est pas attribué à la fonction englobante', () => {
		const src = "function aLabel() {\n\treturn `${(function () { return 'Dur'; })()}`;\n}";
		expect(violationsDe(candidatesDe(src))).toEqual([]);
	});
});
