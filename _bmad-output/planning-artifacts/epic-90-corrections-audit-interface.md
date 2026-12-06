# Epic 90 — Corrections nées de l'audit de l'interface (quatre P2) et le taux d'un article

*Créé le 2026-12-04 au soir, sur le plan de la v0.25.0 approuvé par le Project Lead le 2026-12-04 et son audit de l'interface (approuvé le même soir, I1 : une issue par défaut).* Branche `epic/90-corrections-audit-interface`, partie de `origin/main` à `895fa7357`. Release visée : **v0.25.0** (milestone 14, échéance 2026-12-11), numéro **provisoire**. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## Réduction (décision de Guy du 2026-12-05)

L'Epic 90 ne tient pas la v0.25.0 en entier. Il se réduit à ce qui est clos ou presque : **90-1** (#1874) et **90-3** (#1876), plus la story de solde **90-6**. Les stories non commencées **90-2** (#1875), **90-4** (#1877) et **90-5** (#1854) **sortent vers l'Epic 95** (v0.26.0), avec leurs fiches à écrire et leurs décisions D1 à D3. Motif, de Guy : « je ne veux pas d'epic qui s'étale sur plusieurs releases, afin d'éviter des confusions ». L'Epic 90 entre dans `main` une seule fois, avec la v0.25.0.

Story de solde 90-6 : plafond proposé, **aucune issue nouvelle** (les LOW des 90-1 et 90-3 ont été corrigés dans leurs stories ; leurs restes hors périmètre sont tracés en #1928 et #1929, rangés ailleurs) : elle se réduit au bilan de dette de l'epic et à la vérification que rien ne reste ouvert ; à confirmer par le Project Lead.

## Stories

Une issue de comportement par story (§ *Cadence*). Les quatre P2 de l'audit ne tiennent pas dans l'Epic 89 (six stories, solde compris, déjà pleines) ; l'Epic 90 les reçoit, avec **#1854**, sortie de l'Epic 89 (voir son fichier, § *Stories*). Cinq stories et la solde : à la borne de six.

| Story | Issue | Priorité | Modules (production) |
|---|---|---|---|
| 90-1-liste-factures-total-ttc | #1874 | P2 | `features/invoices` (page `invoices`), `kesh-i18n` |
| 90-2-accueil-ecart-releve-manuel | #1875 | P2 | `features/homepage` (`statementGap`, `BankAccountsCard`), au besoin `kesh-api`/`kesh-db` (données du relevé), `kesh-i18n` |
| 90-3-rappels-frais-sans-compte | #1876 | P2 | `kesh-db` (`company_dunning_settings`, `dunning_levels`), `kesh-api` (mêmes routes), `features/dunning` et page `settings/dunning`, `kesh-i18n` |
| 90-4-validation-facture-immuable | #1877 | P2 | `kesh-i18n` (`invoice-validate-confirm-body`, `invoice-validate-success-body`), page `invoices/[id]` (repli), manuel |
| 90-5-article-taux-tva-inactif | #1854 | P2 | `features/products` (page `products`, `openEdit`), `kesh-i18n` |
| 90-6-solde-dette-epic | — | — | dette des stories de l'epic ; plafond à fixer par le Project Lead (proposé : 3 issues) |

Ordre proposé : 90-3 d'abord (seul cas **bloquant** de l'audit : le Comptable ne peut plus enregistrer un règlement), puis 90-1, 90-2, 90-4 ; la 90-5 en dernier, quand l'Epic 70 est dans `main`.

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 90 : début ».*

- **Périmètre et issues** : #1874 (la colonne « Total » de la liste des factures affiche le HT, l'Échéancier et la fiche le TTC) ; #1875 (un « Écart » rouge à l'Accueil contre un relevé saisi à la main sans soldes) ; #1876 (un niveau de rappel avec frais s'enregistre sans compte de frais ; le règlement est refusé plus tard et le Comptable ne peut pas corriger) ; #1877 (le dialogue de validation promet une facture « immuable », qui se dévalide d'un clic) ; #1854 (un taux de TVA inactif d'un article est remplacé sans avis par la première option active, et l'enregistrement l'écrit).
- **Modules et fichiers touchés** (relevés au code de `main`, à confirmer à chaque fiche) :
  - 90-1 : `frontend/src/routes/(app)/invoices/+page.svelte` (l. 413, 430-434 : `inv.totalAmount`, clé `invoice-col-total`) ; au besoin le type de la liste (`features/invoices`) si le TTC n'y est pas encore ; i18n ; manuel (chapitre *Facturation*, déjà en langage clair).
  - 90-2 : `frontend/src/lib/features/homepage/homepage.ts` (`statementGap`), `BankAccountsCard.svelte`, tests `homepage.test.ts` ; la donnée vient de la liste des comptes bancaires (à confirmer : relevé manuel sans soldes, `bank_statements_manual`) ; manuel (chapitre *Tableau de bord*). Règle à trancher (audit C6) : ne plus calculer d'écart contre un relevé sans soldes.
  - 90-3 : `crates/kesh-api/src/routes/company_dunning_settings.rs`, `dunning_levels.rs`, `crates/kesh-db/src/repositories/company_dunning_settings.rs`, `dunning_levels.rs`, `frontend/src/routes/(app)/settings/dunning/+page.svelte`, `frontend/src/lib/features/dunning/` (`FeeAccountMissingNotice`, `fee-income-account.ts`) ; `docs/api-external.md` (refus neuf) ; manuels utilisateur et d'administration (règle visible). Variante retenue par l'audit (C4, approuvé) : **refuser l'enregistrement** d'un niveau avec frais sans compte de frais.
  - 90-4 : `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` (~l. 751, 753 en fr-CH), repli `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (~l. 2103) ; manuel (chapitre *Facturation* : règles exactes de la dévalidation, #440).
  - 90-5 : `frontend/src/routes/(app)/products/+page.svelte` (l. 317-319), tests de la page ; i18n.
- **Migration** : aucune attendue ni admise.
- **Contrat de l'API** : la 90-3 ajoute un refus (code neuf : `c`) ; refuser ce qui était accepté se dit ⚠️ en tête des notes de version. Rien d'autre.
- **Release visée** : v0.25.0. Si la semaine ne suffit pas, la 90-5 sort la première (elle attend l'Epic 70), puis la 90-2.
- **Dépendances** :
  - **la 90-5 dépend de l'entrée de l'Epic 70 dans `main`** : la 70-1b récrit `products/+page.svelte` (`openEdit`, prix datés, #881, #1371). Sa fiche se valide après cette entrée ou sur la branche de release qui porte l'Epic 70 (règle du 2026-12-04).
  - **la 90-3 précède la 91-1a** (Paramètres en onglets, Epic 91), qui déplace `settings/dunning` dans l'onglet Rappels : la 91-1a part de la 90-3 fusionnée, ou le second arrivé résout. La décision A3 de l'audit (lecture des réglages Rappels pour le Comptable et la Consultation) est portée par la 91-1b, non par la 90-3.
- **Recoupements de fichiers** (contrôle du 2026-12-04) :
  - **Contributeur, Epics 81 à 88 (TVA)** : la 90-5 touche le choix du taux de TVA d'un article ; sa conception TVA fait de la ligne un **code** TVA et nomme comme fichiers communs le formulaire de facture et `vat_rates.rs` (que la 90-5 ne touche pas). **À soumettre à son agent avant la fiche** (règle du 2026-12-04). La 90-1 ne touche pas `invoices.rs` côté serveur, sauf si le TTC manque à la liste : alors recoupement avec son fichier commun `crates/kesh-db/src/repositories/invoices.rs`, à déclarer. Rien d'autre, hors catalogues i18n et manuels.
  - **Epic 70** : 90-5 (ci-dessus). La 90-1 et la 90-4 touchent les pages `invoices` et `invoices/[id]`, que l'Epic 70 ne touche pas à ce jour (il touche `InvoiceForm.svelte` et `ProductPicker.svelte`).
  - **Epic 79** : aucun fichier commun.
  - **Epic 77** : la 77-0 (dans `main` ce soir) découpe les manuels en chapitres ; toutes les stories qui écrivent au manuel partent de `main` après elle, sinon procédure « Reporter une branche » (`docs/manual/README.md`). Le chapitre *Facturation* est déjà réécrit (77-1a) : la 90-1 et la 90-4 y écrivent selon le guide de rédaction et le glossaire.
  - **Epic 89** : la 89-4 touche aussi la facture client (`InvoiceForm.svelte`), pas les pages de la 90-1 ni de la 90-4.
  - **Epic 91** : 90-3 et 91-1a (page `settings/dunning`), ci-dessus.
- **Issues peu coûteuses des modules touchés** : aucune retenue ici ; elles vont à l'Epic 91.
- **Story de solde** : 90-6, plafond à fixer par le Project Lead.

## Décisions à prendre (Project Lead)

- **D1 (90-2)** : ne plus calculer d'écart contre un relevé saisi sans soldes (règle proposée par l'audit, C6), ou afficher autre chose qu'un écart rouge.
- **D2 (90-4)** : le mot qui remplace « immuable » (proposition : « validée ; elle se modifie seulement après dévalidation, tant qu'aucun règlement ni rappel ne la retient »), à aligner sur le glossaire de l'Epic 77.
- **D3 (90-5)** : avertir et garder le taux inactif, ou obliger à choisir ; à soumettre aussi à l'agent du contributeur.

## Story de solde 90-6 — close vide (2026-12-06)

Bilan de dette de l'epic, plafond « aucune issue nouvelle » (Guy, 2026-12-05). Les LOW des 90-1 et 90-3 ont été corrigés dans leurs stories (règle du 2026-11-27). Les restes hors périmètre sont déjà tracés : **#1928** (90-1 : colonne « Total » des lignes de facture au HT ; passée à la 94-8), **#1929** (90-1 : export CSV de l'Échéancier et tri affiché ; « Plus tard »), **#1924** (90-3 : messages « choisissez un compte dans Administration → Facturation » adressés à un Comptable). Aucune dette nouvelle : la 90-6 se clôt sans code, comme la solde de l'Epic 52.
