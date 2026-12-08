# Story 95-2-validation-facture-immuable : le dialogue de validation ne promet plus une facture « immuable »

Status: drafted

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement), révisée le 2026-12-08 après la réponse de Guy à la question Q1. Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (la story se développera sur `story/95-2-validation-facture-immuable`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issue : **#1877** (P2, `bug`, milestone v0.26.0, aucun commentaire ; ex-90-4 ; voir aussi #1845 et #440). **Décision D2 de Guy du 2026-12-08** (elle remplace celle du 2026-12-07) : le dialogue de validation dit « Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). » Sans migration, sans changement de l'API. Validation à lancer : prompt `95-2-validation-prompt-p1.md`.*

## Story

En tant que personne qui valide une facture, je veux que le dialogue de validation **dise ce qui reste possible après coup**, au lieu de promettre une facture « immuable » que la fiche permet de dévalider d'un clic, pour que je sache ce que je fais en confirmant.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (v0.25.0) le 2026-12-07, relu le 2026-12-08 (mêmes lignes). **Non** : le dialogue dit encore « sera immuable » (`frontend/src/routes/(app)/invoices/[id]/+page.svelte:2103`, repli ; `fr-CH/messages.ftl:761`) alors que le bouton *Dévalider* existe (`invoice-unvalidate-*`, `fr-CH/messages.ftl:4118-4123`).

## Ce qui se lit au code

1. **Toutes les causes qui empêchent la dévalidation** (`invoices::unvalidate`, `crates/kesh-db/src/repositories/invoices.rs:1647`, contrôles dans l'ordre de précédence de la doc de la fonction, l. 1608-1612 ; refus nommés par `DbError::InvoiceNotUnvalidatable` / `UnvalidationBlocker`, l. 1697-1762 pour les cinq premiers) :

   | # | Cause | Code d'erreur | Dite par le dialogue (D2 du 2026-12-08) ? |
   |---|---|---|---|
   | 0 | la facture n'est pas validée, ou a changé depuis que l'écran l'a lue (verrou optimiste) | `IllegalStateTransition`, conflit de version | hors sujet (état, pas obstacle) |
   | 1 | **réglée, même en partie** (`invoice_settlements` ou `paid_at`) | `INVOICE_HAS_SETTLEMENTS` | nommée (« règlement ») |
   | 2 | **créditée par un avoir** (`credit_notes.invoice_id`) | `INVOICE_CREDITED` | nommée (« avoir ») |
   | 3 | **historique de rappels** (`invoice_reminders`) | `INVOICE_HAS_REMINDERS` | nommée (« rappel ») |
   | 4 | **envoyée par e-mail depuis Kesh** (`emailed_at`), refus sec | `INVOICE_EMAILED` | nommée (« envoi ») |
   | 5 | **écriture rapprochée d'une transaction bancaire** (`bank_transactions.matched_entry_id`) | `MATCHED_BANK_TRANSACTION` | couverte par « … » (la liste est ouverte) |
   | 6 | **exercice de l'écriture clos** | `FISCAL_YEAR_CLOSED` | nommée (« clôture ») |
   | 7 | **un exercice postérieur est clos** | `LATER_FISCAL_YEAR_CLOSED` | nommée (« clôture ») |
   | 8 | **écriture contre-passée** | `ENTRY_IS_REVERSED` | couverte par « si rien ne la retient » |
   | 9 | **écriture en période verrouillée** | `PERIOD_LOCKED` | couverte par « si rien ne la retient » |
   | — | lettrage (`ENTRY_LETTERED`) | inatteignable ici (une facture lettrée a déjà un règlement ou un avoir) | — |

   Preuve : `invoices.rs:1647-1790` (contrôles 1 à 5, `journal_entries::delete_in_tx` qui porte 6 à 9) ; le manuel les liste tous (`facturation.tex:1168-1177`, tableau des refus, **R404 à R413 : dix lignes, dont la ligne 0 (état) et les neuf causes ci-dessus** ; les neuf causes 1 à 9 y sont, avec le lettrage absent car inatteignable) et le chapitre ajoute R415 (la facture remise à la main, l. 1181). **La phrase retenue par Guy est une formule ouverte** : elle nomme cinq causes (règlement, rappel, avoir, envoi, clôture) et renvoie les autres (rapprochement bancaire, contre-passation, verrou de période) à « si rien ne la retient » ; elle ne promet donc pas une dévalidation que Kesh refuse. Rôle : Admin et Comptable seulement (`unvalidate_invoice_handler`, `routes/invoices.rs:1049`, doc).
2. **Tous les sites qui portent la promesse « immuable » ou son équivalent** (grep le 2026-12-07 sur `crates/kesh-i18n/locales`, `frontend/src`, `frontend/tests`, `crates/*/tests`, `docs/manual/*/chapitres`, les PDF aplatis par `pdftotext … | tr '\n' ' ' | tr -s ' '`, `docs/*.md`, `README.md`, `website/` ; relu le 2026-12-08) :

   | Site | Texte | Traitement |
   |---|---|---|
   | `invoice-validate-confirm-body` : `fr-CH/messages.ftl:761`, `de-CH:3108`, `it-CH:3109`, `en-CH:3115` | « sera immuable » / « unveränderlich » / « immutabile » / « immutable » | **corrigé** (D2, textes proposés à la tâche T2) |
   | `invoice-validate-success-body` : `fr-CH:763`, `de-CH:3111`, `it-CH:3112`, `en-CH:3118` | « désormais validée et immuable » | **retirée des quatre catalogues** (choix de l'orchestrateur, Q2 ; voir *Choix de l'orchestrateur*) : la clé n'est lue par aucun code (aucun `i18nMsg`, aucune référence au dépôt hors catalogues et fiches, regrep le 2026-12-08) |
   | Repli Svelte `invoices/[id]/+page.svelte:2102-2105` | texte français en dur de `invoice-validate-confirm-body` | **corrigé** avec la clé |
   | `docs/i18n-glossaire.md:141` (ligne « immuable » de la partie A) et l. 232 | terme figé, cité comme tenu par `invoice-validate-confirm-body` | **mis à jour** : le terme sort de la partie A (aucune clé ne le porte plus) |
   | `docs/manual/fr/chapitres/utilisateur/facturation.tex:16` | « **Validée** : numérotée et comptabilisée. Elle ne se modifie plus. » | **corrigé** (même promesse) |
   | `facturation.tex:229` | « La validation rend la facture définitive » | **relu** : `définitive` ne vaut que pour le numéro (conservé à la dévalidation) ; **reformulé** pour ne pas promettre l'inverse de la dévalidation |
   | `annexes.tex:68` (glossaire, *Valider*) | « Rendre une facture définitive. » | **reformulé** de même |
   | `invoice-edit-not-draft-validated` (`fr-CH:678`, `de-CH:684`, `it-CH:684`, `en-CH:684`) et `invoice-error-illegal-state` (749/753) | « Cette facture est validée : elle ne se modifie plus. » | **non touchés** (choix de l'orchestrateur, Q3) : refus au moment de l'édition, vrai à cet instant |
   | Tests, guide de l'API, README, site, brochure, manuels DE/IT/EN, PDF | — | **aucune occurrence** (grep vide, sonde positive : le PDF `fr/user-manual.pdf` contient bien « rend la facture définitive » et sept « ne se modifie plus », que la recherche trouve) |

   La clé voisine `supplier-invoices-validate-confirm-body` (facture fournisseur, `fr-CH:3449`) dit la vérité (« pour la corriger ensuite, il faudra la repasser en brouillon ») : conservée.
3. **Le bouton rouge** : le tableau d'audit (E-07) ajoutait de faire descendre *Dévalider* dans un menu « Plus ». **D2 ne porte que sur le texte du dialogue** : le déplacement du bouton n'est pas dans cette fiche (hors décision ; angle mort assumé).

## Décisions

### Décision de Guy (2026-12-08)

- **D2** (remplace celle du 2026-12-07, qui ne nommait que le règlement et le rappel) : le dialogue de validation dit « **Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…).** » Elle répond à l'ancienne question Q1 : la formule est **complétée** et reste **ouverte** (« si rien ne la retient », « … »), sans énumérer rapprochement bancaire, contre-passation ni verrou de période.

### Choix de l'orchestrateur (2026-12-08, non posés à Guy ; retenus selon les propositions de la fiche du 2026-12-07)

- **Q2. La clé inutilisée `invoice-validate-success-body`** : **retirée des quatre catalogues**. Le retrait est plus simple que de corriger quatre textes que personne n'affiche, et aucune garde ne l'exige : aucune référence hors catalogues et fiches (grep du 2026-12-08, `crates/`, `frontend/src`, `docs/`), et ni `crates/kesh-api/tests/textes_coherents.rs` ni `frontend/src/lib/shared/i18n-keys.test.ts` ne la nomment (grep). **À dire au code par le développement** : refaire ce grep avant de retirer ; si une garde la nomme ou compte les clés, corriger le texte à la place (le texte corrigé proposé : « La facture { $invoiceNumber } est désormais validée. L'écriture comptable associée a été générée. » et ses traductions) et le dire au Dev Agent Record. Le catalogue garde `invoice-validate-success` (le message réellement affiché).
- **Q3. Le refus de modification** (« Cette facture est validée : elle ne se modifie plus. », quatre langues) : **non touché**, hors périmètre de #1877. Il n'est pas faux au moment où il s'affiche ; y ajouter « Dévalidez-la d'abord. » est une amélioration à part, à ouvrir en issue si Guy la veut (angle mort assumé).
- **Q4. Le reste du dialogue** : on **remplace seulement la première partie** et l'on garde « Elle recevra un numéro définitif et générera une écriture comptable. Continuer ? » (le numéro reste définitif : il survit à la dévalidation).

## Critères d'acceptation

1. **AC1** Le corps du dialogue de validation d'une facture client porte la phrase de D2 puis la suite de Q4, dans les **quatre langues** (textes à T2), et ne contient plus « immuable », « immutable », « unveränderlich », « immutabile » ; le repli Svelte et la clé disent la même chose (test Vitest : le repli égale `fr-CH`).
2. **AC2** La clé `invoice-validate-success-body` n'existe plus dans les quatre catalogues (ou, si le développement doit la garder, son texte ne promet plus l'immutabilité : voir Q2), et aucune clé n'est référencée à vide.
3. **AC3** Une garde teste, dans les quatre catalogues, qu'**aucune clé** ne porte les quatre mots ci-dessus pour une facture client validée (grep de la valeur) ; et que le corps du dialogue **nomme la dévalidation**, par langue (radical : `dévalid`, `Freigabe`, `convalida`, `unvalidat`).
4. **AC4** Chaque cause de dévalidation refusée du point 1 est écrite **au manuel** (chapitre *Facturation*, tableau des refus R404 à R413, déjà complet, à relire ligne à ligne contre le point 1) et le texte du dialogue n'en contredit aucune ; la phrase de l'état *Validée* (`facturation.tex:16`) et celle de `:229` ne promettent plus l'immutabilité ; **le manuel dit la règle du dialogue** (ce que dit la phrase, la formule ouverte, le renvoi au tableau des refus).
5. **AC5** Le glossaire (`docs/i18n-glossaire.md`) ne tient plus « immuable » comme terme figé de ces clés.
6. **AC6** Aucune route, aucun refus, aucune règle de dévalidation ne change (tests existants `invoice_delete_e2e.rs`, `supplier_invoice_response_e2e.rs` verts à la lettre).

## Tâches

**T1. Tests rouges d'abord** : la garde de l'AC3 (rouge sur `main`, puisque les quatre catalogues portent encore le mot) ; test Vitest du repli de la page `invoices/[id]` (AC1) ; E2E : ouvrir le dialogue de validation, lire la phrase.

**T2. Textes** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) : `invoice-validate-confirm-body` aux valeurs suivantes ; retrait de `invoice-validate-success-body` (Q2). Le repli Svelte (`+page.svelte:2102-2105`) reprend la valeur française exacte. Les termes DE, IT, EN reprennent ceux déjà portés par `invoice-unvalidate-button` et par les refus `error-invoice-unvalidate-blocked-*` (relus le 2026-12-08 : `Freigabe aufheben`, `Annulla convalida`, `Unvalidate` ; `Zahlung`/`Mahnhistorie`/`Gutschrift`, `pagamento`/`solleciti`/`nota di credito`, `payment`/`reminder`/`credit note`) :

   | Langue | `invoice-validate-confirm-body` |
   |---|---|
   | fr-CH | Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). Elle recevra un numéro définitif et générera une écriture comptable. Continuer ? |
   | de-CH | Nach der Validierung lässt sich die Rechnung erst ändern, nachdem ihre Freigabe aufgehoben wurde, sofern nichts sie zurückhält (Zahlung, Mahnung, Gutschrift, Versand, Abschluss …). Sie erhält eine endgültige Nummer und erzeugt einen Buchungssatz. Fortfahren? |
   | it-CH | Una volta convalidata, la fattura si modifica solo dopo l'annullamento della convalida, se nulla la trattiene (pagamento, sollecito, nota di credito, invio, chiusura…). Riceverà un numero definitivo e genererà una scrittura contabile. Continuare? |
   | en-CH | Once validated, the invoice can only be edited after unvalidation, if nothing holds it back (payment, reminder, credit note, sending, closing…). It will receive a final number and will generate a journal entry. Continue? |

   Le catalogue DE garde sa ponctuation (espace avant « … ») ; le développement s'assure que le radical de la garde AC3 apparaît dans chaque texte (`dévalid`, `Freigabe`, `convalida`, `unvalidat`).

**T3. Manuel** : `facturation.tex:16` (état *Validée*, à dire par exemple « numérotée et comptabilisée. Elle ne se modifie qu'après dévalidation, si rien ne la retient. »), `:229` (*La validation rend la facture définitive*, à ne plus promettre l'inverse de la dévalidation), `annexes.tex:68` (*Valider*), et **la règle visible du dialogue** dans la section *Dévalider une facture* (`facturation.tex:1147-1182`) : ce que dit la phrase de confirmation, que la liste (règlement, rappel, avoir, envoi, clôture…) est ouverte, et le renvoi au tableau des refus. **Vérification demandée** : relire le tableau R404-R413 contre le point 1 (chaque cause du code y est : règlement, avoir, rappels, envoi, rapprochement, exercice clos, exercice postérieur clos, contre-passation, verrou de période, plus l'état) et ne rien en retirer ; DE, IT, EN plus tard ; aucun PDF commité.

**T4. Glossaire** : `docs/i18n-glossaire.md:141` et :232 (voir point 2).

**T5. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : le dialogue de validation dans les quatre langues.

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`. Grep du symptôme avant la passe : `immuable`, `immutable`, `unveränderlich`, `immutabile`, `ne se modifie plus`, `rend la facture définitive`, sur tout le dépôt (code, fiches, tests, quatre locales, manuels dont les PDF aplatis).

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Facturation** : le dialogue de validation d'une facture ne promet plus qu'elle sera « immuable » : il dit qu'elle ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). Le manuel reprend les règles de la dévalidation et la phrase du dialogue. Le message de succès de la validation, qui n'était pas affiché, est retiré des catalogues.
- Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Le bouton *Dévalider*** reste rouge et à sa place (la demande d'audit d'un menu « Plus » n'est pas décidée).
- **Une facture remise à la main** (papier, messagerie) reste dévalidable : Kesh ne connaît que ses envois (limite déjà écrite au manuel, R415).
- **Le refus de modification** (« Cette facture est validée : elle ne se modifie plus. ») ne dit pas la sortie : non touché (Q3).
- **Rapprochement bancaire, contre-passation, verrou de période** ne sont pas nommés dans le dialogue : la formule est ouverte, le refus nomme toujours son motif, le manuel les liste.

## Fichiers touchés (prévus)

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (repli) et son test ; une garde dans les tests d'i18n (`frontend/src/lib/shared/` ou `crates/kesh-api/tests/textes_coherents.rs`, au choix du développement).
- `docs/manual/fr/chapitres/utilisateur/{facturation,annexes}.tex` ; `docs/i18n-glossaire.md`.
- **Modules de production** : `kesh-i18n` et frontend (page `invoices/[id]`) : **deux**. Rien côté Rust métier.

## Questions au Project Lead

Aucune. Q1 est tranchée par Guy (D2 du 2026-12-08) ; Q2, Q3 et Q4 sont des choix de l'orchestrateur, écrits ci-dessus comme tels, à confirmer par Guy avec les fiches de l'epic (Q3 du fichier d'epic).

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : D2 de Guy reprise telle quelle ; relevé complet des causes de refus de la dévalidation (six manquent à la phrase de D2) ; sites de la promesse « immuable » inventoriés ; quatre questions ; aucun code ; aucune écriture sur GitHub.
- 2026-12-08 — Fiche révisée après la réponse de Guy à Q1 : D2 remplacée par « … si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). », formule ouverte ; Q1 retirée, Q2 (clé `invoice-validate-success-body` retirée des quatre catalogues, sauf garde à découvrir au développement), Q3 (refus de modification non touché) et Q4 (seule la première partie du dialogue change) tranchées par l'orchestrateur, écrites comme telles ; textes FR, DE, IT, EN proposés en toutes lettres (T2) ; lignes citées relues au code (`invoices.rs:1647`, `routes/invoices.rs:1049`, `fr-CH/messages.ftl:761-763` et `4118-4123`, `+page.svelte:2102-2105`, `facturation.tex:16, 229, 1168-1181`, `annexes.tex:68`, glossaire l. 141 et 232 : toutes exactes) ; tableau des refus du manuel relu contre le code : R404 à R413 couvrent l'état et les neuf causes, aucune ne manque ; AC2, AC3 et AC4 réécrits ; passes de validation à lancer (P1 : `95-2-validation-prompt-p1.md`).
