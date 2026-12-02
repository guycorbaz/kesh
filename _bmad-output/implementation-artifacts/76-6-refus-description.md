# Story 76-6-refus-description : Le refus d'une description de compte bancaire nomme le caractère fautif (#763)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation à venir. -->

## Story

En tant que **comptable qui saisit la description d'un compte bancaire**,
je veux que **le refus me dise où est le caractère fautif et lequel c'est** (position et point de code), et non seulement « caractère de contrôle ou de mise en page »,
afin de **retrouver à l'œil nu un logo Apple (U+F8FF) ou un caractère invisible que le message ne nommait pas, et que je ne peux plus enlever quand la description déjà enregistrée en porte un**.

- Issue : [#763](https://github.com/guycorbaz/kesh/issues/763) (P3, LOW de la revue de la Story 32-8b0, point 1). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Un texte de refus. Aucune migration, aucune règle métier changée** : le **prédicat** (`kesh_core::text::is_hidden_in_line`) et ses refus ne bougent pas ; seul le **message** change.
- Modules (deux) : `kesh-api` (`routes/bank_accounts.rs` et deux fichiers de test) ; documentation (`docs/manual/fr/user-manual.tex`).

## Constats relus au code (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `crates/kesh-api/src/routes/bank_accounts.rs:566-585`, `normalize_description` : le refus est `La description ne peut pas contenir de saut de ligne ni de caractère de contrôle ou de mise en page` (`:577`), **sans position ni point de code**. Le prédicat `is_forbidden_in_description` (`:551`) délègue à `kesh_core::text::is_hidden_in_line` (`crates/kesh-core/src/text.rs`, `is_hidden_in_line` = `Cc` ∪ `is_hidden_format` : `Cf`, `Co` (**usage privé : U+F8FF, le logo Apple**), `Cn` (**non attribué**, Unicode postérieur à 17.0), plus deux listes écrites).
- **Un seul message, deux voies.** `normalize_description` est appelée par la validation commune des champs (`bank_accounts.rs:619`, création **et** modification) et par l'étape bancaire de l'assistant (`pub(crate)`, Story 34-1 : « un seul contrôle, un seul message »). **`update_bank_account` revalide la description du corps reçu** (`bank_accounts.rs:1891-1894`, `body.description` ; **ce n'est pas la valeur stockée** qui est jugée : un `PUT` qui l'omet l'efface, `docs/api-external.md:260`) : le formulaire d'édition **préremplit** la description enregistrée (`+page.svelte:682`) et la renvoie, donc un compte dont la description **déjà enregistrée** porte un tel caractère ne peut plus être modifié (IBAN compris) tant qu'on ne le retire pas (l'issue, B-L4). **Ce blocage n'est pas l'objet de cette story** (c'est une règle : on ne la change pas ici) ; le message nommé sert à **trouver** le caractère.
- **Trois endroits écrivent le message en toutes lettres** : `bank_accounts.rs:577` ; `crates/kesh-api/tests/bank_accounts_e2e.rs:2108` (boucle sur six saisies : `a\nb`, `Épar\ngne`, `a\u{2028}b`, `a\u{202E}b`, `a\tb`, `a\u{200B}b`) ; `crates/kesh-api/tests/onboarding_bank_account_e2e.rs:543` (`Ligne\nsuivante au milieu`). Les tests d'unité `description_refuse_par_categorie` (`bank_accounts.rs:2735-2750`, U+0600, U+F8FF, U+0378, U+115F, U+E0100) ne regardent que `is_err()`.
- **Le message n'est pas dans le catalogue i18n** (`AppError::Validation(String)` en dur, comme le message de longueur voisin) ; le **nom du compte du prestataire** (`bank_accounts.rs:742-747`) porte le même défaut de formulation (« ni saut de ligne ni caractère de contrôle ») mais **passe par `t()`** et un autre prédicat d'emploi : **hors périmètre** : **verdict de la validation P1 : une issue séparée (P4), non l'entrée dans la story.** Le code réellement partagé est le seul prédicat, déjà commun ; le gabarit du message, lui, ne l'est pas : le voisin est un message **traduit** (`t()`, clé `error-provider-account-hidden-char` à retoucher dans les **quatre** catalogues, garde de propriété i18n), nomme un champ différent (le compte du prestataire, trimé à 120 caractères) et a ses propres tests ; l'y mêler ferait sortir la story du module (catalogues i18n) et passer le message par des paramètres de traduction. L'orchestrateur ouvre l'issue (P4) avec ce motif.
- **Le manuel ne décrit pas la règle** : `docs/manual/fr/user-manual.tex:248` et `:3225` disent « description optionnelle, 60 caractères au plus », **sans** dire que saut de ligne, tabulation, caractère de contrôle ou invisible sont refusés.

## Critères d'acceptation

- **AC1 — Le message nomme le caractère.** Le refus est un `400 VALIDATION_ERROR` dont le message dit **la position** (1-based, en caractères Unicode, **dans la description telle que reçue**, espaces de tête compris : c'est ce que voit l'utilisateur ; elle vaut donc **le nombre de caractères rognés en tête + le rang du caractère dans le texte rogné**, le prédicat ne jugeant **que le texte rogné** : `Épargne\n` et `\n Épargne` restent **acceptés**, comme avant) et **le point de code** du **premier** caractère fautif, au format `U+XXXX` (au moins quatre chiffres hexadécimaux majuscules). Forme proposée : `La description contient un caractère interdit à la position 7 (U+F8FF) : saut de ligne, tabulation, caractère de contrôle, de mise en page, d'usage privé ou non attribué.`
- **AC2 — Le premier, seulement.** Avec plusieurs caractères fautifs, le message nomme le **premier** (position la plus petite).
- **AC3 — Le prédicat inchangé.** Les six saisies du test E2E et les cinq catégories du test d'unité restent **refusées**, ni plus (`Épargne` et `Épargne 💻` passent comme avant), ni moins.
- **AC4 — Un message, un site.** Le texte se construit **dans `normalize_description`**, seul point d'appel des deux voies (création/modification et assistant) ; **aucune copie** du gabarit ailleurs (`git grep "caractère interdit à la position"` : un site de production).
- **AC5 — Le blocage de la modification n'est pas levé, et se retrouve.** Un compte dont la description enregistrée porte U+F8FF (posée par SQL **sur l'instance jetable**) est refusé à `PUT /bank-accounts/{id}` **dont le corps renvoie cette description** (le test la relit par `GET` puis la renvoie, comme le formulaire ; un corps qui l'omet l'efface et passe) avec le message de l'AC1, **position et U+F8FF compris** ; retirer le caractère rend la modification possible. Un test E2E le prouve.
- **AC6 — Le manuel.** Voir § Manuel.
- **AC7 — Notes de version.** « Le refus d'une description de compte bancaire contenant un caractère invisible ou de contrôle indique la position et le point de code Unicode de ce caractère (#763). »

## Tests rouges d'abord

1. **Unitaire** (`mod tests` de `bank_accounts.rs`) : `normalize_description(Some("Épargne \u{F8FF}"))` → `Err(AppError::Validation(m))` avec `m` contenant `position 9` (« Épargne » = 7 caractères, espace = 8, U+F8FF = 9) et `U+F8FF` ; la même avec une espace de tête (`"  a\u{200B}"`) → `position 4`, `U+200B` (position dans le texte **reçu**), et avec un **saut de ligne de tête** (`"\n a\u{200B}"`) → `position 4` (le `\n` de tête est rogné, non refusé) ; **non-régression** : `"\nÉpargne\n"` reste `Ok(Some("Épargne"))` (les caractères de bord que `trim` retire ne sont jamais nommés) ; écrire « É » en précomposé (U+00C9) dans les littéraux ; deux caractères fautifs → la plus petite position. **Rouge** sur le code actuel (message sans position).
2. **E2E** : les littéraux de `bank_accounts_e2e.rs:2108` et `onboarding_bank_account_e2e.rs:543` deviennent **le message exact** de chaque saisie (la boucle y met la position et le point de code attendus pour chacune des six saisies, par exemple `a\nb` → position 2, `U+000A` ; `a\tb` → `U+0009` ; `a\u{2028}b` → `U+2028`) : **rouge** d'abord, vert ensuite.
3. **E2E de l'AC5** : `PUT` d'un compte dont la description porte U+F8FF.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : position comptée à 0 → le test d'unité rougit.
- **M2** : position comptée sur la description **rognée** (`trimmed`) → le cas à espace de tête rougit.
- **M3** : le point de code écrit en décimal ou en minuscules → l'unitaire rougit.
- **M4** : le **dernier** caractère fautif au lieu du premier → le cas à deux caractères rougit.
- **M5** : retirer `is_hidden_format` du prédicat (ancien point 2 de l'issue : le test de la description d'un compte, **côté `kesh-api`**, doit être tué, non seulement ceux de `kesh-core`) → `description_refuse_par_categorie` et l'E2E rougissent. Le résultat se consigne.

## Manuel

`docs/manual/fr/user-manual.tex:248` (étape *Compte bancaire* de l'assistant) et `:3225` (§ des comptes bancaires) : ajouter que la description **ne peut pas contenir de saut de ligne, de tabulation ni de caractère invisible ou de contrôle**, et que **le refus indique la position et le code Unicode du caractère fautif** (un logo Apple ou un caractère collé d'un traitement de texte se retrouve ainsi) ; ajouter que le caractère se **retire** pour pouvoir modifier le compte, IBAN compris. **`docs/api-external.md:260`** (note ⁷, la description d'un compte) : ajouter la même règle et le refus nommé (`400 VALIDATION_ERROR`, position et `U+XXXX` du premier caractère fautif), et que les caractères de bord retirés par le rognage ne sont pas jugés (validation P1, M-2 : une règle visible s'écrit au manuel et au guide de l'API). Pas de manuel DE/IT/EN (README seulement). **Le PDF ne se commite pas** dans la branche ; les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Recette visuelle

Le message **s'affiche** à l'écran (il reste rédigé en français quelle que soit la langue de l'interface, comme le voisin du nom de banque) : états à capturer sur une base de démonstration (thème clair, `kesh-gate-logs/e76/76-6/`) : (1) le formulaire de compte bancaire avec une description collée contenant U+200B, refusée, **message affiché dans le dialogue** (`formError`, `bank-accounts/+page.svelte:867`, non sous le champ) ; (2) la modification d'un compte dont la description enregistrée porte U+F8FF, refusée avec le message ; (3) l'étape bancaire de l'assistant avec la même saisie. Jointes au Dev Agent Record et au prompt de la revue.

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

**Voisin (`bank_accounts.rs:742-747`)** : **issue séparée (P4)**, motif au constat de la fiche (message traduit, quatre catalogues, autre champ ; le code partagé est déjà le prédicat).

**Axes exercés** : constats, AC, test rouge, mutations, sémantique du rognage, deux voies (CRUD et assistant), blocage de la modification, front (`formError`, préremplissage), manuel FR (`:248`, `:3225`), `docs/api-external.md`, périmètre du voisin, i18n. **Non exercés** : PDF du manuel (non commité) ; manuels DE/IT/EN (hors périmètre) ; rendu réel de l'écran (recette visuelle du développement) ; `kesh-core::text` (prédicat inchangé, non relu).

**Verdict** : des MEDIUM ont été rendus (remédiés dans la fiche) : la règle d'itération impose une **passe P2, Opus**. Statut **maintenu à `drafted`**.

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
- 2026-12-02 : validation P1 (Sonnet 5.5) : 0/0/2/2, remédiée, passe P2 à lancer.
