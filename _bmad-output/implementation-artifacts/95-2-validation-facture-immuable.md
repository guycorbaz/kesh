# Story 95-2-validation-facture-immuable : le dialogue de validation ne promet plus une facture « immuable »

Status: drafted

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (la story se développera sur `story/95-2-validation-facture-immuable`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issue : **#1877** (P2, `bug`, milestone v0.26.0, aucun commentaire ; ex-90-4 ; voir aussi #1845 et #440). **Décision D2 de Guy du 2026-12-07** : le dialogue de validation dit « Une fois validée, la facture ne se modifie qu'après dévalidation, tant qu'aucun règlement ni rappel ne la retient. » Sans migration, sans changement de l'API.*

> ⚠️ **La phrase de Guy est inexacte au code : six causes qui empêchent la dévalidation manquent.** Preuve au § *Ce qui se lit au code*, point 1. Je ne l'ai pas corrigée : elle reste écrite telle quelle comme D2, et la question **Q1** demande si Guy la garde ou la complète. Les tâches et critères sont écrits pour le texte de D2 **sous réserve de Q1**.

## Story

En tant que personne qui valide une facture, je veux que le dialogue de validation **dise ce qui reste possible après coup**, au lieu de promettre une facture « immuable » que la fiche permet de dévalider d'un clic, pour que je sache ce que je fais en confirmant.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (v0.25.0) le 2026-12-07. **Non** : le dialogue dit encore « sera immuable » (`frontend/src/routes/(app)/invoices/[id]/+page.svelte:2103`, repli ; `fr-CH/messages.ftl:761`) alors que le bouton *Dévalider* existe (`invoice-unvalidate-*`, `fr-CH/messages.ftl:4118-4123`).

## Ce qui se lit au code

1. **Toutes les causes qui empêchent la dévalidation** (`invoices::unvalidate`, `crates/kesh-db/src/repositories/invoices.rs:1647`, contrôles dans l'ordre de précédence de la doc de la fonction, l. 1608-1612 ; refus nommés par `DbError::InvoiceNotUnvalidatable` / `UnvalidationBlocker`) :

   | # | Cause | Code d'erreur | Dans la phrase de D2 ? |
   |---|---|---|---|
   | 0 | la facture n'est pas validée, ou a changé depuis que l'écran l'a lue (verrou optimiste) | `IllegalStateTransition`, conflit de version | hors sujet (état, pas obstacle) |
   | 1 | **réglée, même en partie** (`invoice_settlements` ou `paid_at`) | `INVOICE_HAS_SETTLEMENTS` | **oui** (« règlement ») |
   | 2 | **créditée par un avoir** (`credit_notes.invoice_id`) | `INVOICE_CREDITED` | **non** |
   | 3 | **historique de rappels** (`invoice_reminders`) | `INVOICE_HAS_REMINDERS` | **oui** (« rappel ») |
   | 4 | **envoyée par e-mail depuis Kesh** (`emailed_at`), refus sec | `INVOICE_EMAILED` | **non** |
   | 5 | **écriture rapprochée d'une transaction bancaire** (`bank_transactions.matched_entry_id`) | `MATCHED_BANK_TRANSACTION` | **non** |
   | 6 | **exercice de l'écriture clos** | `FISCAL_YEAR_CLOSED` | **non** |
   | 7 | **un exercice postérieur est clos** | `LATER_FISCAL_YEAR_CLOSED` | **non** |
   | 8 | **écriture contre-passée** | `ENTRY_IS_REVERSED` | **non** |
   | 9 | **écriture en période verrouillée** | `PERIOD_LOCKED` | **non** |
   | — | lettrage (`ENTRY_LETTERED`) | inatteignable ici (une facture lettrée a déjà un règlement ou un avoir) | — |

   Preuve : `invoices.rs:1650-1790` (contrôles 1 à 5, `journal_entries::delete_in_tx` qui porte 6 à 9) ; le manuel les liste tous (`facturation.tex`, tableau des refus R404-R413) et son conseil dit « tant que la facture n'est ni réglée, ni créditée, ni partie ». **La phrase de D2 ne nomme que le règlement (1) et le rappel (3)** : manquent l'**avoir** (2), l'**envoi par e-mail** (4), le **rapprochement bancaire** (5), la **clôture** de l'exercice ou d'un exercice postérieur (6, 7), la **contre-passation** (8) et le **verrou de période** (9). La phrase promet donc encore, de façon plus étroite, une dévalidation que Kesh refuse dans six cas de plus. Rôle : Admin et Comptable seulement (`unvalidate_invoice_handler`, `routes/invoices.rs:1049`, doc).
2. **Tous les sites qui portent la promesse « immuable » ou son équivalent** (grep le 2026-12-07 sur `crates/kesh-i18n/locales`, `frontend/src`, `frontend/tests`, `crates/*/tests`, `docs/manual/*/chapitres`, les PDF aplatis par `pdftotext … | tr '\n' ' ' | tr -s ' '`, `docs/*.md`, `README.md`, `website/`) :

   | Site | Texte | Traitement |
   |---|---|---|
   | `invoice-validate-confirm-body` : `fr-CH/messages.ftl:761`, `de-CH:3108`, `it-CH:3109`, `en-CH:3115` | « sera immuable » / « unveränderlich » / « immutabile » / « immutable » | **corrigé** (la décision D2) |
   | `invoice-validate-success-body` : `fr-CH:763`, `de-CH:3111`, `it-CH:3112`, `en-CH:3118` | « désormais validée et immuable » | **corrigé** : même promesse, après la validation. ⚠️ **La clé n'est lue par aucun code** (aucun `i18nMsg`, aucune référence au dépôt hors catalogues et fiches) : la corriger (le catalogue reste à jour) ou la retirer (Q2) |
   | Repli Svelte `invoices/[id]/+page.svelte:2102-2105` | texte français en dur de `invoice-validate-confirm-body` | **corrigé** avec la clé |
   | `docs/i18n-glossaire.md:141` (ligne « immuable » de la partie A) et l. 232 | terme figé, cité comme tenu par ces deux clés | **mis à jour** : le terme sort de la partie A (aucune clé ne le porte plus) |
   | `docs/manual/fr/chapitres/utilisateur/facturation.tex:16` | « **Validée** : numérotée et comptabilisée. Elle ne se modifie plus. » | **corrigé** (même promesse) |
   | `facturation.tex:229` | « La validation rend la facture définitive » | **relu** : `définitive` ne vaut que pour le numéro (conservé à la dévalidation) ; **reformulé** pour ne pas promettre l'inverse de la dévalidation |
   | `annexes.tex:68` (glossaire, *Valider*) | « Rendre une facture définitive. » | **reformulé** de même |
   | `invoice-edit-not-draft-validated` (`fr-CH:678`, `de-CH:684`, `it-CH:684`, `en-CH:684`) et `invoice-error-illegal-state` (749/753) | « Cette facture est validée : elle ne se modifie plus. » | **non touchés** : refus au moment de l'édition, vrai à cet instant ; ils ne disent pas la sortie (dévalider). Voir Q3 |
   | Tests, guide de l'API, README, site, brochure, manuels DE/IT/EN, PDF | — | **aucune occurrence** (grep vide, sonde positive : le PDF `fr/user-manual.pdf` contient bien « rend la facture définitive » et sept « ne se modifie plus », que la recherche trouve) |

   La clé voisine `supplier-invoices-validate-confirm-body` (facture fournisseur, `fr-CH:3449`) dit la vérité (« pour la corriger ensuite, il faudra la repasser en brouillon ») : conservée.
3. **Le bouton rouge** : le tableau d'audit (E-07) ajoutait de faire descendre *Dévalider* dans un menu « Plus ». **D2 ne porte que sur le texte du dialogue** : le déplacement du bouton n'est pas dans cette fiche (hors décision ; angle mort assumé).

## Décisions et questions

### Décision prise (Guy, 2026-12-07)

- **D2** Le dialogue de validation dit : « **Une fois validée, la facture ne se modifie qu'après dévalidation, tant qu'aucun règlement ni rappel ne la retient.** »

### Questions à Guy

- **Q1. La phrase de D2 est-elle gardée telle quelle ?** Au code, la dévalidation est aussi refusée pour un **avoir**, un **envoi par e-mail**, un **rapprochement bancaire**, une **clôture** d'exercice (le sien ou un suivant), une **contre-passation** et un **verrou de période** (point 1). Telle quelle, la phrase est fausse dans ces six cas. Deux voies, aucune n'est faite sans lui : (a) la garder et dire les autres causes au manuel et dans le refus (le refus nomme toujours son motif) ; (b) la compléter, par exemple « …tant qu'aucun règlement, avoir, rappel, envoi ou rapprochement bancaire ne la retient, et tant que son exercice n'est pas clos » (sans le verrou de période ni la contre-passation, qui paraissent trop rares), ou la raccourcir en « …tant que rien ne la retient : le refus en dit la cause ».
- **Q2. Que faire de la clé inutilisée `invoice-validate-success-body`** (quatre langues) : corriger son texte (proposé : un catalogue ne garde pas une promesse fausse) ou la retirer ?
- **Q3. Faut-il aussi dire la sortie dans le refus de modification** (« Cette facture est validée : elle ne se modifie plus. », quatre langues) en ajoutant « Dévalidez-la d'abord. » ? Il n'est pas faux, mais ne dit pas comment faire. Proposé : **non**, hors périmètre de #1877.
- **Q4. Le reste du dialogue** : D2 remplace-t-elle seulement le mot « immuable », ou tout le corps ? Proposé : **remplacer seulement la première partie** et garder « Elle recevra un numéro définitif et générera une écriture comptable. Continuer ? » (le numéro reste en effet définitif : il survit à la dévalidation).

## Critères d'acceptation (sous réserve de Q1 à Q4)

1. **AC1** Le corps du dialogue de validation d'une facture client porte la phrase de D2 (ou celle que Q1 retient), dans les **quatre langues**, et ne contient plus « immuable », « immutable », « unveränderlich », « immutabile » ; le repli Svelte et la clé disent la même chose (test Vitest : le repli égale `fr-CH`).
2. **AC2** Le message de succès de la validation (`invoice-validate-success-body`, si Q2 le corrige) ne promet plus l'immutabilité.
3. **AC3** Une garde teste, dans les quatre catalogues, qu'**aucune clé** ne porte les quatre mots ci-dessus pour une facture client validée (grep de la valeur) ; et que le corps du dialogue **nomme la dévalidation** (terme de `invoice-unvalidate-button`, par langue).
4. **AC4** Chaque cause de dévalidation refusée du point 1 est écrite **au manuel** (chapitre *Facturation*, tableau des refus, déjà complet : R405-R413) et le texte du dialogue n'en contredit aucune ; la phrase de l'état *Validée* (`facturation.tex:16`) et celle de `:229` ne promettent plus l'immutabilité.
5. **AC5** Le glossaire (`docs/i18n-glossaire.md`) ne tient plus « immuable » comme terme figé de ces clés.
6. **AC6** Aucune route, aucun refus, aucune règle de dévalidation ne change (tests existants `invoice_delete_e2e.rs`, `supplier_invoice_response_e2e.rs` verts à la lettre).

## Tâches

**T1. Tests rouges d'abord** : la garde de l'AC3 (rouge sur `main`, puisque les quatre catalogues portent encore le mot) ; test Vitest du repli de la page `invoices/[id]` (AC1) ; E2E : ouvrir le dialogue de validation, lire la phrase.

**T2. Textes** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) : `invoice-validate-confirm-body` (et `-success-body` selon Q2) ; traductions de la phrase de D2 : DE, IT, EN à rédiger au glossaire (« dévalidation » = `Validierung aufheben` / `invalidazione` / `unvalidation`, selon les termes déjà portés par `invoice-unvalidate-button` des trois catalogues, relus avant d'écrire). Le repli Svelte reprend la valeur française exacte.

**T3. Manuel** : `facturation.tex:16` (état *Validée*), `:229` (*La validation rend la facture définitive*), `annexes.tex:68` (*Valider*), et la règle visible du dialogue (ce qu'il dit, ce que la dévalidation exige, renvoi au tableau des refus) ; DE, IT, EN plus tard ; aucun PDF commité.

**T4. Glossaire** : `docs/i18n-glossaire.md:141` et :232 (voir point 2).

**T5. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : le dialogue de validation dans les quatre langues ; le message de succès (Q2).

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`. Grep du symptôme avant la passe : `immuable`, `immutable`, `unveränderlich`, `immutabile`, `ne se modifie plus`, `rend la facture définitive`, sur tout le dépôt (code, fiches, tests, quatre locales, manuels dont les PDF aplatis).

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Facturation** : le dialogue de validation d'une facture ne promet plus qu'elle sera « immuable » : il dit qu'elle ne se modifie qu'après dévalidation, tant qu'aucun règlement ni rappel ne la retient *(texte sous réserve de Q1)*. Le manuel reprend les règles de la dévalidation.
- Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Le bouton *Dévalider*** reste rouge et à sa place (la demande d'audit d'un menu « Plus » n'est pas décidée).
- **Une facture remise à la main** (papier, messagerie) reste dévalidable : Kesh ne connaît que ses envois (limite déjà écrite au manuel, R415).
- **Clé `invoice-validate-success-body` inutilisée** : traitée à Q2, sans autre effet.

## Fichiers touchés (prévus)

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (repli) et son test ; une garde dans les tests d'i18n (`frontend/src/lib/shared/` ou `crates/kesh-api/tests/textes_coherents.rs`, au choix du développement).
- `docs/manual/fr/chapitres/utilisateur/{facturation,annexes}.tex` ; `docs/i18n-glossaire.md`.
- **Modules de production** : `kesh-i18n` et frontend (page `invoices/[id]`) : **deux**. Rien côté Rust métier.

## Questions au Project Lead

Q1 à Q4 ci-dessus. Aucune n'est posée ailleurs.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : D2 de Guy reprise telle quelle ; relevé complet des causes de refus de la dévalidation (six manquent à la phrase de D2) ; sites de la promesse « immuable » inventoriés ; quatre questions ; aucun code ; aucune écriture sur GitHub.
