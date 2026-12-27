# Story 77-15 : chapitres « L'agent IA et le serveur MCP » et « FAQ et dépannage utilisateur » en langage clair (#1507)

Status: review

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
garder la présente rédaction, puis ajouter la communication à R017 et R022, avec les renvois `sec:numero-communication` et
`sec:nom-du-payeur`. La note de `bienvenue-dans-kesh.tex` entre aussi en conflit : garder les lignes des deux côtés.

## Relevé des règles

`routes/`, `mcp/` : `crates/kesh-api/src/`. « dépôt » : `crates/kesh-db/src/repositories/`. « ftl » : `crates/kesh-i18n/locales/fr-CH/messages.ftl`.

### L'agent IA et le serveur MCP

| Règle | Contenu | Preuve |
|---|---|---|
| R001, R011, R021 | Écrans de l'Administrateur seul, jamais par une clé | `(app)/+layout.svelte:195-238` ; `lib.rs:481-540` ; `mcp_envois.rs:16` |
| R002, R030 | Deux sortes de clés ; la clé API lit sans validation | `serveur_mcp.rs` ; `sec:cles-api` |
| R003 à R009 | Portées et outils, aucun n'écrit dans les livres | `mcp/outils/*.rs` ; `mcp/textes.rs` (masque des tiers) |
| R010, R016 | *Requise* par défaut, *Dispensée* | `mcp/politique.rs:98-140` ; ftl:4564-4566 |
| R012 | Seul le texte validé part | `mcp/textes.rs` ; ftl:2815-2847 |
| R013, R014 | 24 heures ; un refus efface le contenu | dépôt `envois_mcp.rs:55-65` |
| R015 | Réponse sans données : sans validation | `mcp/politique.rs` ; `mcp/textes.rs` |
| R017 à R020 | Prompts : `books:read`, deux standards, proposition jamais servie avant l'accord | `mcp/prompts.rs:51` ; `mcp_prompt_standards.rs` |
| R022 à R025 | Traces au journal, silence des listes, rien ne part sans trace | `mcp/repartiteur.rs` ; `serveur_mcp.rs:183-340` |
| R026 | Ancien « Rapport généré » sans canal | `rapports.rs:520-528` |
| R027 à R029 | Limites de la garantie | `mcp/textes.rs` (donnée signalée comme non fiable) |

### FAQ et dépannage utilisateur

| Règle | Contenu | Preuve |
|---|---|---|
| R001 | Égalité exacte | `kesh-core/src/accounting/balance.rs:224` |
| R002 | Compte 6940 | `kesh-core/assets/charts/{pme,independant,association}.json` |
| R003 | Bouton grisé | `JournalEntryForm.svelte:1052-1070` |
| R004 à R007 | Refus du PDF | ftl:1018, 1248, 5278, 5279 ; `invoice_pdf_service.rs` |
| R008 | Doublons ignorés par défaut | `routes/bank_imports.rs:1881-1900` ; ftl:1625 |
| R009, R011 | Premier relevé du compte seul lu ; autre IBAN refusé | `routes/bank_imports.rs:982-1013` ; ftl:1622 |
| R010, R012 | Relevé vide ; aucun contrôle d'exercice à l'import | `routes/bank_imports.rs` (aucune mention d'exercice) |
| R013 | Détail d'un import | page `bank-import` ; ftl:1802 |
| R014 | 5 centimes, frais de rappel | `routes/reconciliation.rs:99` |
| R015, R016, R018 | 30 jours ; un jour ; 7 et 365 jours | dépôt `reconciliation.rs:135, 295, 500, 504` |
| R017 | Aucun indice, score nul | `kesh-reconciliation/src/matching.rs:211, 259-265` |
| R019 à R023 | Lot en cours, devise, règle, page périmée | `reconciliation-bancaire.tex`, règles relues au chapitre |
| R024 | Écriture manuelle et règle ne règlent aucune facture | `reconciliation-bancaire.tex:172, 307` |
| R025, R026 | Valeur refusée | ftl:3208 ; `api-client.ts:299-308` ; page `payment-batches:366-374` |
| R027 à R031 | Langue de la facture | `routes/issued_invoice_pdf.rs:150-193` ; `invoice_email.rs:70` ; `contacts.rs:580-592` ; `InvoiceForm.svelte:555` ; `invoice_pdf_service.rs:384, 462` |
| R032, R033, R042 | *Modifier*, *Supprimer*, *Contre-passer*, motifs de refus | page `journal-entries/[id]:700-745` ; `errors.rs:524-567` |
| R034, R038 | Suppression d'un brouillon par l'Administrateur | `lib.rs:409, 422` ; page `supplier-invoices/[id]:1097` |
| R035 à R037, R045 | Dévalider, avoir, règlement | dépôt `credit_notes.rs:567-583` ; `sec:suppression-facture`, `sec:avoirs`, `sec:annuler-reglement` |
| R039 à R041 | Facture fournisseur, rapprochement | dépôt `supplier_invoices.rs` ; `CancelReconciliationDialog.svelte` et ses deux écrans |
| R044 | Numéro jamais réattribué | dépôt `journal_entries.rs:16, 3144` |
| R046 à R048 | Exercice clôturé, verrou | `routes/journal_entries.rs:4924-4931` ; dépôt `supplier_invoices.rs:2255-2261`, `reconciliation_cancel.rs:1163`, `fiscal_years.rs:9` |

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
