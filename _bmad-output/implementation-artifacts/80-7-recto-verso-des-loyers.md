# Story 80-7 : PDF des loyers du mois, impression recto verso

Status: ready-for-dev (rédigée et validation terminée le 2026-12-27)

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
2. **AC-2 — La page blanche** : un objet page neuf à chaque fois, sans `Contents` (ni texte, ni filet, ni numéro de page),
   aux ressources vides, avec le `MediaBox` de la page qui la précède (A4). Des pages des factures, les **flux de contenu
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
   d'octets par page blanche.
5. **AC-5 — La case**, à côté de *Télécharger le PDF du mois* (`data-testid="month-pdf-duplex"`), libellé « Recto verso ».
   Elle se voit quand le bouton est allumé ou en cours d'assemblage ; tous les rôles l'ont. Décochée à chaque ouverture
   de l'écran ; **non mémorisée** (ni navigateur, ni adresse, ni serveur) ; elle garde sa valeur quand on change de mois
   sans quitter l'écran. Le client n'ajoute `doubleSided=true` que cochée.
6. **AC-6 — Accessibilité** : case native `<input type="checkbox">` avec son `<label for>`, comme celle de la liste des
   baux ; texte `duplex-hint` relié par `aria-describedby` ; atteinte à la
   tabulation, cochée à la barre d'espace, éteinte pendant un geste (`occupe`), le focus reste visible.
7. **AC-7 — Le texte d'étape** (`leases-month-pdf-help`) cède la place à la clé neuve `help-duplex` quand, **à la
   fois**, l'étape est `pdf`, la case est visible (`connu.possible || geste === 'pdf'`) et cochée. Sinon il reste tel quel :
   un mois au bouton éteint ne parle pas d'une case qu'il ne montre pas.
8. **AC-8 — Quatre langues** : catalogues et repli français du composant, aucune chaîne en dur.
9. **AC-9 — Manuel et guide de l'API** : tâche T4.

## Textes (fr-CH, de-CH, it-CH, en-CH)

| Clé (`leases-month-pdf-*`) | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `duplex` | Recto verso | Doppelseitig | Fronte retro | Double-sided |
| `duplex-hint` | Pour imprimer des deux côtés : chaque facture commence sur une nouvelle feuille, et le dos de son bulletin de paiement reste blanc. | Zum beidseitigen Drucken: Jede Rechnung beginnt auf einem neuen Blatt, und die Rückseite des Zahlteils bleibt weiss. | Per stampare su entrambi i lati: ogni fattura inizia su un nuovo foglio e il retro della sezione pagamento resta bianco. | For printing on both sides: each invoice starts on a new sheet, and the back of the payment part stays blank. |
| `help-duplex` | Un seul fichier, à imprimer en recto verso. | Eine einzige Datei zum doppelseitigen Drucken. | Un solo file da stampare fronte retro. | A single file, to print double-sided. |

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
  sans la case ; texte d'étape (les trois conditions de l'AC-7) ; case éteinte
  pendant l'assemblage ; la case garde sa valeur quand on change de mois.
- **Playwright**, `leases-month.spec.ts` : cocher au clavier, télécharger, lire le nombre de pages du fichier (fonction neuve
  `nombreDePages` dans `tests/e2e/helpers/pdf.ts`, qui compte les objets par le motif `/Type\s*/Page(?!s)` : `lopdf` écrit `/Type/Page`) ; après rechargement, la case est
  décochée.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) : M1 page blanche aussi après le dernier
document → `recto_verso_ordre_4_3_2_1` ; M2 pas de blanche avant la dernière page d'un document pair → `…_1_2_3_4` ; M3 la
blanche avant la dernière page aussi quand `n` est impair (`n` > 1) → le même ; M4 un document seul de 2 pages rendu tel
quel → `recto_verso_un_seul_document` ; M5 `recto_verso` vrai par défaut → `sans_le_parametre_rien_ne_change` ; M6 un même
objet blanc réemployé, et M7 `MediaBox` omis → `page_blanche_vide_et_a4` ; M8 le client n'envoie pas le paramètre → Vitest
(adresse) ; M9 case non éteinte pendant l'assemblage → Vitest ; M10 pas de
blanche après une facture → `recto_verso_ordre_1_2_3_4` ; M11 la condition de visibilité de la case retirée de l'AC-7 →
Vitest (texte d'étape).

## Tâches

- [ ] **T0** — relire les fichiers cités à la tête de la branche ; relever les numéros de règle libres du manuel.
- [ ] **T1** — tests rouges (`kesh-qrbill`, puis API) ; commit.
- [ ] **T2** — assemblage (AC-1, AC-2) et route (AC-3, AC-4) ; textes à mettre à jour : en-têtes et doc-comments d'`assemblage.rs`, `lib.rs` (ligne
  d'`assembler`, « pages untouched »), `lease_invoices_pdf.rs`, `leases.api.ts` ; commit.
- [ ] **T3** — écran, client, catalogues (AC-5 à AC-8), Vitest ; `sitesTotal` de `i18n-keys.test.ts` recompté ; commit.
- [ ] **T4** — manuel utilisateur, `factures-recurrentes.tex` (`.tex` seul), et `docs/api-external.md` ; commit. Au manuel :
  - [ ] la case : décochée au départ, non mémorisée, où elle est ;
  - [ ] chaque facture commence sur une nouvelle feuille et le dos de son bulletin reste blanc ; une facture de 2, 4…
    pages a pour cela une page blanche avant sa dernière page ; même nom de fichier ; borne en factures ;
  - [ ] R2172 récrit, et l'étape « imprimez-le en recto » : **sans la case, en recto ; avec la case, en recto verso** ;
  - [ ] ne pas activer l'option de l'imprimante qui ignore les pages blanches : la facture suivante sortirait au dos de la
    précédente ;
  - [ ] relire R1214 (`facturation.tex`, « recto seul ») : elle vaut pour le PDF d'une facture ; renvoyer à la règle des
    loyers sans la redire ;
  - [ ] guide de l'API : `doubleSided`, facultatif, et son refus, ligne `VALIDATION_ERROR` du tableau comprise (elle ne
    nomme que `month`).
- [ ] **T5** — recette visuelle, mutations, `leases-month.spec.ts` ; commit.
- [ ] **T6** — gate complet, contrôles du frontend, E2E complet au dernier commit de code ; Dev Agent Record ; push.

## Angles morts assumés

- **Option « ignorer les pages blanches »** de certains pilotes d'imprimante : activée, elle retire les pages ajoutées : la
  facture suivante sort au dos de la précédente, ou un bulletin au dos d'une page imprimée, sans signe. Écrit au manuel, non codé.
- Kesh ne pilote pas l'imprimante : la case prépare le fichier, le recto verso se choisit dans la fenêtre d'impression.
  Sens de retournement, plusieurs pages par feuille et mise à l'échelle restent à la main de l'utilisateur.
- Un fichier préparé recto verso et imprimé en recto sort des feuilles blanches : sans conséquence.
- Le téléchargement d'**une** facture depuis sa fiche n'a pas la case : hors périmètre, question posée à part au Project
  Lead.

## Questions au Project Lead

**Q1 — La section de paiement au verso. CLOSE le 2026-12-27** (Project Lead) : la page qui porte la section de paiement est
toujours au recto d'une feuille au dos blanc ; D1 est réécrite en ce sens. La réponse recommandée (l'écrire seulement au
manuel) est écartée. Aucune autre question ouverte dans cette fiche.

## Notes de version

- **Loyers du mois, recto verso** : une case « Recto verso », décochée au départ, fait commencer chaque facture du PDF du
  mois sur une nouvelle feuille et laisse blanc le dos de son bulletin de paiement.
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

## Dev Agent Record

*À remplir au développement : modèle, journaux, notes, liste des fichiers.*
