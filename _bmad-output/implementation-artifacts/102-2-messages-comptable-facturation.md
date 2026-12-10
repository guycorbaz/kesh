# Story 102.2 : six messages qui renvoient un Comptable à une page qu'il ne peut pas ouvrir (#1924)

Status: ready-for-dev

*Epic 102 (correctifs v0.26.1), deuxième story ; issue [#1924](https://github.com/guycorbaz/kesh/issues/1924), **P3**, milestone v0.26.1. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-2-messages-comptable-facturation`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration, textes seuls.** Validation à lancer par l'orchestrateur.*

## Story

En tant que Comptable à qui Kesh refuse un règlement ou une émission faute de compte désigné,
je veux que le message me dise de m'adresser à un administrateur, et non de « choisir un compte » dans une page qui m'est fermée,
afin de savoir qui peut lever le blocage.

## Le défaut, au code (lu à `9eba79416`)

1. **Les six messages.** `crates/kesh-api/src/errors.rs` : `DbError::RoundingAccountNotConfigured { context }` (l. 7130-7148) rend `ROUNDING_ACCOUNT_NOT_CONFIGURED` (400) avec deux clés selon le contexte — `error-rounding-account-not-configured` (paiement, repli l. 7135-7136) et `error-rounding-account-not-configured-issuance` (émission, l. 7139-7140) — ; `DbError::WriteOffAccountNotConfigured { nature }` (l. 7150-7172) rend `WRITE_OFF_ACCOUNT_NOT_CONFIGURED` (400) avec quatre clés : `…-discount` (l. 7154), `…-bank-fees` (l. 7158), `…-bad-debt` (l. 7162), `…-rounding` (l. 7166). Les six textes disent « choisissez-en un dans Administration → Facturation » (catalogues `crates/kesh-i18n/locales/{fr,en,de,it}-CH/messages.ftl`, **l. 397-402 dans chacun**).
2. **Qui les reçoit.** Les routes qui les produisent sont de rôle **Comptable** et plus (règlement d'une facture, solde du reste, rapprochement, émission de pièce) ; la page *Administration → Facturation* est dans le menu `adminOnly` (`frontend/src/routes/(app)/+layout.svelte:194`, `nav-invoicing` → `/settings/invoicing`). Le Comptable lit un ordre qu'il ne peut pas exécuter.
3. **Un des six est aussi un repli du frontend.** `frontend/src/lib/features/reconciliation/failed-proposal-label.ts:541-546` : `ROUNDING_ACCOUNT_NOT_CONFIGURED` → `i18nMsg('error-rounding-account-not-configured', "Ce paiement solde la facture au centime, … choisissez-en un dans Administration → Facturation.")` : même texte en repli, à aligner (la garde G9 de `crates/kesh-api/tests/textes_coherents.rs:827-839` tient les replis **Rust** égaux au catalogue fr-CH ; les replis Svelte sont tenus par les tests `i18n-repli-*` du frontend).
4. **Le modèle existe déjà**, trois fois : la 90-3 (#1876) pour les frais de rappel (`error-dunning-fee-account-not-configured` : « … : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs. », fr/de/it/en) ; `reconciliation-failed-group-rounding-not-configured` (fr : « … : un administrateur doit en choisir un dans Administration → Facturation. ») ; `invoices-write-off-missing-nature-account` (« … : demandez à un administrateur de le choisir dans Administration → Facturation. »), que le dialogue *Solder le reste* affiche (`WriteOffDialog.svelte:184-198`). **DRY** : les six reprennent la construction « un administrateur doit en désigner un dans … », avec ses traductions déjà relues (`Ein Administrator muss …`, `un amministratore deve …`, `an administrator must …`).

## Textes retenus (proposition ; Q2 de l'epic)

Une construction commune, le reste de chaque phrase **inchangé**. Seule la fin change : « choisissez-en un dans » → « un administrateur doit en désigner un dans » ; la section « Solde du reste » reste citée.

| Clé | fr-CH (retenu) |
|---|---|
| `error-rounding-account-not-configured` | Ce paiement solde la facture au centime, mais aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation. |
| `error-rounding-account-not-configured-issuance` | Le total de cette pièce est arrondi à 5 centimes, mais aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation. |
| `error-write-off-account-not-configured-discount` | Aucun compte d'escompte utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation, section Solde du reste. |
| `…-bank-fees` | Aucun compte de frais bancaires utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation, section Solde du reste. |
| `…-bad-debt` | Aucun compte de pertes sur créances utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation, section Solde du reste. |
| `…-rounding` | Aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation. |

**de-CH, it-CH, en-CH** : même fin, reprise des catalogues voisins — de : « …: Ein Administrator muss eines unter Administration → Fakturierung festlegen. » (+ « , Abschnitt Restbetrag ausbuchen » pour les trois natures) ; it : « …: un amministratore deve designarne uno in Amministrazione → Fatturazione. » (+ « , sezione Saldo del residuo ») ; en : « …: an administrator must designate one in Administration → Invoicing. » (+ « , section Writing off the remainder »). Le genre suit le mot du compte (« Skontokonto », « Konto » : *eines*) ; le dev relit chaque phrase avec le catalogue voisin, ne traduit pas de tête.

**Le substring « Administration → Facturation » est conservé** : `invoice_echeancier_e2e.rs:1316` (`.contains("Administration → Facturation")`) reste vert.

## Critères d'acceptation

1. **Six clés × quatre locales** : chaque texte nomme l'**administrateur** (fr « administrateur », de « Administrator », it « amministratore », en « administrator ») **et** garde le nom de la page ; plus aucun des six ne dit à l'utilisateur de choisir lui-même.
2. **Replis alignés** : les six replis Rust d'`errors.rs` égalent le fr-CH (G9 reste verte) ; le repli du frontend (`failed-proposal-label.ts:545`) égale le fr-CH.
3. **Rien d'autre ne change** : codes (`ROUNDING_ACCOUNT_NOT_CONFIGURED`, `WRITE_OFF_ACCOUNT_NOT_CONFIGURED`), statuts, `details`, ordre des refus, clés (aucune clé neuve, aucune supprimée : `sitesTotal` de `i18n-keys.test.ts` **inchangé**, à recompter par une garde lancée).
4. **Manuel** (T4) : la règle visible « ce refus se lève par l'administrateur » est écrite.

## Tâches

- [ ] **T0 — Recontrôles** : relire les lignes citées sur la tête de la branche ; refaire `git grep -n "choisissez-en un dans Administration"` sur tout le dépôt (code, catalogues, manuels `.tex`, **PDF aplatis** : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : au 2026-12-10, les seuls sites sont les six clés (4 catalogues, `errors.rs`, `failed-proposal-label.ts:545`) ; écrire au Dev Agent Record tout site neuf (`grep` de la **valeur** de la phrase, pas de sa forme).
- [ ] **T1 — Test rouge d'abord** (commit « test rouge », `refs #1924`) : dans `crates/kesh-api/tests/textes_coherents.rs`, une garde à **liste close** des six clés : pour chacune des quatre locales, la valeur contient le mot de l'administrateur de sa langue **et** le nom de la page de sa langue ; **rouge aujourd'hui** (aucune ne contient le mot). Le test relit les catalogues comme G9 (même extracteur de clés). Un test de la route : `invoice_echeancier_e2e.rs:1316` ajoute `.contains("administrateur")` (rouge aujourd'hui).
- [ ] **T2 — Textes** : les 24 valeurs (6 × 4), puis les six replis Rust et le repli du frontend ; un seul commit par couche (catalogues, `errors.rs`, frontend), `refs #1924`.
- [ ] **T3 — Mutations** : **M1** remettre « choisissez-en un dans » dans une seule locale (de-CH, par exemple) → la garde de T1 rougit ; **M2** retirer le nom de la page d'un texte → rouge ; **M3** décaler un repli Rust d'un mot → G9 rouge ; **M4** décaler le repli de `failed-proposal-label.ts` → le test du frontend qui tient les replis rouge **si** un tel test existe pour cette clé (sinon le dire : angle mort à déclarer, et ajouter l'assertion sur le texte dans `failed-proposal-label.test.ts`, qui n'asserte aujourd'hui que la clé, l. 515). Restauration `git checkout -- <fichier>` puis `touch`.
- [ ] **T4 — Manuel** (« toute règle visible s'écrit au manuel ») : `docs/manual/fr/chapitres/utilisateur/facturation.tex` — les lignes de refus de l'arrondi (R274, l. ~806 : « faites désigner ce compte ») disent déjà le recours ; **ajouter** au même tableau (et à *Solder le reste*, l. ~843-860) que le message nomme l'administrateur, et que **seul l'Administrateur** ouvre *Administration → Facturation*, un Comptable le lui demande. Un `% R` neuf (dernier du manuel au 2026-12-10 : R468). Vérifier le manuel **PDF compris**. Pas de PDF commité.
- [ ] **T5 — Gate ciblé** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(textes_coherents) | binary(invoice_echeancier_e2e)'` ; frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` (voie frontend) ; gate complet et E2E complet à l'orchestrateur (voie rapide de la v0.26.1).
- [ ] **T6 — Recette visuelle** : le message paraît à l'écran dans le dialogue *Solder le reste* (toast ou bandeau d'erreur) et dans la liste des propositions de rapprochement ; **captures** de chacun, hors dépôt (`kesh-gate-logs/e102/`), thème clair, base de démonstration : un Comptable règle une facture dont le compte d'arrondi n'est pas désigné (état préparé sur base de gate, **jamais sur le NAS**).

## Dette non retenue (à ouvrir en issues par l'orchestrateur, une par problème, après recherche de doublons ; rien n'est élargi dans cette story)

D'autres messages envoient aussi à *Administration → Facturation* sans nommer l'administrateur, et peuvent atteindre un Comptable (lu au catalogue fr-CH, 2026-12-10) : `error-default-invoice-accounts-unavailable`, `error-invoice-below-minimum`, `error-bank-account-ledger-is-receivable` / `…-payable`, `invoice-settings-required`, `invoice-error-configuration-required`, `vat-purchase-config-required` (et son repli `VatPurchaseAssistant.svelte:268`), `invoice-default-revenue-account-unusable`. Certains parlent d'un geste de l'administrateur qui configure (écrans d'assistant, onboarding : admin), d'autres non ; **non triés ici**. Une recherche `gh issue list --state all --search` sur les mots du titre n'a trouvé que #1924 elle-même (2026-12-10).

## Version, migration, contrat de l'API

- **Migration : aucune.** Release `c`. **Contrat** : les **textes** des messages d'erreur changent ; les codes et les formes ne changent pas. À dire aux notes de version.

## Modules (règle de splitting)

`kesh-i18n` (catalogues), `kesh-api` (replis d'`errors.rs`), frontend (un repli) : trois modules, textes seuls ; sous la barre des cinq.

## Notes de version

*Corrigé* : les six messages qui disaient à un Comptable de « choisir un compte dans Administration → Facturation » (comptes d'arrondi, d'escompte, de frais bancaires et de pertes sur créances) disent désormais qu'un administrateur doit le désigner. *(refs #1924)*

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur.
