# Story 80-7 : PDF des loyers du mois, impression recto verso

Status: review (développée le 2026-12-27 ; revue de l'état réuni close le 2026-12-29 en deux passes ; reste le gate complet et l'E2E complet à l'intégration des loyers)

*Née d'une décision du Project Lead, qui répond à l'angle mort « recto verso » de la 80-5b (revue de code, L1). Sources :
les fiches 80-5b et 80-5c, le code relu à `70ac6b0d9` (branche des loyers réunis).*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte). Commits : `refs #223`,
aucun mot-clé de fermeture. Branche : `story/80-7-recto-verso`, partie de `70ac6b0d9`. **Aucune migration.** Dépend de :
80-5b et 80-5c. Release : celle des baux ; la release ne l'attend pas sans accord du Project Lead.

## Ce qui est déjà décidé

- **D1** (Project Lead, 2026-12-27, **réécrite au soir** par sa réponse à Q1) : au PDF qui réunit les loyers du mois, une
  case « Recto verso », **décochée au départ**. Cochée : chaque facture commence sur une nouvelle feuille et finit sur une
  feuille entière, et sa **dernière page** (celle du bulletin) **sort toujours au recto, dos blanc**. *Motif : qui paie à la
  poste découpe le bulletin et perdrait ce qui est imprimé au dos.* Décochée, rien ne change.
- **Clos** (décision de Guy) : **rien ne s'imprime au dos du talon**. La dernière page d'une facture longue peut porter
  aussi la fin des lignes et les totaux au-dessus de la section de paiement : elle a sa propre feuille, au dos blanc.
- **D3** (Project Lead, 2026-12-28) : le **PDF joint d'un autre outil** à un loyer validé dans Kesh entre au PDF du mois
  (une facture créée comme émise ailleurs n'a pas de bail et n'y entre jamais, R2148). En recto verso, le code **suppose** (supposition de l'intégration, non une décision) sa
  section de paiement en dernière page.
- **D2** (dérivée par la fiche, confirmée avec D1) : **pas de page blanche après la toute dernière facture** du fichier.

## Récit

En tant que petit bailleur,
je veux imprimer des deux côtés le PDF des loyers du mois,
afin qu'aucune page d'un locataire ne sorte au dos d'une autre facture, ni rien au dos de son bulletin.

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

1. **AC-1 — L'assemblage** prend un booléen `recto_verso`. Faux : octets et pages comme aujourd'hui. Vrai, pour chaque
   facture de `n` pages **lues** (le nombre ne s'estime ni des lignes ni de la facture) :
   - `n` **pair** : une page blanche **avant sa dernière page** ;
   - **toute facture sauf la dernière** du fichier (D2) : une page blanche après elle.

   Soit : `n` impair, une blanche après ; `n` pair, une avant la dernière page et une après. La dernière page de chaque
   facture tombe ainsi sur un rang impair du fichier. **Un document seul suit la même règle** : il rend ses propres octets
   si la case est décochée ou `n` impair, et se réassemble si `n` est pair. Jamais de page blanche en tête ni en fin de
   fichier.
   L'original d'un autre outil (D3) suit la même règle, selon son nombre de pages lues. Illisible, incomplet, chiffré (clé
   `Encrypt` présente au `trailer`, sous toute forme) ou à une page sans `MediaBox`, hérité compris, il est écarté au
   contrôle, avant le lot, et sa facture est nommée au sommaire.
2. **AC-2 — La page blanche** : un objet page neuf à chaque fois, sans `Contents` (ni texte, ni filet, ni numéro de page),
   aux ressources vides, à la taille visible de la page qui la précède : ses `MediaBox`, `CropBox` et `Rotate` (A4 pour une
   facture de Kesh). Des pages des factures, les **flux de contenu
   restent inchangés à l'octet**, les ressources et le format aussi (`Parent` et attributs hérités se récrivent, comme
   aujourd'hui) : la section de paiement garde sa place au bas de la dernière page, et « Page n / N » ne compte pas les
   blanches. Dans une facture, la seule page blanche possible est celle qui précède sa dernière page.
3. **AC-3 — L'API** : `GET /api/v1/leases/invoices/pdf?month=AAAA-MM&doubleSided=true`. Paramètre facultatif ; absent ou
   `false`, comportement actuel. Seuls `true` et `false` passent : autre valeur, `400 VALIDATION_ERROR`, avant tout rendu.
   Il se lit par une structure propre à cette route, à **deux champs propres, sans `#[serde(flatten)]`** (une structure
   aplatie ne lit plus un booléen d'une requête) : `MonthQuery`, le sommaire et l'état du mois ne changent pas. Mêmes rôles, mêmes clés, aucune
   route neuve (registre des routes inchangé).
4. **AC-4 — Fichier et bornes** : même nom (`loyers-AAAA-MM.pdf`, ou `…-incomplet.pdf`), aucune trace en plus, rien de
   stocké ni de figé de plus. Un document seul **réassemblé** perd titre, métadonnées et profil de couleur, comme tout
   fichier de plusieurs factures aujourd'hui. La borne reste de **500 factures**, non de pages. Une facture absente du fichier ne compte
   pas pour la parité : « la dernière » est la dernière facture **réunie**. La taille ne croît que de quelques centaines
   d'octets par page blanche. Les originaux joints (D3) entrent avec leur poids, 10 Mio chacun au plus, sans borne
   d'ensemble (angle mort).
5. **AC-5 — La case**, à côté de *Télécharger le PDF du mois* (`data-testid="month-pdf-duplex"`), libellé « Recto verso ».
   Elle se voit quand le bouton est allumé ou en cours d'assemblage ; tous les rôles l'ont. Décochée à chaque ouverture
   de l'écran ; **non mémorisée** (ni navigateur, ni adresse, ni serveur) ; elle garde sa valeur quand on change de mois
   sans quitter l'écran. Le client n'ajoute `doubleSided=true` que cochée.
6. **AC-6 — Accessibilité** : case native `<input type="checkbox">` avec son `<label for>`, comme celle de la liste des
   baux ; phrase d'impression reliée par `aria-describedby` (AC-7) ; atteinte à la
   tabulation, cochée à la barre d'espace, éteinte pendant un geste (`occupe`), le focus reste visible.
7. **AC-7 — Une seule phrase d'impression**, celle de l'état de la case, reliée à elle par `aria-describedby` dès que la case
   est visible : décochée `duplex-hint`, cochée `help-duplex`. À l'étape `pdf`, elle tient lieu de texte d'étape ; aux
   autres étapes elle le suit. Bouton éteint (case absente) : `leases-month-pdf-help`, inchangé.
8. **AC-8 — Quatre langues** : catalogues et repli français du composant, aucune chaîne en dur.
9. **AC-9 — Manuel et guide de l'API** : tâche T4.

## Textes (fr-CH, de-CH, it-CH, en-CH)

| Clé (`leases-month-pdf-*`) | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `duplex` | Recto verso | Doppelseitig | Fronte retro | Double-sided |
| `duplex-hint` | Un seul fichier, à imprimer en recto. Pour imprimer des deux côtés, cochez « Recto verso ». | Eine einzige Datei, einseitig zu drucken. Um beidseitig zu drucken, kreuzen Sie «Doppelseitig» an. | Un solo file, da stampare solo sul fronte. Per stampare su entrambi i lati, selezionate «Fronte retro». | A single file, to print on one side. To print on both sides, check “Double-sided”. |
| `help-duplex` | Un seul fichier, à imprimer en recto verso : chaque facture commence sur une nouvelle feuille, et le dos de sa section de paiement reste blanc. | Eine einzige Datei zum doppelseitigen Drucken: Jede Rechnung beginnt auf einem neuen Blatt, und die Rückseite ihres Zahlteils bleibt weiss. | Un solo file da stampare fronte retro: ogni fattura inizia su un nuovo foglio e il retro della sua sezione pagamento resta bianco. | A single file, to print double-sided: each invoice starts on a new sheet, and the back of its payment part stays blank. |

## Tests et mutations

Tests rouges d'abord. Chaque test d'ordre **vérifie d'abord** le nombre de pages de ses documents (1, 2, 3 et 4).

- **`kesh-qrbill`**, `tests/assemblage.rs` (`B` = page blanche ; `2a, 2b` = pages de la facture de 2 pages ; ordre lu page
  par page) :
  - `recto_verso_ordre_1_2_3_4` : `1, B, 2a, B, 2b, B, 3a, 3b, 3c, B, 4a, 4b, 4c, B, 4d` (15 pages) ;
  - `recto_verso_ordre_4_3_2_1` : `4a, 4b, 4c, B, 4d, B, 3a, 3b, 3c, B, 2a, B, 2b, B, 1` (15 pages) ;
  - `recto_verso_un_seul_document` : 1 et 3 pages rendent leurs octets ; 2 pages : `2a, B, 2b` ; 4 pages : `4a, 4b, 4c, B,
    4d` ;
  - `page_blanche_vide_et_a4` : aucun flux de contenu, ressources vides, `MediaBox` A4, flux des autres pages inchangés à l'octet ; deux
    pages blanches d'un même fichier ont des **identifiants d'objet distincts** ;
  - les tests existants, `recto_verso` faux, assertions inchangées.
- **`kesh-api`**, `lease_invoices_pdf_e2e.rs` : `recto_verso_ajoute_les_pages_blanches` (deux factures d'une page : 3 pages,
  la deuxième vide) ; `sans_le_parametre_rien_ne_change` (absent et `false` : 2 pages) ; `recto_verso_illisible_refuse`
  (`oui` : 400, rien de figé) ; `recto_verso_absente_ignoree` (la facture écartée est **la dernière** des trois,
  les deux autres d'une page : `1, B, 1`, 3 pages, aucune page finale). `numeros_du_fichier` exige un numéro par page et
  panique sur une blanche : il rend `None` pour une page sans texte, ses appelants actuels n'en admettant aucune.
- **Vitest**, `leases-month-page.test.ts` : case décochée au départ, libellé et description ; adresse du fichier avec et
  sans la case ; une seule phrase d'impression, selon la case, reliée à elle, et tenant lieu de texte d'étape à l'étape `pdf` ;
  case éteinte pendant l'assemblage ; la case garde sa valeur quand on change de mois ; bouton éteint, ni case ni phrase
  d'impression.
- **Playwright**, `leases-month.spec.ts` : cocher au clavier, télécharger, lire le nombre de pages du fichier (fonction neuve
  `nombreDePages` dans `tests/e2e/helpers/pdf.ts`, qui compte les objets par le motif `/Type\s*/Page(?!s)` : `lopdf` écrit `/Type/Page`) ; après rechargement, la case est
  décochée.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) : M1 page blanche aussi après le dernier
document → `recto_verso_ordre_4_3_2_1` ; M2 pas de blanche avant la dernière page d'un document pair → `…_1_2_3_4` ; M3 la
blanche avant la dernière page aussi quand `n` est impair (`n` > 1) → le même ; M4 un document seul de 2 pages rendu tel
quel → `recto_verso_un_seul_document` ; M5 `recto_verso` vrai par défaut → `sans_le_parametre_rien_ne_change` ; M6 un même
objet blanc réemployé, et M7 `MediaBox` omis → `page_blanche_vide_et_a4` ; M8 le client n'envoie pas le paramètre → Vitest
(adresse) ; M9 case non éteinte pendant l'assemblage → Vitest ; M10 pas de
blanche après une facture → `recto_verso_ordre_1_2_3_4` ; M11 la condition `caseVisible` retirée d'`aideDImpression`
(à l'étape `pdf`, bouton éteint, le texte d'étape disparaît) → Vitest (« … un mois au bouton éteint ne la montre ni n'en
parle »).

## Tâches

- [x] **T0** — relire les fichiers cités à la tête de la branche ; relever les numéros de règle libres du manuel.
- [x] **T1** — tests rouges (`kesh-qrbill`, puis API) ; commit.
- [x] **T2** — assemblage (AC-1, AC-2) et route (AC-3, AC-4) ; textes à mettre à jour : en-têtes et doc-comments d'`assemblage.rs`, `lib.rs` (ligne
  d'`assembler`, « pages untouched »), `lease_invoices_pdf.rs`, `leases.api.ts` ; commit.
- [x] **T3** — écran, client, catalogues (AC-5 à AC-8), Vitest ; `sitesTotal` de `i18n-keys.test.ts` recompté ; commit.
- [x] **T4** — manuel utilisateur, `factures-recurrentes.tex` (`.tex` seul), et `docs/api-external.md` ; commit. Au manuel :
  - [x] la case : décochée au départ, non mémorisée, où elle est ;
  - [x] chaque facture commence sur une nouvelle feuille et le dos de son bulletin reste blanc ; une facture de 2, 4…
    pages a pour cela une page blanche avant sa dernière page ; même nom de fichier ; borne en factures ;
  - [x] R2172 récrit, et l'étape « imprimez-le en recto » : **sans la case, en recto ; avec la case, en recto verso** ;
  - [x] ne pas activer l'option de l'imprimante qui ignore les pages blanches : la facture suivante sortirait au dos de la
    précédente ;
  - [x] relire R1214 (`facturation.tex`, « recto seul ») : elle vaut pour le PDF d'une facture ; renvoyer à la règle des
    loyers sans la redire ;
  - [x] guide de l'API : `doubleSided`, facultatif, et son refus, ligne `VALIDATION_ERROR` du tableau comprise (elle ne
    nomme que `month`).
- [x] **T5** — recette visuelle, mutations, `leases-month.spec.ts` ; commit.
- [ ] **T6** — gate complet, contrôles du frontend, E2E complet au dernier commit de code ; Dev Agent Record ; push.

## Angles morts assumés

- **Plusieurs exemplaires** : le fichier a un nombre de pages impair (D2) ; une imprimante qui n'ouvre pas une feuille neuve à
  chaque copie mettrait la suivante au dos de la dernière page. Non éprouvé ; le manuel dit d'imprimer un exemplaire à la
  fois.
- **Option « ignorer les pages blanches »** de certains pilotes d'imprimante : activée, elle retire les pages ajoutées : la
  facture suivante sort au dos de la précédente, ou un bulletin au dos d'une page imprimée, sans signe. Écrit au manuel, non codé.
- Kesh ne pilote pas l'imprimante : la case prépare le fichier, le recto verso se choisit dans la fenêtre d'impression.
  Sens de retournement, plusieurs pages par feuille et mise à l'échelle restent à la main de l'utilisateur.
- Un fichier préparé recto verso et imprimé en recto sort des feuilles blanches : sans conséquence.
- **Mémoire et originaux joints** (revue 80-7, L2) : la borne de 500 factures suppose des documents rendus par Kesh. Des
  originaux de 10 Mio coexistent trois fois en mémoire (lus, recopiés, écrits) ; une trentaine au plafond pourrait
  atteindre `mem_limit: 1g`. Estimation, non mesurée. Le code n'offre aucune borne en octets avec un refus à réemployer ;
  écrit au manuel (R2265), non codé.
- **Calques masqués** (L4) : l'assemblage rend visibles tous les calques (`ON`) ; un calque éteint dans un original
  s'imprime, contre « tel quel ». Vaut pour tout fichier réuni, depuis la 80-5b.
- **Clé `Encrypt` nulle** : un document qui écrirait `/Encrypt null` serait écarté comme chiffré, et sa facture nommée.
- Le téléchargement d'**une** facture depuis sa fiche n'a pas la case : hors périmètre, question posée à part au Project
  Lead.
- **`UserUnit`** (P2, L3) : la page blanche ne le reprend pas ; un original qui en porte un est rare.

## Questions au Project Lead

**Q1 — La section de paiement au verso. CLOSE le 2026-12-27** (Project Lead) : la page qui porte la section de paiement est
toujours au recto d'une feuille au dos blanc ; D1 est réécrite en ce sens. La réponse recommandée (l'écrire seulement au
manuel) est écartée. Aucune autre question ouverte dans cette fiche.

## Notes de version

- **Loyers du mois, recto verso** : une case « Recto verso », décochée au départ, fait commencer chaque facture du PDF du
  mois sur une nouvelle feuille et laisse blanc le dos de sa section de paiement.
- **Guide de l'API** : paramètre facultatif `doubleSided` de `GET /api/v1/leases/invoices/pdf` (ajout).

## Recette visuelle

Base de démonstration, données inventées, thème clair, captures hors du dépôt (`kesh-gate-logs/`), jointes au Dev Agent
Record et au prompt de revue : case décochée ; cochée, avec le texte d'étape ; focus au clavier ; pendant l'assemblage ;
bouton éteint (case absente) ; écran étroit ; les quatre langues pour la ligne des boutons. Plus les vignettes des pages
d'un fichier réel aux factures de 1, 2, 3 et 4 pages, et la lecture du fichier par `mutool` ou `gs` sans erreur.

## Change Log

- 2026-12-27 — Fiche rédigée (Opus 5.6). Quatre modules, 9 critères, 7 tâches (T0 à T6), 3 mutations, 1 question ouverte.
- 2026-12-27 — **Validation, passe 1** (complète, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`) : 0/0/2/10, tous
  corrigés en un lot. M1 : réserve sous la case, remède complet au manuel. M2 : angle mort et manuel. L9 : paramètre
  `doubleSided`. D2 déclarée ; mutations M4 à M7. Q1 reste ouverte.
- 2026-12-27 — **Q1 tranchée** par le Project Lead : D1 réécrite (bulletin au recto, dos blanc), la réserve « nombre pair »
  retirée. Contenu neuf décidé en cours de boucle : **la validation ouvre une boucle neuve** (CLAUDE.md). Quatre modules,
  9 critères, 7 tâches, 9 mutations, aucune question ouverte.
- 2026-12-27 — **Validation terminée** (boucle neuve) : passe 2 complète (Sonnet 5.6), 0/0/0/6, corrigés en un lot (motif de
  comptage des pages, perte des métadonnées dite, ressources vides contrôlées, M10 et M11, texte sous la case, test du
  changement de mois). 11 mutations. Tendance : 0/0/2/10, puis 0/0/0/6.
- 2026-12-27 — **Développée** (Opus 5.6) : aucune règle changée ; contrôles ciblés et écarts au Dev Agent Record.
- 2026-12-27 — **Revue de code, passe 1** (complète, Opus 5.6 ; rapport hors dépôt) : 0/0/1/5, corrigés en un lot. M1 : une
  seule phrase d'impression, selon la case (AC-7 et textes récrits). L1 « section de paiement » ; L2, L3 et L5 au manuel ;
  L4 écart déclaré.
- 2026-12-27 — **Revue de code, passe 2** (ciblée sur `a60c5c782`, Sonnet ; rapport hors dépôt) : 0/0/0/3, de texte et de
  pièces (captures de, it et en antérieures au correctif, fiche non propagée, R2232), corrigés en un lot. **Boucle close**
  sans passe de plus (LOW de texte) : P1 complète Opus 0/0/1/5, P2 ciblée Sonnet 0/0/0/3. La story reste `review` : le gate
  complet et l'E2E complet se jouent à l'intégration des loyers.

- 2026-12-29 — **Revue de code de l'état réuni** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/rel033/revue-80-7-p1.md`) : 0/0/1/9, sur le diff de la story et l'original joint entré à l'intégration.
  Boucle neuve sur ce contenu. M1 (clé `Encrypt` directe ou perdue), L1 (page sans `MediaBox`), L3 (page blanche) et L6
  (tests) corrigés au code, tests rouges d'abord ; L2 et L4 en angles morts ; L5 et L7 au manuel et au guide de l'API ;
  L8 ici ; L9 clos. Passe suivante à faire.
- 2026-12-29, clôture de la revue de l'état réuni : passe 1 (Opus) 0/0/1/9, remédiée ; passe 2 ciblée (Sonnet) 0/0/0/3, trois retouches de texte.

## Dev Agent Record

**Modèle** : Opus 5.6. **Journaux et pièces**, hors dépôt : `kesh-gate-logs/e80/80-7/` (PDF, pages rendues, captures).

**Rouge d'abord** (paramètre présent, sans effet) : 4 tests `assemblage`, 3 tests d'API et 5 tests Vitest rouges ;
`sans_le_parametre_rien_ne_change` vert, comme attendu.

**Contrôles joués** : `fmt`, `clippy --workspace --all-targets` ; `kesh-qrbill` (250), `kesh-api` unitaires,
`lease_invoices_pdf_e2e`, `lease_invoices_e2e`, `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`,
`audit_route_registry` (1323), `kesh-i18n` (45), `kesh-db` `le_manuel` (1) ; `check`, `lint-i18n-ownership`, `build`,
Vitest entier (11432, deux rouges dus à la story : `sitesTotal` et un test neuf qui n'attendait pas la lecture du mois ;
corrigés, leurs deux fichiers rejoués verts) ; `leases-month.spec.ts` (11). `sitesTotal` : 6234 → 6237.
**Non joués** : gate complet, E2E complet, `make` des manuels.

**Mutations** M1 à M11 : les onze rouges, sources restaurées et touchées. M11 a été rejouée sous sa forme actuelle après la
revue P1 : rouge (1 test sur 41 de la page).

**Fichier réel** (serveur réel, données inventées, factures de 1, 2 et 3 pages allongées par des lignes de commentaire
posées en base d'essai) : 6 pages sans la case, 9 avec (`1, B, 2a, B, 2b, B, 3a, 3b, 3c`), toutes A4 ; les trois blanches
sont blanches au rendu ; les six autres sont identiques au pixel (50 ppp) à celles du fichier sans la case ; bulletins aux
rangs 1, 5 et 9 ; `mutool` et `gs` lisent le fichier.

**Rejoués pour la remédiation de la revue P1** (contenu de `a60c5c782`) : `check`, `lint-i18n-ownership`, `build`, Vitest de
la page et de `i18n-keys` (52), `textes_coherents` (81), `kesh-i18n` (45), `le_manuel` (1), `leases-month.spec.ts` (11),
captures françaises. **Après `a60c5c782`** (fiche, manuel, captures ; aucun code de production) : M11, captures allemandes,
italiennes et anglaises, `textes_coherents`, `le_manuel`. Ni Vitest entier, ni `clippy`, ni gate complet depuis la remédiation.

**Rejoués pour la remédiation de la revue de l'état réuni** (2026-12-29, base `kesh_807`) : rouge d'abord, 3 tests
`assemblage` et 1 test d'API (`original_de_plusieurs_pages_en_recto_verso`, test manquant et non correctif, vert d'emblée) ;
puis `kesh-qrbill` (257 passés, 8 ignorés), `lease_invoices_pdf_e2e` (26), unitaires de la route (5), `textes_coherents`
(85), `kesh-db` `le_manuel` (1), `fmt`, `clippy -p kesh-qrbill -p kesh-api`. **Non joués** : suite complète, E2E Playwright,
`make` des manuels.

**Recette visuelle** : français (décochée, cochée, focus, assemblage, bouton éteint), allemand, italien, anglais
(décochée, cochée, focus). L'écran étroit n'apprend rien : la mise en page de l'application ne se resserre pas à 390 px,
indépendamment de cette story.

**Écarts à la fiche** : `numeros_du_fichier` garde son type, la fonction neuve `pages_du_fichier` rend `None` pour une page
blanche ; le fichier réel s'arrête à des factures de 1, 2 et 3 pages, la facture de 4 pages n'étant éprouvée que par
les tests de `kesh-qrbill` ; règles du manuel R2230 à R2233 (R2198 à R2200 pris par des branches voisines).

**Fichiers** : `kesh-qrbill` (`assemblage.rs`, `lib.rs`, `tests/assemblage.rs`) ; `kesh-api`
(`routes/lease_invoices_pdf.rs`, `tests/lease_invoices_pdf_e2e.rs`) ; `kesh-i18n` (quatre catalogues) ; frontend
(`leases.api.ts`, page `leases/invoices` et son test, `i18n-keys.test.ts`, `leases-month.spec.ts`, `helpers/pdf.ts`) ;
`docs/api-external.md`, `factures-recurrentes.tex`, `facturation.tex` ; la fiche, le registre.
