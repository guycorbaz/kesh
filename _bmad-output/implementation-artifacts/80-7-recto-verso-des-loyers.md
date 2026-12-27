# Story 80-7 : PDF des loyers du mois, impression recto verso

Status: backlog (rédigée le 2026-12-27 ; à valider avant `ready-for-dev`)

*Née d'une décision du Project Lead, qui répond à l'angle mort « recto verso » de la 80-5b (revue de code, L1). Sources :
les fiches 80-5b et 80-5c, le code relu à `70ac6b0d9` (branche des loyers réunis).*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte). Commits : `refs #223`,
aucun mot-clé de fermeture. Branche : `story/80-7-recto-verso`, partie de `70ac6b0d9`. **Aucune migration.** Dépend de :
80-5b et 80-5c. Release : celle des baux ; la release ne l'attend pas sans accord du Project Lead.

## Ce qui est déjà décidé

- **D1** (Project Lead, 2026-12-27) : au PDF qui réunit les loyers du mois, une case « Recto verso », **décochée au
  départ** ; cochée, chaque facture commence sur une nouvelle feuille, par l'ajout d'une page blanche après une facture au
  nombre de pages impair. **Rien d'autre.**

## Récit

En tant que petit bailleur,
je veux imprimer des deux côtés le PDF des loyers du mois,
afin qu'aucune page d'un locataire ne sorte au dos de celle d'un autre.

## État des lieux (relu au code)

- **Assemblage** : `crates/kesh-qrbill/src/assemblage.rs`, `assembler(&[Vec<u8>])`, réexportée par le crate. Elle lit chaque
  document par `lire`, qui rend les **pages réelles** (contrôlées contre le compte annoncé). Un document seul rend ses
  propres octets.
- **Routes** : `crates/kesh-api/src/routes/lease_invoices_pdf.rs` : `get_month_pdf_contents`, `get_month_pdf`,
  `documents_du_mois`, `reunir` (appelle `assembler` sous `spawn_blocking`). Les deux lisent `MonthQuery`
  (`routes/lease_invoices.rs`), partagée avec l'état du mois. Une requête illisible passe par `requete` (`routes/vat.rs`).
- **Écran** : `frontend/src/routes/(app)/leases/invoices/+page.svelte` (`telecharger`, bouton `month-pdf`, texte d'étape
  `leases-month-pdf-help` « … Imprimez en recto. ») ; client `getLeaseMonthPdf` (`features/leases/leases.api.ts`).
- **Bulletin** : la section de paiement est en bas de la **dernière page** de chaque facture, parfois seule sur elle
  (`pdf.rs` ; manuel, R1213). Les pages font 595.2756 × 841.8898 points (A4).
- **Tests** : `crates/kesh-qrbill/tests/assemblage.rs`, `crates/kesh-api/tests/lease_invoices_pdf_e2e.rs`,
  `leases-month-page.test.ts` (à côté de la page), `frontend/tests/e2e/leases-month.spec.ts`.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-qrbill`, `kesh-api`, `frontend/…/leases` (client et page), `kesh-i18n`.

## Critères d'acceptation

1. **AC-1 — L'assemblage** prend un booléen `recto_verso`. Faux : octets et pages comme aujourd'hui. Vrai : après chaque
   document **sauf le dernier** dont le nombre de pages **lues** est impair, une page blanche. Le nombre ne s'estime ni
   des lignes ni de la facture. Un seul document rend ses propres octets, quelle que soit la case. Jamais de page blanche
   en tête ni en fin de fichier.
2. **AC-2 — La page blanche** : un objet page neuf à chaque fois, sans `Contents` (ni texte, ni filet, ni numéro de page),
   aux ressources vides, avec le `MediaBox` de la page qui la précède (A4). Les pages des factures restent inchangées à
   l'octet : la section de paiement garde sa place au bas de la dernière page de sa facture, et la page blanche ne
   s'intercale jamais à l'intérieur d'une facture.
3. **AC-3 — L'API** : `GET /api/v1/leases/invoices/pdf?month=AAAA-MM&rectoVerso=true`. Paramètre facultatif ; absent ou
   `false`, comportement actuel. Autre valeur : `400 VALIDATION_ERROR`, avant tout rendu. Il se lit par une structure
   propre à cette route : `MonthQuery`, le sommaire et l'état du mois ne changent pas. Mêmes rôles, mêmes clés, aucune
   route neuve (registre des routes inchangé).
4. **AC-4 — Fichier et bornes** : même nom (`loyers-AAAA-MM.pdf`, ou `…-incomplet.pdf`), aucune trace en plus, rien de
   stocké ni de figé de plus. La borne reste de **500 factures**, non de pages. Une facture absente du fichier ne compte
   pas pour la parité : « la dernière » est la dernière facture **réunie**. La taille ne croît que de quelques centaines
   d'octets par page blanche.
5. **AC-5 — La case**, à côté de *Télécharger le PDF du mois* (`data-testid="month-pdf-duplex"`), libellé « Recto verso ».
   Elle se voit quand le bouton est allumé ou en cours d'assemblage ; tous les rôles l'ont. Décochée à chaque ouverture
   de l'écran ; **non mémorisée** (ni navigateur, ni adresse, ni serveur) ; elle garde sa valeur quand on change de mois
   sans quitter l'écran. Le client n'ajoute `rectoVerso=true` que cochée.
6. **AC-6 — Accessibilité** : case native `<input type="checkbox">` avec son `<label for>`, comme celle de la liste des
   baux ; texte « Chaque facture commence sur une nouvelle feuille. » relié par `aria-describedby` ; atteinte à la
   tabulation, cochée à la barre d'espace, éteinte pendant un geste (`occupe`), le focus reste visible.
7. **AC-7 — Le texte d'étape** (`leases-month-pdf-help`) ne dit plus « Imprimez en recto » quand la case est cochée : il
   dit « Un seul fichier, à imprimer en recto verso. » (clé neuve).
8. **AC-8 — Quatre langues** : catalogues et repli français du composant, aucune chaîne en dur.
9. **AC-9 — Manuel et guide de l'API** : tâche T4.

## Textes (fr-CH, de-CH, it-CH, en-CH)

| Clé (`leases-month-pdf-*`) | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `duplex` | Recto verso | Doppelseitig | Fronte retro | Double-sided |
| `duplex-hint` | Chaque facture commence sur une nouvelle feuille. | Jede Rechnung beginnt auf einem neuen Blatt. | Ogni fattura inizia su un nuovo foglio. | Each invoice starts on a new sheet. |
| `help-duplex` | Un seul fichier, à imprimer en recto verso. | Eine einzige Datei zum doppelseitigen Drucken. | Un solo file da stampare fronte retro. | A single file, to print double-sided. |

## Tests et mutations

Tests rouges d'abord. Chaque test de parité **vérifie d'abord** le nombre de pages de ses documents (1, 2 et 3).

- **`kesh-qrbill`**, `tests/assemblage.rs` (`B` = page blanche ; l'ordre se lit page par page) :
  - `recto_verso_ordre_1_2_3` : `1, B, 2a, 2b, 3a, 3b, 3c` (7 pages, rien après la dernière) ;
  - `recto_verso_ordre_3_1_2` : `3a, 3b, 3c, B, 1, B, 2a, 2b` (8 pages) ;
  - `recto_verso_pages_paires_sans_blanc` : deux factures de 2 pages, 4 pages ;
  - `recto_verso_un_seul_document_rend_ses_octets` (1 page) ;
  - `page_blanche_vide_et_a4` : aucun flux de contenu, `MediaBox` A4, contenus des autres pages inchangés à l'octet ;
  - les tests existants, `recto_verso` faux, assertions inchangées.
- **`kesh-api`**, `lease_invoices_pdf_e2e.rs` : `recto_verso_ajoute_les_pages_blanches` (deux factures d'une page : 3 pages,
  la deuxième vide) ; `sans_le_parametre_rien_ne_change` (absent et `false` : 2 pages) ; `recto_verso_illisible_refuse`
  (`oui` : 400, rien de figé) ; `recto_verso_absente_ignoree` (une facture écartée entre deux : parité jugée sur les
  réunies).
- **Vitest**, `leases-month-page.test.ts` : case décochée au départ, libellé et description ; adresse du fichier avec et
  sans la case ; texte d'étape ; case éteinte pendant l'assemblage.
- **Playwright**, `leases-month.spec.ts` : cocher au clavier, télécharger, lire le nombre de pages du fichier ; après
  rechargement, la case est décochée.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) : M1 page blanche aussi après le dernier
document → `recto_verso_ordre_1_2_3` ; M2 après chaque document, quelle que soit la parité →
`recto_verso_pages_paires_sans_blanc` ; M3 `recto_verso` vrai par défaut → `sans_le_parametre_rien_ne_change`.

## Tâches

- [ ] **T0** — relire les fichiers cités à la tête de la branche ; relever les numéros de règle libres du manuel.
- [ ] **T1** — tests rouges (`kesh-qrbill`, puis API) ; commit.
- [ ] **T2** — assemblage (AC-1, AC-2) et route (AC-3, AC-4), doc-comments ; commit.
- [ ] **T3** — écran, client, catalogues (AC-5 à AC-8), Vitest ; `sitesTotal` de `i18n-keys.test.ts` recompté ; commit.
- [ ] **T4** — manuel utilisateur, `factures-recurrentes.tex` (`.tex` seul), et `docs/api-external.md` ; commit. Au manuel :
  - [ ] la case : décochée au départ, non mémorisée, où elle est ;
  - [ ] page blanche après une facture au nombre de pages impair, sauf la dernière ; même nom de fichier ; borne en
    factures ;
  - [ ] R2172 et l'étape « imprimez-le en recto » : en recto **si la case n'est pas cochée** ;
  - [ ] case cochée, une facture au nombre de pages pair porte sa section de paiement **au verso d'une page imprimée**,
    alors que la norme veut ce verso blanc : imprimez-la en recto depuis sa fiche (§ *Question*) ;
  - [ ] relire R1214 (`facturation.tex`, « recto seul ») et renvoyer à la règle des loyers sans la redire ;
  - [ ] guide de l'API : `rectoVerso`, facultatif, son refus.
- [ ] **T5** — recette visuelle, mutations, `leases-month.spec.ts` ; commit.
- [ ] **T6** — gate complet, contrôles du frontend, E2E complet au dernier commit de code ; Dev Agent Record ; push.

## Angles morts assumés

- **Section de paiement au verso** d'une facture de 2, 4… pages (au-delà d'environ cinq à huit lignes imprimées, R1213) :
  écrit au manuel, non codé.
- Kesh ne pilote pas l'imprimante : la case prépare le fichier, le recto verso se choisit dans la fenêtre d'impression.
  Sens de retournement, plusieurs pages par feuille et mise à l'échelle restent à la main de l'utilisateur.
- Un fichier préparé recto verso et imprimé en recto sort des feuilles blanches : sans conséquence.
- Le téléchargement d'une facture depuis sa fiche n'a pas la case.

## Question au Project Lead

**Q1 — La section de paiement au verso.** La règle D1 donne, pour une facture au nombre de pages **pair**, une dernière page
(donc le bulletin) au dos de l'avant-dernière. La norme veut ce dos blanc, et détacher le bulletin découpe la page
imprimée de l'autre côté. **Recommandation : appliquer D1 telle quelle et l'écrire au manuel** (T4) : un loyer tient
d'ordinaire sur une page. Écartées : une page blanche avant le bulletin (autre règle que D1, et l'ordre des pages change) ;
refuser le recto verso quand une telle facture est dans le lot. Une autre réponse change AC-1, AC-2 et les tests.

## Notes de version

- **Loyers du mois, recto verso** : une case « Recto verso », décochée au départ, fait commencer chaque facture du PDF du
  mois sur une nouvelle feuille.
- **Guide de l'API** : paramètre facultatif `rectoVerso` de `GET /api/v1/leases/invoices/pdf` (ajout).

## Recette visuelle

Base de démonstration, données inventées, thème clair, captures hors du dépôt (`kesh-gate-logs/`), jointes au Dev Agent
Record et au prompt de revue : case décochée ; cochée, avec le texte d'étape ; focus au clavier ; pendant l'assemblage ;
bouton éteint (case absente) ; écran étroit ; les quatre langues pour la ligne des boutons. Plus les vignettes des pages
d'un fichier réel aux factures de 1, 2 et 3 pages, et la lecture du fichier par `mutool` ou `gs` sans erreur.

## Change Log

- 2026-12-27 — Fiche rédigée (Opus 5.6). Quatre modules, 9 critères, 7 tâches (T0 à T6), 3 mutations, 1 question ouverte.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
