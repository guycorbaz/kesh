# Story 77-15 : chapitres « L'agent IA et le serveur MCP » et « FAQ et dépannage utilisateur » en langage clair (#1507)

Status: done

*Fiche courte du 2026-12-27, branche `docs/77-15-agent-ia-faq`, partie de la tête de la 77-8 (`7a97441b3`). Aucun code, aucune migration,
aucune clé i18n, aucun E2E. Seuls les `.tex` se commitent.*

## Motif

La FAQ répétait les règles d'autres chapitres, avec des phrases de cent mots, et certaines réponses menaient à un bouton qui n'existe pas.
Le chapitre de l'agent mêlait gestes, garanties et noms de produits.

## Périmètre

| Fichier (`docs/manual/fr/chapitres/utilisateur/`) | Sort |
|---|---|
| `l-agent-ia-et-le-serveur-mcp.tex` | réécrit : cinq sections en trois parties |
| `faq-et-depannage-utilisateur.tex` | réécrit : onze questions |
| `bienvenue-dans-kesh.tex` | deux lignes de plus à la note des chapitres réécrits |

Étiquettes gardées, citées ailleurs : `sec:agent-mcp`, `sec:faq-utilisateur`, `sec:faq-aucun-match`, `sec:faq-valeur-refusee`.
Les marqueurs se numérotent par chapitre depuis R001.

**Recoupement avec `story/116-6-nom-du-payeur`.** Elle modifie trois phrases de l'ancienne FAQ : la communication du paiement et le nom du
payeur « reconnu ou douteux » comptent alors dans la proposition. Ce code n'est pas dans la base : rien n'en est écrit ici. À la fusion,
garder la présente rédaction, puis ajouter la communication à R017, R022 et R050, avec les renvois `sec:numero-communication` et
`sec:nom-du-payeur`. La note de `bienvenue-dans-kesh.tex` entre aussi en conflit : garder les lignes des deux côtés.

## Relevé des règles

Preuves refaites en entier après la passe 1 : plusieurs chemins de la première version n'existaient pas (`routes/serveur_mcp.rs`, dépôt
`envois_mcp.rs`), d'autres renvoyaient au manuel. Chaque ligne ci-dessous a été lue au code de cette base.

« api » : `crates/kesh-api/src/`. « dépôt » : `crates/kesh-db/src/repositories/`. « ftl » : `crates/kesh-i18n/locales/fr-CH/messages.ftl`.
« app » : `frontend/src/routes/(app)/`.

### L'agent IA et le serveur MCP

| Règle | Contenu | Preuve |
|---|---|---|
| R001 | Serveur désactivé par défaut | `kesh-db/migrations/20261025000001_mcp_keys_and_server_settings.sql:73` (`DEFAULT FALSE`) ; ligne absente : `kesh-db/src/entities/mcp_server_settings.rs:19, 62` ; seules les sociétés activées sont servies : dépôt `mcp_server_settings.rs:102` |
| R001, R011, R021 | Administrateur seul, jamais par une clé | api `lib.rs:481-541` (routes), `724-731` (`require_admin_role`, puis `require_not_pat`) ; `routes/mcp_envois.rs:14-18` |
| R002, R030 | Deux sortes de clés, préfixes distincts | api `auth/api_key.rs:32, 114-118` ; `middleware/auth.rs:142` ; `services/cles_mcp.rs:83` |
| R003 | Aucun outil n'écrit dans les livres | api `mcp/registre.rs:60-78` (19 outils de lecture) ; `mcp/repartiteur.rs` (`kesh_lire_envoi`, et `proposer_prompt`, qui n'écrit qu'une proposition) |
| R004 à R006, R008, R009 | Portée de chaque outil | `fn portee` : api `mcp/outils/` `ecritures.rs:230, 302`, `exercices.rs:60`, `grand_livre.rs:133`, `plan_comptable.rs:75`, `postes_ouverts.rs:228`, `rapports.rs:589, 717, 795`, `factures.rs:317, 387, 457`, `factures_fournisseur.rs:139, 205`, `balance_agee.rs:92`, `contacts.rs:218, 285`, `pieces.rs:106` |
| R007 | Coordonnées masquées sans `contacts:read` ; le nom des tiers ne l'est pas | api `mcp/sortie.rs:346-385` ; `mcp/textes.rs:176-179` ; `mcp/outils/factures.rs:484` ; `mcp/outils/factures_fournisseur.rs:238-239` |
| R008 | Pièces : métadonnées seules | api `mcp/outils/pieces.rs:45-57` |
| R010 | *Requise* par défaut | même migration, `:54` (`DEFAULT 'required'`) ; api `mcp/politique.rs` (`autoriser`) |
| R012 | L'agent reçoit le texte validé, et sait s'il a été modifié | dépôt `mcp_sends.rs:329-352` ; api `mcp/textes.rs:161, 226` |
| R013 | 24 heures | api `services/envois_mcp.rs:62, 230` ; dépôt `mcp_sends.rs:310` |
| R014 | Un refus efface le contenu | dépôt `mcp_sends.rs:355-358` ; ftl:2845, 2847 |
| R015 | Une erreur part sans dépôt | api `mcp/repartiteur.rs:556-605` (seul un résultat passe par la politique) |
| R016, R025 | Chaque appel est inscrit ; sans inscription, rien ne part | api `mcp/repartiteur.rs:10-22` ; `services/serveur_mcp.rs:183-215` |
| R018, R020 | Prompts : `books:read` ; une proposition n'est jamais servie | api `mcp/prompts.rs:51` ; `services/prompts_mcp.rs:60` ; dépôt `mcp_prompts.rs:598-610` ; standards : `kesh-db/src/entities/mcp_prompt_standards.rs:25, 53` |
| R023 | Un prompt demandé s'inscrit, servi ou non | api `mcp/repartiteur.rs:242-272` ; `services/serveur_mcp.rs:274-300` |
| R024 | Les listes ne s'inscrivent pas | api `mcp/repartiteur.rs` (bras `ToolsList` et `PromptsList`, sans entrée) |
| R028 | Texte de tiers signalé comme donnée | api `mcp/textes.rs:165` |
| R017, R019, R027, R029 | Conseils et limites hors du code de Kesh | — |

R022 et R026 sont retirées : la section `sec:tracabilite-auteur` dit déjà au nom de qui s'inscrit l'appel, et par quelle entrée le reconnaître.

### FAQ et dépannage utilisateur

| Règle | Contenu | Preuve |
|---|---|---|
| R001 | Égalité exacte | `kesh-core/src/accounting/balance.rs:224` |
| R002 | Compte 6940 | `kesh-core/assets/charts/` : `pme.json:77`, `independant.json:77`, `association.json:74` |
| R003 | Bouton grisé | `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte:1052-1068` |
| R004 | Compte principal absent | api `routes/invoice_pdf_service.rs:374-376, 1159-1162` |
| R005, R006 | IBAN étranger ; QR-IBAN au mauvais champ | api `routes/invoice_pdf_service.rs:1099-1108, 749` ; `kesh-qrbill/src/validation.rs:532-538` ; ftl:5278, 5279 |
| R007 | NPA et localité du client et de l'entreprise | api `routes/invoice_pdf_service.rs:502, 696, 1188-1199` ; ftl:1231-1235 |
| R008 | Doublons ignorés par défaut | api `routes/bank_imports.rs:1881-1900` ; ftl:1625 |
| R009, R011 | Un seul relevé lu par compte ; autre IBAN refusé | api `routes/bank_imports.rs:982-1013` ; ftl:1622 |
| R010, R012 | Relevé vide ; aucun contrôle d'exercice | api `routes/bank_imports.rs` (aucune mention d'exercice) |
| R013 | Détail d'un import | app `bank-import` ; ftl:1802 |
| R014 | 5 centimes, frais de rappel | api `routes/reconciliation.rs:99` |
| R015, R016, R018 | 30 jours ; un jour ; 7 et 365 jours | dépôt `reconciliation.rs:135, 295, 500, 504` |
| R017 | Aucun indice, score nul | `kesh-reconciliation/src/matching.rs:211, 259-265` |
| R019 | Lot en cours sur **ce** compte bancaire : ni facture ni règle | dépôt `reconciliation.rs:938-972` ; api `routes/reconciliation.rs:1677-1688` |
| R020 | CHF seulement | api `routes/reconciliation.rs:582, 1448` |
| R021 | Compte de la règle archivé ou non imputable | api `routes/reconciliation.rs:1591, 1618-1622` |
| R022 | Décompte de TVA et facture devant la règle | api `routes/reconciliation.rs:1877-1886, 380-389` |
| R050 | Facture désignée à quelques centimes : règle retenue, crédit et débit | api `routes/reconciliation.rs:1762-1767, 1690-1712` ; dépôt `reconciliation.rs:977` |
| R023 | Motif sous *Échecs partiels* | ftl:1892 |
| R024 | Écriture manuelle, éclatement et règle ne règlent aucune facture | chacun n'écrit qu'au journal ; aucun des trois ne crée de règlement |
| R049 | Carte de crédit : aucune facture client | api `routes/reconciliation.rs:1512-1516, 3362-3365` |
| R025 | Date du lot tenue par le navigateur | app `payment-batches/+page.svelte:366-374` (`min`, `max`, `required`) ; ftl:3208 |
| R026 | Date illisible sous le champ | `frontend/src/lib/features/projects/project-form.ts:60-61` |
| R027 | Langue du client, figée avec le PDF | api `routes/issued_invoice_pdf.rs:140-176, 335-348` |
| R028 | Libellé des conditions, posé si le champ est vide | api `routes/contacts.rs:580-592` ; `frontend/src/lib/components/invoices/InvoiceForm.svelte:555` |
| R029 | Mot devant le numéro | api `routes/invoice_pdf_service.rs:384-390, 439` ; ftl:1207 ; de-CH:1133 |
| R030 | PDF anciens au mot français | un PDF figé se sert tel quel : api `routes/issued_invoice_pdf.rs:351-360` ; fiche 31-5, AC10 |
| R031 | Rappel rendu à chaque envoi | api `routes/invoice_email.rs:594-610, 1395-1439` |
| R032, R033 | *Modifier*, *Supprimer*, *Contre-passer* | app `journal-entries/[id]/+page.svelte:699, 723, 732` |
| R034, R038 | Suppression d'un brouillon par l'Administrateur | api `lib.rs:413-424` ; app `supplier-invoices/[id]/+page.svelte:1096-1104` |
| R035 | *Dévalider*, refusé après l'envoi | dépôt `invoices.rs:2054` ; app `invoices/[id]/+page.svelte:1615` |
| R036 | *Créer un avoir* | app `invoices/[id]/+page.svelte:1568` |
| R037, R041 | Annuler un règlement, un rapprochement | ftl:1103, 1104, 1156 ; `CancelReconciliationDialog` dans app `bank-import/[id]/+page.svelte:218` et `InvoiceSettlements.svelte:16` |
| R039, R040 | *Repasser en brouillon*, *Annuler la facture* | app `supplier-invoices/[id]/+page.svelte:1138, 1562` ; dépôt `supplier_invoices.rs:2046` |
| R042 | Motifs qui mènent à la pièce | `kesh-db/src/errors.rs:521-552` |
| R043 | Écriture lettrée | `kesh-db/src/errors.rs:634-639` ; dépôt `journal_entries.rs:3202` |
| R044 | Numéro jamais réattribué | dépôt `journal_entries.rs:16, 3144` |
| R045 | Facture réglée | dépôt `invoices.rs:2009` (dévalidation), `credit_notes.rs:567-583` (avoir) |
| R046 | Contre-passation à la date du jour, dans l'exercice ouvert | dépôt `journal_entries.rs:4924-4931` |
| R047 | Annulation refusée dans un exercice clos ; réouverture du plus récent au plus ancien | dépôt `settlement_cancellation.rs:139-145`, `supplier_invoices.rs:2255-2261, 3619`, `reconciliation_cancel.rs:1163`, `fiscal_years.rs:9, 1620-1624` |
| R048 | Verrou de période | dépôt `settlement_cancellation.rs:51-59, 227` |

## Retiré ou corrigé

- **Faux** : écriture admise « à 1 centime près » ; l'égalité est exacte.
- **Faux** : transactions « antérieures à l'exercice ignorées » à l'import ; l'import ne regarde pas les exercices.
- **Inexistants** : le lien « Voir détails » et les « logs d'import ».
- **Faux** : « forcer la langue dans le formulaire » de la facture ; aucun champ de langue n'y figure.
- **Faux dans cette base** : le rapprochement « lit le numéro » dans la communication ; il ne lit que la référence.
- « Moins d'une seconde », noms de banques, d'applications et de produits, commandes propres à un agent, numéros d'issues et de versions.
- Règles répétées de la réconciliation, de la facturation, de l'audit et des exports : remplacées par des renvois, présence vérifiée.

## Ajouté

- Le tableau des portées, vu de l'utilisateur ; le tableau « à défaire, geste, détail ».
- L'avertissement R024, rappelé à l'endroit où l'on cherche un paiement de client.

## Notes de version

Manuel utilisateur : « L'agent IA et le serveur MCP » et « FAQ et dépannage utilisateur » réécrits en langage clair ; cinq réponses
fausses corrigées.

## Dev Agent Record

Mesures de `scripts/langage-clair.py`, sur `7a97441b3` puis sur la branche :

| Chapitre | Phrases trop longues | Mots par phrase | Plus longue |
|---|---|---|---|
| Agent IA | 9 → 0 | 24.4 → 10.0 | 61 → 22 |
| FAQ | 26 → 0 | 25.5 → 8.5 | 103 → 22 |

Contrôles : `glossaire` et `structure` à 0 erreur sur les deux chapitres ; `make user` sans référence indéfinie ; pages relues dans le PDF.
`textes_coherents` : 81 passed; 0 failed, un seul passage (`kesh-gate-logs/77-15-textes.log`).

## Change Log

- 2026-12-27 : relevé au code, réécriture, contrôles.
- 2026-12-27, passe 1 de revue (Sonnet, complète) : 0/0/1/9. Les dix prémisses ont été relues au code et sont exactes. Corrigés : M1 (le
  paiement d'un décompte de TVA est proposé aussi, par renvoi, sans règle neuve), L1 à L9. Pour L7, R022 et R026 seules sont retirées ;
  R023 reste, car le chapitre de la traçabilité ne dit pas qu'un prompt refusé s'inscrit. Preuves du relevé refaites, chemins corrigés.
  Contrôles : langage clair, structure et glossaire à 0 ; compilation. `textes_coherents` : 81 passed; 0 failed, au passage unique de la 77-7, qui porte ce commit.
- 2026-12-27, passe 2 de revue (Opus, ciblée sur `187943dd0`) : 0/0/0/5, M1 et L1 à L9 réglés. Les cinq LOW, de texte seulement, sont
  corrigés et contrôlés par `grep` ; aucune passe de plus. Tendance : 0/0/1/9, puis 0/0/0/5. Boucle fermée, story terminée.
