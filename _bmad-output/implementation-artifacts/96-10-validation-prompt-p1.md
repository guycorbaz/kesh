# Prompt — validation P1 de la fiche 96-10 (#1880), passe complète

Tu valides, **en lecture seule**, la fiche de story `_bmad-output/implementation-artifacts/96-10-payer-facture-en-lot.md` de Kesh (comptabilité suisse ; Rust/Axum, MariaDB, SvelteKit 5 runes). Kesh tient des livres réels. Release visée v0.26.0, aucune migration, changement additif de l'API.

- **Modèle : Opus. Contexte frais. Passe complète** (première passe : jamais ciblée, jamais Haiku). Rapport en français.
- Lis d'abord : `CLAUDE.md` (Qualité du code, Priorités des défauts, Review Iteration Rule, Migration breaking policy pour confirmer l'absence de migration), l'epic `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`, la fiche modèle `96-4-comptes-bancaires-relecture-perimee.md`, l'issue #1880 (`gh issue view 1880`, lecture seule).
- **Interdits** : écrire un fichier ; lancer `scripts/prepare-release.sh` ou tout script qui écrit ; `git commit`, `git push`, `gh` en écriture ; cargo, npm, make, docker ; sous-agent.

## À établir au code (cite fichier:ligne)

1. La garde du paiement (`guard_not_in_generated_batch`, `in_generated_batch`, `OPEN_BATCH_LINE_SQL`) : le code de refus réel (`ILLEGAL_STATE_TRANSITION` ?), les lots et lignes qu'elle refuse ou laisse passer ; le tableau des états de la fiche est-il exact, ligne par ligne ?
2. Ce que la fiche de la facture porte déjà (`SupplierInvoiceResponse`, `from_view`, `get_settlement_view_in_tx`, types TypeScript) : le champ proposé manque-t-il vraiment ? Un champ existant le remplacerait-il ?
3. Les neuf gestes qui écrivent et tout site qui construit une `SupplierInvoiceResponse` ou une `SupplierInvoiceSettlementView` : lesquels doivent recevoir le champ ? Inventaire **clos des sites qui ne le reçoivent pas**.
4. L'instantané : la lecture est-elle cohérente dans la transaction de chaque geste ? Verrous, interblocages, coût (une requête de plus par lecture de fiche) ; garde de source `payment_batch_predicates_inventory` (littéral unique).
5. Isolation par société : la lecture est-elle bornée par `company_id` ? Fuite possible entre sociétés (lot, date) ? Rôles : qui lit le lot (`GET /payment-batches/{id}`), le lien est-il utilisable par Consultation ?
6. Relecture : un lot créé ou annulé ailleurs ; `isStaleState` / `reloadAfterStaleRefusal` couvrent-ils réellement le refus du paiement ? Cas du second clic, de la réponse perdue.
7. Frontend : le bloc remplace-t-il tout le formulaire sans casser les gardes existantes (`paying`, `payError`, `clearRefusals`, `cycleOutcome`) ? La note grise du bloc « Annuler » reste-t-elle cohérente ? Tests existants qui cliquent `supplier-invoice-pay-submit` sur une facture ouverte : aucun ne reçoit le champ ?
8. Textes : quatre locales, paramètres, `formatSwissDate`, `lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` ; texte fidèle à ce que fait Kesh (« annulez d'abord ce lot s'il n'a pas été téléchargé ; sinon un administrateur libère la facture » : vrai pour chaque état de lot ? droits de l'annulation et de la libération).
9. **Manuel** : lis `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` **et son PDF**, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), contre le code : la règle écrite par T4 est-elle complète (refus, cause, où aller, droits, API) ? Une phrase existante est-elle contredite par la story (« le refus nomme le lot », l. 348, etc.) ? `docs/api-external.md` aussi.
10. Les tâches, les AC et les mutations : chaque AC est-il vérifiable et rouge sur `main` ? Une mutation ne passe-t-elle pas à vide ? Le tableau des tests prouve-t-il plus que `disabled` ou la simple présence d'un élément ?
11. Recoupements (96-9, contributeur TVA sur `supplier_invoices.rs`, Epic 91) : relevés au code de la branche, pas sur la foi de la fiche ; règle de splitting (modules) ; priorité P3 et notes de version.
12. Le remède est-il le plus simple et le plus sûr ? Propose, si tu en vois une, une voie plus simple (sans changer le serveur ?) et dis ce qu'elle perd.

## Rapport

Findings classés CRITICAL / HIGH / MEDIUM / LOW, chacun avec preuve (extrait cité). Pour tout finding CRITICAL ou HIGH affirmant une absence, vérifie par `grep -nF` avant de le rendre. **Déclare les axes exercés et les axes non exercés** (liste ci-dessus, numéro par numéro, avec la raison de chaque non-exercé) : un « 0 finding » sans cette liste ne compte pas comme passe. Termine par la tendance (nombre de findings par sévérité).
