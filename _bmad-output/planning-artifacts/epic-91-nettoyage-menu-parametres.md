# Epic 91 — Nettoyage de la semaine, et Menu et Paramètres (tranche 1)

*Créé le 2026-12-04 au soir ; mis à jour le même soir (91-1 découpée, 91-3 sortie vers la v0.26.0, 91-6 de solde, décisions du Project Lead), sur le plan de la v0.25.0 approuvé par le Project Lead le 2026-12-04 et son audit de l'interface (A1 à A6, C2 et C11 approuvés ; plan dans `kesh-gate-logs/ux-audit/analyses/architecture.md`, maquette `maquette-menu.html`, réponses dans la page de décision `2026-12-05-audit-interface-reponses.html` du dossier de projet).* Branche `epic/91-nettoyage-menu-parametres`, partie de `origin/main` à `895fa7357`. Release visée : **v0.25.0** (milestone 14, échéance 2026-12-11), numéro **provisoire**. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

C'est l'**epic de nettoyage** de la semaine (§ *Cadence* : issues sans risque, 10 à 15 par story, regroupées par module), plus **deux stories à part**, la 91-1a et la 91-1b (la 91-1 découpée), qui changent l'interface et le manuel sans règle comptable.

## Stories

| Story | Issues | Nombre | Modules (production) |
|---|---|---|---|
| 91-1a-menu-parametres-onglets | #1252 (CR), #1248 | 2 | voir § 91-1a |
| 91-2-champ-de-compte-et-listes-de-choix | #1005, #1081, #1085, #1166, #1168, #1170, #1185, #1186, #1238, #1335 | 10 | `features/journal-entries` (`AccountAutocomplete`), `components/invoices` (`ContactPicker` seul), `features/contacts` (`ContactPersonsManager`), `features/bank-accounts` (`maxlength`), `kesh-i18n` |
| ~~91-3-ecrans-parametres-et-administration~~ — **sortie vers un epic ultérieur (v0.26.0)** | #740, #801, #804, #991, #997, #1001, #1011, #1014, #1129, #1144 | 10 | voir ci-dessous (décision du 2026-12-04) |
| 91-4-tests-et-gardes-du-serveur | #758, #761, #806, #867, #914, #1043, #1059, #1111, #1130, #1133, #1134, #1135, #1136, #1137, #1138 | 15 | tests seulement, et des commentaires de code (`#867`, `#1138`) |
| 91-5-textes-des-refus-et-documentation | #1042, #1065, #1068, #1069, #1075, #1092, #1104, #1106, #1110, #1113, #1128, #1145, #1201 | 13 | `kesh-i18n` (refus), `kesh-api` (texte et garde du refus du PDF), `docs/` (guide de l'API, `MULTI-TENANT-SCOPING-PATTERNS.md`), manuel, fiches passées de `_bmad-output/` |
| 91-6-solde-dette-epic | — | — | dette des stories de l'epic ; plafond proposé : 3 issues, à fixer par le Project Lead |
| 91-1b-menu-administration-droits | #1883, #1884, #1885, #1886, #1887 | 5 | voir § 91-1b |

**Total : 38 issues sans risque (91-2, 91-4, 91-5), 2 à la 91-1a et 5 à la 91-1b : 45 issues dans l'epic ; la 91-3 (10 issues) est sortie.** Six stories : 91-1a, 91-1b, 91-2, 91-4, 91-5 et la 91-6 de solde.

### Choix des issues de nettoyage

Issues ouvertes P3 et P4, **les plus anciennes d'abord**, retenues si elles sont sans risque (textes, traductions, manuel, cosmétique, tests, dette d'un même module ; ni règle métier, ni migration, ni changement d'API), relevées le 2026-12-04 par `gh issue list` en lecture seule. **Écartées** :

- les issues citées par un fichier d'epic ouvert ou réservé (Epics 37 à 40, 46, 51, 54, 55, 62, 68, 70, 72, 74, 77, 78, 79, 80) ;
- la TVA (Epics 81 à 88 du contributeur) et les prestataires PayPal, Wise et Stripe (domaine du contributeur : #1567, #1569, #1578, #1579, #1593, #1598, #1614, #1625, #1630, #1635, #1662, #1663, #1665, #1672…) ;
- les issues au milestone « Plus tard » ou v0.26.0 (rangées par le Project Lead), sauf celles que la 91-1a et la 91-1b corrigent ;
- les **défauts de comportement P3** (une issue par story) : #1013, #1181, #1820, et les fins d'envoi sur fenêtre rouverte (#1412, #1417, #1418, #999, P4 mais de comportement), restés au milestone v0.25.0 sans epic — voir le rapport du kickoff ;
- les dates de test de 2026 (#1125, KF-060, fiche 73-2a sortie, campagne de fin décembre) et ses voisines (#1140, #1141, #1197, #1205) ;
- les couleurs du thème (#645, #1866) et les composants communs : chantier « Socle » de l'audit (C1), release suivante ;
- les lots de LOW anciens qui mêlent comportement et texte (#738, #765 à #794, #875, #892, #893), à scinder d'abord ;
- #1675 (paramètres de période des rapports par l'API) : recoupe l'Epic 92 et l'epic TVA-3 du contributeur.

## 91-1a et 91-1b — Menu et Paramètres, tranche 1 (deux stories à part)

**Objet** : la tranche 1 du plan approuvé (`architecture.md` § 6) — Paramètres en sept onglets à adresse propre, le groupe Administration du menu dans sa forme finale, les liens morts selon le rôle corrigés.

- **Paramètres en onglets verticaux**, dans un groupe de routes `frontend/src/routes/(app)/settings/(onglets)/` (sans changer d'URL) : Organisation `/settings/organization` (neuve) ; Comptabilité `/settings/accounting` (neuve) ; TVA `/settings/vat` (neuve ; taux, et les **comptes TVA** sortis de Facturation) ; Facturation `/settings/invoicing` ; Rappels `/settings/dunning` ; E-mails `/settings/email-templates` (avec l'e-mail d'essai et, décision **A2**, les textes des rappels par niveau, rattachés à leur niveau ; renvoi depuis Rappels) ; Utilisateurs `/settings/users` (neuve ; avec le délai d'inactivité).
- **Redirections** : `/settings` → `/settings/organization` ; `/settings/vat-rates` → `/settings/vat` ; `/users` → `/settings/users`.
- **Déplacements** : le verrou de période rejoint *Exercices comptables* (I-08) ; les cartes en doublon (Comptes bancaires, Exercices) disparaissent ; les Clés API vont dans *Intégrations*.
- **Menu, groupe Administration final** : Paramètres, Intégrations (onglets Clés API · Serveur MCP · Prompts · Envois, adresses gardées), Sauvegarde et restauration (onglets, adresses gardées), Export des données, Journal d'audit. Les sept autres entrées forment le groupe d'attente « Référentiels » (décision **A6**) jusqu'à la tranche 2.
- **Rôles** (V-01 à V-06, décisions **A3** et **A4**) : un lien, une carte ou un onglet ne se montre qu'aux rôles qui peuvent ouvrir sa page ; TVA, Rappels et Facturation se lisent par tous les rôles et se modifient par l'Administrateur seul ; l'onglet Envois MCP ne se montre qu'à l'Administrateur. → #1883 à #1887.
- **Manuel** : chapitres *Paramètres* (aujourd'hui dans les chapitres utilisateur concernés) et *Administration*, et la navigation ; **qui peut lire et modifier chaque onglet** s'écrit au manuel (règle visible). Recette visuelle de chaque onglet et du menu par rôle.

**Modules** : `routes/(app)/settings` et `routes/(app)/users`, `routes/(app)/admin`, le layout `routes/(app)/+layout.svelte`, un composant d'onglets partagé (#1248), `features/settings`, `features/vat-rates`, `features/invoicing`, `features/dunning`, `features/email-templates`, `features/api-keys`, `features/mcp-*`, `kesh-i18n` ; **et `kesh-api`** si A3 ouvre en lecture des routes aujourd'hui réservées à l'Administrateur (taux de TVA, réglages des rappels) — c'est un **ajout** au contrat (`c`), mais une règle « qui peut faire quoi » qui change.

**Découpage décidé** (Project Lead, 2026-12-04, voir § *Décisions du Project Lead*) : la 91-1 touchait plus de cinq modules ; elle se découpe avant `bmad-create-story`, la 91-1b prenant la place de l'ancienne 91-6. **91-1a** : le composant d'onglets (#1248) et Paramètres en sept onglets avec leurs adresses et redirections (#1252), le déplacement du verrou de période vers *Exercices comptables* et la disparition des cartes en doublon ; modules `routes/(app)/settings` et `routes/(app)/users`, composant d'onglets partagé, `features/settings`, `features/vat-rates`, `features/invoicing`, `features/dunning`, `features/email-templates`, `kesh-i18n`, manuel (chapitre *Paramètres*). **91-1b** : le groupe Administration du menu dans sa forme finale (Intégrations avec les Clés API, Sauvegarde et restauration en onglets, Export des données, Journal d'audit, groupe d'attente « Référentiels »), les droits de lecture par rôle (décisions A3 et A4) et #1883 à #1887 ; modules `routes/(app)/admin`, `routes/(app)/+layout.svelte`, `features/api-keys`, `features/mcp-*`, `features/settings` (garde par rôle), `kesh-api` (ajout de droits de lecture), `kesh-i18n`, manuel (chapitre *Administration* et navigation ; **qui lit et qui modifie chaque onglet** s'écrit au manuel). La 91-1b part de la 91-1a fusionnée. Chacune garde sa boucle de revue et sa recette visuelle (menu par rôle, chaque onglet).

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 91 : début ».*

- **Périmètre et issues** : ci-dessus (55 issues : 2 à la 91-1a, 5 à la 91-1b, 48 au nettoyage).
- **Modules et fichiers touchés** (principaux) :
  - 91-1a et 91-1b : § 91-1a et 91-1b.
  - 91-2 : `frontend/src/lib/features/journal-entries/AccountAutocomplete.svelte` (+ test), `frontend/src/lib/components/invoices/ContactPicker.svelte` (+ test), `frontend/src/lib/features/contacts/ContactPersonsManager.svelte`, page `bank-accounts` (`maxlength` de la description), catalogues i18n.
  - 91-3 (sortie vers la v0.26.0, à relever à sa reprise) : page `settings` (société, verrou de période), `frontend/src/lib/features/settings/`, `features/admin-backup/` (écran de la sauvegarde automatique, test `AutoBackupSection`), `features/mcp-server/`, catalogues i18n.
  - 91-4 : tests de `crates/kesh-api/tests/` (garde `audit_acteur`, journal MCP, contrat MCP), `crates/kesh-db/` (tests de `document_storage`, `RELEASE_LOCK`, comptes désignés de mauvais type), garde i18n de `kesh-i18n`, commentaires Rust (`is_overdue`, état `open` d'une facture fournisseur).
  - 91-5 : `crates/kesh-i18n/locales/*/messages.ftl` (refus du PDF, compte désigné de mauvais type), `crates/kesh-api/` (garde des phrases du refus du PDF), `frontend/src/lib/features/reconciliation/already-booked.ts` (en-tête), `frontend/src/lib/shared/utils/local-date-guard.test.ts` (commentaire), `docs/api-external.md` (413 du dé-rapprochement), `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, manuel (rappels par lot), `_bmad-output/implementation-artifacts/35-6-solde-ouverture-saisie.md` (fiche passée), fixture du solde d'ouverture.
- **Migration** : aucune attendue ni admise.
- **Contrat de l'API** : aucun changement au nettoyage ; à la 91-1b, un éventuel élargissement des droits de lecture (ajout, `c`).
- **Release visée** : v0.25.0. Ce qui ne tient pas sort vers l'epic de nettoyage suivant : la 91-3 est déjà sortie (v0.26.0) ; si la semaine ne suffit pas, la 91-5 sort ensuite.
- **Dépendances** :
  - **la 91-3 (sortie vers la v0.26.0) se reprendra après la 91-1a et la 91-1b** : elle corrige des écrans (société, verrou de période, sauvegarde automatique, serveur MCP) que la 91-1a et la 91-1b déplacent dans des onglets ; la fiche de la 91-3 relit les lignes après elles.
  - **la 91-1a après la 90-3** (Epic 90 : refus d'un niveau de rappel avec frais sans compte, page `settings/dunning`), ou le second arrivé résout.
  - les 91-2, 91-4 et 91-5 sont indépendantes.
- **Recoupements de fichiers** (contrôle du 2026-12-04) :
  - **Contributeur, Epics 81 à 88 (TVA)** : la 91-1a crée l'**onglet TVA** (`/settings/vat`), où ses réglages TVA prendront place (annoncé à son agent le 2026-12-04) ; elle **déplace** la section « Comptes TVA » de `settings/invoicing` et la page `settings/vat-rates`. Son agent doit le savoir avant d'écrire ses écrans de réglages : **à lui soumettre avec la liste du nettoyage** (règle du 2026-12-04). Aucune issue du nettoyage ne touche ses fichiers communs ; les catalogues i18n et les manuels, un bloc chacun.
  - **Epic 70** : la 91-2 touche `components/invoices/ContactPicker.svelte`, voisin d'`InvoiceForm.svelte` et `ProductPicker.svelte` que la 70-1b modifie ; fichier distinct, pas de conflit attendu. La 91-1a touche `settings/invoicing` ; l'Epic 70 ne le touche pas à ce jour (l'Epic 80 prévoit des réglages des factures récurrentes, plus tard, dans l'onglet Facturation).
  - **Epic 79** : la 79-2a/79-2b touche `crates/kesh-api/src/routes/{admin,backup_schedule}.rs` et le manuel d'administration (sauvegardes). La 91-1b (onglets Sauvegarde et restauration) et la 91-3 (sortie ; #740, écran de la sauvegarde automatique) touchent l'écran correspondant, non ces routes ; le chapitre d'administration *Sauvegarde et restauration* est commun : le second arrivé résout.
  - **Epic 77** : la 77-0 (dans `main` ce soir) découpe les manuels par chapitre ; l'epic part de `main` après elle pour toute écriture au manuel, sinon procédure « Reporter une branche ». La 91-1a et la 91-1b réécrivent le chapitre *Paramètres* et celui de l'*Administration* : ils doivent suivre le guide de rédaction de l'Epic 77, et **la story 77-16 (administration) et les chapitres utilisateur concernés s'appuieront sur ce texte** — à coordonner avec l'Epic 77 (le Project Lead dit si la 91-1a et la 91-1b livrent un chapitre « réécrit » au sens de l'Epic 77).
  - **Epic 89** : la 91-2 et la 89-5 touchent la page `bank-accounts` (lignes différentes). **Epic 90** : 90-3 et 91-1a, ci-dessus.
  - **Epic 68 (budgets)** et **Epic 72 (comptes clients)** : la 91-1a et la 91-1b ne créent pas leurs entrées ; elles prendront leur place cible (§ 3.5 du plan) dans leurs propres epics.
- **Issues peu coûteuses des modules touchés** : c'est l'objet même de l'epic.
- **Story de solde** : 91-6, plafond proposé de 3 issues, à fixer par le Project Lead (décision du 2026-12-04, ci-dessous).

## Décisions du Project Lead

- **2026-12-04, Guy, découpage de la 91-1.** La story du menu se découpe en **91-1a** (composant d'onglets et Paramètres en sept onglets avec leurs adresses) et **91-1b** (groupe Administration et droits de lecture par rôle). **La 91-1b prend la place de la 91-6.** Répartition des issues : #1252 et #1248 à la 91-1a ; #1883, #1884, #1885, #1886 et #1887 (liens morts et droits par rôle, V-01 à V-06) à la 91-1b. *À vérifier à la fiche de la 91-1a* : si l'une des issues #1883 à #1887 porte sur une page que la 91-1a déplace (par exemple un onglet de Paramètres), elle passe à la 91-1a ; le total de sept reste inchangé.
- **2026-12-04, Guy, la règle s'applique telle qu'écrite** (« au plus six stories, story de solde comprise » ; « une story de solde à la fin de chaque epic ») : **la 91-3 est sortie vers un epic ultérieur, la v0.26.0**, avec ses dix issues (#740, #801, #804, #991, #997, #1001, #1011, #1014, #1129, #1144), et remplacée par la **91-6, story de solde** (plafond proposé : 3 issues). L'epic compte donc 91-1a, 91-1b, 91-2, 91-4, 91-5 et 91-6. Les issues de la 91-3 passent au milestone v0.26.0 (décision d'orchestration ; action GitHub non faite ici). La 91-3 reste à reprendre après la 91-1a et la 91-1b, qui déplacent ses écrans.
