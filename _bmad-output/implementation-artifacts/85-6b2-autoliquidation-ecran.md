# Story 85-6b2 : Mention d'autoliquidation — l'écran

Status: done

Epic 85 « Les documents codés » (TVA-5). Seconde moitié de la story 85-6b, **découpée le 2026-12-16** en 85-6b1 (serveur,
migration, rendu : `85-6b1-autoliquidation-serveur.md`) et 85-6b2 (l'écran : cette fiche), selon la règle de splitting
préventif. Les AC [E] de la fiche d'origine `85-6b-mention-autoliquidation.md` forment cette fiche, renumérotés (ancien
numéro entre parenthèses). **Migration : non.** **Dépend de 85-6b1** (API, vecteurs communs, attribut des codes), elle-même
dépendante de 85-6.

## Story

En tant que **comptable d'une société suisse qui facture des services à des entreprises de l'Union européenne**,
je veux **voir sur la facture, à l'écran, la case « autoliquidation par le preneur » que Kesh me propose d'après le
code et le client, pouvoir la cocher ou la décocher dans les deux sens, la retrouver sur la fiche de la facture, et
régler l'attribut d'un code TVA dans le dialogue des codes**,
afin que **la décision reste la mienne et visible avant la validation, sans que Kesh affirme une autoliquidation que
je n'ai pas confirmée**.

Le serveur (attribut, colonne, proposition, gel, avoir, avertissements, API, rendu du PDF) est livré par 85-6b1 ; cette
fiche n'en refait rien : elle consomme `reverseCharge` et `reverseChargeProposed`, les trois avertissements et le
fichier de vecteurs communs.

## Contexte

### Le droit et la décision, en bref

Voir 85-6b1 (recherche du coordinateur, § 0, § 6, § 7, § 8). Retenir ici : un **seul** cas se déduit sûrement (un service
relevant de la règle générale à un client **assujetti établi dans l'UE**) ; tous les autres dépendent d'une option
nationale (art. 194) et restent **un choix de l'utilisateur**. D'où : **(a)** un code dédié (`PSETRUE`) porte un
attribut, seul à **proposer** la case ; **(b)** une case par facture, proposée, modifiable dans les deux sens, figée à la
validation (par le serveur). L'écran propose et laisse décider.

### Ce que le code est, lu pour cette fiche

- `frontend/src/lib/components/invoices/InvoiceForm.svelte` (1817 lignes) : conditions de paiement et projet
  `:220-222`, `:1314-1340`, charge utile `:1113-1114`.
- Fiche : `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (pays et numéro TVA figés `:1727-1742`,
  `InvoiceWarnings` `:1747`).
- Avertissements : `frontend/src/lib/features/invoices/invoice-warnings.ts` (table code → clé et repli, `:72-73`) ;
  types `frontend/src/lib/features/invoices/invoices.types.ts` (`:198-200`).
- Codes : `frontend/src/lib/features/vat-codes/` — `VatCodeDialog.svelte` (corps `VatCodePayload` construit en
  `save()`, `:248`), `vat-codes.rules.ts` (miroir de `valider_code`, garde G31 : forme imposée, une entrée par ligne),
  `vat-codes.types.ts` (`VatCodeResponse`, `VatCodePayload` `:71`), `vat-codes.api.ts` (`payloadOf` `:91`, le corps
  **plein** que renvoie la liste pour activer ou désactiver un code : `routes/(app)/settings/vat-codes/+page.svelte:147`) ;
  fixture `jeu-suisse.test-helper.ts` (trente et un codes **après 85-6b1**, qui y ajoute `PSETRUE` **en dernier**,
  identifiant 31, **sans** `reverseCharge` : le type ne porte pas encore le champ ; c'est **cette fiche** qui ajoute
  le champ au type et à la fixture, AC-3). La fixture est une liste de quintuplets `[code, genre, chiffre, catégorie,
  méthodes]` (`JEU`) passés à `codeDeFixture` (`:56`), sans champ d'attribut.
- Le mécanisme des avertissements, **code compris** : `entreeDe` (`invoice-warnings.ts`) ne choisit une variante par
  `details.case` que pour `VAT_CODE_COUNTRY_MISMATCH` ; `texteDAvertissement` ne passe au gabarit que les variables
  `line`, `sent`, `applied`, `rate`, `label`, `country`, `category`, `found`, `expected`, `group` ; un code ou un cas
  que la table ne connaît pas s'affiche en JSON brut (`texteBrut`). Liste fermée des suffixes
  `'invoices-warning-'` dans `frontend/src/lib/shared/i18n-keys.test.ts:1883`. Le formulaire retient les avertissements
  de la réponse par `retenir` (`InvoiceForm.svelte:1132-1139`, il n'injecte le pays que pour `VAT_CODE_COUNTRY_MISMATCH`).
- Le formulaire : liste des codes `vat.codes.liste` (`GET /vat-codes?includeInactive=true&date=`, `InvoiceForm.svelte:706`,
  réduite aux codes de vente suisses par `codesDeVente`, qui garde les codes désactivés) ; contact relu après coup à
  l'édition (`:481-488`) ; colonne *Code* (`showVatColumn`) absente pour une société non inscrite.
- La garde G31 est un test **Rust** (`crates/kesh-api/tests/textes_coherents.rs`, `regles_du_serveur` `:5129`, qui
  construit `VatCodeRules { … }` et appelle `valider_code`) ; 85-6b1 y met déjà le champ `reverse_charge` à `false`.
- **Vecteurs partagés Rust–TS** : précédent `crates/kesh-core/tests/fixtures/pied-vecteurs.json`, lu côté écran par
  `document-footer.test.ts:38` ; le fichier de cette fonctionnalité,
  `crates/kesh-core/tests/fixtures/autoliquidation-vecteurs.json`, est **écrit par 85-6b1** (AC-5 de 85-6b1 : liste
  `territoireTvaUe` (ex-`etatsDeLUe`, vingt-huit codes, Monaco compris : nom de la clé fixé par la validation P4 de 85-6b1) et cas `{ nom, codes: [{ genre, chiffre, attribut }], pays, numero, attendu }` — `genre` en chaîne de
  `VatCodeKind`, `chiffre` nombre ou `null`, `attribut` booléen, `codes: []` pour une facture sans ligne codée, `pays`
  et `numero` chaîne ou `null`). Ce format est un contrat de 85-6b1 : cette fiche le lit tel quel, ne le redéfinit pas.
- Côté serveur, consommé tel quel : `GET /api/v1/vat-codes` porte `reverseCharge` ; toute réponse d'une facture porte
  `reverseCharge` (`null`, `true`, `false`) ; `reverseChargeProposed` (booléen) n'est porté **que** par les réponses
  `POST`, `PUT` et `GET` d'un **brouillon** — **absent** ailleurs (`skip_serializing_if`, jamais `null`) : facture
  validée, et toute autre route qui rend une facture sans le calculer, **dont la dévalidation** (85-6b1 AC-6) ;
  `warnings` des `POST`, `PUT` et de la validation portent les trois avertissements
  (`REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` avec `details.case` ∈ `country_unknown`, `country_not_eu`, `no_vat_number` ;
  `REVERSE_CHARGE_CODE_UNCHECKED` et `REVERSE_CHARGE_WITH_SWISS_VAT` avec `details.lines`) —
  `REVERSE_CHARGE_CODE_UNCHECKED` se rend **aussi quand la case n'est pas proposée** (choix `null`, client hors de l'UE
  ou sans numéro, 85-6b1 AC-8) ; refus `400 VALIDATION_ERROR` nommant `reverseCharge` pour un code qui n'admet pas
  l'attribut ; au `PUT` d'un code, un `reverseCharge` **absent garde la valeur enregistrée** (C-6b1-3 de 85-6b1).
- La fiche de la facture, après une dévalidation, garde la **réponse** de la route (`invoice = await
  unvalidateInvoice(…)`, `invoices/[id]/+page.svelte:667`) sans relecture ; après une validation, elle relit par
  `getInvoice` (`:700-705`).

## Dérogation à la règle de splitting préventif

Sans objet : la dérogation demandée par la fiche d'origine n'a pas été retenue ; l'orchestrateur a découpé le
2026-12-16. Le couplage serveur/écran est tenu par le fichier de vecteurs communs (85-6b1, AC-5), lu ici (AC-1).

## Acceptance Criteria

*(Ancien numéro de la fiche 85-6b entre parenthèses.)*

1. **AC-1 (ancien AC-13) — La case dans le formulaire de facture** (`InvoiceForm.svelte`, à côté des conditions de
   paiement) : case « Autoliquidation par le preneur » (sans le terme anglais : charte VO3, « ni anglais ni jargon à
   l'écran » ; validation P4, M2).
   - **Visibilité** : toujours, comme les conditions de paiement — **jamais** conditionnée à la colonne *Code*
     (`showVatColumn`) : une société non inscrite à la TVA peut devoir la mention (C-6b-2, Q-6b-1 ; C-6b2-3). Sans code
     à attribut, la proposition est simplement `false`.
   - **État** : une variable `choix: boolean | null`, initialisée à `initialInvoice.reverseCharge ?? null` ; case
     affichée = `choix ?? proposee`. `proposee` = le miroir TS `proposerAutoliquidation(attributs, pays, numero)`
     (`frontend/src/lib/features/invoices/reverse-charge.ts`, constante `TERRITOIRE_TVA_DE_L_UE`, miroir de celle de 85-6b1 — vingt-huit codes : les vingt-sept États de l'UE **et Monaco** (`MC`, rattaché au territoire TVA
     français), ni l'île de Man ni les territoires exclus, décision du coordinateur reprise de 85-6b1 ; le Vitest
     l'égale à la liste `territoireTvaUe` des vecteurs (clé exacte, vingt-huit éléments, `MC` compris), jamais réécrite
     ici d'après une autre source ; **numéro** blanc (`"  "`) = absent, comme les vecteurs de 85-6b1 ; l'entrée `codes` a
     **la forme des vecteurs** de 85-6b1, `readonly { genre, chiffre, attribut }[]`, pour que le Vitest passe chaque
     cas tel quel : un élément par **ligne chiffrée** qui porte un code, construit depuis le code lu dans
     `vat.codes.liste` (`kind`, `formBox`, `reverseCharge ?? false`) ; la règle ne décide que sur `attribut`), le pays
     `selectedContact.addressStructured.country` et le `selectedContact.vatNumber`), recalculé **à chaque changement**
     de lignes, de code ou de client, tenu égal au serveur par les vecteurs communs écrits en 85-6b1 (AC-5 de 85-6b1).
     **Tant que la liste des codes ou le contact ne sont pas résolus**, `proposee` est `reverseChargeProposed` de la
     réponse (`false` s'il est absent, cas d'une création) : la case ne clignote pas à `false` le temps d'un
     chargement. **Résolus** (validation P3, L1) : la liste est dans l'état `loaded` (l'attribut ne dépend pas de la date)
     **et** chaque ligne chiffrée codée y retrouve son code (un identifiant absent de la liste = non résolu, jamais
     « sans attribut ») **et** le contact l'est — à la création, un contact non choisi est résolu (pays et numéro
     `null`) ; à l'édition, `selectedContact` est non nul (relu après coup `:481-488`). *(Corrigé à la revue de code
     P1, L1 : cette phrase disait le contact « remis à `null` pendant le rechargement d'un conflit », ce que le code ne
     fait pas. `reloadFromServer` ne le remet à `null` qu'en échec de la relecture ou sans contact ; pendant la
     relecture, le miroir calcule sur les lignes fraîches et l'ancien contact, le temps de l'attente, sous la modale de
     conflit encore ouverte et la saisie verrouillée ; le contact relu corrige ensuite, et le choix envoyé vient de
     `fresh.reverseCharge`.)*
   - **Note et lien** (validation P3, M2, C-6b2-9) : la note discrète « proposée d'après le code et le client » est
     visible **si et seulement si** `choix === null` **et** `proposee` est vrai (une case décochée sans proposition n'a
     rien à expliquer, et ne dit pas « proposée » sur chaque facture de chaque société) ; le lien « Revenir à la
     proposition » **si et seulement si** `choix !== null` **et** `choix !== proposee` — c'est-à-dire quand il
     changerait la case (validation P4, M1, C-6b2-11 : depuis 85-6b1, toute facture validée porte une case non nulle,
     `false` presque toujours, et un brouillon dévalidé la garde comme choix, C-6b-6 ; le lien sur chaque facture
     dévalidée ne dirait rien). Un choix égal à la proposition reste un choix (envoyé tel quel) ; si la proposition
     change ensuite (client, lignes), le lien reparaît. Toucher la case pose `choix = true` ou `false` ; le lien remet
     `null` (aucun état bloqué). Le lien est un **bouton discret** `type="button"` (il est dans le formulaire : sans
     ce type, il l'enverrait ; charte BO3, verbe à l'infinitif ; validation P4, L3).
   - **États de la case et source de vérité** (validation P4) :

     | État | `choix` initial | case affichée | note « proposée » | lien |
     |---|---|---|---|---|
     | création | `null` | `proposee` (miroir ; `false` tant que non résolu) | si `proposee` | non |
     | brouillon rechargé, jamais touché | `null` | `proposee` (repli `reverseChargeProposed` reçu) | si `proposee` | non |
     | brouillon à choix enregistré | `true`/`false` du serveur | `choix` | non | si `choix !== proposee` |
     | conflit de version rechargé | `fresh.reverseCharge ?? null` | idem selon la valeur relue | idem | idem |
     | brouillon dévalidé | valeur figée (`true`/`false`), ou `null` si validé avant 85-6b1 | `choix ?? proposee` | si `choix === null` et `proposee` | si `choix !== proposee` |
     | facture validée, avoir | (pas de formulaire) | fiche seulement, AC-2 | — | — |

     Le serveur reste la source à l'enregistrement et à la validation ; le miroir ne sert qu'à l'affichage pendant la
     saisie. **Limite assumée** (validation P4, L1) : le miroir ne voit que les codes portés par les lignes du
     formulaire ; quand la colonne *Code* n'est pas rendue (société non inscrite sans code porté), le serveur peut
     poser à l'enregistrement le code proposé d'une ligne sans code (`preparer_brouillon`) et proposer la case que le
     formulaire montrait décochée : la fiche le dit alors (« oui (proposée) », AC-2) avant toute validation. Quand la
     colonne est rendue, l'envoi attend les propositions en vol (`InvoiceForm.svelte:1090`), et le formulaire les
     place par la même règle de compatibilité que le serveur.
   - **Rechargement après un conflit de version** (validation P3, M1) : `reloadFromServer` (`InvoiceForm.svelte:1196`,
     qui relit date, échéance, conditions, projet, lignes et contact `:1216-1240`) remet aussi `choix` à
     `fresh.reverseCharge ?? null` ; sans cela, le choix local périmé repartirait au `PUT` suivant, à la version
     fraîche, et écraserait la case posée par l'autre session (le piège « site 4/5 » de 16-1a, fiche d'AC9-bis).
     `reverseChargeProposed` de la réponse relue (`invoice = fresh`) sert de repli tant que le contact se recharge.
   - **Saisie gelée** (validation P3, M3) : la case et le lien sont **dans le `fieldset`** désactivé quand la saisie est
     gelée (`unknownOutcome`, issue inconnue d'une création, 75-2 D2 ; `saisieGelee` après l'Epic 70, qui y ajoute la
     lecture des prix du catalogue, `origin/epic/70-factures-recurrentes`), et leurs gestionnaires portent la garde
     défensive des autres gestes (`if (unknownOutcome) return;`, au patron de `onContactSelect`) : aucun geste n'écrit
     `choix` pendant le gel.
   - **Requête** : `reverseCharge: choix` (`null` tant que la case n'est pas touchée, `true` ou `false` ensuite), dans
     la création **et** la modification (remplacement complet, C-6b-7 de 85-6b1).
   - **Avertissements** : ceux d'AC-8 de 85-6b1 s'affichent par `InvoiceWarnings` sur la fiche, retenus après
     l'enregistrement comme les autres (`retenir`), **sans** injection de pays (C-6b2-4). Le mécanisme se complète
     **par du code**, non par les seules entrées de table (AC-4) : variante par `details.case` pour
     `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` dans `entreeDe`, variable `lines` (positions jointes par « , ») dans
     `texteDAvertissement`. Cinq textes (clés `invoices-warning-…`) : trois cas du premier code, plus les deux autres
     codes ; un cas inconnu s'affiche par le repli brut existant (rien ne se perd). Le texte de
     `REVERSE_CHARGE_CODE_UNCHECKED` couvre **les deux cas** que 85-6b1 rend (case décochée par l'utilisateur, et case
     non proposée faute d'un client de l'UE avec numéro) : il dit « la case n'est pas cochée » et invite à vérifier le
     client ou le code, **jamais** « vous l'avez décochée » (C-6b2-7).
   - **Charte d'interface** (étape 0), règles à vérifier sur la case, la note, le lien et les avertissements : VO1
     (le glossaire de l'Epic 77 : l'écran et le manuel emploient le même mot — « autoliquidation par le preneur »
     pour la case, « Autoliquidation » pour la mention imprimée ; validation P4, la fiche décrivait VO1 à tort comme
     « aucun libellé en dur »), VO3 (ni anglais ni jargon : pas de « reverse charge » à l'écran), BO3 (le lien, verbe
     à l'infinitif), AC3 (case reliée à son libellé), AC4 (la note et les avertissements se
     disent en texte, la couleur n'est jamais le seul signe), ME6 (aucun code technique dans un texte), CO2 (l'attention
     est orange : le bandeau existant). Les composants « à créer » de la charte (`FormField`, `Notice`) n'existent pas
     sur la branche : on emploie ceux de 85-4b.
2. **AC-2 (ancien AC-14) — La fiche de la facture** (`invoices/[id]/+page.svelte`, bloc du pays et du numéro figés) :
   pour une facture qui n'est plus un brouillon (`status !== 'draft'`, patron du pays figé `:1727`), la ligne
   « Autoliquidation par le preneur : oui » quand la case figée est cochée (rien sinon, `NULL` compris) ; pour un
   brouillon, « oui » quand `reverseCharge` est `true` (un choix) ; « non » quand il est `false` **seulement si**
   `reverseChargeProposed` est vrai (l'utilisateur a écarté une proposition ; validation P4, M1, C-6b2-11 : sans cette
   condition, chaque brouillon dévalidé — case figée à `false` par 85-6b1, gardée comme choix — porterait
   « non »), rien sinon ; quand il est `null`, la ligne n'est
   montrée que si `reverseChargeProposed` est **vrai** — « oui (proposée) » (validation P3, M2, C-6b2-9 : un « non
   (proposée) » sur chaque brouillon de chaque société n'apprend rien) — et, si `reverseChargeProposed` est **absent**
   (réponse qui ne le calcule pas) ou faux, **aucune ligne** : l'écran n'affirme pas une proposition qu'il n'a pas
   reçue (« l'absence se lit »).
   **Après une dévalidation**, la fiche relit la facture par `getInvoice` (patron de la validation, `:700-705`, échec
   toléré) pour recevoir la proposition ; sans cette relecture, une facture validée avant 85-6b1 (`NULL`) puis
   dévalidée n'aurait pas de ligne jusqu'au rechargement. La fiche d'un **avoir** ne porte pas la ligne : la mention
   n'est qu'au PDF, par la facture d'origine (C-6b2-6).
3. **AC-3 (ancien AC-15) — Le dialogue d'un code TVA** (`VatCodeDialog.svelte`) :
   - case « Autoliquidation par le preneur », **toujours montrée**, **active seulement** quand la règle d'AC-1 de 85-6b1
     l'admet (genre de vente, **sans** catégorie de taux — `categoryRule(kind, formBox) === 'forbidden'` —, chiffre
     220 ou 221) ; inactive, une aide sous la case dit pourquoi (clé i18n : « réservée aux ventes sans taux aux chiffres
     220 et 221 ») ; la décocher d'office quand le genre, le chiffre ou la catégorie la rendent inadmissible.
   - **Miroir de la règle** dans `vat-codes.rules.ts` : deux listes **sur une ligne**, au patron de
     `GENRES_A_PART_DEDUCTIBLE` (`GENRES_A_AUTOLIQUIDATION = ['sale']`, `CHIFFRES_A_AUTOLIQUIDATION = [220, 221]`) et une
     fonction `autoliquidationAdmise(kind, formBox)` qui y ajoute la catégorie interdite ; la table `VAT_CODE_RULES`
     (forme imposée à G31) **ne change pas** (C-6b2-5).
   - **G31 étendue** (test Rust `crates/kesh-api/tests/textes_coherents.rs`, nouveau test à côté de
     `g31_les_regles_de_l_ecran_des_codes_tva_sont_celles_du_serveur`) : les deux listes égalent ce que
     `valider_code` admet avec `reverse_charge: true` — pour chaque genre, chaque chiffre de `None` et de 0 à 999, avec
     et sans catégorie — et la ligne de G31 de l'en-tête du fichier est complétée ; témoins rouges de l'extracteur
     (liste absente, sur plusieurs lignes, vide). C'est la **seule** modification de Rust de cette fiche.
   - **Le corps envoyé porte l'attribut** : `VatCodePayload.reverseCharge: boolean` (**toujours envoyé**, au `POST`
     comme au `PUT` : c'est le seul moyen de **changer** l'attribut — au `PUT`, un champ absent garde la valeur
     enregistrée, C-6b1-3 de 85-6b1 ; au `POST`, absent vaut `false`) ; `VatCodeDialog.save()` l'écrit ; **`payloadOf`
     (`vat-codes.api.ts:91`) le recopie** (`c.reverseCharge ?? false`), pour que le `PUT` plein d'une activation ou
     d'une désactivation depuis la liste (`+page.svelte:147`) reste le corps **plein** des valeurs reçues — le type
     obligatoire l'impose à la compilation ; le serveur garderait l'attribut s'il manquait, mais un corps « plein » qui
     omet un champ ne l'est plus. `VatCodeResponse.reverseCharge?: boolean`, facultatif comme `jurisdiction` pour les
     fixtures et réponses simulées antérieures, lu `?? false` (C-6b2-5).
   - **La fixture** `jeu-suisse.test-helper.ts` reçoit l'attribut : `PSETRUE` (identifiant 31, posé par 85-6b1) porte
     `reverseCharge: true`, par une surcharge nommée de son entrée (le quintuplet de `JEU` n'a pas de place pour lui :
     un sixième élément facultatif, ou un ensemble `AVEC_AUTOLIQUIDATION` lu par `jeuSuisse()`) ; `codeDeFixture` pose
     `reverseCharge: false` par défaut. Test : exactement un code de la fixture porte l'attribut, `sale`, 221, sans
     catégorie (le même invariant que le test Rust du jeu, 85-6b1 AC-2). Les identifiants 1 à 31 ne bougent pas.
   - **La liste** des codes montre l'attribut par une ligne de texte sous le libellé (« Autoliquidation par le
     preneur », `data-testid="vat-codes-reverse-charge-<code>"`), au patron de la ligne « employé » (`:287`) — il n'existe
     pas de pastille dans cet écran.
   - **Dialogue** (validation P3, L4) : l'état de la case se pose à l'ouverture (`code?.reverseCharge ?? false`, donc
     `false` à la création) comme les autres champs ; pour un code **employé** (`frozen`), genre, chiffre et catégorie
     sont figés mais la case **reste modifiable** (changer l'attribut ne touche aucune facture, 85-6b1 AC-1) et ne se
     décoche jamais d'office, ces trois champs ne pouvant plus changer.
4. **AC-4 (ancien AC-16, partie [E]) — i18n quatre locales** (`kesh-i18n/locales/*/messages.ftl`, bloc `85-6b` de
   l'écran, à la suite de celui de 85-6b1) : libellés de la case, de la note de proposition, du lien de retour, de la
   ligne de fiche, de la case du dialogue des codes et de son aide, de la ligne de la liste, et **cinq** textes
   d'avertissement (`invoices-warning-reverse-charge-…` : les trois cas de `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT`,
   `REVERSE_CHARGE_CODE_UNCHECKED`, `REVERSE_CHARGE_WITH_SWISS_VAT`), sans nom de pays. **Clés** (validation P3, L2 ;
   préfixes d'ownership) : `invoice-field-reverse-charge*` (case, note, lien : `InvoiceForm.svelte`),
   `invoice-detail-reverse-charge*` (ligne de fiche : « oui », « non », « (proposée) »), `vat-codes-reverse-charge*`
   (case, aide, ligne de liste), et pour les avertissements les suffixes `reverse-charge-country-unknown`,
   `reverse-charge-country-not-eu`, `reverse-charge-no-vat-number`, `reverse-charge-code-unchecked`,
   `reverse-charge-with-swiss-vat`. Les cinq entrées de
   `INVOICE_WARNING_LABELS` (une par ligne, forme imposée) **et** la liste fermée `'invoices-warning-'` de
   `frontend/src/lib/shared/i18n-keys.test.ts` (`:1883`) reçoivent les mêmes suffixes ; `sitesTotal` **recompté** (non
   incrémenté de confiance, depuis la source, après la fusion de 85-6b1), `sitesGabarit` inchangé (même table, mêmes
   sites) ; `npm run lint-i18n-ownership` vert.
5. **AC-5 (ancien AC-18, partie écran) — Manuel FR** (`.tex` seulement, jamais de PDF) : dans
   `docs/manual/fr/chapitres/utilisateur/facturation.tex`, **à la suite du paragraphe d'autoliquidation écrit par
   85-6b1**, la description de l'écran : où se trouve la case (à côté des conditions de paiement), la note « proposée
   d'après le code et le client » (montrée seulement quand la case est proposée cochée), le lien « Revenir à la
   proposition » (montré seulement quand il changerait la case), la ligne de la fiche (brouillon : « oui », « oui
   (proposée) », ou « non » quand une proposition a été écartée ; facture validée : « oui » seulement) ; **les trois avertissements s'ajoutent à la liste de § `sec:avertissements-facture`**
   (`facturation.tex:275-290`, liste énumérative aujourd'hui de quatre points : sans eux, le manuel en dirait moins que
   l'écran — validation P3, M4) ; dans `rapports-comptables.tex` § `sec:codes-tva` (paragraphes « La liste » et
   « Créer, modifier, désactiver, supprimer »), la case « Autoliquidation par le preneur » du dialogue des codes (active
   pour une vente sans taux aux chiffres 220 et 221, modifiable aussi pour un code employé) et la ligne de texte
   « Autoliquidation par le preneur » de la liste (non une pastille : l'écran n'en a pas). Contrôle par `pdftotext` aplati **à la release** seulement (PDF non commités).
6. **AC-6 (ancien AC-20) — Captures** (PNG, hors dépôt, `kesh-gate-logs/epic-tva/epic-85/e856b2/`) : formulaire, case
   proposée cochée (code dédié, client allemand avec numéro) ; case décochée par l'utilisateur avec l'avertissement
   `REVERSE_CHARGE_CODE_UNCHECKED` ; case cochée pour un client suisse avec `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` ;
   fiche validée (« Autoliquidation par le preneur : oui ») ; dialogue d'un code avec la case active, puis inactive
   (code imposable) ; page du PDF rendu avec la mention, en français et en allemand ; avoir avec la mention. *(Les
   deux dernières captures montrent le rendu de 85-6b1 ; elles se prennent ici, une fois l'écran disponible.)* Charte
   d'interface : les écrans se vérifient contre elle (étape 0).
7. **AC-7 (ancien AC-21, partie [E]) — Tests d'abord, mutations prescrites.**
   - Vitest : miroir et vecteurs (liste `territoireTvaUe` et cas, dont `MC` avec et sans numéro, au format `{ nom, codes: [{ genre, chiffre, attribut }], pays,
     numero, attendu }` de 85-6b1 lu tel quel, chaque cas passé à `proposerAutoliquidation(cas.codes, cas.pays,
     cas.numero)` et nommé par `nom` dans le message d'échec ; le test **échoue** si le fichier est absent, si
     `territoireTvaUe` est absente ou n'a pas vingt-huit éléments, si un cas n'a pas cette forme ou si moins de cas que ceux d'AC-5 de 85-6b1 sont lus :
     jamais un test muet) ; fixture (un seul code à l'attribut, AC-3) ; formulaire (proposition,
     choix, retour à la proposition, charge utile `null` / `true` / `false`, visibilité sans colonne *Code*, état
     initial d'un brouillon dont `reverseCharge` vient du serveur ; **note absente quand rien n'est proposé** (M2) ;
     **`choix` remis à la valeur du serveur par le rechargement d'un conflit** (M1) ; **repli sur
     `reverseChargeProposed` tant que la liste ou le contact ne sont pas résolus, y compris un code de ligne absent de
     la liste** (L1) ; **aucun geste de la case ni du lien pendant le gel** (M3) ; **lien absent quand `choix` égale
     la proposition, dont un brouillon dévalidé à case `false` sans proposition**, et lien `type="button"` qui
     n'envoie pas le formulaire (validation P4)) ; fiche (validée, brouillon proposé, brouillon sans
     `reverseChargeProposed` ou à proposition fausse → aucune ligne, **brouillon à choix `false` : « non » seulement
     si `reverseChargeProposed` est vrai** (validation P4), relecture après la dévalidation) ;
     dialogue des codes (miroir de la règle, case inactive et décochée d'office, case modifiable pour un code employé
     (L4), **corps envoyé** avec `reverseCharge`, à la création et à la modification) ; `payloadOf` (l'attribut recopié, par un
     `PUT` d'activation) ; avertissements (cinq textes, cas inconnu en repli brut, `lines` jointes ; le texte de
     `REVERSE_CHARGE_CODE_UNCHECKED` rendu pour une case non proposée, choix `null`).
   - Rust : le test G31 étendu (AC-3), par `nextest.sh` ciblé sur `binary(textes_coherents)`.
   - E2E (Playwright, `fr_CH`, une spec neuve `invoice-reverse-charge.spec.ts`) : **montage par l'API** sur celui de
     `invoice-vat-codes.spec.ts` (jeu suisse installé, inscription, comptes) ; le code à attribut est retrouvé **par son
     attribut** (`reverseCharge`) dans `helpers/vat-form-fixtures.ts` (`codesDeRecette` étendu), jamais par son nom ; un
     contact allemand avec numéro TVA est créé par **un `POST /api/v1/contacts` direct** (`addressStructured.country: 'DE'`,
     `vatNumber` de forme valide : le helper `createContactWithAddressViaApi` ne crée que des contacts suisses, L5). Cas : brouillon à ce code pour ce client → case cochée
     « proposée » ; valider → fiche « oui », `GET` rend `reverseCharge: true` ; second brouillon, case décochée →
     avertissement affiché sur la fiche.
   - **Mutations** (chacune rougit un test nommé au Dev Agent Record) : (M9) miroir TS divergent (liste de l'UE, dont `MC` retiré, ou règle)
     → Vitest des vecteurs rouge, dont le cas « code dédié + `MC` + numéro → vrai » ; (M12) `payloadOf` qui oublie `reverseCharge` → test de l'activation rouge ; (M13)
     requête qui envoie `false` au lieu de `null` tant que la case n'est pas touchée → test de la charge utile rouge ;
     (M14) case conditionnée à la colonne *Code* → test « société non inscrite » rouge ; (M15) `CHIFFRES_A_AUTOLIQUIDATION`
     élargie à 225 → G31 rouge ; (M16, validation P3) `reloadFromServer` qui oublie de remettre `choix` → test du
     rechargement de conflit rouge ; (M17) note « proposée » montrée dès que `choix === null` → test « rien n'est
     proposé » rouge ; (M18, validation P4) ligne « non » de la fiche montrée pour tout choix `false` → test « brouillon
     dévalidé sans proposition, aucune ligne » rouge ; (M19) lien montré dès que `choix !== null` → test « choix égal à
     la proposition, aucun lien » rouge. *(M9 est le numéro de la fiche d'origine ; M1 à M8, M10 et M11, celles du
     serveur, sont à 85-6b1 ; M12 à M19 sont neuves ici.)*

## Tâches

- [x] T0 — **Étape 0** : lire la charte d'interface (`git show origin/main:_bmad-output/planning-artifacts/charte-interface.md`
  et `charte-interface-ecarts.md`) pour AC-1 à AC-3 ; relire au code la tête de la branche d'epic après la fusion de
  85-6b1 (réponses des factures, avertissements, `GET /vat-codes`, format du fichier de vecteurs) et les écrire au Dev
  Agent Record.
- [x] T1 — Tests d'abord (AC-7) ; lecture des vecteurs communs ; inventaire des fixtures `VatCodeResponse` et des
  constructions de `VatCodePayload` / `CreateInvoiceRequest` touchées par les types, **et des tests existants qui
  comparent le corps envoyé tel quel** (`VatCodeDialog.test.ts` `:96` — `toHaveBeenCalledWith` exact ; `:190` est un `toMatchObject`, que le champ
  neuf ne casse pas —, `vat-codes-page.test.ts` `:173` : ils recevront `reverseCharge`, validation P3, L3 ; lignes
  relues en validation P4).
- [x] T7 — Écran : types (`invoices.types.ts` : `reverseCharge?: boolean | null` et `reverseChargeProposed?: boolean`
  — facultatif, jamais `null` — de `InvoiceResponse`, `reverseCharge: boolean | null` de `CreateInvoiceRequest`, dont
  `UpdateInvoiceRequest` hérite, `:533` ; `vat-codes.types.ts`), miroir TS
  (`reverse-charge.ts`), formulaire (dont `reloadFromServer` et le gel de la saisie, AC-1), fiche (relecture après la dévalidation), dialogue, `payloadOf`, fixture
  `jeu-suisse.test-helper.ts` (attribut de `PSETRUE`) et liste des codes, avertissements (code et table),
  `vat-codes.rules.ts` et test G31 étendu (`textes_coherents.rs`), i18n de l'écran, `sitesTotal` et liste fermée.
- [x] T6b — Manuel de l'écran (`facturation.tex`, `rapports-comptables.tex`).
- [x] T8 — Gates par les scripts de l'epic : `front.sh` ; `nextest.sh` ciblé `binary(textes_coherents)` (G31, seul
  Rust touché) ; `e2e.sh` ciblé au dernier commit de code ; captures (AC-6) ; notes de version.

## Dépendances

- **85-6b1** (bloquante) : API des codes et des factures (`reverseCharge`, `reverseChargeProposed`), avertissements,
  fichier `autoliquidation-vecteurs.json` (format `{ nom, codes: [{ genre, chiffre, attribut }], pays, numero,
  attendu }`), fixture à trente et un codes (`PSETRUE` en dernier, identifiant 31, sans l'attribut, que cette fiche
  ajoute), `reverseChargeProposed` absent hors des brouillons, `PUT` d'un code qui garde un attribut absent (C-6b1-3),
  texte de la mention au PDF. Si 85-6b1 change
  l'une de ces formes avant sa fusion, 85-6b2 reprend la sienne à l'étape 0 (T0) ; 85-6b2 se développe **après** la
  fusion de 85-6b1.
- **85-4b** : `InvoiceForm.svelte`, `InvoiceWarnings` et `invoice-warnings.ts` (table code/cas → clé), affichage du
  pays et du numéro figés sur la fiche ; `VatCodeSelect` alimenté par `GET /vat-codes`.
- **85-7a / 85-7b** : fixture `jeu-suisse.test-helper.ts` et garde G31 de `vat-codes.rules.ts` ; **85-6b1** touche aussi
  `textes_coherents.rs` (le champ `reverse_charge` des constructions de `VatCodeRules`) : le second arrivé garde les
  deux intentions.
- **85-8** (solde) : assemble les notes de version (ci-dessous).

## Dev Notes

- **Générique** : aucun nom de code en dur dans l'écran — l'attribut `reverseCharge` du code, reçu de l'API, décide ;
  `PSETRUE` n'apparaît que dans les tests et les captures. La liste de l'UE n'est écrite qu'ici (TS) et en Rust
  (85-6b1), tenues égales par les vecteurs.
- **Un appariement propose, il ne crée jamais** : la case est **proposée** et visible (note « proposée ») ; l'utilisateur
  décide dans les deux sens, et peut revenir à la proposition.
- **Le gel tient** : l'écran n'écrit aucune écriture ; la case n'est qu'un champ de la facture, que le serveur fige à la
  validation (85-6b1, AC-7).
- **RBAC** : aucune route neuve ; l'écriture des codes TVA reste réservée à l'Administrateur. **Multi-société** : rien
  de neuf côté écran.
- **Modules** : frontend, catalogues i18n, documentation, et **un test Rust** (G31, `crates/kesh-api/tests/textes_coherents.rs`).
- **Gates** : par les scripts de `kesh-gate-logs/epic-tva/epic-85/` uniquement ; E2E au dernier commit de code.
- **Recoupements** : Epic 70 du mainteneur (`InvoiceForm.svelte`) et Epic 101 (101-4, dialogues de la fiche d'une
  facture) — le second arrivé résout, garder les deux intentions ; relevé mesuré en C-6b2-10 (Epic 70 : `fieldset` et
  `reloadFromServer` voisins ; Epic 101 : aucun diff sur ces deux fichiers à ce jour).

## Choix autonomes et questions produit

*(Repris de la fiche d'origine ; « commun » = écrit aussi dans 85-6b1, où le détail complet figure.)*

- **C-6b-1** (**commun**) — *Une case nullable sur la facture* : `NULL` = « suivre la proposition » au brouillon ;
  `TRUE`/`FALSE` = choix de l'utilisateur ou valeur figée. Pour l'écran : la requête envoie `null` tant que la case n'est
  pas touchée, `true` ou `false` ensuite.
- **C-6b-6** (**commun**) — *La dévalidation garde la case* : la facture redevient un brouillon qui porte, comme choix,
  la valeur imprimée ; une valeur venue d'une proposition devient un choix, et le lien « Revenir à la proposition » la
  remet à `NULL` ; les avertissements signalent une incohérence si le client ou les lignes changent.
- **C-6b-8** (**commun**) — *Troisième avertissement, `REVERSE_CHARGE_WITH_SWISS_VAT`* : défini par 85-6b1 ; l'écran en
  porte les textes (quatre locales) et l'entrée de la table de `invoice-warnings.ts`.
- **C-6b-10** — *Miroir TS de la proposition, tenu par des vecteurs communs* (précédent 85-3, `pied-vecteurs.json`) :
  la case se met à jour pendant la saisie, avant tout enregistrement ; le serveur reste la source à la validation. Le
  fichier de vecteurs est écrit par 85-6b1 ; le Vitest d'ici le lit et compare aussi la liste de l'UE.
- **Q-6b-2** (**commun**) — *Territoires exclus du territoire TVA de l'UE* (Canaries, DOM…) : la proposition se fonde sur
  le pays ; le manuel liste les territoires et dit de décocher ; aucune détection par adresse.
- **C-6b-2** (**commun**) — *La mention suit la case, non l'assujettissement suisse* ; pour l'écran : la case est montrée
  et modifiable **même pour une société non inscrite** (Q-6b-1 tranchée oui : cochée, elle imprime la mention à toute
  date) — voir C-6b2-3.
- **C-6b2-1** — *Partage des tâches du manuel* (choix du découpage) : voir C-6b1-1 de 85-6b1 ; la description de l'écran
  est ici, la règle et les textes là-bas. Réversible (une phrase déplacée).
- **C-6b2-2** — *Captures du rendu PDF prises ici* : elles ne dépendent que du rendu de 85-6b1 mais s'obtiennent par
  l'écran ; elles font donc partie de la recette de cette fiche.

- **C-6b2-3** — *La case n'est pas conditionnée à la colonne Code* (`showVatColumn`). Contexte : une société non
  inscrite n'a ni colonne ni code, mais C-6b-2 veut que sa mention s'imprime si elle la coche. Retenu : case toujours
  présente. Alternative écartée : la cacher sans code (la mention serait impossible pour ces sociétés). Réversible.
- **C-6b2-4** — *Les textes d'avertissement ne nomment pas le pays* : `details` ne porte que le cas, et la fiche d'un
  brouillon ne connaît pas le pays figé (`supplyCountry` est `null` avant la validation) ; le formulaire n'injecte donc
  rien pour ces codes. Réversible (une variable de plus, l'injection de `InvoiceForm.svelte:1135` étendue).
- **C-6b2-5** — *Forme du miroir de la règle de l'attribut* : deux listes sur une ligne (patron
  `GENRES_A_PART_DEDUCTIBLE`, extracteur `liste_sur_une_ligne` de G31) plutôt qu'une colonne de plus à `VAT_CODE_RULES`
  (forme imposée, une entrée par ligne, que G31 lit telle quelle). `VatCodeResponse.reverseCharge` facultatif (précédent
  `jurisdiction`), `VatCodePayload.reverseCharge` obligatoire (seul moyen de changer l'attribut, le serveur gardant un
  champ absent au `PUT`, C-6b1-3 ; corps plein de `payloadOf` imposé à la compilation). Réversible.
- **C-6b2-7** — *Un seul texte pour `REVERSE_CHARGE_CODE_UNCHECKED`* (validation P2) : 85-6b1 rend ce code aussi
  quand la case n'a pas été proposée (choix `null`, client hors de l'UE ou sans numéro) ; plutôt que deux variantes
  (décochée / non proposée), que `details` ne distingue pas, un texte neutre « la case n'est pas cochée … vérifiez le
  client ou le code ». Alternative écartée : un `details.case` de plus, à demander à 85-6b1. Réversible.
- **C-6b2-8** — *Relecture après la dévalidation ; aucune ligne sans proposition reçue* (validation P2) : la réponse
  de la dévalidation ne porte pas `reverseChargeProposed` (85-6b1 AC-6) ; la fiche relit par `getInvoice` (patron de
  la validation) et, sans la proposition, ne montre pas de ligne plutôt qu'un « non (proposée) » non calculé.
  Alternative écartée : faire calculer la proposition par la route de dévalidation (modification de 85-6b1).
  Réversible.
- **C-6b2-9** — *La note et la ligne de fiche « proposée » ne se montrent que pour une proposition positive*
  (validation P3, M2). Contexte : la fiche d'origine montrait la note dès que `choix === null` et « non (proposée) » sur
  tout brouillon ; or la proposition est `false` pour toute facture sans code à attribut, c'est-à-dire presque toutes :
  une case décochée annoncée « proposée » et une ligne « non (proposée) » sur chaque brouillon de chaque société, pour
  une fonction que la plupart n'emploient pas. Retenu : note et ligne seulement si `proposee`/`reverseChargeProposed`
  est vrai ; la case reste toujours visible (C-6b2-3). Alternative écartée : les montrer toujours (bruit, et « proposée »
  sans proposition). Réversible (une condition).
- **C-6b2-10** — *Rechargement d'un conflit et gel de la saisie* (validation P3, M1 et M3) : la case suit les autres
  champs de `InvoiceForm.svelte` — remise à la valeur du serveur par `reloadFromServer`, désactivée avec le `fieldset`
  gelé (75-2, puis l'Epic 70). Pas de choix produit : une conséquence des règles du formulaire. Recoupement relevé le
  2026-12-16 sur `origin/epic/70-factures-recurrentes` (fichier de la branche lu) : l'Epic 70 ne touche ni la
  charge utile, ni le bloc des conditions de paiement, ni `choix` ; ses hunks voisins sont `disabled={saisieGelee}` du
  `fieldset` et, dans `reloadFromServer`, deux lignes de `messageCatalogue` ajoutées juste après `lines = …` — là où
  cette fiche ajoute `choix = …` (conflit de texte probable, résolu en gardant les deux). L'Epic 101 (101-4) n'a, à
  cette date, aucun diff sur `InvoiceForm.svelte` ni sur la fiche `invoices/[id]/+page.svelte` (hunks de
  `invoices.types.ts` : `paymentStatus` et `differenceRoundingThreshold`, sans rapport).
- **C-6b2-11** — *Après une dévalidation, ni lien ni « non » qui ne disent rien* (validation P4, M1). Contexte : depuis
  85-6b1, toute facture validée porte une case non nulle (`false` presque toujours), que la dévalidation garde comme
  choix (C-6b-6) ; la règle de C-6b2-9 (« proposée » seulement pour une proposition positive) n'en tenait pas compte,
  et chaque brouillon dévalidé aurait porté « Autoliquidation par le preneur : non » sur sa fiche et le lien « Revenir à
  la proposition » dans son formulaire. Retenu : lien seulement si `choix !== proposee` ; ligne « non » seulement si
  `reverseChargeProposed` est vrai. Un choix égal à la proposition reste envoyé tel quel (aucune perte : le lien
  reparaît si la proposition change, et les avertissements de 85-6b1 signalent l'écart). Alternatives écartées :
  remettre la case à `NULL` à la dévalidation (contraire à C-6b-6, commune) ; garder lien et ligne toujours (bruit).
  Réversible (deux conditions).
- **C-6b2-6** — *La fiche d'un avoir ne montre pas la case* : l'avoir n'a pas de colonne (C-6b-5), la mention est au PDF.
  Alternative reportée : une ligne lue sur la facture d'origine, si le mainteneur la demande.
- **C-6b2-15** — *Le rôle Consultation et la case, renvoyés à la story 101-2* (revue de code P1, M1 ; décision du
  coordinateur, 2026-12-16). Contexte : `/invoices/new` monte `InvoiceForm` sans garde de rôle (`new/+page.svelte`,
  aucun `role`/`canWrite`), si bien que le rôle Consultation y voit la case active ; la route de modification est gardée
  (`[id]/edit/+page.svelte:19`). Le défaut de garde de la création est **antérieur à cette story** (tout le formulaire
  de création), la story y ajoute un contrôle de plus. Option retenue : aucune garde de route ici ; la story 101-2 de
  l'Epic 101 (#1986) pose exactement cette garde (`invoices/new` et `invoices/[id]/edit` renvoient à la liste pour le
  rôle Consultation) et doit entrer dans `main` avant l'Epic 85 (prévision ; l'Epic 101 et sa release se décident hors de cet epic). À la reprise de `main` avec la story 101-2 : ajouter le test
  qui prouve que la case d'autoliquidation n'est jamais montrée au rôle Consultation, en création comme en
  modification, sur la garde de 101-2, et corriger la garde si elle ne couvre pas l'un des deux chemins. Propriétaire :
  l'orchestrateur de l'Epic 85, en fin d'epic. Alternative écartée : une garde propre à cette branche (conflit certain
  avec 101-2, deux gardes pour un même chemin). Le serveur refuse déjà l'écriture (`comptable_routes`) : l'écart est à
  l'écran seulement.

## Notes de version

- Une case « Autoliquidation par le preneur » sur la facture, à côté des conditions de paiement : Kesh la propose
  cochée (la note « proposée d'après le code et le client » le dit) quand une ligne porte le code des services à un assujetti de l'UE
  et que le client est dans l'Union européenne (ou à Monaco) avec un numéro TVA ; vous la cochez ou la décochez, et « Revenir à la
  proposition » rétablit la proposition quand votre choix s'en écarte. La fiche de la facture dit si elle est cochée. Trois avertissements, non
  bloquants, s'affichent : case cochée pour un client hors de l'UE ou sans numéro, case non cochée malgré le code, case
  cochée sur une ligne à TVA suisse.
- La case est toujours présente sur la facture, même pour une société non inscrite à la TVA : cochée, elle imprime la
  mention à toute date.
- Le dialogue d'un code TVA porte la case « Autoliquidation par le preneur », active seulement pour un code de vente
  sans taux aux chiffres 220 ou 221.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-85/e856b2/` : `vitest1.log`, `vitest2.log`, `g31.log`, `mutA.log`,
`mutB.log`, `m15.log`, `clippy.log`, `e2e1/`, `final.log` (nextest complète), `final/` puis `final2/` (gate frontend).
Captures (thème clair) : `kesh-gate-logs/epic-tva/epic-85/85-6b2/captures/`.

### Completion Notes List

**Étape 0 (T0), lignes lues et suite donnée.**
- Change Log de la fiche : aucun point renvoyé « au T0 » hors T0 lui-même ; la fiche n'a pas de section « Recontrôle à
  l'étape 0 ».
- `issues-a-ouvrir.md`, § « À transmettre » : aucune entrée ne vise 85-6b2 ; l. 91-92 (85-6b, Q-6b-4 ViDA, issue P3 à
  ouvrir ; Q-6b-1 à Q-6b-3 tranchées) — rien à faire à l'écran, l'issue reste à ouvrir par l'orchestrateur (rapport).
- Contrat de 85-6b1 relu au code (tête `d59f131b4`) : `routes/invoices.rs:391,397` (`reverse_charge`,
  `reverse_charge_proposed` en `skip_serializing_if`), `:579-580` (réponse sans proposition), `:1021, :1144, :1271`
  (proposition aux `GET`, `POST`, `PUT` d'un brouillon) ; `:153` (`POST` : `Option<bool>`, absent = `null`), `:175`
  (`PUT` : `Option<Option<bool>>`, absent = gardé) ; `kesh-db/src/repositories/sale_documents_vat.rs:299-301` (détails
  `{ case }` et `{ lines: [positions] }`, sans `line`) ; `kesh-core/src/accounting/mentions_tva.rs:104-107`
  (`TERRITOIRE_TVA_DE_L_UE`, 28 codes, `MC` compris), `:165-189` (numéro blanc = absent, pays exact) ;
  `autoliquidation-vecteurs.json` (15 cas, `territoireTvaUe` de 28) ; `vat_codes.rs:404-414` (attribut : vente, sans
  catégorie, 220 ou 221) ; `routes/vat_codes.rs:444-445` (`PUT` d'un code : absent = gardé) ; fixture
  `jeu-suisse.test-helper.ts` à 31 codes, `PSETRUE` identifiant 31 sans attribut. Conforme à la fiche.
- Charte d'interface (`origin/main`) relue pour VO1, VO3, BO3, AC3, AC4, ME6, CO2 : libellé sans anglais, lien
  « Revenir à la proposition » (infinitif, `type="button"`), case reliée à son libellé (`for`/`id`), note et
  avertissements en texte (bandeau orange existant), aucun code technique dans les textes. Écarts de la charte relus
  (`charte-interface-ecarts.md`) : aucun ne vise le formulaire de facture, la fiche ou les codes TVA dans le périmètre.
- Registre C-0-* : aucune contradiction relevée avec la fiche.

**Implémenté.**
- `reverse-charge.ts` : `TERRITOIRE_TVA_DE_L_UE`, `proposerAutoliquidation` (miroir), `codesDesLignes` (non résolu =
  `null`), `noteProposeeVisible`, `lienRetourVisible`, `ligneDeFiche` (fonctions pures, testées seules et par les
  composants).
- `InvoiceForm.svelte` : `choixAutoliquidation` (`initialInvoice.reverseCharge ?? null`), proposition par le miroir
  (liste `loaded`, chaque code de ligne chiffrée retrouvé, contact résolu ; sinon `reverseChargeProposed`, `false` à la
  création), case, note et lien dans le `fieldset` gelé avec garde `unknownOutcome`, `reverseCharge` à la charge utile
  (création et modification), remise du choix dans `reloadFromServer`.
- Fiche : ligne « Autoliquidation par le preneur » (`ligneDeFiche`), relecture par `getInvoice` après la dévalidation
  (échec toléré).
- Codes TVA : `GENRES_A_AUTOLIQUIDATION`, `CHIFFRES_A_AUTOLIQUIDATION`, `autoliquidationAdmise` ; case du dialogue
  (toujours montrée, active seulement si admise, aide sinon, décochée d'office au changement de genre ou de chiffre,
  modifiable pour un code employé) ; `VatCodePayload.reverseCharge` obligatoire, `payloadOf` le recopie ;
  `VatCodeResponse.reverseCharge?` ; ligne de texte de la liste ; fixture (`AVEC_AUTOLIQUIDATION`, défaut `false`).
- Avertissements : variante par `details.case` pour `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT` (`entreeDe`), variable
  `lines` (`texteDAvertissement`), cinq entrées de `INVOICE_WARNING_LABELS`, liste fermée de `i18n-keys.test.ts`.
- i18n quatre locales (17 clés, bloc « Story 85-6b2 » en fin de catalogue) ; `sitesTotal` 5330 → **5340**, relevé par
  la garde (« expected 5340 to be 5330 »), `sitesGabarit` inchangé.
- G31 étendue (`textes_coherents.rs`) : `g31_l_autoliquidation_de_l_ecran_des_codes_tva_est_celle_du_serveur` et
  `g31_l_extracteur_des_listes_d_autoliquidation` (témoins : absente, sur plusieurs lignes, vide) ; ligne G31 de
  l'en-tête complétée.
- E2E neuve `invoice-reverse-charge.spec.ts` (quatre cas) ; `codesDeRecette` rend aussi le code à l'attribut, retrouvé
  par `reverseCharge`.
- Manuel FR (`.tex` seulement) : `facturation.tex` (trois avertissements à `sec:avertissements-facture`, règles R1534
  à R1536 de l'écran), `rapports-comptables.tex` (`sec:codes-tva` : ligne de la liste, case du dialogue) ;
  `docs/api-external.md` : deux notes (l'écran envoie toujours le champ), sans changement de contrat.

**Gates réellement exécutés.**
- `cargo fmt --all -- --check` : vert.
- clippy `--workspace --all-targets -D warnings` (`lourd.sh`) : rc 0.
- nextest ciblé `binary(textes_coherents) | package(kesh-i18n)` (place 2) : **112/112**.
- Vitest ciblé : `vitest1` 1252 tests, 4 rouges (`sitesTotal`, corps exact d'AC9 a de `InvoiceForm.test.ts`, liste de
  la table des avertissements, un test du lien qui envoyait deux fois après un succès) — corrigés ; `vitest2` **251/251**.
- nextest complète (`place.sh 2 nextest.sh 6b2 final`, au `6f9b500c4`) : **9086 passés / 9086, 31 ignorés**.
- `front.sh 6b2 final` : `check` rouge (24 erreurs de typage dans le test de la fiche, `ReturnType<typeof render>`),
  lint, test:unit (527 fichiers, 9316 tests) et build verts ; corrigé (`b8094bf32`, test seulement) ;
  `front.sh 6b2 final2` : **check 0 erreur (31 avertissements, tous antérieurs et hors périmètre), lint, test:unit
  527 fichiers / 9316 tests, build verts**.
- E2E partiel port 3856, place 2 (`invoice-reverse-charge`, `invoice-vat-codes`, `vat-codes`), au `6f9b500c4` :
  **17/17** au premier passage. Le dernier commit de code (`b8094bf32`) ne touche qu'un test Vitest : l'E2E n'a pas à
  repasser.

**Mutations jouées (chacune rougit un test nommé ; code rétabli après chaque lot, `git diff` vide).**
- M9 (`MC` retiré du miroir) : « `territoireTvaUe` : vingt-huit codes… », cas « code_dedie_monaco_avec_numero ».
- M12 (`payloadOf` pose `false`) : « payloadOf renvoie les valeurs reçues… », « autoliquidation : ligne de la liste,
  et attribut recopié au PUT plein ».
- M13 (charge utile `?? false`) : « code dédié, client allemand… envoyée `null` », « « Revenir à la proposition »
  remet `null` », « rechargement après un conflit… (M16) ».
- M14 (case sous `showVatColumn`) : « société non inscrite, sans colonne *Code* : la case est là (M14) ».
- M15 (`CHIFFRES_A_AUTOLIQUIDATION` + 225) : `g31_l_autoliquidation_de_l_ecran_des_codes_tva_est_celle_du_serveur`.
- M16 (`reloadFromServer` sans remise du choix) : « rechargement après un conflit de version… (M16) ».
- M17 (note dès `choix === null`) : « note seulement si… », « rien n'est proposé… (M17) », « création sans client ».
- M18 (« non » pour tout choix `false`) : « brouillon à choix `false`… » (miroir et fiche).
- M19 (lien dès `choix !== null`) : « lien seulement si… », « brouillon à choix du serveur égal à la proposition…
  (M19) », « brouillon dévalidé à case `false` sans proposition ».
- M13, M17 et M19 ont été jouées dans le même lot (fichiers distincts) ; chacune a au moins un test qui ne dépend que
  d'elle (M17 et M19 : leurs tests unitaires de `reverse-charge.test.ts`).

**Écarts à la fiche.**
- Captures du PDF : françaises seulement (facture et avoir, rendus en PNG depuis les PDF de l'API). Le PDF suit la
  langue de la comptabilité (C-0-9), qu'aucune route ne change sur la base E2E : la capture allemande n'a pas été
  prise. *(Revue de code P1, L4, vérifié au code : la langue de la comptabilité ne s'écrit que par
  `set_accounting_language`, à l'étape 4 de l'onboarding — `onboarding.rs:449`, `lock_state_at_step(tx, 4, true)` ;
  les routes de `companies.rs` la recopient sans la changer. La base E2E a passé l'onboarding : l'E2E partiel ne peut
  pas la prendre sans écrire en base hors de l'API, ce qui changerait la langue de tous les autres specs de la base
  partagée. Le rendu allemand de la mention est celui de 85-6b1, prouvé par ses tests de rendu. Écart accepté.)*
- L5 (revue de code P1) : la raison de la case inactive du dialogue des codes est un texte visible sous la case, relié
  par `aria-describedby`, non une bulle d'aide (charte CO5) ; code laissé tel quel, conformément à AC-3 de cette fiche
  (« une aide sous la case dit pourquoi »), plus lisible qu'une bulle.
- Tests d'abord : les tests ont été écrits avant le code des composants, mais leur premier passage a eu lieu après
  l'implémentation (le premier lancement avait échoué faute de `node_modules` dans le worktree) ; le rouge de chaque
  critère est établi par les mutations ci-dessus.
- Deux fichiers de test et la fixture ont été complétés par un ajout en fin de fichier ou un petit script au lieu de
  l'outil d'édition (`VatCodeDialog.test.ts`, `vat-codes.rules.ts`, `jeu-suisse.test-helper.ts`) ; contenu relu au
  `git diff`, sans effet sur le résultat.

**Choix autonomes.**
- C-6b2-12 — *Clés i18n* : `invoice-field-reverse-charge{,-proposed,-reset}`, `invoice-detail-reverse-charge{,-yes,
  -yes-proposed,-no}`, `vat-codes-reverse-charge{,-field,-hint}` ; libellés en allemand, italien et anglais
  explicites (« Steuerschuldnerschaft des Leistungsempfängers », « Inversione contabile (imposta dovuta dal
  destinatario) », « Reverse charge (VAT due by the customer) »). Réversible.
- C-6b2-13 — *Place de la case* : un bloc à part dans la grille, juste après les conditions de paiement (pleine
  cellule), testid `invoice-reverse-charge` ; la ligne de la fiche porte `invoice-detail-reverse-charge` (bloc) et
  `-value` (valeur). Réversible.
- C-6b2-14 — *Décocher d'office dans le dialogue* : aux seuls gestes qui changent le genre ou le chiffre (jamais à
  l'ouverture), si bien qu'un code employé n'est jamais décoché d'office. Réversible.

**Questions produit.** Aucune neuve.

### File List

- `frontend/src/lib/features/invoices/reverse-charge.ts` (neuf)
- `frontend/src/lib/features/invoices/reverse-charge.test.ts` (neuf)
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.reverse-charge.test.ts` (neuf)
- `frontend/src/lib/components/invoices/InvoiceForm.test.ts`
- `frontend/src/lib/features/invoices/invoice-warnings.ts`
- `frontend/src/lib/features/invoices/invoice-warnings.test.ts`
- `frontend/src/lib/features/invoices/invoices.types.ts`
- `frontend/src/lib/features/vat-codes/VatCodeDialog.svelte`
- `frontend/src/lib/features/vat-codes/VatCodeDialog.test.ts`
- `frontend/src/lib/features/vat-codes/jeu-suisse.test-helper.ts`
- `frontend/src/lib/features/vat-codes/vat-codes.api.ts`
- `frontend/src/lib/features/vat-codes/vat-codes.api.test.ts`
- `frontend/src/lib/features/vat-codes/vat-codes.rules.ts`
- `frontend/src/lib/features/vat-codes/vat-codes.rules.test.ts`
- `frontend/src/lib/features/vat-codes/vat-codes.types.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
- `frontend/src/routes/(app)/invoices/[id]/invoice-display-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-codes/+page.svelte`
- `frontend/src/routes/(app)/settings/vat-codes/vat-codes-page.test.ts`
- `frontend/tests/e2e/invoice-reverse-charge.spec.ts` (neuf)
- `frontend/tests/e2e/helpers/vat-form-fixtures.ts`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`
- `docs/api-external.md`

## Change Log

- 2026-12-16 — Fiche issue du **découpage** de 85-6b (créée le 2026-12-16, agent de fiche) en 85-6b1 et 85-6b2 sur
  décision de l'orchestrateur (règle de splitting préventif). AC [E] de la fiche d'origine renumérotés (ancien numéro
  entre parenthèses), AC-16, AC-18 et AC-21 partagés avec 85-6b1. Aucune règle ni aucun critère ajouté ou retiré.
  Statut `drafted`.
- 2026-12-16 — **Validation P1** (passe complète, modèle B) : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 7 LOW avant remédiation.
  HIGH : `payloadOf` et le corps du dialogue ne portaient pas l'attribut (le `PUT` plein d'une activation l'aurait
  effacé). MEDIUM : G31 étendue (test Rust, forme des listes) absente des tâches, des modules et des gates ; mécanisme
  des avertissements à compléter par du code (variante par cas, `lines`, liste fermée de `i18n-keys.test.ts`, « quatre
  cas » faux : cinq textes) ; types de requête et de réponse des factures et fixtures omis ; états de la case
  (initial, `reverseChargeProposed`, lien) ambigus ; case cachée pour une société non inscrite contre C-6b-2 ; E2E sans
  montage ni code retrouvé par attribut. LOW : « pastille » inexistante, aide du dialogue, règles de charte nommées,
  vecteurs muets possibles, fiche d'avoir, dossier de captures, mutations M12 à M15. Tout remédié dans la fiche
  (AC-1 à AC-4, AC-6, AC-7, tâches, C-6b-2 commun, C-6b2-3 à C-6b2-6). Statut `drafted`.
- 2026-12-16 — **Validation P2** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 3 LOW avant remédiation,
  axée sur l'alignement avec 85-6b1 validée en P1 (`5fecdc3c7`). MEDIUM : `reverseChargeProposed` dit `null` pour une
  facture validée (il est **absent** hors des brouillons) ; fiche d'un brouillon issu d'une dévalidation sans
  proposition reçue (la fiche garde la réponse de `unvalidate`, `+page.svelte:667`) qui aurait affiché « non
  (proposée) » ; format des vecteurs périmé (`{ codes: [{ attribut }] }` au lieu de `{ nom, codes: [{ genre, chiffre,
  attribut }], … }`) et entrée du miroir TS d'une autre forme ; `PUT` d'un code « absent = `false` » contraire à
  C-6b1-3 (absent = valeur gardée), motif de `payloadOf` et C-6b2-5 faux ; texte de `REVERSE_CHARGE_CODE_UNCHECKED`
  non contraint alors qu'il se rend aussi sans proposition ; attribut de `PSETRUE` dans la fixture (ajouté par
  85-6b2, forme de `JEU`) non prescrit. LOW : `regles_du_serveur` à `:5129` (non `:5115`) ; `UpdateInvoiceRequest`
  hérite de `CreateInvoiceRequest` ; fiche « validée » = `status !== 'draft'`. Tout remédié (Contexte, AC-1, AC-2,
  AC-3, AC-7, T7, Dépendances, C-6b2-5, C-6b2-7 et C-6b2-8 neufs, notes de version). Statut `drafted`.
- 2026-12-16 — **Validation P3** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 5 LOW avant remédiation.
  MEDIUM : `reloadFromServer` (conflit de version) ne remettait pas `choix`, qui repartait périmé au `PUT` suivant
  (`InvoiceForm.svelte:1196-1240`) ; note « proposée » et « non (proposée) » montrées sur toute facture sans proposition
  (C-6b2-9) ; gel de la saisie (75-2, puis `saisieGelee` de l'Epic 70) non prescrit pour la case et le lien, recoupement
  avec les diffs réels des Epics 70 et 101 non mesuré (C-6b2-10) ; manuel : « pastille » résiduelle d'AC-5 et liste
  énumérative de `sec:avertissements-facture` qui aurait dit moins que l'écran. LOW : définition de « résolu »
  (code de ligne absent de la liste, contact nul) ; préfixes et suffixes de clés i18n ; tests existants qui comparent le
  corps d'un code envoyé ; dialogue d'un code employé (case modifiable, état initial) ; contact allemand de l'E2E par
  `POST` direct. Tout remédié (AC-1, AC-2, AC-4, AC-5, AC-7, T1, T7, C-6b2-9 et C-6b2-10 neufs, mutations M16 et M17,
  notes de version). Statut `drafted`.
- 2026-12-16 — **Validation P4** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW avant remédiation.
  MEDIUM : (M1) la règle « proposée seulement pour une proposition positive » de la P3 ignorait la dévalidation — toute
  facture validée porte depuis 85-6b1 une case non nulle, gardée comme choix : chaque brouillon dévalidé aurait montré
  « non » sur sa fiche et le lien « Revenir à la proposition » dans son formulaire ; (M2) libellé de la case avec le
  terme anglais « (reverse charge) », contraire à la charte VO3. LOW : miroir qui ne voit pas le code que le serveur pose
  sur une ligne sans code quand la colonne *Code* n'est pas rendue (limite écrite) ; règle VO1 de la charte décrite à
  tort ; lien à écrire en bouton `type="button"` dans le formulaire (BO3) ; lignes de `VatCodeDialog.test.ts` (`:96`
  exact, `:190` `toMatchObject`). Remédié : AC-1 (libellé, lien, tableau des états et de la source de vérité, limite du
  miroir, règles de charte), AC-2 (ligne « non »), AC-5, AC-7 (tests, mutations M18 et M19), T1, C-6b2-11 neuf, notes
  de version ; noms de modèles des entrées passées remplacés par « modèle A/B » (règle des fichiers versionnés, sens
  inchangé). Statut `drafted`.
- 2026-12-16 — Complément de la validation P4 : liste des pays du miroir alignée sur la décision du coordinateur
  (vingt-sept États de l'UE et Monaco, `MC` ; ni l'île de Man ni les territoires exclus) — AC-1 et notes de version.
  Statut `drafted`.
- 2026-12-16 — **Validation P5** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant remédiation,
  axée sur l'alignement avec 85-6b1 après sa P4 (`9b63ab465`). MEDIUM : la fiche lisait encore la clé `etatsDeLUe` des
  vecteurs (renommée `territoireTvaUe`, vingt-huit codes) et nommait le miroir `ETATS_DE_L_UE`, nom de la constante à
  vingt-sept codes de 85-6 : le Vitest aurait lu une clé absente ou comparé 27 à 28. LOW : vecteurs `MC` (avec et sans
  numéro) et nombre de codes non exigés au Vitest, mutation M9 sans `MC` ; numéro blanc du miroir non précisé. Remédié :
  Contexte, AC-1 (constante `TERRITOIRE_TVA_DE_L_UE`, clé, numéro blanc), AC-7 (Vitest, M9). Vérifié sans écart : tableau
  des états de la case et C-6b2-11, lien en bouton `type="button"`, « non » seulement si la proposition est vraie, libellé
  sans anglais, limite du miroir (colonne *Code* masquée), manuel et notes de version sans renvoi à « Monaco à cocher à
  la main », lignes de code citées. Statut `drafted` (un MEDIUM remédié : une passe de plus est requise).
- 2026-12-16 — **Validation P6** (passe ciblée sur la P5, modèle C) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW au-dessus de
  LOW. Trois remédiations de la P5 relues : M1 (clé `territoireTvaUe`, constante `TERRITOIRE_TVA_DE_L_UE`, vingt-huit
  codes) égale à 85-6b1 (`territoireTvaUe` l. 277, `TERRITOIRE_TVA_DE_L_UE` l. 271 et l. 624) ; `ETATS_DE_L_UE` ne
  subsiste dans cette fiche que dans les entrées de Change Log datées, et `etatsDeLUe` n'y survit que dans la note de
  renommage (l. 64) ; L1 (vecteurs `MC` avec et sans numéro, mutation M9 sans `MC`, vingt-huit éléments exigés) égale
  85-6b1 l. 284 ; L2 (numéro blanc `"  "` = absent) égale 85-6b1 l. 272 et l. 285. Aucune contradiction avec le fichier
  d'epic (l. 118) ni le registre : aucune entrée `C-6b2-*` n'y figure, les choix sont dans la fiche. Constante et
  vecteurs absents du code (story non développée) : rien à vérifier au code. Statut `ready-for-dev` (0 finding au-dessus
  de LOW). Dépendance : 85-6b1 reste `drafted` à cette date.
- 2026-12-16 — **Développement** (agent de développement, modèle A) : AC-1 à AC-7 implémentés sur la tête de l'epic
  après la fusion de 85-6b1 (`d59f131b4`) ; commits `6f9b500c4` (code et tests), `3dff44a01` (manuel, API),
  `b8094bf32` (typage d'un test, dernier commit de code). Gates : nextest complète 9086/9086 (31 ignorés), G31 ciblé
  112/112, clippy vert, gate frontend vert (527 fichiers, 9316 tests), E2E partiel 17/17 ; mutations M9, M12 à M19
  rouges chacune sur un test nommé (Dev Agent Record). Écarts : capture du PDF allemand non prise ; premier passage des
  tests après le code. Choix C-6b2-12 à C-6b2-14. Statut `review`.
- 2026-12-16 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW. Prémisses lues
  au code. **M1** (rôle Consultation et case sur `/invoices/new`, prémisse vraie : `new/+page.svelte` sans garde de
  rôle, `[id]/edit/+page.svelte:19` gardé) : défaut de garde de la création **antérieur à la story** ; renvoyé, sur
  décision du coordinateur, à la story 101-2 de l'Epic 101 (#1986), qui pose la garde des deux routes et doit entrer dans
  `main` avant l'Epic 85 (prévision) : le test « la case n'est jamais montrée au rôle Consultation », en création et en
  modification, s'ajoute à la reprise de `main`, propriétaire l'orchestrateur de l'Epic 85 en fin d'epic (C-6b2-15).
  Aucune garde de route ajoutée ici. **L1** (contact périmé pendant la relecture d'un conflit, prémisse vraie :
  `reloadFromServer` ne remet `selectedContact` à `null` qu'en échec ou sans contact) : la fiche est alignée sur le code
  (AC-1), l'effet étant transitoire, sous la modale de conflit ouverte et la saisie verrouillée, sans effet sur le
  corps envoyé ; code inchangé. **L2** : trois tests neufs dans `InvoiceForm.reverse-charge.test.ts` — changement de
  client après le montage (suisse → allemand → suisse : case, note et lien suivent), repli sur `reverseChargeProposed`
  quand la liste des codes est en attente, et sa sonde (liste chargée, le miroir l'emporte) ; mutation de la garde
  `loaded` (`return null` → `return false`) : le test du repli rougit, 1 échec sur 17, puis code rétabli. **L3** :
  manuel, `facturation.tex` (avertissements de la facture et R1532), « hors du territoire TVA de l'Union européenne
  (Monaco compris) » aux deux sites ; valeur grepée (`Suisse comprise`, `hors de l'Union européenne`) : le texte d'écran
  `invoices-warning-reverse-charge-country-not-eu` ne se rend jamais pour `MC`, laissé tel quel ; `mentions_tva.rs:216`
  et `docs/api-external.md:966` disent « hors du territoire, Suisse comprise » sans ambiguïté, laissés. **L4** : capture
  du PDF allemand non prenable par l'E2E partiel (langue de la comptabilité fixée à l'onboarding seulement,
  `onboarding.rs:449`) : motif écrit au Dev Agent Record, écart accepté. **L5** : code laissé tel quel, conforme à AC-3,
  noté au Dev Agent Record. Rien rejeté, rien renvoyé en issue. Fichiers de production touchés : aucun (un test, le
  manuel, la fiche). Gates : `cargo fmt --check` vert ; clippy workspace `-D warnings` vert ; Vitest ciblé 17/17 ;
  `front.sh` vert (check, lint-i18n-ownership, 527 fichiers et 9319 tests, build). Ni nextest (aucun fichier Rust
  touché) ni E2E (écran inchangé).
- 2026-12-16 — **Revue de code P2** (passe ciblée sur `dae963ac3`, modèle C) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, remédiés par l'orchestrateur, hors production :
  M1 — `facturation.tex` (deux sites) écrivait « hors du territoire TVA de l'Union européenne (Monaco compris) », qui se lit « Monaco hors du territoire » ; devenu « (dont Monaco fait partie) » ; valeur grepée (`Monaco compris`) : seul reste le titre d'un test qui dit la composition de la liste, juste. L1 — le titre du test « changer de client » annonçait une mutation jamais jouée : mention retirée. L2 — l'entrée de la 101-2 dans `main` avant l'Epic 85 est une prévision : écrite comme telle (C-6b2-15 et Change Log). Gate : Vitest ciblé `InvoiceForm.reverse-charge.test.ts` 17/17 (journal `e856b2/vitest-p2b.log`). Une passe ciblée P3 suit.
- 2026-12-16 — **Revue de code P3** (passe ciblée sur `d84ee4726`, modèle B) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**, remédiés par l'orchestrateur, hors production : M1 — C-6b2-15 datait la release de la 101-2 (« 20.12 ») sans source dans les fichiers d'epic : la date est retirée, l'ordre reste une prévision décidée hors de cet epic. L1 — « hors du territoire TVA de l'Union européenne (dont Monaco fait partie) » restait ambigu : réécrit « n'est pas établi dans / établi ailleurs que dans le territoire TVA de l'Union européenne (Monaco compris) », où la parenthèse ne peut porter que sur le territoire. Valeur grepée (`Monaco`) : aucun autre site. Aucun code touché, pas de gate. Une passe ciblée P4 suit.
- 2026-12-16 — **Revue de code P4** (passe ciblée sur `b14f1f7d5`, modèle C) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** (ligne de C-6b2-15 non recoupée, cosmétique, laissée). **Boucle close** : P1 0/0/1/5 (M1 renvoyé à la reprise de `main` avec la story 101-2) → P2c 0/0/1/2 → P3c 0/0/1/1 → P4c 0/0/0/1. Statut `done`.
