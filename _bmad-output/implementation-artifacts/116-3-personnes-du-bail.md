# Story 116-3 : personnes du bail

Status: done (close le 2026-12-27 : gate-ci 10391/0, E2E 938 passés et les sept KF-029, tête 70ac6b0d9 ; développement terminé le 2026-12-27 ; validation terminée le 2026-12-26, trois passes ; après les 80-4b et 80-4c)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources :
`epic-116-reglement-loyers.md`, `modele-baux-charges.md` (§ 4.2), les fiches 80-4b et 80-4c, le code relu à cette tête.
Elle suppose la 80-4b et la 80-4c fusionnées.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire). Branche : `story/116-3-personnes-du-bail`.
**Une migration**, `<horodatage>_lease_parties.sql`, non breaking. Dépend de : 80-4b, 80-4c. Bloque : Epic 117.

## Ce qui est déjà décidé

- **D1** — Un bail a un ou plusieurs locataires. La fiche note les cotitulaires, le conjoint, le garant et les occupants.
- **D2** — La facture garde un **seul destinataire** et n'imprime qu'**un seul nom** : le locataire de la fiche
  (`contact_id`). Une seule créance, jamais répartie (Q5, tranchée le 2026-12-26).
- **D3** — On ne change pas le destinataire d'un bail existant (80-4b).
- **D4** — Kesh n'écrit aucun courrier à ces personnes.
- **D5** — Les personnes sont des **contacts** existants ; Kesh n'en crée aucun depuis la fiche.

## Story

En tant que bailleur,
je veux noter sur la fiche toutes les personnes liées au bail,
afin de savoir qui a signé, qui répond de la dette et à qui écrire.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

- `leases` (`20261224000002_leases.sql`, que la 80-4b reprend) a un seul `contact_id`. Dépôt `repositories/leases.rs`
  (`create`, `update`, `archive`, `reactivate`, `list_all_by_company`, `list_all_rents_by_company`), routes
  `routes/leases.rs` (`LeaseRequest`, `LeaseResponse`, `check_tenant`, `contact_of_company`), refus `LeaseError`.
- **Une table de bail neuve touche** : `kesh-db/src/backup.rs` (`TABLES_TO_TRUNCATE`, registre des absences admises à
  l'import), `kesh-api/src/exports/{global,csv_tables}.rs`, `pre_upgrade_backup/tests.rs`, et les tests
  `admin_full_export_e2e`, `admin_full_import_e2e`, `exports_global_e2e`, `onboarding_audit_e2e`.
- `contacts::archive` ne contrôle aucun usage : un contact lié à un bail s'archive.
- **Impression** : le bloc du destinataire a un nom et des lignes d'adresse libres (`InvoicePdfData.debtor_name`,
  `debtor_address_lines`) ; il **pourrait** porter d'autres noms. La QR-facture n'a qu'un débiteur. Le PDF d'une facture
  validée est figé. Un seul nom s'imprime (D2).
- Le manuel dit : « Une fiche a un seul locataire… créez un contact « A et B » » (marqueur `R582`).
- La fiche de bail n'a jamais été publiée : son contrat d'API peut encore changer sans rupture.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases`.

## Critères d'acceptation

### Base

1. **AC-1 — Table `lease_parties`** : `id` ; `lease_id` et `contact_id`, clés étrangères `RESTRICT` ; `role`, `CHECK` sur
   `tenant` (cotitulaire), `spouse`, `guarantor`, `occupant`, comparé **en binaire** (`BINARY`), la collation ignorant la
   casse ; unique `(lease_id, contact_id)`. Aucune part, aucun montant. Pas de `created_at` : le remplacement en bloc (AC-4)
   la remettrait à neuf pour tous ; les dates se lisent à l'audit.
2. **AC-2 — Deux colonnes de `leases`** : `family_home` (booléen, faux par défaut) et `joint_liability` (booléen ou vide,
   vide = « non renseigné »). `previous_lease_id`, que le modèle place aussi ici, attend l'Epic 117.

### Serveur

3. **AC-3 — Lecture et écriture avec la fiche.** Le corps et la réponse du bail portent `parties` (`contactId`, `role` ;
   la réponse ajoute le nom et l'état d'archivage du contact), `familyHome`, `jointLiability`. Facultatifs à la création ;
   **obligatoires au `PUT`** (`jointLiability` peut valoir `null`, distinct de l'absence : `double_option`), pour qu'un appel ancien n'efface rien en silence. La
   **liste** `GET /leases` ne porte pas `parties` : le détail seul.
4. **AC-4 — Remplacement en bloc** sous le verrou de la fiche, dans la transaction de la mise à jour, avec le contrôle de
   version existant. Un `PUT` identique n'écrit rien (`is_no_op_change` compare aussi les personnes, sans l'ordre).
5. **AC-5 — Refus**, avec l'indice de la ligne en cause :
   - rôle hors de la liste, ou `parties`, `familyHome` ou `jointLiability` absent du `PUT` : `LEASE_FIELD_INVALID`, avec le
     champ (code de la 80-4b) ;
   - contact introuvable ou d'une autre société : `LEASE_PARTY_INVALID` ;
   - contact archivé **nouvellement ajouté** : `LEASE_PARTY_ARCHIVED` ; une personne déjà liée, archivée depuis, reste
     admise ;
   - deux fois le même contact : `LEASE_PARTY_DUPLICATE` ;
   - le destinataire de la fiche : `LEASE_PARTY_IS_TENANT` ;
   - plus de 20 personnes : `LEASE_PARTY_TOO_MANY`.

   Une contrainte de la base heurtée par une course (doublon, contact disparu) se traduit dans ces mêmes refus, jamais en
   500, comme `uq_lease_rents_lease_date` (`kesh-db/src/errors.rs`).
6. **AC-6 — Aucune facture ne change** : destinataire, QR-facture, PDF, rappels et rapprochement ne lisent pas ces
   personnes. Leur modification reste permise après des factures.
7. **AC-7 — Fiche archivée** : figée, personnes comprises (refus existant).
8. **AC-8 — Audit** : `lease.created` et `lease.updated` portent les personnes et les deux champs, avant et après. Pas
   d'action nouvelle.
9. **AC-9 — Sauvegarde, import, exports** : `lease_parties` se vide avant `leases`, se restaure après, et entre dans
   l'export global et les CSV. Une sauvegarde antérieure s'importe, table vide. Compteurs recomptés depuis la source.

### Écran

10. **AC-10 — Section « Personnes du bail »** de `LeaseForm.svelte` : une ligne par personne (contact, rôle, *Retirer*),
    un bouton *Ajouter une personne*, la phrase d'explication. Le locataire de la fiche s'y lit comme destinataire des
    factures. Un contact archivé porte la pastille « Archivé ». Refus du serveur affiché sur sa ligne.
11. **AC-11 — Aide-mémoire** : case « Logement de la famille » ; « Solidarité entre locataires » à trois valeurs (non
    renseigné, oui, non). Une phrase dit que Kesh n'en tire rien.
12. **AC-12 — Lecture seule** pour le rôle Consultation et pour une fiche archivée : *Ajouter une personne* et *Retirer* n'y sont
    pas montrés.

**Règles de la charte exercées** (§ 14), à vérifier en revue : FO2 (« (facultatif) », clé `common-optional`, au titre de la
section et à la solidarité), FO8 (`ContactPicker`, et la liste de choix commune pour le rôle), BO3, BO7 (gestes cachés, non
grisés), TA12 (`StatusBadge`), ME6, VO3. Un écart (revue P1) : `ContactPicker` ne
reçoit que l'`id`, si bien que ni l'erreur ni l'obligation d'une ligne ne sont reliées à son champ. C'est l'écart E-10 de la 80-1d,
déjà celui du champ *Locataire* ; le composant partagé n'est pas changé ici.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `leases-parties-title` | Personnes du bail | Personen des Mietvertrags | Persone del contratto | People on the lease |
| `leases-parties-hint` | Notez ici les cotitulaires, le conjoint et le garant ; la facture va au seul destinataire. | Erfassen Sie hier Mitmieter, Ehegatten und Bürgen; die Rechnung geht nur an den Empfänger. | Indicate qui i cointestatari, il coniuge e il garante; la fattura va al solo destinatario. | Record co-tenants, spouse and guarantor here; the invoice goes to its single recipient only. |
| `leases-party-role-tenant` | Cotitulaire | Mitmieter | Cointestatario | Co-tenant |
| `leases-party-role-spouse` | Conjoint ou partenaire | Ehegatte oder Partner | Coniuge o partner | Spouse or partner |
| `leases-party-role-guarantor` | Garant | Bürge | Garante | Guarantor |
| `leases-party-role-occupant` | Occupant | Bewohner | Occupante | Occupant |
| `leases-party-add` | Ajouter une personne | Person hinzufügen | Aggiungere una persona | Add a person |
| `leases-party-duplicate` | Cette personne figure déjà dans la liste. | Diese Person ist bereits aufgeführt. | Questa persona figura già nell’elenco. | This person is already listed. |
| `leases-party-is-tenant` | Cette personne est déjà le destinataire des factures. | Diese Person ist bereits die Empfängerin der Rechnungen. | Questa persona è già la destinataria delle fatture. | This person is already the invoice recipient. |
| `leases-party-invalid` | Ce contact n’existe pas dans cette société. | Dieser Kontakt existiert in dieser Firma nicht. | Questo contatto non esiste in questa società. | This contact does not exist in this company. |
| `leases-party-archived` | Ce contact est archivé : réactivez-le pour l’ajouter. | Dieser Kontakt ist archiviert: Reaktivieren Sie ihn, um ihn hinzuzufügen. | Questo contatto è archiviato: riattivatelo per aggiungerlo. | This contact is archived: reactivate it to add it. |
| `leases-party-too-many` | Une fiche admet 20 personnes au plus. | Ein Mietvertrag lässt höchstens 20 Personen zu. | Un contratto ammette al massimo 20 persone. | A lease allows 20 people at most. |
| `leases-party-recipient` | Destinataire des factures | Rechnungsempfänger | Destinatario delle fatture | Invoice recipient |
| `leases-party-contact` | Personne | Person | Persona | Person |
| `leases-party-role` | Rôle | Rolle | Ruolo | Role |
| `leases-party-remove` | Retirer | Entfernen | Rimuovere | Remove |
| `leases-family-home` | Logement de la famille | Familienwohnung | Abitazione familiare | Family home |
| `leases-joint-liability` | Solidarité entre locataires | Solidarhaftung der Mieter | Solidarietà tra inquilini | Joint liability of tenants |
| `leases-joint-liability-unknown` | Non renseigné | Nicht angegeben | Non indicato | Not specified |
| `leases-joint-liability-yes` | Oui | Ja | Sì | Yes |
| `leases-joint-liability-no` | Non | Nein | No | No |
| `leases-parties-memo` | Ces indications sont un aide-mémoire : Kesh n’en tire aucun calcul ni aucun envoi. | Diese Angaben dienen als Gedächtnisstütze: Kesh leitet daraus weder Berechnungen noch Versände ab. | Queste indicazioni sono un promemoria: Kesh non ne ricava alcun calcolo né invio. | These entries are a reminder: Kesh derives no calculation or mailing from them. |

La pastille réemploie `leases-state-archived`. Si une clé commune porte déjà « Retirer », « Oui » ou « Non », elle sert à la
place (T5).

## Tests et mutations

- **`kesh-db`**, `tests/leases_repository.rs` : `personnes_creees_et_relues`, `remplacement_en_bloc`,
  `put_identique_n_ecrit_rien`, `role_inconnu_refuse_par_la_base` (« Tenant » compris), `doublon_refuse_par_la_base`, `ordre_de_vidage`.
- **Concurrence** : `deux_modifications_des_personnes` — même version, un seul aboutit, la liste n'est jamais mêlée.
- **`kesh-api`**, `tests/leases_e2e.rs` : un test par refus de l'AC-5 ; `contact_archive_deja_lie_admis` ;
  `put_sans_parties_refuse`, `put_sans_joint_liability_refuse_et_null_admis` et
  `role_inconnu_refuse` (`LEASE_FIELD_INVALID`, champ nommé) ; `contact_d_une_autre_societe_refuse` ; `fiche_archivee_figee` ;
  `facture_inchangee_apres_ajout_d_un_cotitulaire` ; `audit_porte_les_personnes` ; `liste_sans_parties` ;
  `course_sur_un_doublon_refus_et_non_500`. Les tests existants du `PUT` reçoivent les trois champs.
- **Sauvegarde et exports** : aller et retour complet avec une fiche à trois personnes, et les trois états de
  `joint_liability` (vide compris) dans la sauvegarde et le CSV ; import d'une sauvegarde sans la
  table ; `export_ignore_les_personnes_d_une_autre_societe`, puisque la table n'a pas de `company_id` et se lit par ses baux.
- **Migration**, `tests/migrations_upgrade_path.rs` : montée sur une base peuplée de baux ; SQL de retour exécuté.
- **Vitest** : `LeaseForm.test.ts`, `lease-helpers.test.ts`. **Playwright** : `leases.spec.ts`, ajout, refus, retrait,
  lecture seule.

| Mutation | Test qui rougit |
|---|---|
| M1 : contrôle de société retiré | `contact_d_une_autre_societe_refuse` |
| M2 : personnes hors de `is_no_op_change` | un ajout seul de personne n'est plus écrit : `remplacement_en_bloc` |
| M3 : `parties` facultatif au `PUT` | `put_sans_parties_refuse` |
| M4 : `lease_parties` vidée après `leases` | `ordre_de_vidage` |
| M5 : contact archivé refusé même déjà lié | `contact_archive_deja_lie_admis` |
| M6 : export sans filtre de société | `export_ignore_les_personnes_d_une_autre_societe` |
| M7 : `jointLiability` absent lu comme `null` | `put_sans_joint_liability_refuse_et_null_admis` |

## Recette visuelle

Données inventées, hors du dépôt : section vide ; trois personnes ; refus sur une ligne ; contact archivé ; fiche archivée ;
rôle Consultation.

## Tâches

- [x] **T0** — Relire la 80-4b et la 80-4c livrées ; recompter tables et migrations.
- [x] **T1** — Tests rouges, corps des tests existants du `PUT` compris ; commit.
- [x] **T2 — Migration** et ses suites : en-tête (non breaking, `min_required` inchangé), SQL de retour, empreinte
  `migrations.sha384`, squash, `test_schema_guard.rs`, ligne d'audit et ses deux totaux (P5), sites positionnels (P6), DDL
  seul, rien au registre des rejeux (P7), aucune migration publiée touchée (P8). Commit.
- [x] **T3** — Dépôt, sauvegarde, import ; commit.
- [x] **T4** — Routes, refus, audit, exports, guide de l'API ; commit.
- [x] **T5** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [x] **T6 — Manuel** (`.tex` seulement). `factures-recurrentes.tex` : section de la fiche et `sec:bail-limites`, dont la
  règle `R582` se récrit. `exports-de-souverainete.tex` : `lease_parties.csv` dans la liste des baux.
  `administration/mise-a-jour-de-kesh.tex` : la migration (paragraphe, total recompté, retour) et le paragraphe « Les fiches
  de bail », où « Deux locataires d'un même bail… se saisissent comme un seul contact » devient faux. Règles visibles : qui se note ici et avec quel rôle ; la facture va au seul destinataire ; Kesh
  ne répartit pas le loyer ; un contact ne figure qu'une fois et n'est pas le destinataire ; 20 personnes au plus ; un
  contact archivé ne s'ajoute pas ; les deux aide-mémoire n'ont aucun effet ; une fiche archivée est figée ; Kesh n'écrit
  à aucune de ces personnes ; le paiement d'un cotitulaire n'est pas reconnu par son nom ; pour voir deux noms sur la
  facture, créer un contact « A et B », puisqu'elle n'en imprime qu'un.
- [x] **T7** — Mutations, recette visuelle.
- [ ] **T8** — Gate complet (`kesh-db`), E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Angles morts assumés** : pas d'historique des entrées et sorties de cotitulaires (l'audit garde l'avant et l'après) ;
  une personne à deux rôles n'en porte qu'un ; aucun contrôle de cohérence entre « logement de la famille » et la présence
  d'un conjoint ; tant qu'une erreur s'affiche sous un contact (*Personne* ou *Locataire*), un clic dans le champ n'ouvre pas la
  liste, une frappe ou une flèche l'ouvre ; *Ajouter une personne* pose le focus sur le contact neuf, ce qui déplie sa liste
  par-dessus le bouton et les aide-mémoire, jusqu'à un choix, Échap ou la sortie du champ ; *Retirer* porte le focus à
  *Ajouter une personne*, sous la dernière ligne : qui retire plusieurs personnes d'une longue liste doit remonter.
- **Données personnelles** : un garant devient un contact de la société et figure dans les exports, comme tout contact.
- **Périmètre exclu** : impression de plusieurs noms (D2), reconnaissance du payeur par ces personnes (Q6), part de
  loyer, garantie de loyer, changement de locataire (Epic 117), création d'un contact depuis la fiche.

### Écarts entre l'epic et le code

1. Le modèle nomme le rôle `tenant` pour un cotitulaire, alors que le destinataire est aussi « locataire » : le refus
   `LEASE_PARTY_IS_TENANT` et les libellés lèvent la confusion.
2. Le PDF pourrait imprimer plusieurs noms sans refonte ; la QR-facture, non. La décision est d'en garder un seul.
3. Le modèle ajoute trois colonnes à `leases` ; la troisième, `previous_lease_id`, va à l'Epic 117, qui la lit.

## Questions au Project Lead (numéros de l'epic)

Tranchée le 2026-12-26 : **Q5**, un seul nom sur la facture. Ouverte, sans effet sur cette fiche :

- **Q6** — Reconnaître au rapprochement le nom d'un cotitulaire ou du conjoint ? **Recommandation : oui, à l'Epic 117**,
  par une issue à part. D'ici là, le numéro de la facture dans la communication (116-5) suffit à la désigner.

Ouverte, posée au Project Lead le 2026-12-27 :

- **Réactiver un contact** — Des textes conseillent « réactivez-le », or ni l'écran ni l'API ne réactivent un contact. Faut-il un
  bouton *Réactiver*, ou corriger les textes ? Rien n'est changé d'ici là. Sites : `leases-party-archived` et
  `error-lease-tenant-archived` dans les quatre langues, leurs replis de `kesh-api/src/errors.rs`, R526 au manuel. Deux
  sites de plus, hors de cette story : R2052 (préparation du lot) et `error-contact-archived` (envoi d'une facture par e-mail).

## Notes de version

- La fiche de bail note les cotitulaires, le conjoint, le garant et les occupants, le logement de la famille et la
  solidarité. La facture garde un seul destinataire.
- ⚠️ Une migration : sauvegarde complète avant la mise à jour.

## Change Log

- 2026-12-26 — Fiche rédigée.
- 2026-12-26 — **Réponse du Project Lead** : Q5, un seul nom sur la facture.
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e116/validation-116-1-2a-3-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 1,
  LOW 6, aucun réfuté, tous corrigés. **MEDIUM** : M1, trois passages de manuel ajoutés (exports, migration, fiches de
  bail). **LOW** : comparaison binaire du rôle (L1) ; libellés manquants (L2) ; `previous_lease_id` (L3) ; liste sans
  `parties`, tests du `PUT` (L4) ; trois états de la solidarité (L5) ; contraintes traduites en refus (L6). Après la passe :
  12 critères, 9 tâches (T0 à T8), 5 mutations.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-2a-3-p2.md`).
  CRITICAL 0, HIGH 0, MEDIUM 0, LOW 3, aucun réfuté, tous corrigés : rôle inconnu et champs absents (L1) ; `created_at`
  retiré (L2) ; isolation à l'export, M6 (L3). Release 0.31.0. Après la passe : 12 critères, 9 tâches (T0 à T8), 6 mutations.
- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-2a-3-p3.md`). CRITICAL 0,
  HIGH 0, MEDIUM 0, LOW 3, prémisses relues au code, aucun réfuté, tous corrigés : absence et `null` distingués, M7 (L1) ; règles
  de la charte nommées, pastille commune (L2) ; italien (L3). **Validation terminée** : passe sans finding au-dessus de LOW.
  Après la passe : 12 critères, 9 tâches (T0 à T8), 7 mutations.
- 2026-12-27 — **Développement** (Opus 5.6), sur `7e04451b4`. État de départ recompté (T0) : 115 migrations, 57 tables à
  l'export ; `lease_rents` s'appelle désormais `lease_amounts`. À l'arrivée : 116 migrations, 58 tables. La T1 n'a pas eu
  son commit à part : le code et ses tests ont été écrits ensemble, le rouge se prouve par les mutations M1 à M7.
- 2026-12-27 — **Revue de code, passe 1** (complète, contexte frais, Sonnet, sur `e1d546b6c` ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-3-p1.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 6, aucun réfuté, traités en un lot : changement de rôle
  seul éprouvé, mutation M8 (L1) ; écart E-10 déclaré (L2) ; focus après *Ajouter* et *Retirer* (L3) ; angle mort d'`openOnFocus`
  (L4) ; phrase d'introduction du manuel (L5) ; art. 266m et 266n CO, R2172, devenue R2197 à la réunion du même jour (L6). Contrôles
  ciblés : `fmt`, clippy de `kesh-db`, `leases_repository` 31/31, `textes_coherents` 81/81, `le_manuel`, `check`, lint i18n, Vitest
  11 344/11 344, `build`, E2E `leases` 20/20, manuel compilé ; M8 (comparaison par contact seul) fait rougir `remplacement_en_bloc`.
  Suite : passe ciblée sur cette remédiation.
- 2026-12-27 — **Revue de code, passe 2** (ciblée, contexte frais, Opus 5.6, sur `e1d546b6c..5e36cc163` ; rapport hors dépôt,
  `kesh-gate-logs/e116/revue-116-3-p2.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 3 ; **revue terminée**. Tendance : 0/0/0/6,
  0/0/0/3. Corrigés à la réunion : liste dépliée par *Ajouter* (L1) et focus après *Retirer* (L3), en angles morts ; recours au
  juge de l'art. 266m al. 2 CO au manuel (L2).
- 2026-12-27 — **Réunion avec la 80-5c** (`6ad5d4eb3`) sur cette branche. Les deux stories avaient pris les mêmes numéros de
  règle : ceux de la 116-3, R2160 à R2172, deviennent R2185 à R2197, dans le même ordre. `ContactPicker` garde `openOnFocus`
  et `disabled`. Compteurs relevés par leur garde : `sitesTotal` 6234, candidates 281, `conforme` 255.
  Contrôles joués sur l'arbre réuni : `fmt` ; clippy du workspace ; nextest ciblé 673/673 (binaires touchés par la 116-3, gardes,
  `kesh-i18n`) ; `check`, lint i18n, `build`, Vitest 11 427/11 427 ; E2E ciblé 93/93 (`leases`, `leases-menu`, `leases-month`,
  `invoices`, `sidebar-navigation`) ; les deux manuels composés hors du dépôt. Gate complet et E2E complet non joués.

## Dev Agent Record

### Agent Model Used

Opus 5.6

### Debug Log References

- Journaux et captures hors dépôt : `kesh-gate-logs/e116/116-3/`.
- **Tourné sur l'arbre livré** : `fmt`, `clippy --workspace --all-targets` ; nextest ciblé 1504/1504 (unitaires de `kesh-db` et
  `kesh-i18n`, unitaires des exports, des refus et de la sauvegarde de `kesh-api`, binaires touchés et gardes) ; frontend `check`,
  `lint-i18n-ownership`, `build`, Vitest 11 343/11 343 ; E2E ciblé 56/56 (`leases`, `invoices`, `supplier-invoices`) ; les deux
  manuels compilés hors du dépôt. **Gate complet et E2E complet non lancés** : T8, à l'orchestrateur, après la revue.
- **Premier passage** : quatre rouges, tous corrigés. Un point-virgule dans un commentaire de colonne, où la garde des absences
  admises coupe le SQL ; un tri dans le test de montée ; deux corps de `PUT` sans les trois champs.
- **Mutations M1 à M7** : chacune fait rougir le test que la fiche nomme ; source restaurée, `git diff` vide.
- **Recette visuelle** : huit captures (section vide, trois personnes, liste dépliée, refus sur la ligne, contact archivé, écran étroit,
  fiche archivée, Consultation). Elle a montré un défaut que les tests ne voyaient pas : le focus posé sur le champ refusé
  ouvrait la liste des contacts, qui couvrait le message. `ContactPicker` reçoit `openOnFocus`, faux tant que le champ porte une
  erreur ; le champ *Locataire* en profite aussi.

### Completion Notes List

- **Migration** `20261227000002_lease_parties`, non breaking, structure seule. Le SQL de retour de son en-tête est exécuté
  par le test de montée, qui le relit dans le fichier.
- **Refus** : les cinq `LEASE_PARTY_*` et `LEASE_FIELD_INVALID` portent `partyIndex`, sauf `LEASE_PARTY_TOO_MANY`
  (`{ field: "parties" }`). Deux messages ajoutés à la table des textes, parce que le message commun « sort de ses bornes »
  serait faux : `error-lease-field-missing` et `error-lease-party-role-invalid`. Deux noms accessibles
  ajoutés, `leases-party-contact-aria` et `leases-party-remove-aria`.
- **Ordre des refus** : nombre, puis ligne par ligne, destinataire, doublon, contact inconnu ou archivé ; au `PUT`, les
  champs absents avant les règles de la fiche.
- **Écran** : des lignes de champs et non un tableau, dont le défilement couperait la liste de `ContactPicker`. Au rang 20,
  *Ajouter une personne* est désactivé, comme *Ajouter une ligne* du loyer à 120.
- `ContactPicker`, composant partagé : `openOnFocus` (vrai par défaut) ; le type de `selected` se réduit à l'identifiant et au nom, qu'il lit seuls.
- **« réactivez-le »** : texte de la fiche gardé, voir les questions au Project Lead ; R2195 conseille « choisissez un contact actif ».

### File List

- `crates/kesh-db/migrations/20261227000002_lease_parties.sql` (nouveau), `migrations.sha384`, `test-schema/0001_schema_squash.sql`
- `crates/kesh-db/src/` : `backup.rs`, `errors.rs`, `entities/lease.rs`, `repositories/leases.rs`
- `crates/kesh-db/tests/` : `leases_repository.rs`, `lease_invoices_repository.rs`, `migrations_upgrade_path.rs`
- `crates/kesh-api/src/` : `errors.rs`, `routes/leases.rs`, `exports/global.rs`, `exports/csv_tables.rs`, `pre_upgrade_backup/tests.rs`
- `crates/kesh-api/tests/` : `leases_e2e.rs`, `lease_invoices_e2e.rs`, `common/loyers.rs`, `admin_full_export_e2e.rs`,
  `admin_full_import_e2e.rs`, `exports_global_e2e.rs`, `onboarding_audit_e2e.rs`, `textes_coherents.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/leases/` : `leases.types.ts`, `lease-helpers.ts`, `LeaseForm.svelte` et leurs tests ;
  `frontend/src/lib/components/invoices/ContactPicker.svelte`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts` ;
  `frontend/src/routes/(app)/leases/[id]/lease-detail-page.test.ts` ; `frontend/tests/e2e/leases.spec.ts`
- `docs/api-external.md`, `docs/migrations-idempotence-audit.md`
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`, `exports-de-souverainete.tex`,
  `administration/mise-a-jour-de-kesh.tex`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
