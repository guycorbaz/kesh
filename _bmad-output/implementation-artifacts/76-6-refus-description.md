# Story 76-6-refus-description : Le refus d'une description de compte bancaire nomme le caractère fautif (#763)

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validations P1 (Sonnet 5.5) et P2 (Opus 5.5) faites le 2026-12-02 ; passe P3 ciblée faite le 2026-12-02 (Sonnet 5.5) : 1 LOW corrigé, `ready-for-dev`. -->

## Story

En tant que **comptable qui saisit la description d'un compte bancaire**,
je veux que **le refus me dise où est le caractère fautif et lequel c'est** (position et point de code), et non seulement « caractère de contrôle ou de mise en page »,
afin de **retrouver à l'œil nu un caractère d'usage privé (U+F8FF) ou un caractère invisible que le message ne nommait pas, et que je ne peux plus enlever quand la description déjà enregistrée en porte un**.

- Issue : [#763](https://github.com/guycorbaz/kesh/issues/763) (P3, LOW de la revue de la Story 32-8b0, point 1). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Un texte de refus. Aucune migration, aucune règle métier changée** : le **prédicat** (`kesh_core::text::is_hidden_in_line`) et ses refus ne bougent pas ; seul le **message** change.
- Modules (deux) : `kesh-api` (`routes/bank_accounts.rs` et deux fichiers de test) ; documentation (`docs/manual/fr/user-manual.tex`).

## Constats relus au code (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `crates/kesh-api/src/routes/bank_accounts.rs:566-585`, `normalize_description` : le refus est `La description ne peut pas contenir de saut de ligne ni de caractère de contrôle ou de mise en page` (`:577`), **sans position ni point de code**. Le prédicat `is_forbidden_in_description` (`:551`) délègue à `kesh_core::text::is_hidden_in_line` (`crates/kesh-core/src/text.rs`, `is_hidden_in_line` = `Cc` ∪ `is_hidden_format` : `Cf`, `Co` (**usage privé : U+F8FF, le point de code d'usage privé le plus courant**), `Cn` (**non attribué**, Unicode postérieur à 17.0), plus deux listes écrites).
- **Un seul message, deux voies.** `normalize_description` est appelée par la validation commune des champs (`bank_accounts.rs:619`, création **et** modification) et par l'étape bancaire de l'assistant (`pub(crate)`, Story 34-1 : « un seul contrôle, un seul message »). **`update_bank_account` revalide la description du corps reçu** (`bank_accounts.rs:1891-1894`, `body.description` ; **ce n'est pas la valeur stockée** qui est jugée : un `PUT` qui l'omet l'efface, `docs/api-external.md:260`) : le formulaire d'édition **préremplit** la description enregistrée (`+page.svelte:682`) et la renvoie, donc un compte dont la description **déjà enregistrée** porte un tel caractère ne peut plus être modifié (IBAN compris) tant qu'on ne le retire pas (l'issue, B-L4). **Ce blocage n'est pas l'objet de cette story** (c'est une règle : on ne la change pas ici) ; le message nommé sert à **trouver** le caractère.
- **Trois endroits écrivent le message en toutes lettres** : `bank_accounts.rs:577` ; `crates/kesh-api/tests/bank_accounts_e2e.rs:2108` (boucle sur six saisies : `a\nb`, `Épar\ngne`, `a\u{2028}b`, `a\u{202E}b`, `a\tb`, `a\u{200B}b`) ; `crates/kesh-api/tests/onboarding_bank_account_e2e.rs:543` (`Ligne\nsuivante au milieu`). Les tests d'unité `description_refuse_par_categorie` (`bank_accounts.rs:2735-2750`, U+0600, U+F8FF, U+0378, U+115F, U+E0100) ne regardent que `is_err()`.
- **Le message n'est pas dans le catalogue i18n** (`AppError::Validation(String)` en dur, comme le message de longueur voisin) ; le **nom du compte du prestataire** (`bank_accounts.rs:742-747`) porte le même défaut de formulation (« ni saut de ligne ni caractère de contrôle ») mais **passe par `t()`** et un autre prédicat d'emploi : **hors périmètre** : **verdict de la validation P1 : une issue séparée (P4), non l'entrée dans la story.** Le code réellement partagé est le seul prédicat, déjà commun ; le gabarit du message, lui, ne l'est pas : le voisin est un message **traduit** (`t()`, clé `error-provider-account-hidden-char` à retoucher dans les **quatre** catalogues, garde de propriété i18n), nomme un champ différent (le compte du prestataire, trimé à 120 caractères) et a ses propres tests ; l'y mêler ferait sortir la story du module (catalogues i18n) et passer le message par des paramètres de traduction. Issue ouverte : **[#1831](https://github.com/guycorbaz/kesh/issues/1831)** (P4, « Compte de prestataire : le refus d'un caractère caché dans le nom du compte ne nomme pas le caractère »), relevée à la validation P2.
- **Le manuel ne décrit pas la règle** : `docs/manual/fr/user-manual.tex:248` et `:3225` disent « description optionnelle, 60 caractères au plus », **sans** dire que saut de ligne, tabulation, caractère de contrôle ou invisible sont refusés.

## Critères d'acceptation

- **AC1 — Le message nomme le caractère.** Le refus est un `400 VALIDATION_ERROR` dont le message dit **la position** (1-based, en caractères Unicode, **dans la description telle que reçue**, espaces de tête compris : c'est ce que voit l'utilisateur ; elle vaut donc **le nombre de caractères rognés en tête + le rang du caractère dans le texte rogné**, le prédicat ne jugeant **que le texte rogné** : `Épargne\n` et `\n Épargne` restent **acceptés**, comme avant) et **le point de code** du **premier** caractère fautif, au format `U+XXXX` (au moins quatre chiffres hexadécimaux majuscules). Forme proposée : `La description contient un caractère interdit à la position 7 (U+F8FF) : saut de ligne, tabulation, caractère de contrôle, invisible, de mise en page, d'usage privé ou non attribué.` (« invisible » ajouté à la validation P2 : le prédicat refuse aussi des caractères d'autres catégories, remplissages hangûl `Lo`, sélecteurs de variante `Mn`, `kesh-core/src/text.rs:91-104`, que les autres mots ne couvrent pas.)
  - **La position compte des caractères Unicode (points de code), non des signes visibles** (précisé à la validation P2) — comme la limite de 60 caractères (`trimmed.chars().count()`, `bank_accounts.rs:570`). Elle diffère de ce que l'œil compte quand un caractère invisible s'attache à un signe visible : `Épargne ❤️` porte U+2764 **puis** U+FE0F (sélecteur de variante, refusé, test `emojis_simples_admis_composes_refuses`) ; le message dit `position 10 (U+FE0F)` quand l'utilisateur voit neuf signes. Même décalage pour un accent décomposé (`E` + U+0301, texte collé en forme NFD) : U+0301 (`Mn`) n'est **pas** refusé (`is_hidden_format` ne nomme que U+034F parmi les marques combinantes), mais il compte pour un caractère et décale la position d'un caractère fautif qui le suit. Kesh ne compte pas en graphèmes (aucun changement de dépendance) ; **le manuel le dit** (§ Manuel).
  - **L'assistant rogne avant d'envoyer** (`onboarding/+page.svelte:495`, `bankDescription.trim() || null`) : à l'étape bancaire, la position se compte donc à partir du premier caractère non blanc du champ ; à *Comptes bancaires*, le champ part tel quel (`descriptionPayload`, `bank-accounts/+page.svelte:761-763`) et la position compte les blancs de tête. Angle mort assumé, sans changement d'écran ; l'écart entre `trim()` de JavaScript et `str::trim` de Rust (U+FEFF, U+0085) est déjà tracé en #992.
  - **L'ordre des refus ne bouge pas** : la longueur (`:570-574`) est jugée avant le caractère ; une description de plus de 60 caractères qui porte aussi un caractère interdit rend le refus de longueur, comme avant.
- **AC2 — Le premier, seulement.** Avec plusieurs caractères fautifs, le message nomme le **premier** (position la plus petite).
- **AC3 — Le prédicat inchangé.** Les six saisies du test E2E et les cinq catégories du test d'unité restent **refusées**, ni plus (`Épargne` et `Épargne 💻` passent comme avant), ni moins.
- **AC4 — Un message, un site.** Le texte se construit **dans `normalize_description`**, seul point d'appel des deux voies (création/modification et assistant) ; **aucune copie** du gabarit ailleurs (`git grep "caractère interdit à la position"` : un site de production).
- **AC5 — Le blocage de la modification n'est pas levé, et se retrouve.** Un compte dont la description enregistrée porte U+F8FF (posée par SQL **sur l'instance jetable**) est refusé à `PUT /bank-accounts/{id}` **dont le corps renvoie cette description** (le test la relit par `GET` puis la renvoie, comme le formulaire ; un corps qui l'omet l'efface et passe) avec le message de l'AC1, **position et U+F8FF compris** ; retirer le caractère rend la modification possible. Un test E2E le prouve.
- **AC6 — Le manuel.** Voir § Manuel.
- **AC7 — Notes de version.** « Le refus d'une description de compte bancaire contenant un caractère invisible ou de contrôle indique la position et le point de code Unicode de ce caractère (#763). »

## Tests rouges d'abord

1. **Unitaire** (`mod tests` de `bank_accounts.rs`) : `normalize_description(Some("Épargne \u{F8FF}"))` → `Err(AppError::Validation(m))` avec `m` contenant `position 9` (« Épargne » = 7 caractères, espace = 8, U+F8FF = 9) et `U+F8FF` ; la même avec une espace de tête (`"  a\u{200B}"`) → `position 4`, `U+200B` (position dans le texte **reçu**), et avec un **saut de ligne de tête** (`"\n a\u{200B}"`) → `position 4` (le `\n` de tête est rogné, non refusé) ; **non-régression** : `"\nÉpargne\n"` reste `Ok(Some("Épargne"))` (les caractères de bord que `trim` retire ne sont jamais nommés) ; écrire « É » en précomposé (U+00C9) dans les littéraux ; deux caractères fautifs → la plus petite position ; **points de code** : `"Épargne \u{2764}\u{FE0F}"` → `position 10`, `U+FE0F` (fige le comptage en caractères Unicode, non en signes visibles, validation P2) ; **caractère combinant** : `"E\u{0301}\u{200B}"` → `position 3`, `U+200B`, et `"E\u{0301}"` seul reste admis (validation P3) ; **ordre** : 61 caractères dont un U+200B → refus de **longueur**. **Rouge** sur le code actuel (message sans position).
2. **E2E** : les littéraux de `bank_accounts_e2e.rs:2108` et `onboarding_bank_account_e2e.rs:543` deviennent **le message exact** de chaque saisie (la boucle y met la position et le point de code attendus pour chacune des six saisies, par exemple `a\nb` → position 2, `U+000A` ; `a\tb` → `U+0009` ; `a\u{2028}b` → `U+2028`) : **rouge** d'abord, vert ensuite.
3. **E2E de l'AC5** : `PUT` d'un compte dont la description porte U+F8FF.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : position comptée à 0 → le test d'unité rougit.
- **M2** : position comptée sur la description **rognée** (`trimmed`) → le cas à espace de tête rougit.
- **M3** : le point de code écrit en décimal ou en minuscules → l'unitaire rougit.
- **M4** : le **dernier** caractère fautif au lieu du premier → le cas à deux caractères rougit.
- **M5** : retirer `is_hidden_format` du prédicat (ancien point 2 de l'issue : le test de la description d'un compte, **côté `kesh-api`**, doit être tué, non seulement ceux de `kesh-core`) → `description_refuse_par_categorie` et l'E2E rougissent. Le résultat se consigne.

## Manuel

`docs/manual/fr/user-manual.tex:248` (étape *Compte bancaire* de l'assistant) et `:3225` (§ des comptes bancaires) : ajouter que la description **ne peut pas contenir de saut de ligne, de tabulation ni de caractère invisible ou de contrôle**, et que **le refus indique la position et le code Unicode du caractère fautif** (un caractère d'usage privé ou un caractère collé d'un traitement de texte se retrouve ainsi) — la position se compte **en caractères, comme les 60 caractères de la limite** : un signe écrit en plusieurs caractères (un emoji suivi de son sélecteur de variante, refusé ; une lettre suivie de son accent collé séparément, admis) en compte un de plus que ce que l'œil voit ; dans l'assistant, elle part du premier caractère non blanc (§ AC1) ; le message est rédigé en français quelle que soit la langue de l'interface ; ajouter que le caractère se **retire** pour pouvoir modifier le compte, IBAN compris. **`docs/api-external.md:260`** (note ⁷, la description d'un compte) : ajouter la même règle et le refus nommé (`400 VALIDATION_ERROR`, position et `U+XXXX` du premier caractère fautif), et que les caractères de bord retirés par le rognage ne sont pas jugés (validation P1, M-2 : une règle visible s'écrit au manuel et au guide de l'API). Pas de manuel DE/IT/EN (README seulement). **Le PDF ne se commite pas** dans la branche ; les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Recette visuelle

Le message **s'affiche** à l'écran (il reste rédigé en français quelle que soit la langue de l'interface, comme le voisin du nom de banque) : états à capturer sur une base de démonstration (thème clair, `kesh-gate-logs/e76/76-6/`) : (1) le formulaire de compte bancaire avec une description collée contenant U+200B, refusée, **message affiché dans le dialogue** (`formError`, `bank-accounts/+page.svelte:867`, non sous le champ) ; (2) la modification d'un compte dont la description enregistrée porte U+F8FF, refusée avec le message ; (3) l'étape bancaire de l'assistant avec la même saisie — le message y paraît **dans une notification** (`toast.error(errorMessageOf(…))`, `onboarding/+page.svelte:500-502`), non dans un dialogue. Jointes au Dev Agent Record et au prompt de la revue.

## Notes de version

Voir AC7.

## Ressources

Worktree `/home/gcorbaz/devel/kesh-76-6`, branche `story/76-6-refus-description`, port **3766**, base `kesh_766`, base E2E `kesh_e2e_766`. Gate ciblé : fmt, clippy, `cargo nextest run -E 'binary(bank_accounts_e2e) | binary(onboarding_bank_account_e2e)'` et les tests d'unité de `kesh-api` (`bank_accounts`) ; gate complet au push ; E2E Playwright complète au dernier commit de code (recette visuelle comprise).

## Dev Notes

- Position : `trimmed.chars().position(is_forbidden_in_description)` sur le texte **rogné** (celui que le prédicat juge déjà), **plus** le nombre de caractères que `trim` a retirés en tête (`description.chars().count() - description.trim_start().chars().count()`), plus 1. ⚠️ **Ne pas** chercher sur la description brute : un `\n` ou `\t` de bord, rogné donc accepté aujourd'hui, deviendrait refusé, une règle changée (validation P1, M-1). Le point de code : `format!("U+{:04X}", c as u32)`.
- **Ne rien changer au prédicat** de `kesh-core`. Le point de code d'un caractère **non attribué** (Unicode postérieur à 17.0) s'affiche comme les autres ; le libellé « non attribué » du message couvre ce cas.
- Surveiller que l'écran affiche bien le message du serveur sous le champ (le front le relaie déjà : `bank-accounts` ; à constater à la recette visuelle).

## Validation P1

Passe P1, Sonnet 5.5, contexte frais, adversariale, le 2026-12-02. Base `2b6b1cb4e` sur `60cf50514`.

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW** (recomptés ; périmètre : cette passe).

- **M-1 (MEDIUM, remédié)** : la Dev Note prescrivait de chercher le caractère fautif **sur la description brute** (avant `trim`). Or `normalize_description` ne juge que le texte rogné (`bank_accounts.rs:567-575`) : `"Épargne\n"` est accepté (test `:2809`), `"\n Épargne"` aussi. Suivre la note aurait **refusé** ces saisies : une règle métier changée, contre « le prédicat ne bouge pas » et AC3. Remédié : position = caractères rognés en tête + rang dans le rogné ; tests de non-régression (`"\nÉpargne\n"` accepté, `"\n a\u{200B}"` → position 4) ; AC1 précisé.
- **M-2 (MEDIUM, remédié)** : la fiche ne portait pas la règle au guide de l'API (`docs/api-external.md:260`, note ⁷ de la description), alors que toute règle visible s'écrit au manuel et au guide. Ajouté au § Manuel.
- **L-1 (LOW, remédié)** : AC5 et le constat disaient que la description **stockée** est revalidée ; c'est celle du **corps** (le formulaire la préremplit et la renvoie ; un `PUT` qui l'omet l'efface). Constat et AC5 corrigés : le test renvoie la description relue.
- **L-2 (LOW, remédié)** : la recette visuelle disait « sous le champ » ; le message s'affiche dans le dialogue (`formError`). Corrigé.

**Vérifié au code, exact** : message `:577`, prédicat `:551`, `normalize_description` unique appelée par `validate_bank_input` (`:619`) et l'assistant (`onboarding`), trois sites de texte (`bank_accounts.rs:577`, `bank_accounts_e2e.rs:2108`, `onboarding_bank_account_e2e.rs:543`), un seul site hors `target`/`_bmad-output` ; tests d'unité `:2735-2750` ; manuel `:248` et `:3225` (60 caractères, sans la règle) ; le message n'est pas au catalogue ; mutations M1 à M5 : chacune a un test qui la tue (M2 tue la position sur le rogné ; le cas à saut de ligne de tête s'ajoute à lui).

**Voisin (`bank_accounts.rs:742-747`)** : **issue séparée (P4)**, [#1831](https://github.com/guycorbaz/kesh/issues/1831), motif au constat de la fiche (message traduit, quatre catalogues, autre champ ; le code partagé est déjà le prédicat).

**Axes exercés** : constats, AC, test rouge, mutations, sémantique du rognage, deux voies (CRUD et assistant), blocage de la modification, front (`formError`, préremplissage), manuel FR (`:248`, `:3225`), `docs/api-external.md`, périmètre du voisin, i18n. **Non exercés** : PDF du manuel (non commité) ; manuels DE/IT/EN (hors périmètre) ; rendu réel de l'écran (recette visuelle du développement) ; `kesh-core::text` (prédicat inchangé, non relu).

**Verdict** : des MEDIUM ont été rendus (remédiés dans la fiche) : la règle d'itération impose une **passe P2, Opus**. Statut **maintenu à `drafted`**.

## Validation P2

Passe P2, Opus 5.5, contexte frais, complète, le 2026-12-02. Base `323288510` (fiche, worktree à jour par `git pull --ff-only`). Reprise des axes non exercés de la P1.

**Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** (recomptés ; périmètre : cette passe).

- **M-P2-1 (MEDIUM, remédié)** : AC1 justifiait la position par « c'est ce que voit l'utilisateur ». Faux dès qu'un caractère invisible s'attache à un signe visible : la position compte des points de code (`chars()`, comme la limite de longueur, `bank_accounts.rs:570`), et le cas même que l'issue vise — un emoji composé, dont le sélecteur U+FE0F est refusé (test `emojis_simples_admis_composes_refuses`, `:2751-2755`) — rend une position que l'œil ne retrouve pas. Le manuel, écrit sur cette prémisse, aurait décrit une règle visible fausse. Remédié : AC1 dit l'unité (points de code), un test unitaire la fige (`"Épargne \u{2764}\u{FE0F}"` → position 10, U+FE0F), le § Manuel l'écrit.
- **L-P2-1 (LOW, remédié)** : la forme proposée du message omettait les invisibles d'autres catégories (remplissages hangûl, sélecteurs de variante, `kesh-core/src/text.rs:91-104`) ; « invisible » ajouté.
- **L-P2-2 (LOW, remédié)** : l'assistant rogne la description avant l'envoi (`onboarding/+page.svelte:495`) : la position y part du premier caractère non blanc ; et le message y paraît en notification, non dans un dialogue. AC1 et recette visuelle précisés ; l'écart `trim()` JS / Rust renvoyé à #992, déjà ouverte.
- **L-P2-3 (LOW, remédié)** : l'ordre longueur → caractère n'était pas dit ni testé ; AC1 et test unitaire (61 caractères dont U+200B → refus de longueur).

**Vérifié au code, exact** : **position sur le texte rogné sans changement de règle** — `normalize_description` (`bank_accounts.rs:566-585`) rogne par `str::trim`, puis juge le rogné ; la formule de la Dev Note (blancs de tête `chars().count() - trim_start().chars().count()` + rang dans le rogné + 1) ne fait que **nommer** le caractère que le prédicat refuse déjà : `trim` et `trim_start` retirent le même ensemble `White_Space`, et tout caractère interdit de bord qui est un blanc (`\n`, `\t`, U+2028, U+0085) est rogné, donc accepté comme avant ; aucun caractère non blanc ne peut précéder le premier caractère du rogné. Les deux voies passent par `normalize_description` (`validate_bank_input`, `:619` ; `update_bank_account` juge `body.description`, `:1891-1894`). Trois sites du texte actuel (`git grep`, `bank_accounts.rs:577`, `bank_accounts_e2e.rs:2108`, `onboarding_bank_account_e2e.rs:543`), aucun dans `frontend/` ni dans le manuel. **Quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) : aucune clé pour ce message (en dur, `AppError::Validation(String)`) ; seule la voisine `error-provider-account-hidden-char` (fr-CH `:1950`) et l'aide `bank-accounts-help-description` (« 60 caractères au plus », quatre locales) existent : non touchées, conformément au périmètre. **Affichage** : `errorMessageOf` rend le `message` de l'`ApiError` tel quel (`frontend/src/lib/shared/utils/error-message.ts:59-66`), dans `formError` (`bank-accounts/+page.svelte:867`, `:928` ; rendu `:1454-1455` et `:1714-1715`) et dans le toast de l'assistant (`onboarding/+page.svelte:500-502`). `docs/api-external.md:260` (note ⁷ : 60 caractères, `PUT` qui l'omet l'efface, rien sur les caractères refusés) : le § Manuel l'y ajoute. Manuel `user-manual.tex:248` et `:3225` ; **PDF** aplati (`pdftotext … | tr -s ' '`) : « description optionnelle, de 60 caractères au plus », conforme au `.tex` actuel, régénéré à la release. Issue voisine : **#1831** (lecture seule, `gh issue list --search`), reportée dans la fiche.

**Axes exercés** : position sur le texte rogné et invariance du prédicat ; unité de la position (points de code, graphèmes) ; ordre des refus ; deux voies serveur et deux écrans (dialogue, notification), rognage de l'assistant ; `docs/api-external.md:260` ; manuel FR, `.tex` et PDF, règle « toute règle visible au manuel » ; quatre locales ; `kesh-core::text` relu (non exercé en P1) ; mutations M1-M5 contre les tests ; issue voisine. **Non exercés** : manuels DE/IT/EN (hors périmètre, README seulement) ; rendu réel de l'écran (recette visuelle du développement) ; exécution d'un test (aucun code, consigne de la passe).

**Verdict** : un MEDIUM rendu (remédié dans la fiche) : la règle d'itération impose une **passe P3, Sonnet**. Statut **maintenu à `drafted`**.

## Validation P3

Passe P3, Sonnet 5.5, contexte frais, **ciblée** (une lentille : la position comptée en points de code, dite pareil à l'AC1, au test, au manuel et au message), sur le seul commit de remédiation de la P2 (`61b01b0fb`), le 2026-12-02.

**Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** (recomptés ; périmètre : cette passe).

- **L-P3-1 (LOW, remédié)** : le cas du caractère combinant n'était couvert qu'en prose. L'AC1 et le manuel le disaient « invisible accolé à un signe », alors que U+0301 n'est **pas** refusé (`kesh-core/src/text.rs:91-104` : seul U+034F est nommé parmi les marques combinantes) : il décale seulement la position d'un fautif qui le suit. Texte de l'AC1 et du manuel corrigés (« un signe écrit en plusieurs caractères », emoji + sélecteur refusé, lettre + accent admis) ; deux cas ajoutés au test n° 1 (`"E\u{0301}\u{200B}"` → position 3 ; `"E\u{0301}"` admis).

**Vérifié, sans contradiction** : `"Épargne \u{F8FF}"` → 9 (7 + espace + 1) ; `"Épargne \u{2764}\u{FE0F}"` → 10 (U+2764 `So` admis en 9, U+FE0F refusé en 10 ; l'œil compte neuf signes) ; la limite de 60 compte en `chars().count()` (`bank_accounts.rs:570`), comme la position ; le message proposé liste les « invisibles » ; l'AC1, le test n° 1, le § Manuel, la Dev Note (`chars().position` sur le rogné + blancs de tête) et le texte du message disent tous « caractères Unicode, points de code », sans graphèmes.

**Axes exercés** : unité de la position (AC1, test, manuel, message, Dev Note) ; emoji + U+FE0F ; accent décomposé ; arithmétique des positions des exemples ; prédicat relu (`text.rs`) ; test `emojis_simples_admis_composes_refuses` (`:2755`). **Non exercés** : exécution d'un test (aucun code) ; PDF (relu en P2, inchangé) ; manuels DE/IT/EN (hors périmètre) ; rendu réel de l'écran.

**Verdict** : aucun finding au-dessus de LOW ; LOW de texte corrigé, vérifié au `grep` ; boucle close. Statut **`ready-for-dev`**.

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
- 2026-12-02 : validation P1 (Sonnet 5.5) : 0/0/2/2, remédiée, passe P2 à lancer.
- 2026-12-02 : validation P2 (Opus 5.5) : 0/0/1/3, remédiée (position en points de code, rognage de l'assistant), issue voisine #1831 reportée, passe P3 à lancer.
- 2026-12-02 : validation P3 (Sonnet 5.5, ciblée) : 0/0/0/1, LOW corrigé (caractère combinant : admis, mais décale la position), boucle close, statut `ready-for-dev`.
- Tendance des passes : P1 0/0/2/2, P2 0/0/1/3, P3 0/0/0/1 ; modèles Sonnet, Opus, Sonnet.

## Dev Agent Record

Développement par Sonnet 5.5, le 2026-12-02. Branche `story/76-6-refus-description`.

- **Commits** : `7327891c2` (tests rouges : unitaire, E2E des six saisies et de l'assistant, E2E AC5 ; 4 rouges constatés), `9c91b35e2` (correctif dans `normalize_description`, manuel FR `user-manual.tex`, `docs/api-external.md` note 7).
- **Correctif** : position = blancs de tête retirés par `trim` + rang du premier caractère fautif dans le texte rogné + 1 ; point de code `U+{:04X}`. Prédicat de `kesh-core` et ordre des refus inchangés. Un site de production du gabarit (`git grep` : 1).
- **Gate ciblé** (`station-place`, `mem-guard`) : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ; nextest `kesh-api` (`bank_accounts_e2e`, `onboarding_bank_account_e2e`, tests d'unité `bank_accounts::tests`) et `kesh-core` : 510 passés, 0 échec. Gate complet et E2E Playwright complète : **non lancés** (à faire au push de PR).
- **Mutations** (Edit, rouge, restauration, `touch`) : M1 (`rognes + rang`, sans `+ 1`) rouge, position 8 au lieu de 9 ; M2 (blancs de tête non comptés) rouge, position 2 au lieu de 4 ; M3 (`{:04x}`) rouge, `U+f8ff` ; M4 (dernier fautif) rouge, position 5 au lieu de 3 ; M5 (`is_hidden_format` retiré de `is_hidden_in_line`) : 3 rouges, `description_refuse_par_categorie` et deux E2E de `bank_accounts_e2e`. Les restaurations de M1, M2 et M3 se sont faites par Edit ; celles de M4 et M5 par `git checkout` du fichier (identique au commit), suivies de `touch`.
- **Recette visuelle faite (2026-12-03)**, remédiation de M-2 : backend de la branche (`target/debug/kesh-api`, base jetable `kesh_766c`, port 3766) et frontend buildé, Chromium, thème clair, captures recadrées sur l'état. Script : `/home/gcorbaz/devel/kesh-gate-logs/e76/76-6/captures.mjs` ; journaux `cap-*.log`. Captures (`/home/gcorbaz/devel/kesh-gate-logs/e76/76-6/captures/`) :
  1. `1-creation-compte-refus-description-U200B.png` : dialogue de création, `formError` « …à la position 7 (U+200B) : … » ;
  2. `2-modification-compte-refus-description-UF8FF.png` : modification d'un compte « Épargne » + U+F8FF (posé en base), refus « …à la position 9 (U+F8FF) … » ;
  3. `3-assistant-notification-refus-description.png` : notification de l'assistant (position 7, U+200B) ; `3b-assistant-etape-bancaire-champ-description.png` : l'étape bancaire de l'assistant, formulaire.
- **Notes de version (AC7)** : « Le refus d'une description de compte bancaire contenant un caractère invisible ou de contrôle indique la position et le point de code Unicode de ce caractère (#763). »

## Change Log (développement)

- 2026-12-02 : développement terminé hors recette visuelle et E2E Playwright ; statut `review`.

- 2026-12-03 : revue de code P1 (Opus 5.5) : 0/0/2/5, remédiée en un lot. M-1 : le manuel (`:248`, `:3225`) et `docs/api-external.md` listent les cinq catégories refusées (contrôle, invisible, mise en page, usage privé, non attribué). M-2 : captures reprises en recette visuelle (voir `kesh-gate-logs/e76/76-6/captures/`) ; gate complet et E2E à la clôture. L-1 : cas `\u{3000}a\u{200B}` et `\u{00A0}a\u{200B}` (position 3), qui tue la mutation « octets au lieu de caractères ». L-2 : test `U+E0100` figé dans le message et « au moins quatre chiffres » dans `api-external.md`. L-3 : nom d'entreprise tiers retiré du manuel, de la fiche et de deux commentaires (`bank_accounts.rs`, `kesh-core/src/text.rs`). L-4 : phrases du manuel reformulées (IBAN, exemple « Épargne »), 25 mots au plus. L-5 : point final retiré du message, des deux E2E. Passe P2 (Sonnet) à lancer.
- 2026-12-03 : story close. Gate complet joué sur la station (à la place d'idefix, accord du Project Lead) sur `8dd567a33` : gate-ci 7287 passés, 0 échoué ; frontend vert (vitest 6485) ; E2E 622 passés, 7 échecs, tous de la KF-029.
