# Epic 80 — Baux et loyers

*Recadré le 2026-12-05 sur les baux et les loyers, d'après les décisions de Guy du même jour
(`gestion/decisions.md`, « 2026-12-05 après-midi, Epic 80 »). Il remplace l'Epic 80 « Factures récurrentes :
loyers, abonnements, cotisations », né le 2026-12-03 du découpage de l'Epic 70, qui n'avait jamais commencé.
Branche `epic/80-baux-loyers`, partie de `origin/main` à `3c4742202` (après la v0.24.1). Issue principale : **#223**
(P2), pour son versant « loyers » ; abonnements et cotisations restent à #223 pour un epic ultérieur.*

**Échéance.** Guy facture ses loyers dans Kesh dès **janvier 2027**. **Repli** : si l'epic n'est pas dans `main` vers
le **30 décembre 2026**, Guy fait ses factures de janvier à la main ; il est présent pendant les fêtes pour mettre le
NAS à jour.

## Objet

Tenir dans Kesh la **fiche de bail** — le contrat d'un loyer — et produire chaque mois, d'un geste, les **brouillons
des factures** de loyer et d'acompte de charges de tous les baux, à relire puis à valider en lot. Le loyer n'est pas
un article : il vit dans la fiche de bail, avec son historique.

## Décisions de Guy (2026-12-05)

- **B1 — La fiche de bail** est le contrat récurrent d'un loyer. Elle porte : les parties et l'objet (locataire,
  objet loué, adresse) ; les dates (entrée, durée fixe ou indéterminée, fin éventuelle) ; le **loyer mensuel et son
  historique** (montant, valable dès telle date) ; l'**acompte de charges** ; l'échéance (payable d'avance le 1er) ;
  le préavis et les termes de résiliation ; le taux de référence et l'IPC à la signature, la date de la dernière
  adaptation (information seulement) ; la **garantie** (case à cocher, montant, banque, date — information seulement,
  aucune écriture) ; une remarque ; le **compte de produit** et le **traitement TVA**, portés par la fiche avec des
  valeurs proposées (« Produits des loyers », « exclue, art. 21 LTVA »).
- **B2 — Le loyer n'est plus un article.** L'epic ne passe pas par les prix datés de l'Epic 70 et n'en dépend plus.
- **B3 — Deux factures séparées par bail et par mois** : le loyer, et l'acompte de charges, chacune sur son propre
  compte. Le module des charges (décompte) viendra plus tard (#877).
- **B4 — Factures datées du 1er du mois**, jour calendaire ; échéance le 1er.
- **B5 — Un paiement reçu d'avance** passe par un compte « loyers reçus d'avance » (option A de l'analyse) : une
  phrase au manuel, sans code.
- **B6 — Une période annulée par un avoir reste « facturée »** ; on la refait à la main.
- **B7 — La facture mentionne la période concernée** (« Loyer du 01.01.2027 au 31.01.2027 ») et, si possible, aussi
  le message de la QR-facture.
- **B8 — Hors de l'epic** : abonnements et cotisations, contact « membre », création en série ; ils réutiliseront
  plus tard le moteur, avec des articles. Le **rapprochement par IBAN** (ancienne 80-3) sort aussi.

Les décisions D1 à D11 de l'ancien Epic 80 (reprises de l'Epic 70) ne valent plus que là où elles ne contredisent pas
B1 à B8 : D1 (clients seulement), D3 (une facture est toujours produite), D4 (rien n'entre dans les livres sans geste
de l'utilisateur : brouillons, puis validation en lot ; pas de tâche planifiée). **Ne valent plus** : D2 (révisée par
B3), D5, D7 et D8 (prix datés et prorata par l'article, remplacés par B1 et B2), D9 (envoi par e-mail du lot : hors
de la première version, voir Q-E3), D10 (contrat générique : B8), D11 (sans objet).

## Stories

| Story | Objet | Modules (≤ 5) | Migration |
|---|---|---|---|
| **80-1a-fiche-de-bail** | la fiche de bail : table, historique du loyer et de l'acompte, règles et refus, routes, écran (liste et fiche), sauvegarde, import, export, manuel | **5** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `<horodatage>_leases.sql` |
| **80-2a-lot-du-mois-serveur** | « Préparer les factures du mois » : pour chaque bail actif, brouillon de la facture de loyer et, si l'acompte n'est pas nul, de la facture d'acompte, datées du 1er, échéance le 1er ; **garde d'unicité (bail, type, période) en base** ; période sur la ligne de facture et dans le message de la QR-facture ; compte rendu bail par bail, **dont le bail dont le locataire n'a pas d'adresse complète** (le PDF de sa facture exige un NPA et une localité, F17 de la 80-1a) ; validation en lot selon le **pattern batch** (`FailedProposal`) | **4** : `kesh-core` (période, libellés), `kesh-db` (**migration** : colonnes du lien bail–facture et contrainte unique), `kesh-api`, `kesh-i18n` | **oui** : `<horodatage>_invoice_lease_period.sql` |
| **80-2b-lot-du-mois-ecran** | l'écran du lot : choix du mois, aperçu, compte rendu, validation en lot, **PDF du lot** (un seul fichier à imprimer ; **il ne se produit pas pour un bail dont le locataire n'a pas d'adresse complète**, F17 de la 80-1a, et le compte rendu le dit) ; manuel, recette visuelle, E2E | **≤ 4** : `frontend/…/leases`, `kesh-api` (route du PDF du lot), `kesh-qrbill` si l'assemblage du PDF s'y fait, `kesh-i18n` | non |
| **80-3-solde** | dette des stories de l'epic, plafonnée à **6 issues** | selon la dette | non |

L'ancienne 80-2 (« préparation du lot du mois ») touchait six modules (`kesh-core`, `kesh-db`, `kesh-api`,
`kesh-i18n`, le frontend, `kesh-qrbill` pour le PDF du lot) : **découpée au kickoff** en 80-2a (serveur) et 80-2b
(écran et PDF), règle de splitting préventif. Signal déclaré au Project Lead avec ce kickoff. La 80-1a touche
**cinq** modules : à la limite. Si sa validation recycle, l'écran sort en **80-1b** (le serveur reste en 80-1a).
Depuis la validation P1 de la 80-1a, la **coupe est gratuite** : ses tâches T1 à T5 forment un état serveur complet
(gate complet et push à la fin de T5), et l'écran, le chapitre « Baux et loyers » et la recette visuelle peuvent
sortir en 80-1b sans rien défaire. **La décision de couper revient à Guy.**

**Ordre** : 80-1a, puis 80-2a, puis 80-2b, puis 80-3. La 80-2a dépend de la table des baux (80-1a) : elle peut
partir de la tête de T5 de la 80-1a, sans attendre l'écran ; la 80-2b de la route du lot (80-2a).

**Taille** : quatre stories, sous la borne de l'epic (une semaine). Les P3 et P4 peu coûteuses des modules touchés
(§ Issues) s'y ajoutent sans dépasser cette borne.

### Ce que chaque story porte au manuel (rappel, détail dans les fiches)

- **80-1a** : chapitre neuf « Baux et loyers » du manuel de l'utilisateur (FR) : chaque règle et chaque refus de la
  fiche de bail, les droits ; les phrases « hors sujet » de l'analyse des loyers (garantie hors des livres,
  adaptation du loyer non calculée, rappel de niveau 3 qui n'est pas la mise en demeure de l'art. 257d CO, colocation,
  résiliation dans Kesh qui ne vaut pas résiliation du bail, modèle d'e-mail du niveau 3 qui emploie le mot « mise en
  demeure » sans en avoir l'effet) ; correction de la phrase « le niveau 3 … est la mise en demeure » du chapitre de
  la facturation et des entrées « Mise en demeure » et « Rappel » du glossaire ; manuel d'administration : sauvegarde
  d'avant la mise à jour (migration), paragraphe « Compatibilité » des sauvegardes (les deux directions), fichiers
  neufs de l'export. Le **texte du modèle d'e-mail** du niveau 3 n'est pas dans l'epic : issue à ouvrir par
  l'orchestrateur, décision de Guy.
- **80-2a / 80-2b** : le lot (préparer, relancer, période déjà facturée, période annulée par un avoir qui reste
  facturée — B6 —, exercice 2027 à créer avant le lot de janvier, brouillons qui ne suivent pas les changements de la
  fiche), le **paiement reçu d'avance** par le compte « loyers reçus d'avance » (B5), la période dans la QR-facture.

## La période dans la QR-facture (proposition pour la 80-2a)

**Aujourd'hui** (`crates/kesh-api/src/routes/invoice_pdf_service.rs`, `qr_unstructured_message`, l. 385, et
`build_qrbill_inputs`, l. 503-516) : le champ « message non structuré » (`Ustrd`, 140 caractères au plus,
`kesh_qrbill::validation::USTRD_MAX`) porte « `<préfixe> <numéro>` », soit « Facture F-2027-0001 » (clé
`invoice-qr-message-prefix`, dans la langue du document) ; un rappel porte « Rappel N de la facture X »
(`reminder-qr-message-prefix`). Le rapprochement lit la **présence du numéro** dans ce message, non le préfixe.

**Proposé** : la facture issue d'un bail ajoute la période après le numéro, séparée par une virgule, en caractères
ASCII seulement (le jeu de caractères de la QR-facture refuse le tiret demi-cadratin et le point médian) :

| Facture | Message (FR) | Longueur |
|---|---|---|
| loyer | `Facture F-2027-0001, loyer du 01.01.2027 au 31.01.2027` | 54 |
| acompte | `Facture F-2027-0002, acompte de charges du 01.01.2027 au 31.01.2027` | 67 |
| loyer (DE) | `Rechnung F-2027-0001, Mietzins vom 01.01.2027 bis 31.01.2027` | 60 |

- Les deux formules vivent dans les quatre catalogues (clés `lease-qr-period-rent`, `lease-qr-period-charges`, avec
  `$from` et `$to` au format `JJ.MM.AAAA`).
- **Le numéro ne se coupe jamais** : si le message dépasse 140 caractères (un préfixe très long), c'est la période
  qui tombe, puis le préfixe, comme aujourd'hui. Un test borne la plus longue des quatre langues avec un numéro de
  la longueur maximale.
- Le **rappel** d'une telle facture garde son message actuel (« Rappel N de la facture X ») : la période est déjà sur
  la facture rappelée.
- La période figure aussi dans la **désignation de la ligne** : « Loyer du 01.01.2027 au 31.01.2027 — <objet loué> »
  et « Acompte de charges du 01.01.2027 au 31.01.2027 — <objet loué> ».

## Section de lancement

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, sous l'objet « [Kesh synchro] Epic 80 : début ».*

### Périmètre

Fiche de bail, préparation du lot mensuel des factures de loyer et d'acompte, validation en lot, PDF du lot. Hors
périmètre (B8) : abonnements, cotisations, création en série, envoi du lot par e-mail (Q-E3), rapprochement par IBAN,
prorata d'entrée et de sortie (Q-E2), décompte des charges (#877), calcul des adaptations de loyer.

### Modules et fichiers touchés, par story

| Story | Modules | Fichiers principaux |
|---|---|---|
| 80-1a | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | `kesh-core/src/leases/` (neuf) ; `kesh-db/migrations/<horodatage>_leases.sql`, `entities/lease.rs`, `repositories/leases.rs` (neufs), `backup.rs`, `errors.rs` et `repositories/invoices.rs` (fonction pure partagée `revenue_account_rejection`), `test-schema/` (régénéré), `tests/migrations_upgrade_path.rs` ; `kesh-api/src/routes/leases.rs` (neuf), `lib.rs`, `errors.rs`, `audit_labels.rs`, `exports/global.rs`, `exports/csv_tables.rs`, `routes/invoices.rs` (extraction de la garde du contact, en enveloppe), `repositories/accounts.rs` (désignation d'un compte par un bail, F18), `docs/manual/chapitres.txt`, `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`, `comptabilite-multi-devises.tex` (gains et pertes de change, F18), `administration/le-serveur-mcp.tex` (règle « mêmes tables »), tests `onboarding_audit_e2e.rs`, `admin_full_export_e2e.rs`, `audit_route_registry.rs` ; `kesh-i18n/locales/*/messages.ftl` (dont le texte de l'export, « 33 tables ») ; `frontend/src/lib/features/leases/` et `frontend/src/routes/(app)/leases/` (neufs), `routes/(app)/+layout.svelte` (menu), `routes/(app)/export/+page.svelte` (repli) ; `docs/manual/fr/chapitres/utilisateur/baux-et-loyers.tex` (neuf), `facturation.tex`, `annexes.tex`, `exports-de-souverainete.tex`, `user-manual.tex`, `administration/sauvegarde-et-restauration.tex`, `administration/mise-a-jour-de-kesh.tex`, `administration/securite.tex` (compte du registre d'audit) ; `docs/api-external.md`, `docs/migrations-idempotence-audit.md` |
| 80-2a | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | `kesh-db/migrations/<horodatage>_invoice_lease_period.sql`, `repositories/invoices.rs`, `repositories/leases.rs`, `backup.rs` ; `kesh-api/src/routes/leases.rs` (lot), `routes/invoice_pdf_service.rs` (message de la QR) ; catalogues |
| 80-2b | `frontend/…/leases`, `kesh-api`, `kesh-i18n`, peut-être `kesh-qrbill` | écran du lot, route du PDF du lot ; manuel |

**Recoupements à surveiller** : `crates/kesh-db/src/backup.rs` et `crates/kesh-db/tests/migrations_upgrade_path.rs`
(toute branche qui ajoute une migration : l'Epic 70 sur `epic/70-factures-recurrentes`, les epics de la TVA du
contributeur) — les compteurs se recomptent après la fusion ; `docs/manual/fr/chapitres/utilisateur/facturation.tex`
et `annexes.tex` (Epic 77, réécriture des manuels : la 80-1a n'y change qu'une phrase et une définition) ;
`crates/kesh-api/src/routes/invoice_pdf_service.rs` (80-2a) ; les epics 81 à 88 (TVA, réservés au contributeur), pour
le classement « exclue » d'un taux de 0 % (Q-E4).

### Migrations

- **80-1a** : `<horodatage>_leases.sql` — tables `leases` et `lease_rents`, ajouts seuls, aucune donnée écrite.
- **80-2a** : `<horodatage>_invoice_lease_period.sql` — colonnes du lien entre une facture et son bail (bail, type,
  début et fin de période), contrainte unique (bail, type, début de période), ajouts seuls.
- Les deux sont **non breaking** (pas de bump de `kesh_version_min_required`, qui reste 0.17.6). La release fait monter
  **`b`** ; la sauvegarde complète d'avant la mise à jour (base, `.keshbackup`, dossier des documents) est
  obligatoire, écrite en tête des notes de version et au manuel d'administration. Horodatages fixés au T0 de chaque
  story, strictement postérieurs à toute migration de `main` et des branches d'epic ouvertes.

### Release visée

**v0.26.0** (numéro provisoire jusqu'au tag), au plus tard le **30 décembre 2026** dans `main`.

### Dépendances

- **dépend de** : rien (l'Epic 70 n'est plus une dépendance, B2).
- **bloque** : rien.
- **voisin de** : #877 (décompte des charges), Epic 70 (prix datés, pour les abonnements futurs), Epics 81 à 88
  (TVA), Epic 77 (manuels).

### Issues

- **#223** (P2) : versant loyers. Elle **reste ouverte** après l'epic (abonnements et cotisations, B8) ; ses commits
  la citent en `refs #223`.
- Issues P3 et P4 peu coûteuses des modules touchés : à relever au kickoff par le Project Lead (aucune commande `gh`
  n'a été lancée pour ce fichier) et à déclarer ici avant la première fiche de développement.

## Questions ouvertes (au Project Lead)

- **Q-E1 — Le compte de l'acompte de charges.** Kesh n'accepte sur une ligne de facture qu'un compte de **produit**
  (refus `NOT_REVENUE`, `crates/kesh-db/src/repositories/invoices.rs`, l. 711-713). Un acompte de charges se tient
  d'ordinaire au **passif** (#877). *Recommandation* : en attendant #877, un compte de produit dédié (« Acomptes de
  charges »), choisi dans la fiche ; le décompte de #877 corrigera. Changer la règle des lignes de facture est hors de
  l'epic.
- **Q-E2 — Prorata d'entrée et de sortie.** Un bail commencé le 15 ou fini le 15 : *recommandation* : pas de prorata
  dans cette version ; le brouillon du premier ou du dernier mois se corrige à la main avant validation (une phrase
  au manuel). C'est un cas rare pour un ou deux baux, qui ne fausse pas les comptes puisque la facture se relit.
  La phrase du manuel s'écrit au chapitre des baux (80-1a) : à trancher avant sa tâche T7.
- **Q-E3 — Envoi du lot par e-mail.** *Recommandation* : hors de cette version (papier et PDF du lot seulement) ;
  chaque facture validée s'envoie déjà une à une depuis sa fiche.
- **Q-E4 — TVA « exclue » à 0 %.** La fiche porte un **taux** (comme un article), proposé à 0 % et libellé « exclue
  (art. 21 LTVA) » ; Kesh ne distingue pas aujourd'hui « exclue » d'« exonérée » au décompte de TVA. Pour un bailleur
  non assujetti, sans effet. *Recommandation* : s'en tenir au taux ; la distinction relève des epics de la TVA.
