# Story 102.2 : six messages qui renvoient un Comptable à une page qu'il ne peut pas ouvrir (#1924)

Status: done

*Epic 102 (correctifs v0.26.1), deuxième story ; issue [#1924](https://github.com/guycorbaz/kesh/issues/1924), **P3**, milestone v0.26.1. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-2-messages-comptable-facturation`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration, textes seuls.** Validation à lancer par l'orchestrateur.*

## Story

En tant que Comptable à qui Kesh refuse un règlement ou une émission faute de compte désigné,
je veux que le message me dise de m'adresser à un administrateur, et non de « choisir un compte » dans une page qui m'est fermée,
afin de savoir qui peut lever le blocage.

## Le défaut, au code (lu à `9eba79416`)

1. **Les six messages.** `crates/kesh-api/src/errors.rs` : `DbError::RoundingAccountNotConfigured { context }` (l. 7130-7148) rend `ROUNDING_ACCOUNT_NOT_CONFIGURED` (400) avec deux clés selon le contexte — `error-rounding-account-not-configured` (paiement, repli l. 7135-7136) et `error-rounding-account-not-configured-issuance` (émission, l. 7139-7140) — ; `DbError::WriteOffAccountNotConfigured { nature }` (l. 7150-7172) rend `WRITE_OFF_ACCOUNT_NOT_CONFIGURED` (400) avec quatre clés : `…-discount` (l. 7154), `…-bank-fees` (l. 7158), `…-bad-debt` (l. 7162), `…-rounding` (l. 7166). Les six textes disent « choisissez-en un dans Administration → Facturation » (catalogues `crates/kesh-i18n/locales/{fr,en,de,it}-CH/messages.ftl`, **l. 397-402 dans chacun**).
2. **Qui les reçoit.** Les routes qui les produisent sont de rôle **Comptable** et plus (règlement d'une facture, solde du reste, rapprochement, émission de pièce) ; la page *Administration → Facturation* est dans le menu `adminOnly` (`frontend/src/routes/(app)/+layout.svelte:194`, `nav-invoicing` → `/settings/invoicing`). Le Comptable lit un ordre qu'il ne peut pas exécuter.
3. **Un des six est aussi un repli du frontend.** `frontend/src/lib/features/reconciliation/failed-proposal-label.ts:541-546` : `ROUNDING_ACCOUNT_NOT_CONFIGURED` → `i18nMsg('error-rounding-account-not-configured', "Ce paiement solde la facture au centime, … choisissez-en un dans Administration → Facturation.")` : même texte en repli, à aligner (la garde G9 de `crates/kesh-api/tests/textes_coherents.rs:826-870`, `les_replis_rust_suivent_le_catalogue`, est une **table fermée** de clés par fichier : **aucune** des six clés n'y figure aujourd'hui, `grep -cF "error-rounding-account-not-configured"` et `grep -cF "error-write-off-account-not-configured"` rendent 0 ; elle ne tient donc **pas** ces six replis Rust égaux au catalogue fr-CH tant que T1 ne les y inscrit pas (revue P1, H1). Aucune garde frontend ne tient le repli Svelte pour cette clé : `i18n-un-repli-par-cle.test.ts` ne compare que les replis entre eux).
4. **Le modèle existe déjà**, trois fois : la 90-3 (#1876) pour les frais de rappel (`error-dunning-fee-account-not-configured` : « … : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs. », fr/de/it/en) ; `reconciliation-failed-group-rounding-not-configured` (fr : « … : un administrateur doit en choisir un dans Administration → Facturation. ») ; `invoices-write-off-missing-nature-account` (« … : demandez à un administrateur de le choisir dans Administration → Facturation. »), que le dialogue *Solder le reste* affiche (`WriteOffDialog.svelte:184-198`). **DRY** : les six reprennent la construction « un administrateur doit en désigner un dans … », avec ses traductions déjà relues (`un amministratore deve …`, `an administrator must …`). **de-CH (revue P1, L1)** : forme « Eine Administratorin oder ein Administrator muss … », celle des lignes 395-396 du catalogue, qui renvoient à la même page *Administration → Fakturierung* ; la forme « Ein Administrator muss … » (l. 404, 1851) n'est pas reprise. **Nuance (L3)** : `reconciliation-failed-group-rounding-not-configured` dit « en **choisir** un », non « en désigner un » ; la construction commune est celle de la 90-3 (« désigner »), un choix et non une reprise mot pour mot.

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

**de-CH, it-CH, en-CH** : même fin, reprise des catalogues voisins — de : « …: Eine Administratorin oder ein Administrator muss eines unter Administration → Fakturierung festlegen. » (+ « , Abschnitt Restbetrag ausbuchen » pour les trois natures) ; it : « …: un amministratore deve designarne uno in Amministrazione → Fatturazione. » (+ « , sezione Saldo del residuo ») ; en : « …: an administrator must designate one in Administration → Invoicing. » (+ « , section Writing off the remainder »). Le genre suit le mot du compte (« Skontokonto », « Konto » : *eines*) ; le dev relit chaque phrase avec le catalogue voisin, ne traduit pas de tête.

**Le substring « Administration → Facturation » est conservé** : `invoice_echeancier_e2e.rs:1316` (`.contains("Administration → Facturation")`) reste vert.

## Critères d'acceptation

1. **Six clés × quatre locales** : chaque texte nomme l'**administrateur** (fr « administrateur », de « Administrator » (qui couvre « Administratorin oder … Administrator »), it « amministratore », en « administrator ») **et** garde le nom de la page ; plus aucun des six ne dit à l'utilisateur de choisir lui-même.
2. **Replis alignés** : les six replis Rust d'`errors.rs` égalent le fr-CH, **preuve : les six clés inscrites à la table de G9** (T1), G9 verte ; le repli du frontend (`failed-proposal-label.ts:545`) égale le fr-CH.
3. **Rien d'autre ne change** : codes (`ROUNDING_ACCOUNT_NOT_CONFIGURED`, `WRITE_OFF_ACCOUNT_NOT_CONFIGURED`), statuts, `details`, ordre des refus, clés (aucune clé neuve, aucune supprimée : `sitesTotal` de `i18n-keys.test.ts` **inchangé**, à recompter par une garde lancée).
4. **Manuel** (T4) : la règle visible « ce refus se lève par l'administrateur » est écrite.

## Tâches

- [x] **T0 — Recontrôles** : relire les lignes citées sur la tête de la branche ; refaire `git grep -n "choisissez-en un dans Administration"` sur tout le dépôt (code, catalogues, manuels `.tex`, **PDF aplatis** : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : au 2026-12-10, les seuls sites sont les six clés (4 catalogues, `errors.rs`, `failed-proposal-label.ts:545`) ; écrire au Dev Agent Record tout site neuf (`grep` de la **valeur** de la phrase, pas de sa forme).
- [x] **T1 — Test rouge d'abord** (commit « test rouge », `refs #1924`) : dans `crates/kesh-api/tests/textes_coherents.rs`, une garde à **liste close** des six clés : pour chacune des quatre locales, la valeur contient le mot de l'administrateur de sa langue **et** le nom de la page de sa langue, **et ne contient plus la forme impérative ancienne** (liste close par locale : `choisissez-en`, `Wählen Sie`, `sceglierne` / `sceglietene`, `choose one` ; revue P2, L3) ; **rouge aujourd'hui** (aucune ne contient le mot). Le test relit les catalogues comme G9 (même extracteur de clés). **G9 (revue P1, H1)** : ajouter les six clés à l'entrée `crates/kesh-api/src/errors.rs` de la table de `les_replis_rust_suivent_le_catalogue` (`:879`), `(clé, 1, &[])` chacune ; **lancer d'abord** le test pour constater que les six replis **actuels** égalent bien le fr-CH (lu : `errors.rs:7136`, `:7140`, `:7155`, `:7159`, `:7163`, `:7167` contre `messages.ftl:397-402`), puis les textes neufs gardent l'égalité. Un test de la route : `invoice_echeancier_e2e.rs:1316` ajoute `.contains("administrateur")` (rouge aujourd'hui) ; **il ne voit que le fr-CH** (locale du serveur de test, L4) : les trois autres locales ne sont tenues que par la garde du catalogue, la route n'est pas testée en quatre langues.
- [x] **T2 — Textes** : les 24 valeurs (6 × 4), puis les six replis Rust et le repli du frontend ; un seul commit par couche (catalogues, `errors.rs`, frontend), `refs #1924`.
- [x] **T3 — Mutations** : **M1** remettre « choisissez-en un dans » dans une seule locale (de-CH, par exemple) → la garde de T1 rougit, y compris si un mot de l'administrateur reste dans la phrase (absence de la forme impérative) ; **M2** retirer le nom de la page d'un texte → rouge ; **M3** décaler un repli Rust d'un mot → G9 rouge, **seulement une fois les six clés inscrites à sa table** (T1) ; sans cette inscription M3 survivrait ; **M4** décaler le repli de `failed-proposal-label.ts` → le test du frontend qui tient les replis rouge **si** un tel test existe pour cette clé (sinon le dire : angle mort à déclarer, et ajouter l'assertion sur le texte dans `failed-proposal-label.test.ts`, qui n'asserte aujourd'hui que la clé, l. 515). Restauration `git checkout -- <fichier>` puis `touch`. **Fichiers touchés, tous déclarés à l'epic** (revue P2, L1) : `crates/kesh-api/tests/textes_coherents.rs` (table de G9 ; `epic/70` y ajoute trois clés `error-product-price-*` et `epic/80` environ 60 lignes, au même endroit : le second arrivé résout en gardant les deux côtés), `invoice_echeancier_e2e.rs:1316`, `failed-proposal-label.test.ts`.
- [x] **T4 — Manuel** (« toute règle visible s'écrit au manuel ») : `docs/manual/fr/chapitres/utilisateur/facturation.tex` — les lignes de refus de l'arrondi (R274, l. ~806 : « faites désigner ce compte ») disent déjà le recours ; **ajouter** au même tableau, à la règle de l'émission (`facturation.tex:299`, R082 : « Sans compte de différences d'arrondi, une facture au total pas déjà rond ne se valide pas » : c'est là que le Comptable reçoit le message `…-issuance`, L2) et à *Solder le reste* (l. ~843-860) que le message nomme l'administrateur, et que **seul l'Administrateur** ouvre *Administration → Facturation*, un Comptable le lui demande. Les marqueurs `% R` viennent du bloc **R1200 à R1219** réservé à l'Epic 102 (décision de l'orchestrateur) : R1205 à R1209 pour la 102-2 (102-1 de R1200, 102-3 de R1210). Vérifier le manuel **PDF compris**. Pas de PDF commité.
- [x] **T5 — Gate ciblé** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(textes_coherents) | binary(invoice_echeancier_e2e)'` ; frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` (voie frontend) ; gate complet et E2E complet à l'orchestrateur (voie rapide de la v0.26.1).
- [x] **T6 — Recette visuelle** (revue P1, M1 : `WriteOffDialog.svelte` calcule `missing` (`:86`) et **bloque** l'envoi quand le compte de la nature n'est pas désigné (`:113`, bouton désactivé `:236`), affichant son **propre** message (`invoices-write-off-missing-nature-account`, `…-missing-rounding-account`, `:179-198`) : un compte non désigné ne produit donc jamais le message du serveur dans ce dialogue). Captures hors dépôt (`kesh-gate-logs/e102/`), thème clair, base de démonstration, **jamais sur le NAS**, deux états distincts : **(a) *Solder le reste*** : un compte de la nature (par exemple l'escompte) **désigné puis désactivé** (désigné mais inutilisable) ; le Comptable envoie, capture du message du serveur (`WRITE_OFF_ACCOUNT_NOT_CONFIGURED`) ; **(b) règlement et rapprochement** : le compte d'arrondi **non désigné**, captures du dialogue de règlement d'une facture au centime et de la liste des propositions de rapprochement. Si un état n'est pas atteignable dans l'interface, le dev le dit au Dev Agent Record.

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

Opus 5.5 (workflow `bmad-dev-story`, 2026-12-10).

### Debug Log References

`kesh-gate-logs/e102/102-2/` : `mutations.log` (M1 à M4), `unit.log` (Vitest complet), `build-api.log`, `build-front.log`, `backend.log`, `captures/`.

### Completion Notes List

- **T0** : `git grep` de la valeur « choisissez-en un dans Administration » : seuls sites, les six clés (catalogue fr-CH, `errors.rs` x6, `failed-proposal-label.ts:545`) ; aucun dans les manuels `.tex` ni dans le texte aplati des PDF (`pdftotext | tr`) ; aucun site neuf. Les `choisissez-en un autre` des PDF sont d'autres phrases. Les clés voisines (`invoices-write-off-missing-*`, `reconciliation-failed-group-rounding-not-configured`) nomment déjà l'administrateur.
- **T1** : test rouge commité d'abord (`626a5cb37`) : garde `les_six_refus_de_compte_non_designe_renvoient_a_l_administrateur` rouge (« le mot administrateur manque »), six clés inscrites à G9 (verte avant la correction : les six replis égalaient bien le fr-CH), `.contains("administrateur")` ajouté à `invoice_echeancier_e2e.rs`, assertion du repli du frontend (`valeurFr`).
- **T2** : 24 valeurs (catalogues), six replis `errors.rs`, repli frontend ; un commit par couche. de-CH : « Eine Administratorin oder ein Administrator muss eines unter … festlegen » ; pour les trois natures, la section précède le verbe (« …, Abschnitt Restbetrag ausbuchen, festlegen »). Aucune clé neuve ni supprimée.
- **T3** : M1 (de-CH, impératif remis, mot Administrator gardé), M2 (en-CH, nom de page retiré), M3 (`errors.rs`, repli décalé d'un mot, G9), M4 (`failed-proposal-label.ts`, Vitest) : les quatre rouges ; fichiers restaurés par `git checkout --` puis `touch`, `git status` vide ensuite.
- **T4** : `facturation.tex` (R1205 émission, R1206 règlement, R1207/R1208 *Solder le reste*) et `reconciliation-bancaire.tex` (R1209, nouvelle puce, car l'item d'origine est une seule ligne où un `%` en milieu de ligne commenterait la suite). Phrase du rapprochement alignée (« un administrateur doit en désigner un »). **Manuel non compilé** (`make` non lancé : pas de PDF commité, pas de LaTeX joué) ; PDF existants vérifiés par grep seulement.
- **T5** : `cargo fmt --check` OK ; `cargo clippy --workspace --all-targets -- -D warnings` OK ; `cargo nextest run -E 'binary(textes_coherents) | binary(invoice_echeancier_e2e)'` : 84/84 verts ; `npm run check` 0 erreur (30 avertissements préexistants), `lint-i18n-ownership` PASS, `npm run test:unit` 424 fichiers / 7441 tests verts. Gate complet et E2E complet : non lancés (orchestrateur).
- **T6** : recette sur base jetable `kesh_1022`, backend sur le port 3122, Comptable `compta`, spec Playwright jetable (supprimée, non commitée). Trois captures, thème clair : (a) *Solder le reste*, compte d'escompte désigné puis désactivé : message du serveur affiché dans le dialogue ; (b1) règlement de 10.01 sur une facture à 10.0050, compte d'arrondi non désigné : message dans le dialogue et en toast ; (b2) validation d'une pièce arrondie à 5 centimes sans compte d'arrondi : message de l'émission. **Non atteint** : la liste des propositions de rapprochement (demande un import bancaire et des propositions ; non monté) ; son libellé unitaire est tenu par le test Vitest et le repli aligné. La base `kesh_1022` n'a pas pu être supprimée (commande refusée par les permissions) : à supprimer par l'orchestrateur.
- Non retenu : la dette de la fiche (autres messages vers *Administration → Facturation*) reste à ouvrir en issues par l'orchestrateur ; constat de plus, hors périmètre : rien d'autre.

### File List

- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/tests/textes_coherents.rs`, `crates/kesh-api/tests/invoice_echeancier_e2e.rs`
- `frontend/src/lib/features/reconciliation/failed-proposal-label.ts`, `failed-proposal-label.test.ts`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `reconciliation-bancaire.tex`
- `_bmad-output/implementation-artifacts/102-2-messages-comptable-facturation.md`

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur.
- 2026-12-10 — validation P1 (Opus) 0/1/1/4 ; remédiée : H1 (les six clés inscrites à la table de G9, prémisse § 3 et mutation M3 réécrites), M1 (recette T6 en deux états), L1 à L4.
- 2026-12-10 — validation P2 (Sonnet) 0/0/0/3 ; remédiée : L1 (fichiers déclarés, recoupement de la table G9 avec les Epics 70 et 80), L2 (marqueurs `% R` du bloc R1205-R1209), L3 (la garde de T1 exige l'absence de la forme impérative ancienne, par locale).
- 2026-12-10 — validation P3, passe ciblée (Haiku) 0/0/0/1, LOW de texte corrigé, vérifié par grep, sans passe de plus. **Validation close** : P1 Opus 0/1/1/4, P2 Sonnet 0/0/0/3, P3 ciblée Haiku 0/0/0/1.
- 2026-12-10 — Développement terminé (Opus 5.5) ; statut `review` ; gate ciblé vert, gate complet et E2E complet à l'orchestrateur.
- 2026-12-10 — revue de code P1 (Opus) 0/0/1/4 ; remédiée (manuel R1209 et R1206, tâches, sprint-status). R1209 : la phrase, sortie de la liste des deux boutons, suit le refus faute de compte de différences d'arrondi (et celui du compte d'arrondi égal au compte débiteurs) dans la puce *Accepter*. R1206 : « faites désigner ce compte par un administrateur~: le message le dit ». L4 : trou de preuve limité, déclaré, non codé : la liste des propositions de rapprochement n'est pas capturée ; son libellé est tenu par `failed-proposal-label.test.ts:517` (mutation M4 rouge), et les natures frais bancaires, pertes et arrondi de *Solder le reste* partagent le composant de la capture (a). T6 est cochée avec cette capture non prise, déclarée au Dev Agent Record. Au passage, la branche a repris `epic/102-correctifs-0261` pour porter la ligne 102-2 de `sprint-status.yaml`.
- 2026-12-10 — revue de code P2, passe ciblée (Sonnet, commit `4c11d604d`) : 0/0/0/3, LOW de texte (R1209 et R1206 reformulées, ligne de sprint-status) corrigés par l'orchestrateur et vérifiés par grep, sans passe de plus. **Boucle de revue close** : P1 Opus 0/0/1/4 ; P2 ciblée Sonnet 0/0/0/3. Gate complet et E2E complet lancés sur idefix.
- 2026-12-10 — **story close** : gate complet vert sur idefix (gate-ci 7580 passés, 0 échoué ; E2E 689 passés, 23 ignorés, 7 échecs, tous de la KF-029 #97 au tableau de `docs/testing.md`), tête `209d7277c`.
