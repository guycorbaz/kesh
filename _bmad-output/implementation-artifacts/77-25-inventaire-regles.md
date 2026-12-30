# 77-25 — Inventaire des règles : les annexes des deux manuels

Établi le 2026-12-29 sur la branche `story/77-25-annexes` (version 0.32.0). Une ligne par
règle visible. Les définitions de comptabilité générale, sans comportement de Kesh, sont
groupées.

**Sorts** : *garder* (vraie), *corriger* (fausse ou incomplète), *renvoyer* (écrite
ailleurs : l'annexe n'en garde qu'un renvoi ou une définition courte), *retirer* (motif dit),
*ajouter* (absente de l'annexe).

**Abréviations** : `U:n` = ligne `n` de `utilisateur/annexes.tex` ; `A:n` = ligne `n` de
`administration/annexes.tex` ; `u/` et `a/` = chapitres des deux manuels ; `api` =
`crates/kesh-api/src/routes/` ; `db` = `crates/kesh-db/src/repositories/` ; `fe` =
`frontend/src/` ; `ftl` = `crates/kesh-i18n/locales/fr-CH/messages.ftl`. « présentation » :
définition ou conseil sans comportement propre du logiciel.

## Bloc A — Glossaire du manuel utilisateur (R4500–R4544)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4500 | Actif, Liquidités, Partie double, Grand livre, Balance des comptes, Compte de résultat, Plan comptable, Exercice : définitions générales. | U:10-73 | présentation | garder |
| R4501 | *Bilan* dit « actifs = passifs + capitaux propres », *Passif* « dettes + capitaux propres » : deux sens. *Passif* : « Origine des ressources de l'entreprise : ses dettes et ses capitaux propres. Classe 2. Au bilan de Kesh, la section *Passifs* ne porte que les dettes ; les *Capitaux propres* ont la leur. » *Bilan* : « L'actif y égale le passif, dettes et capitaux propres ensemble. » | U:14, U:53 | `ftl:2667-2668,2676` (*Passifs*, *Capitaux propres*, *Total passifs et capitaux propres*) ; `crates/kesh-report/src/balance_sheet.rs:20` | corriger |
| R4502 | Capitaux propres, TVA, QR-facture : définitions générales. La loi citée sous TVA suit la règle des mentions de loi (R4520). | U:16, U:61, U:72 | présentation | garder |
| R4503 | Charge : « classes 4 à 6 ». Les plans livrés ont aussi des charges en classes 7, 8 et 9. | U:17 | `crates/kesh-core/assets/charts/pme.json` (types par classe) | corriger : « surtout les classes 4 à 6 » |
| R4504 | Produit : « classe 3 ». Les plans livrés ont aussi des produits en classes 6, 7 et 8. | U:59 | idem | corriger : « surtout la classe 3 » |
| R4505 | Débit / Crédit : « débit = entrée pour l'actif et sortie pour le passif » ne dit rien des charges et des produits. Écrire : un débit augmente un actif ou une charge, et diminue un passif ou un produit ; un crédit fait l'inverse. | U:23 | présentation ; `crates/kesh-core/src/chart_of_accounts/mod.rs:16-34` (quatre types) | corriger |
| R4506 | Créance (compte 1100 « Débiteurs ») et Dette (compte 2000 « Créanciers »). | U:22, U:25 | `charts/*.json` (1100, 2000 dans les trois plans) | garder |
| R4507 | Amortissement : définition générale (un emploi au manuel). | U:11 | présentation | garder |
| R4508 | Provision : terme qu'aucun chapitre n'emploie. | U:60 | `grep -rn Provision docs/manual/fr/chapitres/utilisateur` : l'annexe seule | retirer : sans emploi |
| R4509 | Avoir : annule entièrement une facture ; pas d'avoir partiel. | U:12 | `ftl:33` ; `u/facturation.tex:1542` | renvoyer (`sec:avoirs`) |
| R4510 | Brouillon : « ni numéro définitif, ni écriture ». Faux pour une facture dévalidée, qui garde son numéro, et pour une facture émise ailleurs, qui porte le sien. | U:15 | `db/invoices.rs:1148-1149` (numéro posé à la création) ; `u/facturation.tex:28` (R002) | corriger : « pas encore d'écriture ; le numéro se dit au chapitre (`sec:facturation`) » |
| R4511 | Valider : numéroter et passer l'écriture ; dévalidable tant que rien ne retient. Une facture qui a déjà un numéro le garde. | U:73 | `db/invoices.rs:2209` ; `u/facturation.tex:28` | corriger (dernière phrase) |
| R4512 | Dévalider : retour au brouillon, écriture supprimée, numéro gardé. | U:26 | `db/invoices.rs:2209,2410` | garder |
| R4513 | Facture, Échéance, Débiteur : définitions. | U:24, U:27, U:31 | présentation | garder |
| R4543 | Règlement : « somme reçue d'un client », faux pour les fournisseurs. « Paiement enregistré contre une facture : reçu d'un client, ou fait à un fournisseur. Il réduit le reste dû d'une facture client. » *encaissement* reste à éviter si le contrôle `glossaire` reste vert. | U:66 | `ftl:3744,3745` (*Annuler le règlement*, facture fournisseur) ; `docs/i18n-glossaire.md:155` | corriger |
| R4544 | Reste dû : le total moins l'avoir, les règlements et les soldes. | U:68 | `db/invoice_settlements.rs:704-715` (TTC − avoir − règlements, soldes compris) | corriger |
| R4514 | Solder le reste : quatre natures (escompte, frais bancaires, perte, arrondi). | U:69 | `crates/kesh-db/src/entities/invoice_settlement.rs:127-137` ; `ftl:1185-1189` | garder |
| R4515 | Échéancier : écran des factures, échéances et restes dus. | U:28 | `ftl:1086` | corriger : « des factures clients » |
| R4516 | Frais de rappel : comptabilisés au paiement. | U:32 | G36 ; `sec:frais-de-rappel` | renvoyer |
| R4517 | Mise en demeure : le dernier niveau de rappel n'en tient pas lieu. La définition s'ouvre sur « Sommation », terme à éviter de *Rappel* : écrire « Demande formelle de payer dans un délai, qui a des effets juridiques. ». La citation de l'art. 257d suit R4520. | U:50, U:63 | présentation (avertissement) | corriger : sans article ni « Sommation » |
| R4518 | Compte analytique : repère, s'archive, ne se supprime pas ; Sous-compte analytique : un seul niveau. | U:18, U:71 | `db/projects.rs:5` ; `api/projects.rs:370-381` | renvoyer (`sec:comptabilite-analytique`, `sec:analytique-sous-comptes`) |
| R4519 | Compte de produit ; Sous-compte (auxiliaire). | U:19, U:70 | présentation | garder |
| R4520 | Journal d'audit « exigé par le CO Art. 957a » : mention de loi, à retirer (décision F3 de la 77-23, qui laisse l'annexe à la 77-25). | U:37 | `77-23-admin-monitoring-conformite.md:94-100` | retirer (question 1) |
| R4521 | Journal d'audit : ce qu'il ne porte pas, qui le consulte (Comptable, Administrateur), aucune modification à l'écran. | U:37 | `crates/kesh-api/tests/audit_route_registry.rs:547` ; `fe/routes/(app)/+layout.svelte:211-217` ; `u/tracabilite-journal-d-audit.tex:25` | renvoyer (`sec:tracabilite`) : deux phrases au plus |
| R4522 | Journal : deux sens à l'écran, le registre chronologique et le champ *Journal* (Achats, Ventes, Banque, Caisse, OD). | U:36 | `ftl:416-420` ; `crates/kesh-db/src/entities/journal_entry.rs:35` | corriger |
| R4523 | Lettrage : lignes d'un compte d'actif ou de passif sans compte bancaire, somme nulle ; lettrage d'office. La mention « version 0.13 » quitte le corps ; refus et période close vivent au chapitre. | U:38-48 | `db/letterings.rs:364-365` | corriger et renvoyer (`sec:lettrage`) |
| R4524 | Une écriture dont une ligne est lettrée ne se modifie ni ne se supprime. | U:47 | `db/journal_entries.rs:2142-2185` | renvoyer (`sec:lettrage`) |
| R4525 | Postes ouverts : lignes non lettrées à une date ; leur total égale le solde. | U:58 | `u/lettrage-et-postes-ouverts.tex` | garder |
| R4526 | Export de souveraineté : ZIP de CSV avec manifeste, Comptable et Administrateur, *Administration* → *Export global*. | U:30 | `crates/kesh-api/src/exports/global.rs:4` ; `api/exports.rs:3,38` ; `ftl:2771` | garder |
| R4527 | IDE : « numéro d'identification des entreprises » (l'écran dit *Numéro IDE*), format CHE-XXX.XXX.XXX. | U:34 | `crates/kesh-core/src/types/che_number.rs:14` ; `ftl:158,664` | corriger : nom officiel et libellé de l'écran |
| R4528 | Installation : une base, une société. | U:35 | G18 | garder |
| R4529 | Numéro de client : saisi sur la fiche, imprimé sur les factures. | U:51 | `api/invoice_pdf_service.rs:160` | garder |
| R4530 | PDF figé : au premier téléchargement ou envoi, rendu à l'identique. Lire le PDF depuis les justificatifs ne fige pas ; une facture émise ailleurs garde son PDF d'origine. | U:54 | `api/invoice_pdf.rs:12-14,52` ; `u/facturation.tex:175` | garder, avec renvoi à `sec:pdf-fige` |
| R4531 | Pièce justificative ; Pièce à rattacher. | U:55-56 | `u` `sec:pieces-justificatives` | renvoyer |
| R4532 | « Référence numérique unique » : la référence ISO 11649 commence par RF et porte des lettres. *Référence structurée* : « Référence qui permet de reconnaître un paiement : référence QR (27 chiffres) ou référence ISO 11649, qui commence par RF. Une facture faite par Kesh porte une référence QR si le compte principal a un QR-IBAN, et aucune sinon. » *QR-IBAN* : « IBAN réservé aux QR-factures qui portent une référence QR. » | U:62, U:65 | `crates/kesh-qrbill/src/validation.rs:552-572` (QR-IBAN et référence QR vont ensemble) ; `api/invoice_pdf_service.rs:518-545` | corriger |
| R4533 | Rappel : courrier, avec un niveau. | U:63 | présentation | garder |
| R4534 | Réconciliation bancaire : la définition ne cite ni le décompte ni l'acompte de TVA, qui se règlent aussi par le relevé. | U:64 | `u/reconciliation-bancaire.tex:20` ; `api/reconciliation_vat.rs:541-605` | corriger et raccourcir, renvoi à `sec:reconciliation` |
| R4535 | Résultat reporté, et non « Report à nouveau », qui a deux sens dans le manuel. « Bénéfices et pertes des exercices précédents. Kesh le calcule au bilan, que ces exercices soient clôturés ou non, sans écriture. Celui de votre ancienne comptabilité se saisit aux soldes de départ (`sec:soldes-depart`). » *report à nouveau* en terme à éviter ; la story corrige `u/exercices-comptables.tex:272`. Les soldes de bilan passés d'un exercice à l'autre sont dits à `u/exercices-comptables.tex:163`. | U:67 | `ftl:2699` et `reports-retained-earnings` (*Résultat reporté*) ; `crates/kesh-report/src/balance_sheet.rs:91-93` | corriger |
| R4536 | Code TVA, Décompte TVA, Impôt préalable : ajouter. Terme qu'une section définit déjà en tête : une phrase et un renvoi. | — | `ftl:239,5715` ; `sec:codes-tva`, `sec:decompte-tva` | ajouter |
| R4537 | Contre-prestations convenues et reçues : une phrase chacune et un renvoi. | — | `ftl:5815` ; `sec:recu-tva` | ajouter |
| R4538 | Taux de la dette fiscale nette (TDFN), Taux forfaitaire : une phrase chacun et un renvoi. | — | `ftl:5810` ; `sec:decompte-tva-tdfn` | ajouter |
| R4539 | Échéancier TVA, distinct de l'Échéancier : une phrase et un renvoi. | — | `sec:echeancier-tva` | ajouter |
| R4540 | *Gel* : ce qui fige une écriture, en partie ou en entier ; sans liste des gels, un renvoi à ceux du chapitre des écritures (`sec:ecriture-lecture-seule`). | — | `ftl:257-268` ; 77-6 `ecritures-comptables.tex:290-296`, `sec:ecriture-lecture-seule` | ajouter |
| R4541 | Ajouter : Clé API. | — | `ftl:3089` ; `sec:cles-api` | ajouter |
| R4542 | Contre-passation : écriture inverse qui annule sans effacer ; les deux restent au grand livre. | U:21 | `db/journal_entries.rs:4341` | garder, renvoi `sec:contre-passation` |

## Bloc B — Évolutions et raccourcis (R4545–R4559)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4545 | L'annexe des versions porte au plus les quinze dernières versions. Au 0.32.0 : de 0.32.0 à 0.22.0 font quinze au CHANGELOG ; 0.25.1, 0.24.1 et 0.23.1 n'ont pas d'entrée. Borne tenue. | U:76-185 | `CHANGELOG.md` (`## [0.32.0]` à `## [0.22.0]`) ; `a/mise-a-jour-de-kesh.tex:256` | garder sans réécriture ; à la release suivante, 0.22.0 sort |
| R4546 | Pour le reste, les notes de version sur GitHub. | U:82-84 | présentation | garder |
| R4547 | *Ctrl+S* enregistre l'écriture en saisie, comme *Valider* ; ailleurs, rien. | U:193 | `fe/routes/(app)/+layout.svelte:53-56` ; `JournalEntryForm.svelte:1412-1427` ; 77-6 R2910 | renvoyer (77-6, « Saisir une écriture », `sec:champ-compte-indisponible`) : la ligne du tableau reste, courte |
| R4548 | *Ctrl+N* : sur la page des écritures, ouvre la saisie ; ailleurs en mode *Expert*, assistant de démarrage passé, ouvre la page des écritures. | U:194 | `+layout.svelte:58-61` ; `fe/routes/(app)/journal-entries/+page.svelte:417-421` | renvoyer (`u/onboarding.tex:31-32`) : la ligne du tableau reste, les conditions n'y sont pas redites |
| R4549 | Sur Mac, la touche Commande vaut *Ctrl*. | — | `metaKey`, `+layout.svelte:53,58` | ajouter |
| R4550 | *Entrée* dans le dernier champ *Crédit* ajoute une ligne. La 77-6 le dit (R2909). | — | `JournalEntryForm.svelte:1429-1434` ; 77-6 `ecritures-comptables.tex:61` | renvoyer : une ligne courte au tableau |
| R4551 | *Échap* ferme une fenêtre ou un panneau sans enregistrer ; pendant un envoi en cours, la fenêtre reste ouverte. « Qui le prennent en charge » ne dit rien au lecteur. | U:198-201 | `fe/lib/components/ui/page-panel/page-panel.svelte:56-58` ; `escapeKeydownBehavior={submitting ? 'ignore' : 'close'}` (p. ex. `ManualReminderDialog.svelte:156`) | corriger |

## Bloc C — Limites, liens et contact (R4560–R4579)

La sous-section « Nouveautés et limites (v0.3.0) » porte une version dans son titre et son
corps. Elle devient « Ce que Kesh ne fait pas » (`sec:limites`), un tableau de limites.

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4560 | Liste « Nouveautés » 0.3.0 et 0.2.0 (TVA, mot de passe oublié, sauvegarde complète, clés API). | U:203-217 | guide de rédaction, point 13 ; `sec:decompte-tva`, `sec:cles-api` | retirer : histoire hors des quinze versions, règles écrites aux chapitres |
| R4561 | Les factures clients sont en CHF. À écrire à `u/comptabilite-multi-devises.tex`, « Activer le multi-devises », règles : « Les factures clients et fournisseurs restent en CHF. Une vente ou un achat en devise se saisit au journal (`sec:ecritures-devise`). » | U:222 | aucune colonne de devise sur `invoices` (`crates/kesh-db/src/entities/invoice.rs`) | ajouter (au chapitre) ; l'annexe : une ligne et un renvoi |
| R4562 | Les factures fournisseurs sont en CHF : même puce que R4561. | U:222 | `api/imported_supplier_invoices.rs:309-312` ; `u/factures-fournisseurs-et-paiements.tex:1382` (documents seuls) | ajouter (au chapitre) |
| R4563 | Les relevés bancaires sont en francs suisses ; ceux de PayPal, Stripe et Wise s'importent dans la devise de chaque solde. | U:222 | `u/import-bancaire.tex:83,356` ; `sec:comptes-prestataires` | renvoyer |
| R4564 | Le lettrage, quelle que soit son origine, se fait sur les montants en CHF. Même endroit : « Le lettrage se fait sur les montants en CHF (`sec:lettrage`). Deux lignes du même montant en devise, à des cours différents, gardent un écart en CHF et ne se lettrent pas seules. Cet écart ne se saisit pas au journal : la réévaluation le passe quand le solde en devise du compte est nul, et vous lettrez alors toutes les lignes ouvertes ensemble (`sec:reevaluation-devises`). » | U:222 | `db/letterings.rs:237-250` (lit `debit`, `credit`, jamais `amount_currency`), `:1287-1288` (`check_balanced`) ; `db/journal_entry_fx.rs:125` ; migration `20261114000003` (`chk_jel_fx_amount`) ; `crates/kesh-core/src/accounting/fx_revaluation.rs:133,268` (solde en devise nul : l'écart solde les CHF) | ajouter (au chapitre) ; l'annexe : une ligne et un renvoi |
| R4565 | Le règlement de plusieurs factures par une transaction est réservé au CHF. | U:222 | `api/reconciliation_group.rs:980` ; `u/reconciliation-bancaire.tex:244` | renvoyer |
| R4566 | Pas de décompte au taux forfaitaire, ni en TDFN selon les contre-prestations reçues ; pas d'écriture du décompte en TDFN. | U:223 | `CHANGELOG.md` § 0.32.0, *Limites* ; `sec:limites-tdfn` | renvoyer (`sec:limites-tdfn`, `sec:decompte-tva`), une ligne |
| R4567 | Pas d'avoir partiel, ni d'avoir sur une facture réglée, même en partie. | U:224 | `ftl:33` ; `u/facturation.tex:1523,1542` | renvoyer (`sec:avoirs`) |
| R4568 | Kesh ne signe pas ses exports (sans le sigle « QES »). | U:225 | `a/conformite-legale-suisse.tex:22` (R202) | corriger : une ligne de tableau avec R4569 |
| R4569 | Les PDF ne sont pas au format d'archivage PDF/A. | U:226 | aucune occurrence `pdfa`, `PDF/A` dans `crates/*/src` | garder |
| R4570 | Liens utiles : portail PME et standard QR-facture de SIX répondent 404 (relevé du 2026-12-29). Nouvelles adresses : `https://www.kmu.admin.ch/fr` (« Portail PME de la Confédération ») et `https://www.six-group.com/fr/products-services/banking-services/payment-standardization/standards/qr-bill.html` (« QR-facture, SIX ») ; AFC : `https://www.estv.admin.ch/fr` (la racine renvoie à l'allemand). Dans les deux annexes. | U:232-233, U:236 ; A:66-67 | statut HTTP : anciennes 404, nouvelles 200 | corriger |
| R4571 | Liens vers deux organisations professionnelles tierces : le guide (point 14) les exclut. | U:234-235 | guide de rédaction, point 14 | retirer |
| R4572 | Documentation, anomalies, discussions sur GitHub. La section reçoit `sec:support-utilisateur`. | U:239-245 | présentation | garder |

## Bloc D — Annexes du manuel d'administration (R4580–R4599)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4580 | Variables d'environnement et ports : deux renvois sous un même titre. | A:4-6 | `sec:env-vars` ; `sec:ports-exposition` | renvoyer |
| R4581 | Pas d'outil en ligne de commande ; `kesh-api` est le seul exécutable et applique les migrations au démarrage. | A:8-13 | `Dockerfile:49,55` ; `main.rs` sans argument | garder |
| R4582 | Les écrans s'appellent *Administration* → *Sauvegarde complète* et *Restaurer / Importer*, non « Sauvegarde complète / Restaurer ». | A:22-23 | `ftl:2773,3028` | corriger |
| R4583 | Le reset de l'administrateur, les migrations, le dump de la base, le cas Synology. La ligne du dump garde à la lettre `Hyper Backup (\S\ref{sec:backup-dsm}` (garde G16 (e)), p. ex. « Sur Synology, une tâche planifiée fait le dump avant Hyper Backup (\S\ref{sec:backup-dsm}). » | A:17-29 | `crates/kesh-api/tests/configuration_transmise.rs:3418-3419,4034-4041` ; `sec:admin-reset`, `sec:script-sauvegarde` | renvoyer : une ligne par opération |
| R4584 | Le tableau des ports ignore `docker-compose.prod.yml` et 8080 : le supprimer, garder le renvoi (R4580). | A:32-42 | `a/prerequis-systeme.tex:84-94` | retirer |
| R4585 | Glossaire : *Company*, *Tenant* et « multi-tenant » contredisent le terme *installation* (une installation, une société). | A:48, A:51, A:58 | G18 ; note de la 77-16 | retirer |
| R4586 | Glossaire : *Fiscal year*, *Journal entry*, *IDOR* n'ont aucun emploi hors de l'annexe. | A:49, A:50, A:53 | `grep` sur les chapitres d'administration : 0 | retirer |
| R4587 | Journal d'audit « inaltérable sur une installation en service » : la protection ne vaut que dans Kesh ; qui ouvre la base la contourne. | A:52 | `u/tracabilite-journal-d-audit.tex` (« Cette protection ne vaut que dans Kesh ») ; `sec:conformite-audit` | corriger : « aucun écran ne la modifie » |
| R4588 | Glossaire : l'entrée *QES* reste, sans article de loi ; *OLICo* reste, réduit à son nom (employé à `a/securite.tex:166-213` sans développement) ; *RBAC* reste, développé (titre de `securite.tex:131`). | A:54, A:56, A:64-66 | `grep` des chapitres ; décision F3 de la 77-23 | corriger (question 1) |
| R4589 | Jeton de renouvellement : échéance d'inactivité, ou échéance absolue en session longue. | A:57 | `sec:env-vars`, `api/session_settings.rs` | garder, en deux phrases |
| R4590 | CAMT.053 : « extrait de compte bancaire suisse ». C'est une norme internationale ; la Suisse en a ses règles d'emploi. pain.001, QR-facture, RBAC : définitions. | A:47, A:55, A:56, A:58 | présentation | corriger (CAMT.053) |
| R4591 | Glossaire : ajouter *jeton d'accès (JWT)*, *clé API*, *reset administrateur (break-glass)*, employés par les chapitres. | — | `JWT` 28 lignes, `break-glass` 10 lignes dans les chapitres d'administration | ajouter |
| R4592 | Liens : le lien ISO répond 403 aux lectures automatiques, non vérifié : le retirer s'il ne s'ouvre pas à la main. Les liens de loi suivent la question 1. | A:60-70 | statut HTTP 403 | corriger |
| R4593 | Support : anomalies, discussions, documentation technique. La section reçoit `sec:support` ; son titre ne change pas. | A:72-78 | `textes_coherents.rs:83` ; `a/depannage.tex:115,171,221` | garder et étiqueter |

## Recompte

```sh
f=_bmad-output/implementation-artifacts/77-25-inventaire-regles.md
grep -cE '^\| R[0-9]{4} \|' $f
grep -E '^\| R[0-9]{4} \|' $f | awk -F'|' '{s=$6; sub(/^ */,"",s); split(s,a,/[ :,]/); print a[1]}' | sort | uniq -c
```
