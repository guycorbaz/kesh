# Story 115-5 : reconnaître le paiement d'une facture émise ailleurs

Status: done

*Fiche rédigée le 2026-12-26 ; Epic 115 (`planning-artifacts/epic-115-factures-externes.md`). Aucune migration, aucune route
changée. Dépend de 115-3b, qui garde la référence de l'original. Lignes citées de `epic/115-base-tva` (`013e20eb3`). Commits
`refs #1609`.*

## Story

En tant que comptable, je veux que Kesh me propose la bonne facture quand le client paie avec la référence de l'original, afin de ne pas
la chercher à la main.

⛔ **Kesh propose, l'utilisateur valide.** Aucun rapprochement ne se fait d'office, même à référence et montant exacts.

## Le défaut

Une facture émise ailleurs porte souvent une référence QR de l'autre outil. Au rapprochement, `reference_score` rend `0` pour toute référence QR
valide que Kesh n'a pas émise (`kesh-reconciliation/src/matching.rs`, `QrrReading::ValidOther`). La facture n'est donc proposée que par son montant et le
nom du client : entre deux factures du même montant, Kesh peut mettre la mauvaise en tête.

## La règle

Pour une facture **client** qui a une `external_payment_reference` : si la transaction **cite en entier** celle de l'original, la note de
référence est pleine (`1.0`).

*(Étendu le 2026-12-27, à la demande du Project Lead : le motif libre est lu, et un numéro se reconnaît sous sa forme courte ou longue.)*

- **Quatre textes, chacun jugé à part** : la référence, l'identifiant de bout en bout, l'identifiant de transaction et le motif libre (`details`, l'`Ustrd` d'un
  relevé CAMT.053). La meilleure note compte. Rien ne change pour une facture de Kesh ni pour une facture fournisseur.
- **La référence de l'original** se compare blancs retirés, casse et accents ignorés, six caractères alphanumériques au moins. Elle est seule dans le texte ou y figure en
  **mot entier** ; jamais un morceau ni un début commun.
- **Sinon, la référence QR de Kesh**, comme aujourd'hui : les **rappels** de Kesh la portent même pour une facture émise ailleurs.
- **Sinon, hors référence QR, le numéro.** Pour une facture **créée comme externe**, il compte s'il a six caractères alphanumériques au moins, et si la
  référence l'égale (blancs retirés) **ou** le contient comme **mot entier** : ni lettre ni chiffre (`char::is_alphanumeric`) juste avant ou juste après, ni au-delà d'un signe qui lie (`-`, `/`, `_` ; le point et la virgule, seulement s'ils touchent un chiffre), sans tenir compte de la casse ni des accents.
  **Chaque** occurrence est jugée, non la première seule. Cette recherche **garde** les blancs des deux côtés, une suite de blancs valant une espace ; seule l'égalité les retire. « Facture 2026-118 » désigne donc la
  facture 2026-118 ; « 12026-118 » et « 2026-1180 », non. Aujourd'hui, un numéro contenu dans la référence, ou un début commun, suffit (`matching.rs:259-283`) :
  « 12 » prendrait la note pleine au hasard. Pour une facture de Kesh, **rien ne change**.
- **« Créée comme externe »** se lit à `external_request_sha256`, présent (115-3b), non à `pdf_origin`.
- **Une description ne fait pas une autre pièce.** Après le numéro, un signe qui lie (`-`, `/`, `_`) ne continue le mot que devant un chiffre ou un suffixe court : une ou
  deux lettres, « bis », « ter ». Devant un mot qui commence par trois lettres ou plus, la facture est désignée, avec la note `0.5`. Avant le numéro, rien ne change.
- **La racine** d'un numéro long, « RE-2026118 » pour « RE-2026118-Exemple-Chaise », est ce qui précède sa première partie faite de lettres (trois au moins) après une partie à
  chiffres. Si elle a six caractères alphanumériques au moins et finit par un chiffre, elle désigne la facture de même, avec la note `0.5`. Pas de racine si elle finit par une
  année seule (1900 à 2099 : « RE-2026-Exemple »), ni si une partie faite seulement de chiffres suit la description (« INV-2026-WEB-00118 ») : elle vaudrait pour toute l'année. Mais si la dernière
  partie de la racine compte neuf chiffres au moins, plus qu'une date, elle porte sa séquence et désigne une pièce, quoi qu'il suive (« RE-20260211007-Chaise-15 »).
- **La désignation complète passe devant** : à montant égal, `1.0` pour le numéro complet cité, `0.5` pour une facture de même racine.
- **Une référence QR valide écarte le numéro partout**, motif libre compris. Elle se lit, comme aujourd'hui, dans la première valeur non vide de la référence, de l'identifiant de
  bout en bout, de l'identifiant de transaction. La référence de l'original, elle, est jugée avant.

La note **classe** les factures déjà candidates par leur montant et leurs dates. Elle n'en ajoute aucune.

## Prémisses vérifiées au code

1. `propose_matches` ne fait que noter et trier ; le rapprochement passe par `POST /reconciliation/accept`. Les autres chemins (rattachement
   à la main, règlement groupé, propositions des prestataires de paiement) partent aussi d'un geste de l'utilisateur ; aucun rapprochement ne se fait à l'import.
2. L'acceptation **recalcule** la note par la même fonction (`routes/reconciliation.rs`, étape 7) : proposition et acceptation restent d'accord sans rien y écrire.
3. Les candidates et la facture acceptée se lisent toutes deux par `INVOICE_COLUMNS` (`repositories/reconciliation.rs`) : les deux colonnes de la
   115-3b, `external_payment_reference` et `external_request_sha256`, doivent y venir avec l'entité, sans requête neuve (à vérifier à T0).
4. Une facture que le paiement dépasse de quelques centimes n'est pas proposée, mais, si elle porte un indice, la règle d'affectation est écartée
   (`bears_identity_hint`). Une référence reconnue compte comme indice : le paiement d'un client ne part plus en produit par une règle.
5. À note égale, l'ordre de la loi (art. 87 CO) départage, comme aujourd'hui.

## Critères d'acceptation

- **AC1 — Référence égale** : note pleine, que ce soit une référence QR, une référence `RF` ou un autre texte, écrite avec ou sans espaces.
- **AC2 — Deux factures du même montant** : celle que la référence désigne passe devant toute facture que la référence ne désigne pas aussi, même échue plus tôt.
  Une facture de Kesh, notée comme aujourd'hui, peut encore être désignée aussi ; à égalité, l'ordre de la loi s'applique.
- **AC3 — Rien d'approché** : une référence d'original contenue dans une autre, un début commun, ou moins de six caractères ne comptent pas. Le numéro d'une facture créée
  comme externe ne compte qu'en mot entier, de six caractères au moins, à une description près.
- **AC4 — Montant différent** : la référence seule ne fait pas proposer une facture hors des critères de montant et de dates.
- **AC5 — Rien ne change** pour une facture de Kesh : tests existants verts **sans modification**. Un rappel de Kesh désigne toujours sa facture,
  émise ailleurs ou non.
- **AC6 — Jamais d'office** : après `POST /api/v1/bank-imports` d'un relevé dont la référence et le montant sont exacts, la transaction est en attente, aucune écriture n'est
  passée et le reste dû est inchangé. L'acceptation règle la facture.
- **AC7 — Règle d'affectation** écartée quand la facture désignée est dépassée de quelques centimes.
- **AC8 — Réponse de l'API inchangée** dans sa forme.

## Tâches

- [x] **T0** — Relire les prémisses après la 115-3b, les deux colonnes de la prémisse 3 comprises.
- [x] **T1 — Tests rouges.**
- [x] **T2 — Le calcul** : `reference_score` d'`Invoice` (référence de l'original, puis numéro d'une externe, dans chacun des quatre textes), et l'en-tête du module, qui décrit la règle.
- [x] **T3 — Textes** : guide de l'API, là où `external.paymentReference` est dit sans effet (115-3b), et l'ordre des propositions (`docs/api-external.md:1933`) ; manuel (`.tex` seul) : `reconciliation-bancaire.tex`
  (critère « Référence » et paragraphe « La référence QR désigne sa facture », dont la phrase « d'un autre créancier […] ne désigne aucune facture client » devient
  fausse ; aussi `:32` et `:47`), la règle du mot entier et le conseil de vérifier la proposition ; `faq-et-depannage-utilisateur.tex:48`, `conseils-d-utilisation-au-quotidien.tex:91`.
- [x] **T4 — Gates.**

## Tests et mutations

Unitaires dans `matching.rs` ; de bout en bout dans `kesh-api/tests/reconciliation_e2e.rs`.

| Test | Mutation qui doit le faire rougir |
|---|---|
| Référence QR d'un autre outil, `RF`, texte ; avec et sans espaces ; casse (AC1) | comparer sans retirer les blancs ; juger la référence QR avant celle de l'original ; note de `0.5` |
| Deux factures du même montant, la désignée échue plus tard : elle est en tête. Contrepartie sans rapport avec le nom du client (AC2) | référence de l'original ignorée |
| La désignée, et une facture externe de numéro « 12 », contenu dans la référence, échue plus tôt : la désignée est en tête, l'autre a `0` (AC2, AC3) | garder l'inclusion pour le numéro externe |
| Numéro externe : « 2026-118 », « Facture 2026-118 », fin de phrase avec un point, « 12026-118, 2026-118 », « RE-2026-118 » dans « facture re-2026-118 », « RE 2026 118 » dans « Facture RE  2026 118 » : `1` ; « 12026-118 », « 2026-1180 », « 2026-118-2 », « AV-2026-118 » : `0` ; cinq caractères dans une phrase : `0` (AC3) | égalité seule ; inclusion ; minimum retiré ; première occurrence seule ; casse non normalisée ; blancs retirés |
| « 2026-118 » et « 2026-118-2 » au même montant, dans les deux ordres d'échéance : le paiement désigne la sienne | un signe qui lie délimite un mot |
| Quatre formes de numéros (court, long, sept chiffres, une lettre et seize chiffres) ; description, chiffre ou suffixe court après le numéro ; racine | minimum de trois lettres retiré ; « bis » ou « ter » admis ; description à la note pleine ; racine ignorée, sans minimum, finissant par une lettre ou une année, ou suivie d'une séquence ; borne de neuf chiffres |
| Paires de même racine (court et long, deux longs, court et « -2 ») au même montant, dans les deux ordres d'échéance : le numéro complet cité est en tête | racine à la note pleine |
| Numéro et référence de l'original cherchés dans chacun des quatre textes ; QRR d'un tiers et numéro dans le motif : `0` ; motif d'un paiement et facture de Kesh : `0` | motif libre ignoré ; première valeur non vide seule ; QRR qui n'écarte pas le numéro |
| Relevé CAMT importé par l'API, numéro court dans `Ustrd`, facture au numéro long échue plus tard : en tête | motif libre ignoré ; racine ignorée |
| Un numéro court contenu dans la référence, pour une facture de Kesh : note d'aujourd'hui (AC5) | étendre la règle aux factures de Kesh |
| Même référence dans une autre société : jamais proposée | lire les candidates sans la société |
| Référence d'original : morceau, début commun, cinq caractères : `0` (AC3) | égalité remplacée par une inclusion ; minimum retiré |
| Référence exacte, montant différent de plus de 5 centimes : aucune candidate (AC4) | — |
| Référence QR de Kesh sur le rappel d'une facture émise ailleurs : note pleine (AC5) | ne plus lire que la référence de l'original |
| Import, puis lecture : transaction en attente, aucune écriture, reste dû inchangé ; acceptation : facture réglée (AC6) | — |
| Facture désignée dépassée de 2 centimes, règle applicable, contrepartie sans rapport avec le client : aucune règle proposée (AC7) | référence de l'original ignorée |

## Gates ciblés

`cargo fmt`, `cargo clippy` ; `cargo nextest run -p kesh-reconciliation`, puis `-p kesh-api -E 'binary(reconciliation_e2e) | binary(textes_coherents)'`. Nextest
complet à l'assemblage de l'epic ; `gate-ci` et E2E complet à sa clôture.

## Captures

Aucune : l'écran ne change pas, seul l'ordre des propositions.

## Limites

- **Deux factures à la même référence** (certains outils y mettent le numéro du client) : la note ne les départage pas, l'ordre de la loi s'applique. L'utilisateur
  vérifie avant d'accepter.
- Une référence QR émise par **une autre installation de Kesh** peut désigner à la fois la facture importée et une facture d'ici qui porte le même identifiant :
  elles sont à égalité. La limite existe déjà, le manuel la dit.
- **Le montant pèse plus que la référence** : une facture au montant exact du même client passe devant la facture désignée, si celle-ci est payée à quelques centimes près.
- Le motif libre n'est lu que pour une facture émise ailleurs. Les comptes de prestataire (Wise, PayPal, Stripe) ont leur propre réconciliation.
- **Une description de moins de trois lettres** (« -AG »), ou qui commence par une ou deux lettres et une apostrophe (« -L'Atelier »), passe pour un suffixe : la facture n'est pas reconnue.
- **Un numéro long sans racine** (année seule, ou nombre après la description derrière moins de neuf chiffres, « RE-2026118-Chaise-2 ») ne se reconnaît que cité en entier.
- **Seule l'année est exclue d'une racine, non le mois** : « RE-202602-Exemple » a la racine « RE-202602 », et un texte qui cite « RE-202602-Chaise » lui donne `0.5`. Forme peu
  plausible comme numéro unique ; la facture exactement citée passe devant.
- Un numéro long enregistré avec un signe **entre blancs** (« RE-2026118 - Chaise ») ou doublé n'a pas de racine : « RE-2026118 » cité seul ne le reconnaît pas.
- **Plusieurs factures jointes sans espace** (« 2026118/2026119 », « 2026118,2026119 ») ne désignent aucune des deux ; séparées par des blancs, elles les désignent toutes deux et l'ordre
  de la loi départage.
- Le motif libre est, sans `Ustrd`, le libellé de la banque (`AddtlNtryInf`) ; dans un relevé CSV, sa colonne de libellé.
- Un numéro long écrit avec des **blancs** cite aussi, en mot entier, le numéro court qui le commence : les deux factures sont à égalité.
- La référence de l'original se cherche sans tenir compte des blancs : une référence **tout en chiffres** peut se retrouver à la fin ou au début d'un groupe de chiffres espacés.
- **Un signe qui lie continue le mot** : « 2026-118 » ne se trouve ni dans « 2026-118-2 », ni dans « AV-2026-118 », ni dans « Facture/2026-118 ».
- **Un numéro tout en chiffres** compte à partir de six, même dans un texte libre : il peut se retrouver par hasard dans une date (« 260315 »), un code, un montant sans
  centimes (« CHF 100000 ») ou un identifiant de la banque. Le montant exact et la confirmation de l'utilisateur couvrent ce cas ; le manuel conseille de vérifier.
- Un numéro collé à une lettre ne compte pas : « No2026-118 », ou « Nº2026-118 » écrit avec `º`, une lettre pour Unicode, ou avec le signe `№`. « N°2026-118 » compte.
- Un paiement partiel, ou qui groupe plusieurs factures, n'est pas proposé par sa référence.
- La recherche manuelle d'une facture client ne cherche pas la référence de l'original.
- Une facture de Kesh à qui l'on joint son original (115-1) n'a pas de référence d'original : seule une facture **créée** comme externe en a une.

## Fichiers

`crates/kesh-reconciliation/src/matching.rs`, `kesh-api/tests/reconciliation_e2e.rs`, `docs/api-external.md`, trois `.tex`.

*Croisement* : `routes/reconciliation.rs`, que la TVA change, ne l'est que par un commentaire (`bears_identity_hint`).

*Croisement avec les stories 116-5 et 116-6* (branche `story/116-6-nom-du-payeur`, prévues pour la 0.31.0), qui modifient aussi `matching.rs`. Leur règle du
numéro, `cites_number` (avec `searchable` et `is_border`, dans `PaymentTexts`, lue une fois par transaction), est presque la nôtre. Convenu : **le second
arrivé garde une seule fonction, `cites_number`**, l'applique aussi aux factures émises ailleurs, et retire `note_du_numero_externe`. À conserver alors, avec
leurs tests :

- le point et la virgule ne lient qu'un chiffre : « Nr.2026-118 » désigne la facture, « 100000.00 » et « 100000,00 » non ;
- un accent composé ou décomposé est le même ;
- la description, la racine et leurs notes (`0.5`), le motif libre lu pour une facture émise ailleurs, la référence QR qui écarte le numéro ;
- **`cites_number` exige une lettre dans les textes libres : ne pas l'appliquer aux factures émises ailleurs**, dont le numéro peut n'être fait que de chiffres.

`kesh-core/src/text.rs` se recoupe aussi : `strip_accents` là-bas, `repli_de_la_base` ici, qui suit la base (`œ`, `ß`, pleine chasse) et sert au numéro de la 115-3b.

## Dev Agent Record

Développée le 2026-12-27, avec la 115-3b.

**Ce qui a tourné**
- **À `8973b63d8`** : fmt, clippy (workspace) verts ; tests ciblés des deux stories, 1879 sur 1880, tous ceux de cette story verts ; l'échec, d'un test de la 115-3b, est corrigé et vert à
  `ac8d57ac3`.
- **Mutations**, à `ac8d57ac3` : 45 rouges sur 46. La survivante, « racine coupée sans chiffre avant », n'avait pas de test : ajouté (« Chaise-Exemple-2026118-Table »), sans toucher au code ;
  rejouée, elle est rouge, et `kesh-reconciliation` est verte en entier (143 sur 143).
- Non lancés : le nextest complet (à l'assemblage de l'epic), `gate-ci` et l'E2E complet (à sa clôture). PDF des manuels non régénérés.

**La borne d'un numéro très court** (revue P1 de la 115-3b, L6) : `DESIGNATION_MIN_ALNUM`, six lettres ou chiffres, dans `matching.rs`. Tenue par
`la_designee_passe_devant_a_montant_egal` (« 12 » vaut `0`) et `le_numero_d_une_externe_compte_en_mot_entier` (« A-118 » vaut `0`) ; la mutation « minimum retiré » rougit. Une facture de Kesh
garde l'ancienne règle.

## Change Log

- **2026-12-26** — fiche rédigée. À valider.
- **2026-12-26** — validation P1 complète : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW, tous repris. Le numéro d'une facture créée comme externe ne compte que par
  désignation entière. Passe ciblée à suivre.
- **2026-12-26** — validation P2 ciblée : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, tous repris. Le numéro d'une facture créée comme externe compte désormais en mot
  entier, et non par la seule égalité. Passe ciblée courte à suivre, sur ce changement.
- **2026-12-26** — validation P3 ciblée : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, repris. Validation terminée.
- **2026-12-27** — code écrit, ni compilé ni testé. Revue de code P1, à la lecture : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW, repris. Un signe qui lie continue
  désormais le mot : une facture ne prend plus le paiement de « 2026-118-2 ». Passe ciblée à suivre.
- **2026-12-27** — revue de code P2 ciblée, à la lecture : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, repris : le point ne lie qu'un chiffre, deux tests, textes.
- **2026-12-27** — étendu à la demande du Project Lead, avant toute compilation : motif libre lu, numéro reconnu sous sa forme courte ou longue. Passe ciblée à suivre.
- **2026-12-27** — revue de code P3 ciblée, à la lecture : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, repris. Un numéro annuel suivi d'un code et d'une séquence n'a plus de racine :
  une facture ne prend plus la note d'une autre de la même année, sauf si ce qui précède compte déjà neuf chiffres (date et séquence). La virgule ne lie qu'un chiffre. Passe ciblée à suivre.
- **2026-12-27** — revue de code P4 ciblée, à la lecture : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, repris en texte seul. Boucle de revue terminée.
- **2026-12-27** — compilée et testée ; un test ajouté après les mutations.
- **2026-12-28** — gates de fin d'epic verts à `abe01953f`, hors `s2302` (test de durée, rouge aussi sur la 0.30.0) et les sept de la KF-029 ; détail à la fiche 115-6. Statut `done`. *(Annoté le 2026-12-28 : `abe01953f` n'est pas au dépôt publié ; le code de la tête publiée `3da59808f` lui est identique.)*
