# Epic 74 — Nos défauts : prestataires sous garde, rapports justes

**Kickoff : 2026-12-03.** Numéro **74** réservé par le mainteneur à un contributeur (`CLAUDE.md` § *Travailler à
plusieurs développeurs*). Objet : corriger les défauts que les contributions du même contributeur ont introduits
(Epics 37 à 40, 46, 47, 55, 56). Branche `epic/74-nos-defauts`, partie de `main` à `fb291efc2` (release v0.23.0) ; les
branches `story/74-…` en partent et y reviennent. L'epic n'entre dans `main` qu'une fois terminé, par une seule PR.

Source : le triage de 175 issues relues au code de `fb291efc2` et le découpage proposé au mainteneur (documents de
travail hors dépôt, 2026-12-02). Le découpage a été **amendé** par le responsable de l'epic le 2026-12-02 au soir ; les points de produit
restent des propositions au mainteneur, qui tranche (questions en fin de fichier) :

- **#1483** (écarter une proposition d'un prestataire, `enhancement` P2) **sort de l'epic** : jugée inutile à l'usage ;
  elle reste ouverte, à trier par le mainteneur.
- **#1596** devient la 74-2, avec la décision de comportement : **le serveur refuse ou ignore le doublon**.
- L'infobulle des liens de compte prévue au découpage est **remplacée** par une **bulle d'information « i »** sur un
  compte, story à part (74-4) ; les liens d'écriture restent sans infobulle (D9 de l'Epic 56).
- Le lot sans risque des rapports devient une story à part (74-5).

**Release visée** : la **première release sans migration** qui suit la fin de l'epic, au plus tôt la semaine du
lundi 2026-12-07 (releases au fil de l'eau depuis le 2026-12-02 : la date se fixe quand au moins deux epics sont prêts,
par le Project Lead). Le numéro ne s'acquiert qu'au tag.

**Migration** : **aucune** attendue. Une story qui en découvrirait une le signale avant d'écrire la moindre ligne : elle
changerait la release visée.

**API** : des **refus neufs** (74-1 : `BANK_ACCOUNT_IS_PROVIDER` sur des routes de la réconciliation générique ; 74-2 :
refus d'une seconde écriture d'un versement déjà écrit). Le code `BANK_ACCOUNT_IS_PROVIDER` existe déjà
(`crates/kesh-api/src/errors.rs`) ; `docs/api-external.md` dit déjà ces comptes écartés de la réconciliation générique.
Lecture proposée : **la correction d'un comportement contraire au contrat documenté**, donc annoncée ⚠️ en tête des notes
de version (`CLAUDE.md` § *Versions de l'API*). Le mainteneur tranche la lecture (Q1).

**Taille** : **six stories**, solde compris, à la borne d'un epic de correction. Aucune story ne s'ajoute sans qu'une
autre sorte. *(Annoté le 2026-12-03, revue du code d'intégration : la 74-4 a été découpée en 74-4a et 74-4b par la
règle de splitting préventif (C-744-1) ; l'epic livre donc sept fiches pour six stories du kickoff, sans story
ajoutée.)*

## Stories

| Story | Issues | Classe | Modules | Risque |
|---|---|---|---|---|
| 74-0-kickoff | — | ce fichier, le bloc de `sprint-status.yaml` | planification | — |
| 74-1-garde-compte-prestataire | **#1468** (`bug` P2) | comportement | kesh-api (réconciliation), kesh-db (règlements groupés, verrou du compte), doc API, manuel FR | élevé |
| 74-2-versement-stripe-ecrit-une-fois | **#1596** (`bug` P3) | comportement | kesh-api (réconciliation), kesh-db (`reconciliation_link`), frontend réconciliation, i18n, doc API, manuel FR | élevé |
| 74-3-sous-total-capitaux-propres | **#1827**, point 3 seulement (P3) | comportement (libellé) | kesh-report (PDF, CSV), frontend rapports, MCP (description), i18n, manuel FR | faible |
| 74-4-bulle-information-compte | **#1852** (`enhancement`) | évolution d'interface | frontend (composant commun, liens de compte, champs de saisie de compte), i18n, manuel FR ; peut-être une lecture serveur additive | moyen |
| 74-5-lot-rapports-frontend | #1645, #1733, #1735, #1739, #1740, #1745, #1718, #1724, #1725, #1736 (10) | sans risque | frontend rapports, justificatifs, liens soulignés, i18n | faible |
| 74-6-solde-dette-epic | dette des stories 74-1 à 74-5 | solde | selon la dette | faible |

### 74-1 — La réconciliation générique refuse un compte de prestataire (#1468, P2)

Un compte PayPal, Stripe ou Wise ne se rapproche que par la revue de son prestataire. L'écran de la réconciliation
générique l'écarte (`withoutProviders`), le manuel et le guide de l'API le disent, **le serveur non** : six familles de
routes l'acceptent encore.

1. `GET /reconciliation/proposals` (liste des propositions) ;
2. `POST /reconciliation/accept` — propositions « facture », « éclatement », « règle », et les **règlements groupés**
   de factures clients **et de factures fournisseur** (ce dernier ne passe pas par `pay_in_tx_as`) ;
3. `POST /reconciliation/manual` (écriture manuelle) ;
4. `POST /reconciliation/split` (éclatement) ;
5. rattachement d'une transaction à un règlement : `POST …/link` et `GET …/link-candidates` ;
6. `GET …/group-candidates`.

Restent ouverts, parce que le manuel les donne pour remède : `…/entry-candidates` et `…/link-entry` (rattacher une
transaction de prestataire à une écriture déjà passée).

**À trancher dans la fiche** : la garde n'est sûre que **rejugée sous le verrou du compte** dans la transaction
d'écriture, ou si #1476 (un compte ordinaire mouvementé peut devenir compte de prestataire) est corrigée d'abord. #1476
n'est pas dans l'epic : la fiche choisit le rejugement sous verrou, ou motive l'autre voie.

### 74-2 — La réception d'un versement Stripe n'est plus écrite deux fois (#1596, P3)

Après « annuler côté banque », la réception d'un versement Stripe redevient en attente alors que l'écriture du versement
vit. La réconciliation générique la signale « déjà comptabilisée », mais une règle ou une écriture manuelle passe après
une simple confirmation : l'écriture du versement peut être écrite deux fois.

Comportement proposé par le responsable de l'epic (2026-12-02), soumis au mainteneur (Q4) : **le serveur refuse ou ignore le doublon** ; **une écriture passée
reste immuable** ; **le contrôle de compte en fin de période est maintenu**. La fiche dit, route par route, s'il s'agit
d'un refus ou d'un écart silencieux (dans un lot : `FailedProposal`, § *Pattern batch*), et ce que devient la
confirmation de l'écran. Après la 74-1 : mêmes fichiers (`routes/reconciliation.rs`).

### 74-3 — Le sous-total « 28 Capitaux propres » n'est plus pris pour le total (#1827, point 3)

Au bilan par groupes, le sous-total du groupe 28 porte le nom « Capitaux propres » sans en être le total (le résultat
reporté calculé et le résultat de l'exercice s'ajoutent après lui). **Option A** du découpage : qualifier ce sous-total
**au rendu** — à l'écran, au PDF, au CSV — par une clé Fluent à variables dans les quatre locales, et dire dans la
description de l'outil MCP que `totalFondsPropres` est le total des comptes. Aucun champ renommé (ce serait une
rupture). Les points 1 et 2 de #1827 (libellés par année) restent hors de l'epic ; l'issue reste ouverte pour eux.

### 74-4 — Bulle d'information « i » sur un compte

Partout où un compte s'affiche, **saisie comprise**, une petite icône « i » ouvre, **sans quitter la page**, une bulle
qui montre : le **nom** du compte (le numéro n'y est pas répété), son **solde actuel**, son **solde d'ouverture**, ses
**derniers mouvements**, et un lien **« Ouvrir le grand livre »**. Elle remplace l'infobulle « numéro — nom » prévue au
découpage. Les liens d'écriture n'en ont pas (D9 de l'Epic 56).

La fiche inventorie les sites (liens de compte des rapports, `LedgerIconLink`, champs de saisie de compte des
écritures, factures, réglages), décide si les données viennent des routes existantes (grand livre, balance) ou d'une
lecture additive, et règle l'accessibilité (clavier, Échap, lecteur d'écran) et le comportement dans un dialogue. Une
saisie en cours n'est jamais perdue : la bulle ne navigue pas, seul son lien le fait, sous la garde des modifications
non enregistrées (D12 de l'Epic 56). Issue : #1852.

### 74-5 — Lot sans risque des rapports (frontend)

Dix issues du même module, sans règle métier, ni API, ni migration :

| Issue | Prio | Objet |
|---|---|---|
| #1645 | P4 | test Vitest de la table d'ouverture dépendant du répertoire courant |
| #1733 | P3 | tests manquants de la navigation par l'adresse |
| #1735 | P3 | deux tests de la 55-1b passent par un autre chemin que celui qu'ils nomment |
| #1739 | P3 | aucun test Vitest du clic sur l'icône des justificatifs |
| #1740 | P3 | le test des exports pendant un retrait n'asserte pas leur état avant |
| #1745 | P4 | commentaire de `ledgerHref` (« à l'octet près ») |
| #1718 | P4 | nom d'exercice entre guillemets français en dur, quatre langues |
| #1724 | P4 | libellé d'un document assemblé par concaténation |
| #1725 | P4 | message d'erreur de PDF unique pour une facture ou un avoir |
| #1736 | P3 | aucun test par site du soulignement léger |

Une issue qui révèle en cours de route un défaut de comportement sort du lot et suit son propre chemin.

### 74-6 — Solde

La dette des stories 74-1 à 74-5, et elle seule. **Plafond : 8 issues**, fixé au kickoff. Aucune issue préexistante.

## Ordre et dépendances

- 74-1, puis 74-2 (mêmes fichiers de la réconciliation) ; 74-3, 74-4 et 74-5 indépendantes, en parallèle possible ;
  74-4 et 74-5 touchent toutes deux `frontend/src/lib/features/reports/` (`AccountLink`, `LedgerIconLink`) : la
  seconde arrivée reprend l'autre ; 74-6 en dernier.
- **Dépend de** : rien. **Bloque** : rien. #1476 (hors epic) rendrait la garde de la 74-1 plus simple, sans la
  conditionner.

## Fichiers et modules communs

Déclarés pour le contrôle de recouvrement avec les epics en cours du mainteneur (`CLAUDE.md` § *Fusions et fichiers
communs*).

| Module ou fichier | Stories | Recouvrement possible |
|---|---|---|
| `crates/kesh-api/src/routes/reconciliation.rs`, `reconciliation_group.rs` | 74-1, 74-2 | un epic qui toucherait la réconciliation après saisie d'un relevé ; `bank_statements_manual.rs` n'est pas touché |
| `crates/kesh-db/src/repositories/grouped_settlements.rs` (et le dépôt qui pose le verrou du compte), `reconciliation_link.rs` | 74-1, 74-2 | factures et avoirs : `grouped_settlements.rs` règle des factures clients et fournisseur — **à vérifier** |
| `crates/kesh-api/src/errors.rs` (code existant `BANK_ACCOUNT_IS_PROVIDER`) | 74-1 | faible |
| `frontend/src/lib/features/reconciliation/` | 74-2 (et 74-4 si un champ de compte s'y trouve) | aucun annoncé |
| `crates/kesh-report/src/{groupes,pdf,csv}.rs` | 74-3 | aucun annoncé |
| `crates/kesh-api/src/mcp/outils/rapports.rs` (description seule) et fixtures MCP | 74-3 | **serveur MCP** : oui, une description d'outil, à arbitrer |
| `frontend/src/lib/features/reports/` (`AccountLink`, `LedgerIconLink`, vues, tests), `frontend/src/routes/(app)/reports/` | 74-3, 74-4, 74-5 | aucun annoncé |
| composant de saisie de compte et formulaires qui l'emploient (écritures, factures, factures fournisseur, réglages de facturation, devises) | 74-4 | **factures** (réglages de facturation), **écritures** : possible, une icône par champ |
| `crates/kesh-api/src/routes/` d'une éventuelle lecture additive du compte (solde, derniers mouvements) | 74-4 | à déclarer dans la fiche si elle naît |
| `crates/kesh-i18n/locales/*/messages.ftl` (quatre locales) | 74-1 à 74-5 | **oui** : chaque epic dans son bloc, conflit résolu en gardant les deux côtés |
| `docs/manual/fr/user-manual.tex` (réconciliation, prestataires, rapports par groupes, liens et bulle de compte) ; `docs/manual/fr/admin-manual.tex` (ligne `kesh_bilan`, 74-3) | 74-1 à 74-4 | **oui** : sections différentes a priori ; PDF régénérés à la release seulement |
| `docs/api-external.md` | 74-1, 74-2, 74-3 (libellé des exports du bilan), 74-4 si lecture additive | à vérifier |
| `_bmad-output/implementation-artifacts/sprint-status.yaml` | toutes | bloc propre à l'epic |
| catalogue d'articles, avoirs, comptes bancaires (écran et routes), migrations | — | **non touchés** |

## Règles des fichiers communs

- aucune ligne au `CHANGELOG.md` en cours d'epic : chaque fiche porte sa *Note de version* ;
- aucun PDF de manuel commité dans `epic/…` ou `story/…`, seulement le `.tex` ;
- catalogues i18n et `sprint-status.yaml` : un bloc propre ;
- `sitesTotal` de `i18n-keys.test.ts` : recompté par la garde après chaque fusion.

## Gates

- Par story : gates ciblés pendant le travail ; au dernier commit de code de la story, nextest sur le workspace, le
  frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`) et un E2E partiel des specs touchées.
- En fin d'epic : `scripts/gate-ci.sh` et l'E2E complet sur la tête de la branche, puis l'état `ready-for-release`.
- La boucle de revue de code d'une story ne commence qu'avec l'accord du mainteneur.
- **Relevé de fin d'epic (2026-12-03)**, au code de `56cfd5ee9` (la tête suivante n'ajoute que ces notes) :
  `scripts/gate-ci.sh` sur un clone `--shared`, serveur de test dédié : **7360 passés, 0 échec, 24 ignorés** (98 min) ;
  E2E complet : **622 passés, 11 échecs, 20 ignorés** — les sept de la KF-029 (#97), et quatre de
  `date-filtre-frappe.spec.ts` dus au montage (runner lancé sans `LANG=fr_CH.UTF-8`, KF-064, `docs/testing.md`) : la
  spec rejouée seule avec la locale rend **7/7**. Aucune autre régression. État : `ready-for-release`.

- **Revue du code d'intégration (2026-12-03)**, sur la tête `36809abae` : 22 fusions relues en diff de re-fusion,
  puis le diff complet ; prompts `_bmad-output/implementation-artifacts/epic-74-revue-integration-p{1,2,3-ciblee}.md`.
  Tendance : **P1 complète 0/0/1/3** (M1 : trois formes de marque de version provisoire au guide de l'API et au
  manuel, la consigne du tag n'en trouvant qu'une ; L1 : #1852 absente des issues fermées ; L2 : mention périmée au
  registre ; L3 : taille de l'epic) → **P2 ciblée 0/0/0/2** (remédiation et axes effleurés en P1 : PDF du bilan par
  groupes, tests neufs de la réconciliation et E2E ; LOW-1 corrigé, LOW-2 gardé, voulu) → **P3 ciblée 0/0/0/2** (lot
  des LOW ; deux marques voisines jugées voulues, `api-external.md:899` et `:951`, deux faits distincts ; un décompte
  daté de la fiche 74-1 laissé tel quel) : boucle close. Aucun défaut d'interaction dans le code ; correctifs de
  documentation et de planification seulement. Gate ciblé des binaires qui lisent la documentation, tests unitaires de
  `kesh-api` et `kesh-db` compris, au dernier commit de documentation : **1777 passés, 0 échec, 6 ignorés**.

## Décomptes

**Issues ouvertes au tag précédent (v0.23.0)** : **À-MESURER**, dont bugs **À-MESURER** — l'agent de l'epic n'a pas
accès à GitHub ; mesure à faire par le mainteneur ou son agent (`CLAUDE.md` § *Priorités des défauts*). Objectif à
terme : moins d'issues ouvertes au tag qu'au tag précédent ; c'est un objectif, non une barrière.

**Issues que l'epic vise à fermer** : #1468, #1596, #1852 (la bulle, 74-4a et 74-4b), et les dix de la 74-5 (13) ;
#1827 reste ouverte (points 1 et 2). *(#1852 ajoutée le 2026-12-03, revue du code d'intégration : la liste en
comptait 12.)*

**Issues anciennes peu coûteuses des modules touchés** (règle du 2026-11-26) : celles du lot de la 74-5 en tiennent
lieu ; aucune autre retenue au kickoff.

## Questions au mainteneur

- **Q1** — Les refus neufs de la 74-1 et de la 74-2 : correction d'un comportement contraire au contrat documenté
  (annoncée ⚠️), ou ajout ? La lecture proposée est la première ; elle ne change pas la release visée (aucune
  migration), seulement l'annonce.
- **Q2** — #1483 sort de l'epic : la fermer comme non voulue, ou la laisser au milestone « Plus tard » ?
- **Q3** — L'issue de la bulle « i » (74-4) : ouverte par votre agent sur le texte joint à la fiche ?
- **Q4** — #1596 : le refus par le serveur (une écriture passée reste immuable, le contrôle de compte en fin de
  période est maintenu) vous convient-il, plutôt que la confirmation actuelle ?

## Notes de version de l'epic

*(Résumé pour le mainteneur, qui assemble le `CHANGELOG.md` à la release ; le texte prêt à assembler de chaque point
est la section « Notes de version » de la fiche citée — la 74-5 n'en a pas, son résumé est écrit ici. Le fichier
d'epic n'écrit pas le `CHANGELOG.md`. Rédigé le 2026-12-03, à la clôture de l'epic. Release visée : la release « b »
qui suit la fin de l'epic, nommée par sa date ; le numéro ne s'acquiert qu'au tag.)*

⚠️ **Deux changements de contrat de l'API — corrections d'un comportement contraire au contrat documenté** (Q1,
lecture du mainteneur). La marque de version des paragraphes neufs de `docs/api-external.md` et du manuel
utilisateur est provisoire — *(depuis la v0.24.0)* au guide de l'API, « depuis la version~0.24.0 » au manuel, seule
forme depuis la revue du code d'intégration — : **à fixer au numéro du tag**
(`grep -nE "0\.24\.0" docs/api-external.md docs/manual/fr/user-manual.tex`).

- **Compte de prestataire refusé par la réconciliation générique** (74-1, #1468) : `GET /reconciliation/proposals`,
  `POST /reconciliation/manual`, `POST /reconciliation/split`, `POST /reconciliation/transactions/{id}/link` et
  `GET …/group-candidates` rendent `409 BANK_ACCOUNT_IS_PROVIDER` (`details.bankAccountId`) ; `POST
  /reconciliation/accept` rend `200` avec chaque proposition dans `failed[]`, même code, rien d'écrit ;
  `GET …/link-candidates` rend une liste vide. Restent ouverts, parce qu'ils sont le remède : `…/entry-candidates`,
  `…/link-entry` et l'annulation d'un rapprochement. Angle mort restant : #1476.
- **Réception d'un versement de prestataire écrite une seule fois** (74-2, #1596) : `POST /reconciliation/manual` et
  `/split` rendent `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (`details: { bankTransactionId, journalEntryId }`),
  et `POST /reconciliation/accept` pose ce code dans `failed[]` (`details: { journalEntryId }`), pour une transaction
  dont la réception est déjà comptabilisée par l'écriture d'un versement Stripe, PayPal ou Wise rapprochée de son côté
  prestataire. Le remède est le rattachement (`…/link-entry`).

### Migrations et sauvegarde

- **Aucune migration** (`kesh_version_min_required` inchangé) : le retour à la release précédente se fait sans
  restauration.

### Ajouts de l'API (non cassants)

- `GET /api/v1/accounts/{id}/summary` : le résumé d'un compte à une date (lecture seule, sans trace, tous les rôles,
  non servi au MCP) (74-4a).
- `alreadyBooked.providerPostedCount` dans `GET /reconciliation/proposals` (74-2).
- Contenu des exports PDF et CSV du bilan par groupes : libellé « (comptes seuls) » du sous-total des capitaux propres
  (74-3) ; les réponses JSON et la sortie de l'outil MCP `kesh_bilan` ne changent pas, sa description si.

### Nouveautés et corrections pour l'utilisateur

- **Ajouté — la bulle d'information « i » d'un compte** (74-4a, 74-4b, #1852) : à côté du numéro d'un compte dans les
  Rapports, de l'icône « Grand livre » des champs de compte, et du compte d'une ligne dans le formulaire d'écriture, la
  vue d'une écriture et les formulaires de facture et de facture fournisseur ; nom, solde d'ouverture de l'exercice,
  solde à la date, cinq derniers mouvements, « Ouvrir le grand livre » ; depuis un formulaire, les liens s'ouvrent dans
  un nouvel onglet.
- **Réconciliation** (74-1, 74-2) : un compte PayPal, Stripe ou Wise ne se rapproche que par la revue de son
  prestataire ; la réception d'un versement déjà écrit n'est plus écrite une seconde fois — *Écriture manuelle*,
  *Éclater* et *Régler plusieurs factures…* sont désactivés sur sa ligne, qui dit de la rattacher ; le refus « compte
  de prestataire » d'un lot s'affiche en clair.
- **Modifié — bilan par groupes** (74-3, #1827 point 3) : le sous-total d'un groupe des capitaux propres se lit
  « Total Capitaux propres (comptes seuls) », à l'écran, au PDF et au CSV.
- **Corrigé — Rapports** (74-5) : guillemets du nom d'un exercice propres à chaque langue dans l'en-tête d'un rapport
  (#1718) ; libellé d'un justificatif réglé dans l'ordre de mots de chaque langue (#1724) ; message d'erreur propre à
  la lecture d'un PDF de facture ou d'avoir (#1725). Les sept autres issues du lot (#1645, #1733, #1735, #1739, #1740,
  #1745, #1736) sont des tests, des commentaires et une garde du soulignement des liens, sans effet visible.
- **Corrigé — libellés d'exercice** (74-6) : la bulle dit « Solde d'ouverture de l'exercice 2026 », non plus « … de
  l'exercice Exercice 2026 » ; un exercice au nom saisi y est nommé entre guillemets, comme la partie d'un exercice dans
  l'en-tête d'un rapport, qui ne redouble plus le mot non plus. La bulle lit les cinq derniers mouvements sans trier
  toute la période (même réponse).
