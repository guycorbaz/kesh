# Story 75-1-pain001-arrondi : pain.001 — chaque montant émis et le `CtrlSum` justes au centime, `Σ InstdAmt = CtrlSum`

Status: drafted

*Fiche rédigée le 2026-12-02 (Sonnet 5.5), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-75-1`, branche `story/75-1-pain001-arrondi`, partie de `epic/75-corrections-jeudi` (= `36ecc85b5`, qui descend de `main` = `34e48cb25`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-75-corrections-jeudi.md`. **Coupure : jeudi 2026-12-03 au soir** — n'entre que ce qui est clos (boucle de revue terminée, gate complet vert) ; le reste part à la release suivante. Sans migration. Issues : #1441 (P2), #822 (P3). Une même fonction, un même fichier : les deux issues se règlent ensemble (le fichier d'epic le prévoit), chacune avec son test rouge.*

## Story

En tant que Project Lead qui paie ses fournisseurs par fichier pain.001, je veux que **chaque montant que Kesh écrit dans le fichier soit celui que Kesh affiche, arrondi au centime comme partout ailleurs**, et que **le `CtrlSum` soit exactement la somme des montants écrits**, afin que la banque n'accepte jamais un ordre d'un centime de travers ni ne rejette un lot pour un total incohérent.

## Vérification préalable : les issues sont-elles déjà corrigées ?

Relu au code de `36ecc85b5`, le 2026-12-02. **Non, les deux défauts sont présents.**

- `gh issue view 1441` et `gh issue view 822` : **OPEN**, sans commentaire, labels `bug`, `triage`, `P2` / `P3`.
- `gh issue list --state all --search "pain.001 arrondi"` : aucune autre issue ni PR ne porte le défaut. L'issue **#1442** et **#1443** sont citées avec #1441 dans `crates/kesh-api/tests/arrondi_centime_garde.rs:26` comme « autres sites au pair » : ce sont d'autres sites, **hors de cette story** (une issue par problème) ; titres relus le 2026-12-02 : #1442 (rendement % d'un rapport par projet) et #1443 (total de ligne de facture) sont ouvertes et **ne touchent pas ce fichier**.
- `git log -S'round_dp(2)' -- crates/kesh-payment/src/pain001/mod.rs` ne montre aucun correctif depuis l'ouverture des issues.
- La story v017-3b (#687) a fermé la **saisie** d'une facture fournisseur sous le centime, pas les factures déjà enregistrées : le défaut reste atteignable par une facture d'avant la 0.17.0 (manuel utilisateur, § « Une facture fournisseur au total sous le centime »).

## Ce qui se lit au code (`36ecc85b5`)

### #1441 (P2) — chaque `InstdAmt` est arrondi au pair

- `crates/kesh-payment/src/pain001/mod.rs:124-126` : `fn amt(d: Decimal) -> String { format!("{:.2}", d.round_dp(2)) }`. `round_dp` de `rust_decimal` est l'arrondi **au pair** : `10.005` → `10.00`, `10.025` → `10.02`, `10.015` → `10.02`. Le reste de Kesh arrondit le demi-centime **en s'éloignant de zéro** : `kesh_core::types::round_for_display` (`crates/kesh-core/src/types/money.rs:104-107`) et `format_two_decimals` (`:115-117`), qui arrondit puis écrit exactement deux décimales et ne rend jamais « -0.00 ».
- `mod.rs:239` (`write_tx`) : `amt(tx.amount)` écrit l'`InstdAmt` de chaque transaction.
- **D'où vient un montant à plus de deux décimales** : `crates/kesh-db/src/repositories/payment_batches.rs:939-941` passe `item.amount` tel quel à `Pain001Tx` ; `item.amount` est le total de la facture (`:518`, `amount: total_amount`), colonne `DECIMAL(19,4)`. Un total à quatre décimales n'existe plus à la saisie (v017-3b) mais subsiste sur les factures d'avant la 0.17.0.
- **Conséquence** : un ordre de paiement réel peut porter un montant d'un centime de moins que celui que Kesh affiche (la fiche de la facture écrit les décimales exactes, la liste et les rapports arrondissent loin de zéro).

### #822 (P3) — `CtrlSum` arrondit la somme des montants bruts

- `mod.rs:148` : `let ctrl_sum: Decimal = batch.transactions.iter().map(|t| t.amount).sum();` — la somme des montants **non arrondis** ; `mod.rs:150` : `let cs = amt(ctrl_sum);` arrondit cette somme ; `mod.rs:170` et `:181` l'écrivent au `GrpHdr` et au `PmtInf`.
- Le commentaire de `mod.rs:146` affirme « CtrlSum (Σ des InstdAmt …) » : **faux dès que des montants portent plus de deux décimales**, puisque chaque `InstdAmt` est arrondi un à un (`mod.rs:239`) et la somme une seule fois. Exemple : trois montants `0.0050` donnent `InstdAmt` 0.01 × 3 (arrondi loin de zéro) et `CtrlSum` `0.015` → 0.02 ; avant correction de #1441 : `InstdAmt` 0.00 × 3 et `CtrlSum` 0.02. **La banque contrôle la cohérence de l'ISO 20022 et peut rejeter le lot.**
- Les deux défauts sont **deux faces d'un même calcul** : le fichier doit sommer ce qu'il écrit. Corriger #1441 seul laisse #822 entier (l'exemple ci-dessus, `InstdAmt` 0.01 × 3 contre `CtrlSum` 0.02), corriger #822 seul figerait un montant faux : les deux entrent ensemble, avec deux tests rouges distincts.

### Ce que la story ne règle pas (relevé, non traité)

- **Le total du lot enregistré** : `payment_batches.rs:237` somme `a.amount` bruts dans `total_amount` (`DECIMAL(19,4)`) ; l'écran l'affiche arrondi (`format_two_decimals`) : sur quatre décimales, il peut différer d'un centime du `CtrlSum` du fichier. **Aucune valeur écrite dans le fichier n'en dépend** (le fichier est régénéré à la demande depuis les lignes, `generate_pain001_xml`, `:880-941`) : ce n'est pas un défaut du fichier. À signaler à l'orchestrateur pour une issue propre si le Project Lead le veut ; la story n'y touche pas.
- **L'écriture comptable du règlement** : le règlement écrit au compte de la banque le total **tel quel** (manuel utilisateur, `:2792-2800`, section « sous le centime »), quatre décimales comprises. Le fichier porte désormais l'arrondi commercial, l'écriture le montant exact : l'écart est **inférieur à un centime**, déjà décrit au manuel (« un paiement bancaire de ce montant ne pourra être rapproché d'aucune transaction de relevé »). La remédiation reste celle du manuel (corriger la facture au centime). Vérifié : cette story ne change **aucune** écriture.
- **Les autres `round_dp(` au pair** (#1442, #1443) : autres fichiers, autres issues (titres relus, ouvertes).

### La garde de l'arrondi nomme ce site

- `crates/kesh-api/tests/arrondi_centime_garde.rs:26` cite #1441 parmi les angles morts assumés ; `:169-170` inscrit `("kesh-payment/src/pain001/mod.rs", 1)` avec le commentaire « `amt` : `round_dp(2)` avant d'écrire (arrondi au pair, #1441, hors de cette story) ». La garde tient la liste close **à égalité stricte par fichier** : si `amt` ne contient plus de `{:.2}` (D1), le fichier doit **sortir de la liste** (« un fichier absent d'une liste doit compter 0 »), sinon la garde rougit. Ces deux sites sont à mettre à jour dans le même patch (§ *Propagation post-patch*).

## Décisions

- **D1 — Une seule règle d'arrondi, celle de Kesh.** `amt` délègue à `kesh_core::types::format_two_decimals` (arrondi `MidpointAwayFromZero`, deux décimales exactes, zéro sans signe) et ne garde **aucun** `round_dp` ni `{:.2}` de son cru : DRY, et la règle de l'écran est celle du fichier. `kesh-payment` ajoute `kesh-core = { path = "../kesh-core" }` à ses dépendances. **Contrôle de faisabilité fait** : `kesh-core` ne dépend que de `kesh-import` en interne (`crates/kesh-core/Cargo.toml:10`) et n'importe ni `kesh-payment` ni `kesh-db` : aucun cycle ; `kesh-db` dépend déjà des deux. `kesh-payment` n'est pas un crate publiable (seul `kesh-import` l'est). Si le développeur trouve un cycle ou un obstacle de graphe que la lecture n'a pas vu, **repli** : une fonction locale `round_to_centime` à `MidpointAwayFromZero`, dont les tests (AC 1) suffisent ; il le déclare au Dev Agent Record.
- **D2 — Le fichier somme ce qu'il écrit.** Chaque montant est arrondi **une seule fois**, dans un vecteur `Vec<Decimal>` construit avant toute écriture (`round_for_display(tx.amount)`) ; `write_tx` écrit **cette** valeur (formatée par `{:.2}` sur une échelle déjà ≤ 2, ou par `format_two_decimals`) et `CtrlSum` est la **somme de ce vecteur**, écrite avec le même formateur. **Aucun chemin ne recalcule un arrondi ailleurs** : l'égalité `Σ InstdAmt = CtrlSum` tient par construction, et AC 4 la **vérifie en relisant le XML**, non en recalculant avec le même extracteur (§ *Inventorier les sites non résolus* : une assertion dont les deux côtés sortent du même calcul ne prouve rien).
- **D3 — Aucun refus d'un montant à plus de deux décimales.** Le remède « refuser en amont tout montant hors centime » de #822 est écarté : il bloquerait le paiement d'une facture réelle d'avant la 0.17.0 que le manuel dit « lisible, payable et annulable ». Le Project Lead peut en décider autrement ; la fiche ne l'impose pas.
- **D4 — Pas de migration, pas de changement d'API, pas de frontend.** Le fichier est régénéré à la demande depuis les lignes du lot : un lot **déjà téléchargé** n'est pas réécrit ; en retélécharger un après la mise à jour peut changer un centime, ce que les notes de version disent (AC 7).
- **D5 — Le manuel écrit la règle** (« Toute règle visible s'écrit au manuel »). Un montant arrondi dans un fichier que l'utilisateur dépose à sa banque est une règle visible : AC 6. **Note du rédacteur** : cette phrase est citée dans la consigne de la fiche, mais **je ne la retrouve pas** dans `CLAUDE.md` à `36ecc85b5` (`grep -n "règle visible" CLAUDE.md` vide ; elle est peut-être dans une version non fusionnée) ; elle est appliquée dans son esprit, et le motif de § *Documentation à synchroniser* l'impose déjà.

## Critères d'acceptation

1. **Demi-centime loin de zéro.** `generate_pain001` écrit `10.005` en `10.01`, `10.015` en `10.02`, `10.025` en `10.03`, `0.005` en `0.01`, `1081.00` en `1081.00`, `500.5` en `500.50`, `9.994` en `9.99` ; jamais `-0.00`. Le résultat est celui de `kesh_core::types::format_two_decimals` pour **chaque** montant de l'AC (test de parité).
2. **Un montant, une valeur.** Chaque `InstdAmt` est arrondi une seule fois ; le même nombre est ajouté au `CtrlSum`.
3. **`CtrlSum` = Σ des montants émis.** Trois transactions à `0.0050` : trois `InstdAmt` `0.01` et `CtrlSum` `0.03`, au `GrpHdr` **et** au `PmtInf` (le test relit les deux).
4. **Somme relue dans le XML.** Pour un lot qui porte **plusieurs lignes à demi-centime** (au moins quatre, dont une entière, une au demi-centime pair et une au demi-centime impair), un test **extrait du XML** chaque `InstdAmt` et chaque `CtrlSum` (par un balayage de texte indépendant de `generate_pain001`), parse chaque valeur en `Decimal`, et vérifie `Σ InstdAmt == CtrlSum` (deux occurrences) **et** `NbOfTxs` = nombre d'`InstdAmt`.
5. **Les fichiers de référence ne changent pas.** `tests/fixtures/pain001_sample.xml` et `pain001_special_chars.xml` ne changent pas d'un octet (leurs montants sont déjà au centime) ; `golden_file_matches` et `pain001_special_chars` restent verts **sans régénération**. Si l'un rougit, la story s'arrête et le dit : c'est le signe d'un changement non voulu.
6. **Le manuel écrit la règle.** `docs/manual/fr/user-manual.tex` dit, au § « Paiements par fichier pain.001 » : chaque montant du fichier est arrondi **au centime, le demi-centime loin de zéro** (`10.005` s'écrit `10.01`), comme à l'écran ; le total de contrôle du fichier est la **somme des montants écrits** ; une facture d'avant la 0.17.0 à plus de deux décimales entre au fichier arrondie, et le règlement, lui, s'écrit au montant exact (renvoi à `sec:facture-fournisseur-sous-centime`). La phrase de `:2949-2951` (« le fichier en porte le montant arrondi au centime ») est précisée, non dupliquée ; la section `sec:facture-fournisseur-sous-centime` (`:2792-2830`) reçoit le même renvoi. Le **PDF n'est pas commité** (règle des fichiers communs) ; le prompt de la revue demande de **vérifier le manuel contre le code, PDF compris, aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) avant de greper.
7. **Notes de version** (§ *Note de version* ci-dessous) écrites dans la fiche, pour l'assemblage du `CHANGELOG`.
8. **La garde de l'arrondi suit.** `crates/kesh-api/tests/arrondi_centime_garde.rs` : l'entrée `("kesh-payment/src/pain001/mod.rs", 1)` et son commentaire (`:169-170`) sortent de la liste si `mod.rs` ne compte plus aucune précision fixe ; la mention de #1441 parmi les angles morts (`:26`) est retirée ou réécrite pour ne plus nommer #1441 ; `cargo nextest run -E 'binary(arrondi_centime_garde)'` est vert, et la **sonde positive** de la garde (un texte contenant `{:.2}` compte 1) reste verte.
9. **Intégration jusqu'à la base.** Un test de `crates/kesh-db/tests/payment_batches_repository.rs` crée un lot dont deux factures portent `100.0050` et `200.0050`, puis vérifie que `generate_pain001_xml` écrit `100.01`, `200.01` et `CtrlSum` `300.02` (la somme brute `300.0100` donnerait `300.01` : le test distingue les deux calculs). **Il bâtit les factures par la voie de la base (`make_invoice`), non par la route** : la saisie refuse désormais un montant sous le centime.
10. **Aucun autre montant du dépôt ne change.** `git diff --stat` ne montre ni `kesh-core`, ni `kesh-i18n`, ni `frontend/`, ni migration ; seuls `crates/kesh-payment/{Cargo.toml,src/pain001/mod.rs,tests/…}`, `Cargo.lock`, `crates/kesh-api/tests/arrondi_centime_garde.rs`, `crates/kesh-db/tests/payment_batches_repository.rs`, `docs/manual/fr/user-manual.tex`, la fiche et `sprint-status.yaml`.

## Tests à écrire, et la preuve du rouge

**Un test rouge par issue, écrit et vu rouge avant le correctif**, sur le code de `36ecc85b5`, dans `crates/kesh-payment/src/pain001/mod.rs` (`mod tests`) :

| Test | Issue | Rouge attendu avant correctif | Vert après |
|---|---|---|---|
| `un_montant_au_demi_centime_est_arrondi_loin_de_zero` | #1441 | `10.005` → `10.00` (au pair) au lieu de `10.01` ; `10.025` → `10.02` au lieu de `10.03` | chaque cas de l'AC 1 |
| `le_ctrlsum_somme_les_montants_emis` | #822 | trois `0.0050` : `CtrlSum` `0.02` (somme brute `0.0150` arrondie) contre trois `InstdAmt` — et **reste rouge avec le seul correctif de #1441** (`InstdAmt` `0.01` × 3, `CtrlSum` `0.02`), ce qui prouve que le test de #822 est distinct | `CtrlSum` `0.03` |
| `somme_des_instdamt_relue_dans_le_xml_egale_ctrlsum` | #822 / AC 4 | rouge sur un lot de quatre lignes à demi-centime (au pair et loin de zéro divergent) | vert |

Autres tests :
- **Parité avec l'écran** (AC 1) : chaque montant comparé à `kesh_core::types::format_two_decimals`, pour ne pas dériver si la règle de l'écran change.
- **Cas limites** : montant exact au centime inchangé ; `0.004` → `0.00` ; `9.995` → `10.00` ; un lot d'**un** montant à demi-centime ; **un lot de 500 lignes** à `0.0050` (le plafond de lot) : `CtrlSum` `5.00`, 500 `InstdAmt` `0.01`.
- **Intégration** (AC 9) : `generate_pain001_xml_arrondit_les_montants_a_quatre_decimales`, dans `crates/kesh-db/tests/payment_batches_repository.rs`.
- **Non-régression** : `golden_file_matches`, `pain001_special_chars`, `nb_and_ctrlsum_consistent_grphdr_and_pmtinf`, `generate_pain001_xml_is_well_formed`, `arrondi_centime_garde`.
- **E2E** : aucun parcours nouveau, le frontend n'est pas touché ; `frontend/tests/e2e/payment-batches.spec.ts` existe : il est rejoué dans l'E2E complet de clôture (une fois, au dernier commit de code), selon `docs/testing.md`.
- **Recette visuelle** : sans objet, aucun contrôle visible (le fichier n'est pas un écran). Le prompt de la revue le dit, afin que personne ne la cherche.

### Mutations à passer (prouver que les tests mordent)

Chacune, appliquée seule sur `mod.rs`, **fait rougir au moins un test nommé** ; le journal des mutations va au Dev Agent Record. Après restauration, **toucher le fichier** (`touch`) pour que cargo ne garde pas le binaire muté.

| Mutation | Test attendu rouge |
|---|---|
| M1 : remettre `round_dp(2)` dans `amt` | `un_montant_au_demi_centime_est_arrondi_loin_de_zero`, parité |
| M2 : `ctrl_sum` = `amt(Σ t.amount)` (la somme brute, l'état actuel) | `le_ctrlsum_somme_les_montants_emis`, `somme_des_instdamt_relue_dans_le_xml_egale_ctrlsum`, test d'intégration (AC 9) |
| M3 : arrondi par `RoundingStrategy::ToZero` (troncature) | le cas `10.015` → `10.02`, `9.995` → `10.00` |
| M4 : arrondi par `MidpointTowardZero` (le demi vers zéro) | le cas `10.005` → `10.01` |
| M5 : `CtrlSum` du `PmtInf` calculé sur la somme brute, celui du `GrpHdr` sur la somme arrondie | l'assertion des **deux** occurrences (AC 3) |
| M6 : `NbOfTxs` ≠ nombre d'`InstdAmt` (retirer une ligne du vecteur arrondi) | AC 4 |

## Tâches

1. **Branche et rouge.** (Déjà sur `story/75-1-pain001-arrondi`.) Écrire les trois tests rouges de `mod.rs`, les voir **rouges** sur `36ecc85b5` (sortie citée au Dev Agent Record), commiter « test rouge ». *(AC 1, 3, 4)*
2. **Correctif de `kesh-payment`.** Ajouter `kesh-core` ; arrondir une fois dans un `Vec<Decimal>` ; `write_tx` reçoit le montant arrondi ; `CtrlSum` somme le vecteur ; corriger le commentaire de `mod.rs:146` ; documenter `amt` (`///`). *(AC 1, 2, 3, 5)*
3. **Tests d'intégration et garde.** Test de `kesh-db` (AC 9) ; mise à jour de `arrondi_centime_garde.rs` (AC 8) ; relire les doc-comments voisins (`crates/kesh-db/src/repositories/payment_batches.rs:7`, `:880`) pour qu'aucun ne parle d'un arrondi au pair. *(AC 8, 9)*
4. **Mutations** M1 à M6 ; journal. Commiter.
5. **Manuel** (AC 6) et **notes de version** (AC 7) ; **grep de propagation** (voir ci-dessous).
6. **Gates** (ci-dessous), Dev Agent Record, statut `review`.

### Propagation post-patch — grep à faire

Sur tout le dépôt (code, tests, fiches, doc-comments, manuels `.tex`, **PDF aplatis**, `docs/api-external.md`, `website/`, `README.md`) : `round_dp(` dans `crates/kesh-payment` ; `#1441` ; `#822` ; `arrondi au pair` / `banker` / `au pair` ; `CtrlSum` ; `arrondi au centime` dans les manuels ; `\b1441\b` et `\b822\b`. Tout site qui décrit encore l'ancien comportement se corrige dans le même patch. Un grep vide sur un symptôme qu'on vient de corriger éveille le soupçon : citer la commande et le nombre de lignes lues.

## Gates

- **Ciblé entre deux passes** : `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ; `cargo nextest run -E 'binary(kesh_payment) | binary(pain001_special_chars) | binary(arrondi_centime_garde)'` (le nom exact du binaire de test de `src/` se lit avec `cargo nextest list -p kesh-payment`).
- **Exception `kesh-db`** : la story ajoute un test sous `crates/kesh-db/tests/` sans toucher ni migration, ni `post_restore.rs`, ni repository : **gate ciblé suffisant** en cours de boucle (`binary(payment_batches_repository)`).
- **Gate complet** (`scripts/gate-ci.sh`, base remise à zéro avant) au dernier commit de code, avant `done` et avant le push ; **E2E complet** une fois au dernier commit de code. Cargo.lock bougé (nouvelle dépendance interne) : `cargo build --workspace --all-targets` le régénère, `Cargo.lock` se commite avec la story.
- Le Dev Agent Record n'affirme que ce qui a tourné.
- **Pas de décompte écrit dans ce document** : les nombres de tests se recomptent depuis la source au moment de la clôture.

## Ressources de développement (worktree)

- **Port** du serveur de développement et de l'E2E de ce worktree : **3751** (`KESH_PORT=3751`, des deux côtés ; `KESH_TEST_MODE=true`, `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` : `docs/testing.md` § *Prérequis Playwright local*).
- **Bases** : `kesh_751` (développement et tests Rust) et `kesh_e2e_751` (E2E) ; créées par l'agent sur le serveur MariaDB de dev existant, **jamais** par `docker compose` depuis le worktree ; ni redémarrage ni recréation du conteneur (`docs/agents-orchestration.md` § 4). Les tests `#[sqlx::test]` créent leurs propres bases éphémères.
- Poids lourds sous `scripts/mem-guard.sh` et sous le verrou `flock <kesh-gate-logs>/.gate.lock`.
- **Écritures** : seulement sous `/home/gcorbaz/devel/kesh-75-1` et `kesh-gate-logs/` ; `~/kesh/` est en lecture seule ; commits à chaque étape et push de la seule branche `story/75-1-pain001-arrondi`.

## Modules touchés (cinq au plus)

Quatre : **(1)** `crates/kesh-payment` (code, `Cargo.toml`, tests) ; **(2)** `crates/kesh-api` (le seul fichier de test `arrondi_centime_garde.rs`) ; **(3)** `crates/kesh-db` (un test d'intégration, aucun code de production) ; **(4)** `docs/manual/fr`. **`kesh-core` est lu, non modifié** ; frontend, `kesh-i18n` et migrations non touchés. Sous la borne de cinq : pas de splitting.

## Note de version

*(Pour le `CHANGELOG` et les notes de la release ; sans numéro d'epic, sans migration.)*

> **Fichier de paiement pain.001 : montants arrondis au centime comme à l'écran, et total de contrôle exact.**
> Un montant à plus de deux décimales — une facture fournisseur enregistrée avant la version 0.17.0 — s'écrivait dans le fichier pain.001 arrondi « au pair » : `10.005` donnait `10.00`, un centime de moins que l'écran. Kesh l'arrondit désormais au centime supérieur à partir du demi-centime, comme partout : `10.005` donne `10.01`. Le total de contrôle (`CtrlSum`) est maintenant la somme des montants **écrits**, alors qu'il arrondissait la somme des montants bruts, ce qui pouvait différer d'un centime et faire refuser le lot par la banque. Aucune migration. **Un fichier déjà téléchargé n'est pas modifié** ; en télécharger de nouveau un lot non encore transmis peut changer un centime ; **un lot déjà transmis à la banque ne se rejoue pas**. Les écritures comptables ne changent pas. (#1441, #822)

## Dev Notes

- `Decimal::round_dp` est l'arrondi **au pair** ; la règle de Kesh est `RoundingStrategy::MidpointAwayFromZero`. Ne pas confondre `round_dp(2)` et `round_dp_with_strategy(2, MidpointAwayFromZero)` : c'est le défaut même de #1441.
- Le fichier se régénère à la demande (`payment_batches.rs:880`, `generate_pain001_xml`) : aucune donnée stockée ne change, aucun `.keshbackup` n'est concerné.
- Le Project Lead utilise pain.001 en production : **un défaut qui écrit faux se corrige dans les livres par une écriture** ; ici, le seul « faux » est un montant de fichier, rattrapé en retéléchargeant un lot non transmis. Aucun lot transmis n'est réécrit.
- Le prompt de la revue de code **nomme le manuel** (AC 6, PDF aplati), **déclare les axes exercés et non exercés**, et **interdit** les commandes qui écrivent (`scripts/prepare-release.sh` et tout script mutant). Il se versionne à côté de cette fiche (`75-1-pain001-arrondi-review-prompt-p1.md`).
- Revue : Review Iteration Rule (Sonnet ↔ Opus pour les passes complètes ; première passe jamais ciblée ni Haiku). La coupure du jeudi 2026-12-03 au soir borne le nombre de passes qu'on peut tenir : si la boucle n'est pas close, **la story sort de la release**, elle n'y entre pas à moitié.

## Dev Agent Record

*(À remplir par le développeur : sortie du rouge sur `36ecc85b5`, journal des mutations M1 à M6, gates réellement exécutés, décision D1 tenue ou repli déclaré.)*

## Change Log

- 2026-12-02 : fiche créée (`bmad-create-story`), statut `drafted` ; validation à venir.
