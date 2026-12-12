# Prompt — revue de code P1 de la story 96-9, passe complète (Opus)

Revue de code adversariale (`bmad-code-review`), contexte frais, en français, de la story 96-9 (#1879) : le formulaire « Créer un lot de virements » grise les factures déjà dans un lot créé, avec « Déjà dans le lot n° N » ; le serveur ne change pas ses refus.

## À lire

Worktree `kesh-96-9`, branche `story/96-9-lot-factures-deja-en-lot`. Diff : `git diff 0a415f8c7..HEAD` (le premier commit de développement suit `a87b0f770`). Fiche `96-9-lot-factures-deja-en-lot.md` (décisions D1 à D7, tableau D3, angles morts assumés), son Dev Agent Record et son Change Log. Règles : `CLAUDE.md`. Journaux et captures : `kesh-gate-logs/s96-9/` (captures `96-9-a-formulaire-factures-grisees.png`, `96-9-b-toutes-grisees.png`, `96-9-c-refus-inchange.png`). Story sœur 96-10 (fiche d'une facture, `openPaymentBatch`) : développée en parallèle dans un autre worktree ; la 96-9 ne touche pas `SupplierInvoiceResponse`.

Décisions déjà prises (ne pas les rouvrir, les vérifier seulement) : champ de liste `openPaymentBatchId: number | null`, toujours présent ; définition unique `OPEN_BATCH_LINE_SQL` ; ce sont les seules factures d'un lot `generated` qui se grisent ; les factures retenues (lot confirmé rouvert, `debit_on_statement`, état du fichier inconnu) restent cochables et le serveur les refuse (Q1, angle mort assumé) ; le serveur reste le seul juge.

## Axes, chacun à déclarer exercé ou non exercé

1. Définition : la sous-requête de `list_filtered` (`crates/kesh-db/src/repositories/supplier_invoices.rs`) rend-elle exactement ce que `OPEN_BATCH_LINE_SQL` retient, par société, sur toute page et avec `q` ? Aucun littéral `pb.status = 'generated'` de plus (`payment_batch_predicates_inventory`). Plusieurs lots pour une facture : lequel ? Coût : EXPLAIN du Dev Agent Record, relu et critiqué.
2. API : la clé `openPaymentBatchId` est-elle toujours présente (`null`, jamais absente), sur tous les chemins qui rendent un `SupplierInvoiceListItemResponse` ? Les autres lecteurs de la liste (écran des factures, import, MCP, services) sont-ils intacts ? `docs/api-external.md` dit-il vrai (changement additif, `c`, sans ⚠️) ?
3. Écran (`frontend/src/routes/(app)/payment-batches/+page.svelte`) : case inactive, phrase entière en lien vers `/payment-batches/N`, aucune ligne perdue, « Aucune facture… » absent quand tout est grisé, relecture après création, sélection jamais portée par une facture grisée (y compris après « reprendre la saisie » et relecture en échec). Accessibilité du lien dans un `<label>`.
4. Serveur inchangé : refus `ALREADY_IN_GENERATED_BATCH`, `SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH`, libellés ; l'E2E `payment-batches.spec.ts` « réponse perdue » (lignes 285 à 302 de la tête de départ) passe-t-il sans modification ?
5. Tests : chacun peut-il rougir ? Mutations de la fiche (M1 à M5) : lire les journaux `mutations-rust.log` et `mutations-front.log`, vérifier que chaque mutation est tuée par un test nommé ; tests « vrais par construction » ? Le test `click()` natif sur case inactive est-il honnête (jsdom) ? Compteurs `sitesTotal` (4281) et `CLES_RELEVEES` (529) : recomptés depuis la source ?
6. Quatre langues : clé `payment-batches-invoice-in-batch` en fr, de, it, en ; interpolation `{ $batch }`.
7. Manuel (`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, `.tex` seulement ; aucun PDF commité ; pour les PDF existants, les lire aplatis : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : le paragraphe ajouté après l'étape 1 est-il vrai, en langage clair (`docs/manual/guide-de-redaction.md` : phrases de 25 mots au plus), et la phrase de refus « Déjà dans un lot créé » est-elle encore juste ? Chaque règle visible y est-elle ? Quelque passage du manuel (utilisateur, administrateur, FR) devenu faux ?
8. Captures : regarde-les (états neufs : deux factures grisées avec libellé et lien et une libre ; toutes grisées ; refus inchangé). Dis ce que tu y vois, et si le grisé est lisible.
9. Simplicité, DRY, doc-comments ; la fiche dit-elle vrai (décomptes, écarts, File List, notes de version) ?

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/s96-9/revue-P1.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `python3`, `docker`, `mariadb`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Aucune redirection (`>`, `>>`, `tee`) hors le rapport. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Sévérités et réponse

CRITICAL (montant ou écriture faux), HIGH (comportement faux visible, refus sans issue), MEDIUM, LOW ; un cas rare sans effet sur les comptes ni les données est au plus LOW. Réponse en moins de 30 lignes : décompte C/H/M/L, findings avec preuve et correctif, **axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
