# Epic 70 — Prix datés et types de produit (initialement : factures récurrentes)

> **Découpage du 2026-12-03 (décision du Project Lead).** L'Epic 70 ne porte plus que les **prix datés** (#1832), pour la **v0.24.0** : six stories (70-1a, 70-1c, 70-1b-1, 70-1b-2, 70-1b-3, 70-5). Les **factures récurrentes** (#223) passent à l'**Epic 80** (`epic-80-factures-recurrentes.md`), qui dépend de celui-ci. Le fichier garde son nom ; les sections ci-dessous qui parlent du contrat, du lot et de l'envoi (D1 à D4, D7 à D11, stories 70-2 à 70-4) sont reprises par l'Epic 80 (voir § *Découpage du 2026-12-03*).


*Ouvert le 2026-11-29 à la demande du Project Lead (cadrage oral du même jour). Branche `epic/70-factures-recurrentes`,
partie de `main` à `287deea33` (la v0.20.1), **reprise sur `main` à `34e48cb25` le 2026-12-02** (après la v0.22.0 et
l'Epic 56). **Échéance : fin décembre 2026** (factures de janvier 2027) — release
visée le **vendredi 2026-12-18**, kickoff le mardi 2026-12-01. **Porte une migration** : la release fait monter `b`, et
la sauvegarde complète d'avant la mise à jour est obligatoire. Issue principale : #1832 (prix datés et type de produit) ; #223 (P2) est désormais l'issue de l'Epic 80.*

## Objet

Produire chaque période les factures d'un contrat récurrent — loyers d'abord, puis abonnements de service, contrats de
maintenance, honoraires forfaitaires, cotisations d'association — au lieu de les recréer à la main.

## Décisions du Project Lead (2026-11-29)

- **D1 — clients seulement.** Les factures récurrentes des fournisseurs restent hors de l'epic : c'est au fournisseur de
  les envoyer ; elles se **budgètent** (Epic 68, lignes récurrentes).
- **D2 — le loyer seul suffit.** Les acomptes et le **décompte des charges** font l'objet d'une autre facture et d'un
  module à planifier à part (#877). L'adaptation du loyer à un indice reste dehors.
- **D3 — une facture est toujours produite**, pour la trace comptable et le suivi des paiements ; son **envoi est un
  réglage du contrat** : aucun, papier (PDF à imprimer dans le lot), e-mail plus tard. Beaucoup de payeurs ont un ordre
  de virement permanent.
- **D4 — rien n'entre dans les livres sans geste de l'utilisateur** (règle « un appariement automatique propose ») : un
  bouton « Préparer les factures de la période » crée les **brouillons** du lot, validés en lot ; pas de tâche planifiée.
- **D5 — les prix vivent dans les produits, avec un historique daté** : un prix porte sa date de validité ; le prix
  retenu est celui de la **période facturée** (non du jour de préparation), **pour tout produit**, factures ordinaires
  comprises ; une facture émise garde le prix de son émission.
- **D6 — type de produit**, liste **fixe tenue dans le code** : marchandise, service, loyer, abonnement, cotisation,
  autre. Le type porte une valeur **proposée** à la saisie : pour un loyer, TVA « exclu », art. 21 LTVA, sauf option
  (proposée à la création d'un article seulement, DP14). Aucun compte de produits n'est proposé selon le type (DP8,
  2026-12-02). Stocké en **code texte vérifié par Kesh, jamais un `ENUM`** : un type neuf = une release `c`, sans
  migration ; une garde vérifie que chaque type a ses libellés dans les quatre locales. Les produits existants migrent
  en « autre », sans deviner. Une catégorie libre, sans comportement, pourra s'ajouter plus tard.
- **D7 — un produit par objet loué** (« Loyer, appartement 1 ») ; un prix propre au contrat, qui l'emporte sur celui du
  produit, est à étudier à la fiche.
- **D8 — prorata** de la première et de la dernière période ; **changement de montant daté** par l'historique des prix.

## Décisions du Project Lead (2026-12-02)

Réponses aux questions Q1 à Q3 du kickoff (§ Points encore ouverts).

- **D9 — l'envoi par e-mail du lot du mois** est prévu dès la première version, **en option par contrat** (story
  70-3). Il s'ajoute à l'envoi papier de D3 ; « e-mail plus tard » ne vaut plus.
- **D10 — le contrat est générique dès le départ** : loyers, abonnements, contrats de maintenance, honoraires,
  cotisations (story 70-2).
- **D11 — deux migrations dans la même release** sont acceptées : celle de la 70-1a et celle de la 70-2.

Les décisions propres aux stories 70-1a et 70-1b (prix avant la première date, `PUT` d'un produit, avis au changement
de date d'un brouillon, colonne `products.unit_price` et issue #1833, compte de produit par type, manuel FR seul ;
puis, le même jour, issues retenues — #881 et #1371, non #1340 —, limite de l'avis, marque du prochain prix, droits
et confirmation du retrait d'un prix, proposition du loyer à la création seule : DP4 à DP14) sont inscrites dans
leurs fiches.

## Décisions du Project Lead (2026-12-03)

- **DP18 — droits sur les prix d'un article** : l'historique des prix ne fait que s'allonger pour un comptable.
  Un comptable ajoute un prix daté d'aujourd'hui ou d'une date future, à une date encore libre. **Seul l'administrateur**
  ajoute un prix daté d'une date passée, remplace le prix déjà fixé pour aujourd'hui (sauf le jour de la création de l'article, DP20) et retire une entrée de
  l'historique. Côté serveur : story **70-1c-droits-prix-serveur** (précède la 70-1b-1, dont l'écran suit DP18). Aucune
  migration ; deux codes d'erreur neufs. **Décision du Project Lead (DP19, 2026-12-03)** : une clé d'API se comporte comme un comptable, même créée par un
  administrateur (fiche, section « Décisions du Project Lead »).

## Stories (borne de six : six)

| Story | Objet |
|---|---|
| 70-1-produits-types-et-prix-dates | **découpée le 2026-12-02** (règle de splitting : six modules) en 70-1a et 70-1b ci-dessous |
| 70-1a-prix-dates-serveur | types de produit (D6) et historique daté des prix (D5) : **la migration**, la règle du prix en vigueur (`kesh-core`), le dépôt, l'import d'une sauvegarde, les routes ; première story (décision du Project Lead) |
| 70-1c-droits-prix-serveur | DP18 : droits du comptable et de l'administrateur sur les prix d'un article, côté serveur (`kesh-api`, `kesh-db`, `kesh-i18n`) ; **s'ajoute au décompte** ; précède la 70-1b-1 |
| 70-1b-prix-dates-ecrans | l'écran du catalogue (type, prix datés), le prix repris à la date de la facture, le manuel, la recette visuelle, l'E2E |
| ~~70-2-contrats-recurrents~~ → **80-1-contrats-recurrents** (Epic 80) | contrat : client, lignes, périodicité (mois, trimestre, semestre, année), début et fin, prorata, réglage d'envoi ; liste, suspension, résiliation |
| ~~70-3-lot-de-la-periode~~ → **80-2-lot-de-la-periode** (Epic 80) | préparation du lot de brouillons, validation en lot, PDF papier, envoi par e-mail en option par contrat (D9) |
| ~~70-4-rapprochement-ordres-permanents~~ → **80-3-rapprochement-ordres-permanents** (Epic 80) | le rapprochement **propose** le lien d'un virement sans référence QR (débiteur, IBAN, montant) ; un montant différent se signale en paiement partiel ; sort de la release la première si le temps manque |
| 70-1b-3-bouton-prix-catalogue | le bouton « Prix du catalogue à cette date » (DP17, DP17-bis), **sorti de la 70-1b-2 le 2026-12-10** (variante A, décision de Guy) ; dépend de la 70-1b-2 |
| 70-1b-4-remplacer-prix-du-jour | **ajoutée** (décision de Guy du 2026-12-10, suite de la Q2 de la 70-1b-1) : bouton « Remplacer » sur le prix daté du jour, administrateur et comptable, jamais un prix passé ; aucune migration ; septième story, dans la borne de huit à dix du 2026-12-05 ; la release ne l'attend pas |
| 70-5-solde | dette des stories de l'epic (six stories : 70-1a, 70-1c, 70-1b-1, 70-1b-2, 70-1b-3, 70-5) |

Depuis le découpage du 2026-12-03, l'epic compte **six stories** (70-1a, 70-1c, 70-1b-1, 70-1b-2, 70-1b-3, 70-5), à la
borne de six (la 70-1b-3 est sortie de la 70-1b-2 le 2026-12-10, variante A, décision de Guy) ; les trois stories du contrat récurrent sont à l'Epic 80. La 70-1b-1 est close (2026-12-10) ; la 70-1b-2 a été **réalignée le 2026-12-10** sur
`epic/70-factures-recurrentes` (75-2, 77-1a et `main` v0.26.0 dans la base), sa validation recommence à P1 ; **variante A du 2026-12-10** : elle ne livre que le sélecteur au prix de la date, le bouton passe à la 70-1b-3.

## Dépendances

- **dépend de** : Epic 66 (configuration de l'envoi par e-mail, pour l'envoi plus tard) — **dans `main` depuis la
  v0.22.0** : la dépendance est levée ;
- **bloque** : l'**Epic 80** (factures récurrentes), qui reprend les prix datés et le type de produit ;
- **voisin de** : Epic 68 (budgets : versant fournisseur), Epic 69 (amortissements, à venir) ; #877 (décomptes de charges).

## Issues

#223 (principale) ; **#1832** (historique daté des prix et type de produit), ouverte au kickoff pour la 70-1.

## Section de lancement (kickoff du 2026-12-02)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs — à transmettre telle quelle sous l'objet « [Kesh synchro]
Epic 70 : début ».*

### Modules et fichiers touchés, par story

Un **module** est un crate ou un domaine du frontend dont le code de production change (CLAUDE.md § La passe ciblée).

| Story | Modules (≤ 5) | Fichiers principaux |
|---|---|---|
| 70-1a | **4** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | `kesh-core/src/products/` (neuf : type, règle du prix à une date) ; `kesh-db/migrations/<horodatage>_product_prices.sql`, `entities/product.rs`, `repositories/products.rs`, `backup.rs`, `post_restore.rs` (+ `post_restore/<version>_product_prices.sql`), `test-schema/0001_schema_squash.sql` (régénéré) ; `kesh-api/src/routes/products.rs`, `lib.rs` (routes), `exports/global.rs`, `exports/csv_tables.rs`, `errors.rs` ; `kesh-i18n/locales/*/messages.ftl` (libellés des types, messages d'erreur) ; `docs/migrations-idempotence-audit.md`, `docs/api-external.md` |
| 70-1b | **3** : `kesh-i18n`, `frontend/…/products`, `frontend/…/invoices` | `frontend/src/lib/features/products/*`, `routes/(app)/products/+page.svelte`, `lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte` ; `docs/manual/fr/user-manual.tex` (FR seul, DP9 ; DE/IT/EN plus tard) ; `frontend/tests/e2e/products*.spec.ts` |
| 70-2 | à établir à sa fiche ; au moins `kesh-db` (**seconde migration** : tables du contrat), `kesh-api`, `kesh-core`, un domaine frontend neuf (`features/recurring-invoices`), `kesh-i18n` | — |
| 70-3 | à établir ; `kesh-db` (factures), `kesh-api`, `kesh-qrbill` (PDF du lot), `frontend/…/invoices`, `kesh-i18n` | — |
| 70-4 | à établir ; `kesh-reconciliation`, `kesh-api`, `frontend/…/reconciliation`, `kesh-i18n` | — |

La 70-1 entière en touchait **six** (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, produits et factures du
frontend) : **découpée** avant sa fiche (règle de splitting préventif), le serveur d'abord, les écrans ensuite. Signal
déclaré au Project Lead avec ce kickoff.

### Migrations

- **70-1a** : `<horodatage>_product_prices.sql` — table `product_prices` (prix datés), colonne `products.product_type`
  (code texte, `DEFAULT 'other'`, jamais un `ENUM`), reprise du prix courant de chaque produit comme première entrée
  datée. **Non breaking** (ajouts seuls ; `products.unit_price` reste), sans bump de `kesh_version_min_required`.
  Écrit des données : triée au registre `POST_RESTORE_BACKFILLS` (classe A, rejeu inconditionnel de l'`INSERT` gardé, retenue à la validation P2 de la 70-1a), et la
  table neuve inscrite aux absences admises de l'import, pour qu'une sauvegarde de la v0.22.0 reste importable. Détail :
  fiche 70-1a.
- **70-2** : une **seconde migration** (tables du contrat récurrent et de ses lignes), annoncée dès maintenant ; les
  deux se regroupent dans la même release (D11, décision du Project Lead du 2026-12-02).
- La release fait donc monter **`b`** ; sauvegarde complète d'avant la mise à jour obligatoire (en tête des notes et au
  manuel d'administration).

### Release visée

**Vendredi 2026-12-18** (numéro provisoire jusqu'au tag : `v0.23.0` si aucune autre release à migration ne la précède).
Factures de janvier 2027 à préparer fin décembre.

### Dépendances

- **dépend de** : rien qui ne soit dans `main` (l'Epic 66 y est depuis la v0.22.0).
- **recoupe** : l'**Epic 71** (corrections du 2026-12-04) modifie `frontend/src/lib/components/invoices/InvoiceForm.svelte`
  (+28/−5 à `origin/epic/71-corrections-0204`) ; la 70-1b, qui y passe la date de la facture au sélecteur d'articles,
  part de `main` **après** la release de l'Epic 71, ou résout dans sa branche. Les Epics 67 et 68 ne touchent à
  `origin/epic/…` ni aux produits ni aux factures client à ce jour (contrôlé le 2026-12-02 : `git diff --name-only`).
- **bloque** : rien hors de l'epic ; dans l'epic, la 70-1a bloque la 70-1b, la 70-2 et la 70-3.

### Issues

- **#223** (P2, principale) ; **#1832** (70-1a et 70-1b).
- **P3 et P4 peu coûteuses des modules touchés, candidates** (relevées le 2026-12-02 par `gh issue list`, en lecture
  seule ; **non retenues d'office** — le Project Lead tranche, dans la borne de six stories). **Tranché le
  2026-12-02 (DP10)** : la 70-1b retient **#881** et **#1371** ; **#1340 n'est pas retenue** (plusieurs écrans, à
  scinder plus tard) :
  - **#881** (P4) — fiche d'un article : le prix ne perd ses zéros de fin que si les deux dernières décimales sont
    nulles ; même code que la 70-1b (`openEdit`, `products/+page.svelte`), qu'elle récrit pour les prix datés ;
  - **#1371** (P3) — articles : un conflit (409) ferme le formulaire et la saisie est perdue ; même écran, même
    gestion d'erreur que la 70-1b ;
  - **#1340** (P4) — champs coupés en silence (`maxlength`) : le seul site des articles (description, 1000) entre
    dans la 70-1b ; l'issue en porte cinq autres, hors de l'epic (la règle « une issue, une release » demande de la
    scinder avant d'en traiter une part) ;
  - **#498** (KF-054, P3) — `products.spec.ts:166` intermittent : l'E2E des articles est touché par la 70-1b ; cause
    inconnue, donc **pas** peu coûteuse — à ne retenir que si la 70-1b la reproduit ;
  - écartées : **#286** (P3, sortie pour un compte de produit devenu inutilisable : règle de produit à décider),
    **#1360** (P3, six écrans, à scinder d'abord).

### Points encore ouverts

*Depuis le 2026-12-03, Q4 et la colonne `invoice_lines.product_id` relèvent de l'Epic 80.*


- ~~Q1, Q2, Q3~~ — tranchées le 2026-12-02 (D9 : e-mail en option par contrat dès la 70-3 ; D10 : contrat générique
  dès la 70-2 ; D11 : deux migrations dans la même release).
- **Q4** — prix propre au contrat (D7, « à étudier à la fiche ») : relève de la 70-2.
- **À étudier avec la 70-2 : la colonne `invoice_lines.product_id`** (option (c) de la question Q4 de la 70-1b ;
  décision DP11 du Project Lead du 2026-12-02, qui retient pour la 70-1b l'option (a)). Une ligne de facture ne garde
  pas aujourd'hui l'article dont elle vient : l'avis de DP6 (reprendre les prix du catalogue quand la date d'un
  brouillon change) ne vaut donc que pour les lignes prises au catalogue dans la même saisie, et cette limite s'écrit
  au manuel. Persister l'article dans la ligne étendrait l'avis aux brouillons rouverts, et servirait le contrat
  récurrent ; ce serait une migration additive, à regrouper avec celle de la 70-2 (D11). À trancher à la fiche de la
  70-2.
- Les questions propres à la 70-1a et à la 70-1b sont dans leurs fiches (§ Questions au Project Lead).

## Découpage du 2026-12-03

Décision du Project Lead du 2026-12-03 : l'epic comptait huit stories pour une borne de six (70-1a, 70-1c, 70-1b-1,
70-1b-2, 70-2, 70-3, 70-4, 70-5). Il se découpe en deux :

- **Epic 70 — prix datés (#1832), v0.24.0** : 70-1a (done), 70-1c, 70-1b-1, 70-1b-2, 70-1b-3, 70-5 (solde). **Six stories.**
  Une migration (celle de la 70-1a, déjà annoncée). Les décisions D5, D6 et D8 (prorata d'une période, réglée par
  l'Epic 80 sur la base de l'historique des prix) restent ici ; DP4 à DP20 sont dans les fiches.
- **Epic 80 — factures récurrentes (#223)** : 70-2, 70-3 et 70-4, renommées **80-1-contrats-recurrents**,
  **80-2-lot-de-la-periode**, **80-3-rapprochement-ordres-permanents**, plus **80-4-solde**. #223 y reste entière.
  L'epic porte la **seconde migration** (tables du contrat), annoncée. Il **dépend de l'Epic 70**.
- Les fiches 70-1b-1 et 70-1b-2 sont suspendues (« à réécrire » et « à réaligner ») jusqu'à la v0.23.1 : la 75-2 et le
  chapitre réécrit de la 77-1a changent leur base. *(Levée le 2026-12-10 : la 70-1b-1 est close, la 70-1b-2 est réalignée.)*
- Les lignes 70-2 à 70-4 de `sprint-status.yaml` prennent le statut `moved`.
