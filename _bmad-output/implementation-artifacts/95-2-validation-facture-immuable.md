# Story 95-2-validation-facture-immuable : le dialogue de validation ne promet plus une facture « immuable »

Status: done

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement), révisée le 2026-12-08 après la réponse de Guy à la question Q1, puis remédiée le même jour après la validation P1 (Opus, 0/0/1/9). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (la story se développera sur `story/95-2-validation-facture-immuable`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issue : **#1877** (P2, `bug`, milestone v0.26.0, aucun commentaire ; ex-90-4 ; voir aussi #1845 et #440). **Décision D2 de Guy du 2026-12-08** (elle remplace celle du 2026-12-07) : le dialogue de validation dit « Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). » Sans migration, sans changement de l'API. Validation P1 remédiée ; passe ciblée suivante : prompt `95-2-validation-prompt-p2-ciblee.md`.*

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
   | `docs/i18n-glossaire.md:141` (ligne « immuable » de la partie A) et l. 232 | terme figé, cité comme tenu par `invoice-validate-confirm-body` | **ligne 141 annotée, non retirée** (précédent des lignes « écarter » et « justificatif », Story 30-2a : « le terme n'a plus de clé qui l'emploie ») ; la l. 232 raconte une promotion passée et reste vraie ; le compte « 84 entrées » de la partie A ne change pas |
   | `docs/manual/fr/chapitres/utilisateur/facturation.tex:16` | « **Validée** : numérotée et comptabilisée. Elle ne se modifie plus. » | **corrigé** (même promesse) |
   | `facturation.tex:229` | « La validation rend la facture définitive » | **relu** : `définitive` ne vaut que pour le numéro (conservé à la dévalidation) ; **reformulé** pour ne pas promettre l'inverse de la dévalidation |
   | `annexes.tex:68` (glossaire, *Valider*) | « Rendre une facture définitive. » | **reformulé** de même |
   | `invoice-edit-not-draft-validated` (`fr-CH:678`, `de-CH:684`, `it-CH:684`, `en-CH:684`) et `invoice-error-illegal-state` (749/753) | « Cette facture est validée : elle ne se modifie plus. » | **non touchés** (choix de l'orchestrateur, Q3) : refus au moment de l'édition, vrai à cet instant |
   | `de-CH/messages.ftl:515` (`journal-entries-modify-blocked-detached-settlement`, « sie bleibt unveränderlich », paiement d'une facture fournisseur annulée) | « unveränderlich » | **relu, vrai, non touché** : ne parle pas d'une facture client validée ; l'AC3 en tient compte (périmètre `invoice-`) |
   | `docs/kesh-specifications.txt:3006` et `_bmad-output/planning-artifacts/epics.md:955` | « une facture validée est immuable (seul un avoir peut l'annuler) » | **sites historiques, non touchés** : documents de planification anciens, aucun lecteur utilisateur |
   | Tests, guide de l'API, README, site, brochure, manuels DE/IT/EN, PDF | — | **aucune occurrence** (grep vide, sonde positive : le PDF `fr/user-manual.pdf` contient bien « rend la facture définitive » et sept « ne se modifie plus », que la recherche trouve) |

   La clé voisine `supplier-invoices-validate-confirm-body` (facture fournisseur, `fr-CH:3449`) dit la vérité (« pour la corriger ensuite, il faudra la repasser en brouillon ») : conservée.
3. **Le bouton rouge** : le tableau d'audit (E-07) ajoutait de faire descendre *Dévalider* dans un menu « Plus ». **D2 ne porte que sur le texte du dialogue** : le déplacement du bouton n'est pas dans cette fiche (hors décision ; angle mort assumé).

## Décisions

### Décision de Guy (2026-12-08)

- **D2** (remplace celle du 2026-12-07, qui ne nommait que le règlement et le rappel) : le dialogue de validation dit « **Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…).** » Elle répond à l'ancienne question Q1 : la formule est **complétée** et reste **ouverte** (« si rien ne la retient », « … »), sans énumérer rapprochement bancaire, contre-passation ni verrou de période.

### Choix de l'orchestrateur (2026-12-08, non posés à Guy ; retenus selon les propositions de la fiche du 2026-12-07)

- **Q2. La clé inutilisée `invoice-validate-success-body`** : **retirée des quatre catalogues**. Le retrait est plus simple que de corriger quatre textes que personne n'affiche, et aucune garde ne l'exige : aucune référence hors catalogues et fiches (grep du 2026-12-08, `crates/`, `frontend/src`, `docs/`), et ni `crates/kesh-api/tests/textes_coherents.rs` ni `frontend/src/lib/shared/i18n-keys.test.ts` ne la nomment (grep). **À dire au code par le développement** : refaire ce grep avant de retirer ; si une garde la nomme ou compte les clés, corriger le texte à la place (le texte corrigé proposé : « La facture { $invoiceNumber } est désormais validée. L'écriture comptable associée a été générée. » et ses traductions) et le dire au Dev Agent Record. Le catalogue garde `invoice-validate-success` (le message réellement affiché).
- **Q3. Le refus de modification** (« Cette facture est validée : elle ne se modifie plus. », quatre langues) : **non touché**, hors périmètre de #1877. Il n'est pas faux au moment où il s'affiche ; y ajouter « Dévalidez-la d'abord. » est une amélioration à part, proposé en suite (§ *Suites proposées*), non traité ici.
- **Q4. Le reste du dialogue** : on **remplace seulement la première partie** et l'on garde « Elle recevra un numéro définitif et générera une écriture comptable. Continuer ? » (le numéro reste définitif : il survit à la dévalidation).

## Critères d'acceptation

1. **AC1** Le corps du dialogue de validation d'une facture client porte la phrase de D2 puis la suite de Q4, dans les **quatre langues** (textes à T2), et ne contient plus « immuable », « immutable », « unveränderlich », « immutabile » ; le repli Svelte et la clé disent la même chose : `invoice-validate-confirm-body` entre dans `REPLIS_A_SITE_UNIQUE` de `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` (garde G13 : le seul repli de la clé égale sa valeur `fr-CH`), dont le commentaire (« quatre-vingt-seize clés ») se recompte.
2. **AC2** La clé `invoice-validate-success-body` n'existe plus dans les quatre catalogues (ou, si le développement doit la garder, son texte ne promet plus l'immutabilité : voir Q2).
3. **AC3** Une garde teste, dans les quatre catalogues, qu'**aucune valeur de clé commençant par `invoice-`** (`startsWith` sur le nom, ensemble non vide affirmé) ne porte les quatre mots ci-dessus (grep de la valeur, non du nom de clé) ; et que le corps du dialogue **nomme la dévalidation**, par langue, par un motif propre à la dévalidation : `dévalidation` (fr), `Freigabe` (de), `annullamento della convalida` (it), `unvalidation` (en). `convalida` seul est refusé : c'est aussi le radical de *valider* et l'ancien texte italien le contient (« convalidata »). **Chaque motif est éprouvé d'abord contre l'ancien texte de sa langue** (`fr-CH:761`, `de-CH:3108`, `it-CH:3109`, `en-CH:3115`) et doit y être **absent** (la garde rouge, dans les quatre langues), puis **présent** dans le nouveau. La garde réemploie `catalogueDe` de `i18n-repli-catalogue.ts` (ou `valeurs_brutes` de `kesh-i18n/src/loader.rs`).
4. **AC4** Chaque cause de dévalidation refusée du point 1 est écrite **au manuel** (chapitre *Facturation*, tableau des refus R404 à R413, déjà complet, à relire ligne à ligne contre le point 1) et le texte du dialogue n'en contredit aucune ; la phrase de l'état *Validée* (`facturation.tex:16`) et celle de `:229` ne promettent plus l'immutabilité ; **le manuel dit la règle du dialogue**, à la section *Valider une facture* (là où le dialogue s'affiche), en citant la phrase mot pour mot entre guillemets, avec renvoi à *Dévalider une facture* et à son tableau des refus.
5. **AC5** La ligne « immuable » du glossaire (`docs/i18n-glossaire.md:141`) est annotée (« le terme n'a plus de clé qui l'emploie », date, story), non retirée ; ni la l. 232 ni le compte de la partie A ne changent.
6. **AC6** Aucune route, aucun refus, aucune règle de dévalidation ne change : diff vide sur `crates/kesh-db/src` et `crates/kesh-api/src` ; tests existants `crates/kesh-api/tests/invoice_unvalidate_e2e.rs` et `invoice_delete_e2e.rs` (`unvalidate_in_locked_period_returns_400_period_locked`) verts à la lettre.

## Tâches

**T1. Tests rouges d'abord** : la garde de l'AC3, vue rouge sur l'ancien texte **dans les quatre langues** (les quatre catalogues portent encore le mot, et aucun motif de dévalidation) ; l'entrée de la clé dans `REPLIS_A_SITE_UNIQUE` (AC1, rouge tant que le repli diffère) ; E2E : compléter `frontend/tests/e2e/invoice-unvalidate.spec.ts`, qui ouvre déjà `invoice-validate-dialog` (l. 134), pour lire la phrase de D2.

**T2. Textes** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) : `invoice-validate-confirm-body` aux valeurs suivantes ; retrait de `invoice-validate-success-body` (Q2). Le repli Svelte (`+page.svelte:2102-2105`) reprend la valeur française exacte. Les termes DE, IT, EN reprennent ceux déjà portés par `invoice-unvalidate-button` et par les refus `error-invoice-unvalidate-blocked-*` (relus le 2026-12-08 : `Freigabe aufheben`, `Annulla convalida`, `Unvalidate` ; `Zahlung`/`Mahnhistorie`/`Gutschrift`, `pagamento`/`solleciti`/`nota di credito`, `payment`/`reminder`/`credit note`) :

   | Langue | `invoice-validate-confirm-body` |
   |---|---|
   | fr-CH | Une fois validée, la facture ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). Elle recevra un numéro définitif et générera une écriture comptable. Continuer ? |
   | de-CH | Nach der Validierung lässt sich die Rechnung erst ändern, nachdem ihre Freigabe aufgehoben wurde, sofern nichts sie zurückhält (Zahlung, Mahnung, Gutschrift, Versand, Abschluss…). Sie erhält eine endgültige Nummer und erzeugt einen Buchungssatz. Fortfahren? |
   | it-CH | Una volta convalidata, la fattura si modifica solo dopo l'annullamento della convalida, se nulla la trattiene (pagamento, sollecito, nota di credito, invio, chiusura…). Riceverà un numero definitivo e genererà una scrittura contabile. Continuare? |
   | en-CH | Once validated, the invoice can only be edited after unvalidation, if nothing holds it back (payment, reminder, credit note, sending, closing…). It will receive a final number and will generate a journal entry. Continue? |

   Le développement s'assure que le motif de la garde AC3 apparaît dans chaque texte (`dévalidation`, `Freigabe`, `annullamento della convalida`, `unvalidation`). En anglais, `unvalidation` est le nom dérivé du verbe `Unvalidate` du catalogue (`en-CH:4042`) ; il n'y figure pas encore.

**T3. Manuel** : `facturation.tex:16` (état *Validée*, à dire par exemple « numérotée et comptabilisée. Elle ne se modifie qu'après dévalidation, si rien ne la retient. »), `:229` (*La validation rend la facture définitive*, à ne plus promettre l'inverse de la dévalidation), `annexes.tex:68` (*Valider*), et **la règle visible du dialogue** dans la section *Valider une facture* (`facturation.tex:226-232`, où le dialogue s'affiche) : la phrase de confirmation citée mot pour mot entre guillemets, la mention que la liste (règlement, rappel, avoir, envoi, clôture…) est ouverte, et un renvoi `\S\ref{sec:suppression-facture}` à *Dévalider une facture* et à son tableau des refus (`:1147-1182`, qui n'a pas à être commenté davantage). **Vérification demandée** : relire le tableau R404-R413 contre le point 1 (chaque cause du code y est : règlement, avoir, rappels, envoi, rapprochement, exercice clos, exercice postérieur clos, contre-passation, verrou de période, plus l'état) et ne rien en retirer ; DE, IT, EN plus tard ; aucun PDF commité.

**T4. Glossaire** : annoter `docs/i18n-glossaire.md:141` selon le précédent (voir point 2) ; ne toucher ni la l. 232 ni le compte de la partie A.

**T5. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : le dialogue de validation dans les quatre langues.

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`. Grep du symptôme avant la passe : `immuable`, `immutable`, `unveränderlich`, `immutabile`, `ne se modifie plus`, `rend la facture définitive`, sur tout le dépôt (code, fiches, tests, quatre locales, manuels dont les PDF aplatis).

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Facturation** : le dialogue de validation d'une facture ne promet plus qu'elle sera « immuable » : il dit qu'elle ne se modifie qu'après dévalidation, si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). Le manuel reprend les règles de la dévalidation et la phrase du dialogue.
- Aucun changement de l'API ; aucune migration.

*(La clé morte `invoice-validate-success-body` retirée des catalogues n'a aucun effet visible : elle va au Dev Agent Record, non aux notes.)*

## Angles morts assumés (cas rares écrits, non codés)

- **Le bouton *Dévalider*** reste rouge et à sa place (la demande d'audit d'un menu « Plus » n'est pas décidée) : proposé en suite.
- **Une facture remise à la main** (papier, messagerie) reste dévalidable : Kesh ne connaît que ses envois (limite déjà écrite au manuel, R415).
- **Le refus de modification** (« Cette facture est validée : elle ne se modifie plus. ») ne dit pas la sortie : non touché (Q3), proposé en suite ; après la story, le dialogue et ce refus se contredisent à la lettre (« ne se modifie qu'après dévalidation » contre « ne se modifie plus »), sans effet sur les comptes.
- **Rapprochement bancaire, contre-passation, verrou de période** ne sont pas nommés dans le dialogue : la formule est ouverte, le refus nomme toujours son motif, le manuel les liste.

## Suites proposées

*Hors périmètre (choix de l'orchestrateur). **Ouvertes depuis : n° 1 = #1954 (menu « Plus »), n° 2 = #1955 (refus de modification)** ; la story ne les traite pas. (Avant ouverture : à soumettre à Guy, règle « on trace toujours ».) Vérifié le 2026-12-08 : aucune autre issue ne les couvre (`gh issue list --state all --search "menu Plus Dévalider"` ne rend que #1877).*

1. **Titre** : « Facture validée : déplacer le bouton Dévalider dans un menu « Plus » ». **Texte** : « Demande de l'audit d'interface (E-07), reprise du comportement attendu de #1877 : le bouton rouge *Dévalider* de la page d'une facture validée descend dans un menu « Plus », pour qu'un geste qui supprime l'écriture ne soit pas à côté d'*Envoyer* ou d'*Imprimer*. Aujourd'hui le bouton reste en vue, rouge. À faire : un menu « Plus » sur la page `invoices/[id]` ; le bouton et son dialogue de confirmation (`invoice-unvalidate-*`) y descendent sans changer de règle ; manuel (chapitre *Facturation*) et captures à jour dans les quatre langues. Aucune migration, aucun changement d'API. Priorité proposée : P4. »
2. **Titre** : « Refus de modification d'une facture validée : dire la sortie (dévalider) ». **Texte** : « `invoice-edit-not-draft-validated` (« Cette facture est validée : elle ne se modifie plus. », affichée par `invoices/[id]/edit/+page.svelte:68`, quatre langues) et `invoice-error-illegal-state` contredisent à la lettre le dialogue de validation depuis #1877 (« ne se modifie qu'après dévalidation, si rien ne la retient »). Proposé : « Cette facture est validée : dévalidez-la d'abord pour la modifier. » et ses traductions ; adapter le test `invoice-edit-page.test.ts:56` (`/ne se modifie plus/`) et le manuel. Aucune migration, aucun changement d'API. Priorité proposée : P4. »

## Fichiers touchés (prévus)

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ; `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (repli) et son test ; une garde dans les tests d'i18n (`frontend/src/lib/shared/` ou `crates/kesh-api/tests/textes_coherents.rs`, au choix du développement).
- `docs/manual/fr/chapitres/utilisateur/{facturation,annexes}.tex` ; `docs/i18n-glossaire.md` ; `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` ; `frontend/tests/e2e/invoice-unvalidate.spec.ts`.
- **Modules de production** : `kesh-i18n` et frontend (page `invoices/[id]`) : **deux**. Rien côté Rust métier.

## Questions au Project Lead

Aucune. Q1 est tranchée par Guy (D2 du 2026-12-08) ; Q2, Q3 et Q4 sont des choix de l'orchestrateur, écrits ci-dessus comme tels, à confirmer par Guy avec les fiches de l'epic (Q3 du fichier d'epic).

## Dev Agent Record

Développement le 2026-12-08 (Sonnet 5.5), branche `story/95-2-validation-facture-immuable`, parties de `epic/95-tableau-de-bord` puis fusion de `origin/main` (v0.25.1) sans conflit.

**Tâches** (toutes cochées) : [x] T1 tests rouges ; [x] T2 textes ; [x] T3 manuel ; [x] T4 glossaire ; [x] T5 recette visuelle ; [x] T6 notes de version, grep du symptôme.

- **T1** : garde `frontend/src/lib/shared/i18n-validation-facture-promesse.test.ts` (périmètre `invoice-`, relevé non vide > 50 clés, motifs `dévalidation` / `Freigabe` / `annullamento della convalida` / `unvalidation`, éprouvés contre les anciens textes tenus en constantes). Vue rouge sur l'ancien texte : 8 échecs sur 16, dans les quatre langues (journal `kesh-gate-logs/e95/95-2/rouge-garde.log`), commit de tests rouges avant les textes. G13 : `invoice-validate-confirm-body` ajouté à `REPLIS_A_SITE_UNIQUE` (96 → 97, recompté sur la liste par `awk`) ; **écart à la fiche** : cette entrée n'était pas rouge avant les textes, puisque le repli égalait déjà le catalogue d'origine ; elle protège contre une divergence ultérieure. E2E : `invoice-unvalidate.spec.ts` lit la phrase de D2 et l'absence d'« immuable » (non rejoué ici).
- **T2** : les quatre textes de la fiche, mot pour mot ; repli Svelte égal au `fr-CH`. **Q2** : le grep demandé a été refait (`invoice-validate-success-body` : aucune référence hors catalogues et fiches ; ni `textes_coherents.rs` ni `i18n-keys.test.ts` ne la nomment) ; la clé est retirée des quatre catalogues.
- **T3** : `facturation.tex` (état *Validée*, *Valider une facture* : phrase du dialogue entre guillemets, liste dite ouverte, renvoi à `sec:suppression-facture`), `annexes.tex` (*Valider*). Tableau R404-R413 relu contre le code : rien à retirer ni à ajouter. `make fr` compile (3 passes, stable) et le PDF aplati contient la phrase ; les PDF régénérés n'ont pas été commités (restaurés).
- **T4** : ligne « immuable » du glossaire annotée, non retirée ; l. 232 et compte de la partie A inchangés.
- **T5** : captures `kesh-gate-logs/e95/95-2/capture/dialogue-validation-{fr,de,it,en}.png` (build statique, API interceptée, catalogues réels, données inventées, thème clair, script `capture.mjs` voisin). Les quatre images regardées : titre, texte et boutons lisibles, aucun débordement.
- **T6** : grep du symptôme (`immuable`, `immutable`, `unveränderlich`, `immutabile`, `ne se modifie plus`, `rend la facture définitive`) sur `crates frontend docs website README.md` : restent seulement les sites justifiés par la fiche (autres objets : compte bancaire, exercice, facture fournisseur ; `de-CH:515` ; refus de modification Q3, suite #1955 ; sites historiques `kesh-specifications.txt`, `epics.md`).
- AC6 : diff vide sur `crates/kesh-db/src` et `crates/kesh-api/src` (contrôlé par `git diff origin/main...HEAD --stat`).

**Gates joués** (journaux dans `/home/gcorbaz/devel/kesh-gate-logs/e95/95-2/`) : `npm run check` 0 erreur, 30 avertissements préexistants ; `lint-i18n-ownership` PASS ; `test:unit` 394 fichiers, 7038 tests verts ; `npm run build` réussi ; `cargo fmt --all -- --check` propre ; `cargo test -p kesh-i18n` 43 verts ; `cargo test -p kesh-api --test textes_coherents` 44 verts. **Gate complet et E2E complet : non joués** (à l'orchestrateur).

### File List

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
- `frontend/src/lib/shared/i18n-validation-facture-promesse.test.ts` (neuf)
- `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts`
- `frontend/tests/e2e/invoice-unvalidate.spec.ts`
- `docs/manual/fr/chapitres/utilisateur/{facturation,annexes}.tex`
- `docs/i18n-glossaire.md`
- `_bmad-output/implementation-artifacts/95-2-validation-facture-immuable.md`, `95-2-review-prompt-p1.md` (neuf), `sprint-status.yaml`

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : D2 de Guy reprise telle quelle ; relevé complet des causes de refus de la dévalidation (six manquent à la phrase de D2) ; sites de la promesse « immuable » inventoriés ; quatre questions ; aucun code ; aucune écriture sur GitHub.
- 2026-12-08 — Fiche révisée après la réponse de Guy à Q1 : D2 remplacée par « … si rien ne la retient (règlement, rappel, avoir, envoi, clôture…). », formule ouverte ; Q1 retirée, Q2 (clé `invoice-validate-success-body` retirée des quatre catalogues, sauf garde à découvrir au développement), Q3 (refus de modification non touché) et Q4 (seule la première partie du dialogue change) tranchées par l'orchestrateur, écrites comme telles ; textes FR, DE, IT, EN proposés en toutes lettres (T2) ; lignes citées relues au code (`invoices.rs:1647`, `routes/invoices.rs:1049`, `fr-CH/messages.ftl:761-763` et `4118-4123`, `+page.svelte:2102-2105`, `facturation.tex:16, 229, 1168-1181`, `annexes.tex:68`, glossaire l. 141 et 232 : toutes exactes) ; tableau des refus du manuel relu contre le code : R404 à R413 couvrent l'état et les neuf causes, aucune ne manque ; AC2, AC3 et AC4 réécrits ; passes de validation à lancer (P1 : `95-2-validation-prompt-p1.md`).
- 2026-12-08 — Validation P1 (Opus, première passe, 0 CRITICAL / 0 HIGH / 1 MEDIUM / 9 LOW, décompte recompté depuis le rapport `kesh-gate-logs/s95-2/validation-p1.md`) remédiée en un lot, prémisses relues au code (aucun finding réfuté) : V1-1 (motif italien vide : motifs propres à la dévalidation, éprouvés contre l'ancien texte dans les quatre langues), V1-2 (périmètre `invoice-` et inventaire de `de-CH:515`), V1-3 (garde G13 réemployée), V1-4 (tests de l'AC6 et E2E nommés), V1-5 (ponctuation DE), V1-6 (ligne du glossaire annotée, non retirée), V1-7 (règle du dialogue à *Valider une facture*), V1-9 (note de version), V1-10 (deux sites historiques inventoriés) corrigés ; V1-8 : les deux points restent hors périmètre, section *Suites proposées* avec titre et texte d'issue prêts, rien d'ouvert. Pas de recyclage déclaré par la passe. Passe suivante : ciblée sur le seul commit de cette remédiation, `95-2-validation-prompt-p2-ciblee.md` (modèle différent d'Opus : Sonnet).
- 2026-12-08 — **Validation P2, passe ciblée (Sonnet 5.5, 0/0/0/1), validation terminée.** V2-1 corrigé, texte seul : `unvalidation` dit comme nom dérivé de `Unvalidate`. Réserve de la passe, sans suite : les 84 entrées de la partie A du glossaire ne sont pas recomptées, la story n'en retire aucune. Tendance : 0/0/1/9 puis 0/0/0/1 ; modèles : Opus, puis Sonnet en passe ciblée. Statut `ready-for-dev`.
- 2026-12-08 — **Développement terminé (Sonnet 5.5), statut `review`.** Tests rouges (garde vue rouge 8/16 dans les quatre langues), textes, clé morte retirée, manuel, glossaire, recette visuelle (quatre captures) ; gates frontend, fmt et tests Rust touchés verts ; gate complet et E2E complet non joués. Écart : l'entrée G13 n'était pas rouge avant les textes (repli déjà égal au catalogue). #1954 et #1955 ouvertes pour les deux suites proposées. Revue de code à lancer : prompt `95-2-review-prompt-p1.md` (Sonnet).
- 2026-12-08 — **Revue de code P1** (Opus 5.5, passe complète, 0/0/0/3, rapport `kesh-gate-logs/e95/95-2/revue-P1.md`) remédiée en un lot, texte seul : L1, le manuel annonçait le message des refus, que le tableau ne cite pas ; L2, le glossaire disait le terme sans emploi alors que l'allemand garde « unveränderlich » pour un règlement ; L3, deux mentions périmées de `sprint-status.yaml`. Le modèle du développement, écrit « Opus 5.5 » par erreur dans la fiche, le prompt P1 et `sprint-status.yaml`, est corrigé en Sonnet 5.5 d'après la trace de l'agent : la passe P1 a donc bien changé de modèle. Passe ciblée P2 à lancer.
- 2026-12-08 — **Revue de code P2, passe ciblée** (Haiku, 0/0/0/1), boucle terminée, quatre axes exercés sur quatre. Le LOW (le marqueur R414 manque entre R413 et R415) est sans suite : le trou est déjà dans `main`, et ces marqueurs, invisibles au lecteur, sont des identifiants qui ne se renumérotent pas. Tendance : 0/0/0/3 puis 0/0/0/1 ; modèles : Opus, puis Haiku en passe ciblée. Gate complet et E2E complet à passer sur idefix.
- 2026-12-08 — **Gate complet vert, story terminée**, tête `c778f6d3a`, joué sur deux machines. Station (`20261208-101723`) : gate-ci 7479 passés, 0 échoué, 24 ignorés, test `recette_montee_script` écarté (la story n'y touche pas) ; frontend 7038 tests Vitest passés. Idefix (`20261208-112518`) : E2E complet 650 passés, 22 ignorés, 7 échoués, ceux de la KF-029 (#97), contrôlés fichier par fichier : `mode-expert` 26 et 41, `onboarding-path-b` 65 et 92, `onboarding` 57, 77 et 150.
