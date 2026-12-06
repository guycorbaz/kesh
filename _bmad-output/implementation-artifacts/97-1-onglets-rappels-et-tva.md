# Story 97-1 : les onglets Rappels et TVA de *Paramètres* (#1937, suite de #1252 livrée par la 91-1a1)

Status: backlog

> **⚠️ Adresses à revoir (2026-12-06).** Le contributeur crée, dans ses Epics 81 à 83, qui sortent avant l'Epic 91, les
> pages **`/settings/vat`** (réglages TVA **par année**) et **`/settings/vat-codes`** (codes TVA), et modifie
> `settings/vat-rates/`. `/settings/vat` n'est donc plus libre pour l'onglet décrit ci-dessous : **la redirection
> `/settings/vat-rates` → `/settings/vat` et le contenu de l'onglet TVA sont à revoir**, et **les adresses se soumettent à
> l'agent du contributeur avant le développement**. D'ici là, les cartes de ces deux pages sont en bas de l'onglet
> Facturation (91-1a1). Tout ce qui suit décrit le plan d'avant cette annonce.

> **Sortie de l'Epic 91 vers l'Epic 97** (décision de Guy du 2026-12-06, Q10 de la 91-1a1 : « si livré en deux
> releases, alors deux epics »). Ancienne **97-1** ; elle garde son contenu. Issue : **#1937** (« Paramètres : onglets
> TVA et Rappels (suite de #1252) »), ouverte le 2026-12-06 ; **#1252 est livrée entière par la 91-1a1** et se ferme avec
> elle.
>
> **⚠️ Condition de validation** (décision de Guy du 2026-12-06). Cette fiche **se valide après l'entrée dans `main`
> de l'Epic 90** (90-3 : page `settings/dunning`) **et de la PR TVA du contributeur** (Epics 81 à 83 : taux et comptes
> TVA), **ou sur la branche de release qui les porte**. D'ici là, elle attend (`backlog`). **Et de l'Epic 89**
> (ajouté par l'orchestrateur le 2026-12-06, simple dépendance de fichiers) : la 89-7 change aussi
> `settings/vat-rates/+page.svelte`, `vat-rates-page.test.ts` et l'entrée `ANGLE_MORT_CLE_EN_COLONNE` de
> `i18n-keys.test.ts`.
>
> **Elle part de la 91-1a1 fusionnée** (composant `NavTabs`, layout de `/settings/**`, liste des onglets) et, dans
> l'ordre de l'epic, **après la 91-1b** (droits de lecture par rôle, A3), qui ne l'attend pas.
>
> L'Epic 91 n'attend pas cette story : l'Epic 97 s'ouvre quand sa condition est remplie.

*Fiche écrite le 2026-12-06 par découpage de la 91-1a (Opus 5.5), sur la branche `epic/91-nettoyage-menu-parametres`
après la reprise de `main` (`5371d3126`). C'est un **squelette fidèle** : le texte de la 91-1a qui revient à ces deux
onglets, à relire au code au moment de la validation (T0), une fois l'Epic 90, l'Epic 89 et la PR TVA dans `main`.
Issue : **#1937** (voir Q10 de la 91-1a1 : #1252 est livrée entière par la 91-1a1). Release visée :
celle qui suit l'entrée de ses dépendances (provisoire). **Aucune migration. Aucun changement du contrat de l'API.***

## Story

En tant qu'administrateur de Kesh,
je veux que les taux et les comptes TVA, et les réglages des rappels, soient deux onglets de *Paramètres* — **TVA** et
**Rappels** —, chacun à sa propre adresse,
afin de régler la TVA à un seul endroit, et de ne plus ouvrir ces réglages par des cartes en bas de l'onglet
Facturation.

## Ce qui se lit au code (lu le 2026-12-06 sur `5371d3126` ; à relire au T0)

Chemins relatifs à `frontend/src/` sauf mention.

### 1. Les deux pages et leurs gardes

| Page | Garde d'écran (`+page.ts`) | Ce que voit un non-Admin | Routes serveur (`crates/kesh-api/src/lib.rs`) |
|---|---|---|---|
| `/settings/vat-rates` | Admin, sinon `redirect(302, '/')` (`vat-rates/+page.ts`) | renvoyé à l'accueil | GET : tous (l. 1325) ; POST/PUT : Admin (l. 357-360) |
| `/settings/dunning` | Admin, sinon accueil | renvoyé à l'accueil | GET réglages et niveaux : tous (l. 1329-1334) ; écritures : Admin (l. 364-374) |

Après la 91-1a1, on y arrive par deux cartes en bas de l'onglet Facturation (Q8 de la 91-1a1), sans barre d'onglets.
**La 91-1b** (A3) aura pu ouvrir la lecture de ces pages aux autres rôles : la visibilité des deux onglets suit **ses**
règles, à relire au T0.

### 2. Les textes des rappels vivent déjà dans *Modèles d'e-mail* (décision A2)

`settings/dunning/+page.svelte` ne contient **aucun** texte d'e-mail (le formulaire d'un niveau ne porte que le délai et
les frais, l. 442-489 à `5371d3126`) ; les textes de rappel par niveau sont dans l'onglet E-mails
(`settings/email-templates/+page.svelte`, types `invoice_send` et `invoice_reminder` l. 37, sélecteur de niveau
l. 263-284). Il reste à la 97-1 **le renvoi** depuis l'onglet Rappels vers l'onglet E-mails. (La promesse fausse de la
carte `settings-dunning-link` est corrigée par la 91-1a1.)

### 3. La page *Facturation* enregistre les comptes TVA d'un seul `PUT` — le risque de données de cette story

`settings/invoicing/+page.svelte` : sept sections dans **un seul `<form>`** (l. 463), dont « Comptes TVA » (l. 657-724 :
TVA due, TVA récupérable, décompte TVA). `save()` (l. 336-445) envoie **tous** les champs à `PUT
/api/v1/company/invoice-settings` avec `version` ; sur `OPTIMISTIC_LOCK_CONFLICT`, il relit et recharge tout.

Côté serveur, `UpdateInvoiceSettingsRequest` (`crates/kesh-api/src/routes/company_invoice_settings.rs:113-119`) :
`default_vat_payable_account_id`, `default_vat_recoverable_account_id`, `default_vat_decompte_account_id` sont des
`Option<i64>` **sans `#[serde(default)]` de préservation** : un champ absent ou `null` **efface la désignation**
(contrairement aux champs ajoutés plus tard, `Option<Option<…>>` « préservés si absents », l. 122-167).
⇒ **Séparer les comptes TVA de la page Facturation est un geste qui peut effacer des données** : si l'onglet Facturation
cessait d'envoyer les trois comptes TVA, chaque enregistrement de la facturation effacerait les comptes TVA désignés, et
les factures avec TVA seraient refusées (`DESIGNATED_ACCOUNT_*`). C'est le seul risque de données de la story (AC 4).
⚠️ La PR TVA du contributeur peut changer ce contrat (champs, préservation) : **à relire au T0**.

### 4. Liens internes vers les adresses qui changent

| Site | Cible | Suite |
|---|---|---|
| cartes Taux de TVA et Rappels (bas de l'onglet Facturation, 91-1a1) | `/settings/vat-rates`, `/settings/dunning` | disparaissent |
| `routes/(app)/accounts/+page.svelte:1018` | `/settings/invoicing` (« Modifier les paramètres de facturation », archivage d'un compte désigné) | ⚠️ **devient faux pour un compte TVA** : `designatedSettingLabel` (l. 463-488) couvre `vatPayable`, `vatRecoverable`, `vatDecompte` — le lien doit mener à `/settings/vat` quand les réglages en cause sont des comptes TVA (AC 6). (La 94-1 touche ce fichier : relire.) |
| `features/dunning/FeeAccountMissingNotice.svelte:34` | `/settings/dunning` | adresse inchangée |

### 5. Gardes et inventaires

- **G3-bis** (`crates/kesh-i18n/src/loader.rs`, `SECTIONS_PARAMETRES`) : la 91-1a1 y laisse `vat-rates-title` et
  `dunning-title` (titres des cartes) ; la 97-1 les remplace par les titres des onglets TVA et Rappels.
- `frontend/src/lib/shared/i18n-keys.test.ts` : l. 1546 `ANGLE_MORT_CLE_EN_COLONNE = 'routes/(app)/settings/vat-rates/+page.svelte:63'`
  (la 89-7 la porte à `:64`) et l. 1672 nomment le fichier qui déménage.
- Tests unitaires : `settings/vat-rates/vat-rates-page.test.ts`, `settings/dunning/dunning-page.test.ts`,
  `dunning-fee-account-page.test.ts` (dans leur version 90-3 et 89-7).
- E2E : `dunning.spec.ts`, `reminder-fees.spec.ts`, `vat-rates-form.spec.ts`, `dunning-roundtrip.spec.ts`,
  `reminder-batch-refus-pdf.spec.ts`, `montants-ambigus.spec.ts`, `helpers/api-fixtures.ts` (90-3 : fixture du compte
  des frais), `products-vat-disabled.spec.ts` (89-7) — à relever par la commande de la 91-1a (point 10).

### 6. Manuel et catalogues — ce que la 91-1c laisse ici

**Règle** (§ *Règle de partage* de la 91-1c, seule à la tenir depuis la décision de Guy du 2026-12-06) : un texte appartient à qui possède son fichier ; la 91-1a1 n'écrit que les textes de ses propres fichiers de code, **aucune ligne du manuel** ; la **91-1c** écrit **tous les autres** « Administration → … » et « Paramètres → … » (le manuel entier, chapitre *Paramètres* compris, catalogues, replis, Rust, documents). La 97-1 ne reprend donc **que ce que ces deux stories écrivent pour l'intervalle** : « Paramètres → Facturation, carte *Taux de TVA* » (ou *Rappels débiteurs*), « Paramètres → Facturation » pour les comptes TVA, et le paragraphe « état intermédiaire » du chapitre *Paramètres* (écrit par la 91-1c). **Au démarrage**, relancer la **commande de relevé** de la 91-1c (§ *Règle de partage et commande de relevé*, avec ses sondes) et en isoler ces trois familles ; la liste que la 91-1c écrit à son Dev Agent Record (tâche T5) la complète. Connu à la rédaction :

- **Manuel** — *de la 91-1c* (le manuel entier) : le paragraphe « état intermédiaire » du chapitre *Paramètres*, remplacé par les sections
  *TVA* et *Rappels* ; et : `administration/premier-demarrage.tex` § *Rappels débiteurs (réglages)* (l. 331-347 à
  `5371d3126`, « Paramètres → Rappels débiteurs », dans sa version 90-3) ; `utilisateur/facturation.tex:1017` et la ligne
  que la 90-3 y ajoute ; les « Paramètres → Taux de TVA » ; les comptes TVA écrits « Paramètres → Facturation » par la
  91-1c, soit celles des 37 lignes « Administration → Facturation » du manuel qui désignent les comptes TVA (`conformite-legale-suisse.tex:59`, `onboarding`, `facturation.tex`, `plan-comptable.tex:259` à scinder) ;
  `utilisateur/carnet-d-adresses.tex` (la 89-7 y écrit « Paramètres → Taux de TVA »).
- **Catalogues** (quatre locales ; **réécrits d'abord par la 91-1c**, qui possède les clés des autres écrans) : « Paramètres → Taux de TVA » (`vat-purchase-no-rates`, fr-CH l. 429),
  « Paramètres → Rappels débiteurs » (l. 401, 4926, 4957-4959), `dunning-fee-account-warning` et
  `error-dunning-fee-account-required` (90-3), et les comptes TVA repris de « Paramètres → Facturation » vers
  « Paramètres → TVA » (`error-settlement-vat-payable-account-is-receivable` l. 39, `vat-purchase-config-required`
  l. 428, `onboarding-done-todo-vat` l. 3710, `error-designated-account-wrong-type` quand `$setting` est un compte TVA).

## Décisions reprises de la 91-1a (Q1 à Q7, approuvées par Guy le 2026-12-05)

- **Q1** : noms **TVA** (`/settings/vat`) et **Rappels** (`/settings/dunning`) ; ordre des sept : Organisation,
  Comptabilité, TVA, Facturation, Rappels, E-mails, Utilisateurs (un seul tableau de définition, réorganisable).
  « Rappels » plutôt que « Rappels débiteurs » (l'onglet est sous *Paramètres* : il ne se confond pas avec l'écran
  d'envoi « Rappels » du menu, R-05 de l'audit).
- **Q2** : même composant `NavTabs` et même layout que la 91-1a1 ; aucune impression de changer de page.
- **Q3** : la visibilité suit les droits en vigueur au moment de la story (après la 91-1b et sa décision A3 : TVA et
  Rappels lisibles par tous les rôles, modifiables par l'Administrateur seul — à confirmer au T0 sur le code de la 91-1b).
- **Q5** : réécrire tout texte qui désigne un lieu devenu onglet, au format « Paramètres → *onglet* ».
- **Q6** : les sections *TVA* et *Rappels* du chapitre *Paramètres*, selon le guide de l'Epic 77.

## Décisions de la fiche

- **D1 — Deux lignes de plus dans la liste des onglets** (module de la 91-1a1) ; `vat/` neuf, qui reprend la page
  `vat-rates/` ; `dunning/` reste en place (adresse inchangée) et prend la barre par la liste.
- **D2 — Redirection** `/settings/vat-rates` → `/settings/vat` : `+page.ts` (`ssr = false`) dont le `load` lève
  `redirect(301, '/settings/vat' + url.search)`, sans condition de rôle ; l'ancien `+page.svelte` retiré.
- **D3 — Contenu.**

  | Onglet | Vient de | Contenu |
  |---|---|---|
  | TVA | `/settings/vat-rates` ; section « Comptes TVA » de l'onglet Facturation | la liste et le formulaire des taux, tels quels ; les trois comptes TVA, avec leur propre bouton Enregistrer (AC 4) |
  | Rappels | `/settings/dunning` (version 90-3) | période de grâce, compte des frais, niveaux ; un renvoi vers l'onglet E-mails pour les textes de rappel (A2) |
  | Facturation | inchangé, **sans** la section « Comptes TVA » et **sans** les deux cartes | les six autres sections, un formulaire, un bouton |

- **D4 — Lint d'ownership** : les Comptes TVA (`invoices-settings-vat-*`) restent dans la page `vat/` (route, non
  contrôlée) plutôt que dans `features/vat-rates/`.
- **D5 — Gardes de sortie** : l'onglet TVA pose `guardUnsavedChanges` sur les comptes TVA, et sur le formulaire des taux
  s'il en a une ; Rappels garde ce qu'il garde aujourd'hui.

## Critères d'acceptation

1. **Deux onglets, deux adresses.** `/settings/vat` et `/settings/dunning` s'ouvrent sur leur onglet, à leur place dans
   l'ordre de Q1, avec `aria-current="page"` ; lien profond et rechargement mènent au même onglet.
2. **Redirection** : `/settings/vat-rates` mène à `/settings/vat`, paramètres d'adresse conservés ; *Retour* ne boucle
   pas.
3. **Visibilité par rôle** (Q3) : selon les droits en vigueur après la 91-1b ; aucun onglet ne mène un rôle à une page
   qui le renvoie à l'accueil.
4. **Les comptes TVA ne s'effacent pas.** L'onglet TVA enregistre les trois comptes TVA par `PUT
   /api/v1/company/invoice-settings` en renvoyant **toutes les autres valeurs telles que lues** et la version ;
   l'onglet Facturation renvoie les trois comptes TVA **tels que lus**, jamais `null` par omission. Un enregistrement de
   l'un ne change aucune valeur de l'autre (test qui lit le corps envoyé et rougit par mutation : retirer un compte TVA
   du corps envoyé par Facturation). Un `409 OPTIMISTIC_LOCK_CONFLICT` sur l'un ou l'autre relit et recharge.
5. **Contenu** conforme à D3 ; aucun réglage perdu (mêmes champs, refus, avis et `data-testid`, version 90-3 et 89-7
   comprises) ; les deux cartes du bas de Facturation n'existent plus ; l'onglet Rappels renvoie à l'onglet E-mails.
6. **Liens internes** : le lien d'archivage d'un compte désigné (`accounts/+page.svelte:1018`) mène à `/settings/vat`
   quand les réglages en cause ne sont que des comptes TVA, à `/settings/invoicing` sinon (aux deux s'ils sont mêlés).
7. **Textes** : aucun catalogue (quatre locales), repli Svelte ou page du manuel ne cite « Paramètres → Taux de TVA »,
   « Paramètres → Rappels débiteurs », ni les comptes TVA sous « Paramètres → Facturation » ; G3-bis contrôle contre
   les sept onglets ; G3 et G3-bis verts.
8. **Manuel** : sections *TVA* et *Rappels* du chapitre *Paramètres*, avec **qui voit et qui modifie** chacun (tâche
   T6) ; la redirection ; le paragraphe d'état intermédiaire (écrit par la 91-1c) retiré ; sites du § 6 (ce que la 91-1c a écrit pour l'intervalle) triés un à un ; aucun
   PDF commité.
9. **Aucune régression** : tests unitaires des deux pages déplacés et verts ; E2E du § 5 verts.
10. **Recette visuelle** : TVA et Rappels (Administrateur), et chaque rôle qui les voit ; Facturation sans comptes TVA ni
    cartes ; dialogue de saisie non enregistrée sur l'onglet TVA ; dans `kesh-gate-logs/e91/97-1/captures/`.

## Tâches

- [ ] **T0 — Recontrôles** : la condition de validation est remplie (Epic 90, PR TVA, et Epic 89 si Guy l'ajoute, dans
  `main` ou dans la branche de release) ; reprendre toutes les lignes citées, le contrat de `PUT
  /company/invoice-settings` après la PR TVA, les droits posés par la 91-1b, et la liste laissée par la 91-1c à son
  Dev Agent Record (T6) ; noter l'écart.
- [ ] **T1 — Tests rouges** (AC 1, 2, 4, 6) : la redirection ; la préservation des comptes TVA (mutation) ; le lien
  d'archivage ; G3-bis contre sept onglets.
- [ ] **T2 — Onglet TVA** (D1, D3, D5) : `vat/` ; comptes TVA avec formulaire et bouton propres ; corps complet ; 409.
- [ ] **T3 — Onglet Rappels** : la barre, le renvoi vers E-mails ; retrait des deux cartes de Facturation.
- [ ] **T4 — Redirection, liens internes** (AC 2, 6).
- [ ] **T5 — i18n et tests déplacés** (AC 7, 9) : chemins réécrits ; `sitesTotal` et `ANGLE_MORT_CLE_EN_COLONNE`
  recomptés depuis la source ; E2E adaptés.
- [ ] **T6 — Manuel** (AC 8) — **règles visibles à écrire**, chacune vérifiée au code de la tête :

  | Onglet | Qui le voit | Qui le modifie |
  |---|---|---|
  | TVA (taux, comptes TVA) | selon la 91-1b (A3 : tous les rôles) | Administrateur |
  | Rappels (grâce, compte des frais, niveaux) | selon la 91-1b (A3 : tous les rôles) | Administrateur |

  Plus : la redirection `/settings/vat-rates` → `/settings/vat` ; le bouton Enregistrer propre aux comptes TVA ; le
  renvoi de Rappels vers E-mails pour les textes par niveau.
- [ ] **T7 — Recette visuelle** (AC 10) et **T8 — Gates** (ceux de `CLAUDE.md`, E2E complet au dernier commit de code).

## Dev Notes

- **Le risque de données** est l'AC 4 et lui seul. Le test doit **lire le corps envoyé** (simulation de
  `updateInvoiceSettings`), non le seul appel.
- **Pages ouvertes pendant la mise à jour** : un onglet resté ouvert sur l'ancienne page Facturation envoie encore les
  comptes TVA : rien ne s'efface.
- **Les cas rares s'écrivent** : deux administrateurs qui enregistrent en même temps Facturation et TVA se voient
  opposer le 409 existant ; rien de plus à coder.
- Mutations à écrire au Dev Agent Record : un compte TVA omis du corps de Facturation ; la redirection retirée ; le
  lien d'archivage vers `/settings/invoicing` pour un compte TVA.

### Modules (règle de splitting)

Code de production : les routes de `(app)` (`settings/vat`, `settings/vat-rates`, `settings/dunning`,
`settings/invoicing`, `accounts`), `kesh-i18n` (catalogues, G3-bis). `features/vat-rates` et `features/dunning` ne sont
touchés que si le déplacement l'exige (à confirmer au T0). Soit **deux modules, quatre au plus** : dans la borne.

## Notes de version

- *Paramètres* gagne les onglets **TVA** (taux et comptes TVA, sortis de *Facturation*) et **Rappels**. L'ancienne
  adresse `/settings/vat-rates` mène à l'onglet TVA.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche écrite par **découpage de la 91-1a** (décision de Guy du 2026-12-06 ; Opus 5.5), statut `backlog`,
  avec sa condition de validation en tête. Reprend de la 91-1a le texte qui revient aux onglets Rappels et TVA :
  constats (§ 3 et 4 de la 91-1a, comptes TVA effaçables par le `PUT`), AC 6 (préservation des comptes TVA) et AC 9
  (lien d'archivage) de la 91-1a, redirection `/settings/vat-rates`, renvoi A2. Recoupement relevé au contrôle du
  2026-12-06 et proposé à la condition : la 89-7 (Epic 89) change `settings/vat-rates/`.
- 2026-12-06 — **Sortie de l'Epic 91 vers l'Epic 97** : renommée de `91-1a2-onglets-rappels-et-tva.md` en `97-1-onglets-rappels-et-tva.md`, titre et identifiants remplacés (91-1a2 devient 97-1), contenu gardé ; elle porte l'issue **#1937** à la place de #1252 (livrée entière par la 91-1a1). Décision de Guy du 2026-12-06 (Q10 de la 91-1a1). Dépendance ajoutée : la **91-1c** réécrit d'abord « Paramètres → Taux de TVA » et « Rappels débiteurs » en « Paramètres → Facturation » ; cette story les réécrit ensuite en « Paramètres → TVA » et « Paramètres → Rappels ». Condition : Epics 89 et 90, et le travail TVA du contributeur dans `main`.
- 2026-12-06 — **Validation P3 de la 91-1a1 (Sonnet) 0/1/4/10 ; partage par règle et commande de relevé (l'énumération fuyait) ; passe P4 (Opus) à suivre.** § 6 refait sur la règle : la 91-1c (et non la 91-1a1) écrit tous les textes du manuel hors du chapitre *Paramètres*, dont les comptes TVA ; la 97-1 reprend ce que ces deux stories écrivent pour l'intervalle, à relever par la commande du § 12 de la 91-1a1.
- 2026-12-06 — **Décision de Guy du 2026-12-06 (validation P4 de la 91-1a1, variante simple)** : la 91-1a1 n'écrit plus aucune ligne du manuel ; le chapitre *Paramètres*, son paragraphe d'état intermédiaire et la liste de ce que la 97-1 reprend sont à la **91-1c**. § 6, AC 8 et T0 suivent ; la commande de relevé est celle de la 91-1c (élargie en P4).
- 2026-12-06 — **`/settings/vat` est prise par les réglages TVA par année du contributeur** (annonce de son agent) : note d'en-tête ; redirection et adresses à revoir, à lui soumettre avant le développement. Le corps de la fiche n'est pas refait tant que son code n'est pas dans `main`.
