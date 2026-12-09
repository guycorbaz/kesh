# Prompt de la revue de code P2 ciblée — story 99-3 (#1584)

Passe **ciblée**, une seule lentille, **modèle Sonnet** (la P1 était Opus), **contexte frais**. Elle porte sur **le seul commit de la
remédiation** des huit LOW de la P1 : `875af3562` (`git show 875af3562`). La P1 a rendu 0/0/0/8 ; sa liste est au Change Log et au Dev Agent
Record de la fiche `_bmad-output/implementation-artifacts/99-3-factures-fournisseurs-statut-a-l-ecran.md`.

## Lentille : ce que la remédiation a pu casser ou mal tenir

1. **L2, le lien « Statuts par défaut »** (`+page.svelte`, `hrefWith`, gestion du clic) : le `href` garde `q`, `sort`, `order`, `limit` et
   omet `status`, `cancelled`, `offset` dans tous les cas (valeurs vides, caractères à encoder, virgules) ; le clic simple seul est intercepté
   (`button !== 0`, `ctrlKey`, `metaKey`, `shiftKey`, `altKey`) ; aucun double chargement ; les deux tests Vitest rougiraient sans le code.
2. **L8, le focus** : `fieldset tabindex="-1"` et `focus()` après la navigation (le lien disparaît) ; un `tabindex="-1"` sur un `fieldset`
   n'ajoute-t-il pas un arrêt de tabulation ou un contour visible inattendu ? Le test du focus prouve-t-il le focus après la navigation, ou
   seulement l'appel ?
3. **L1 et L3, les tests** : `paid.checked` après le clic forcé ; l'E2E d'AC8 qui part de `offset=50` avec une réponse simulée de 120
   factures : la simulation masque-t-elle un comportement réel (la page 2 vide, `offset` au-delà du total) ? Le test renommé dit-il ce qu'il
   prouve ?
4. **L4, le manuel** (R502, R506) : les phrases réécrites contre le code, en langage clair (25 mots au plus par phrase), sans redite.
5. **L5, les catalogues** : les quatre fichiers `messages.ftl` restent valides (Fluent : un commentaire `#` ne coupe pas une valeur
   multiligne ; aucune clé déplacée ni perdue), traductions « Standardauswahl », « Selezione predefinita », « Default selection » ; le
   manuel et les captures qui citeraient l'ancien libellé allemand, italien ou anglais (grep des quatre langues, `docs/`, E2E).
6. **L6 et L7, la fiche** : chiffres recomptés depuis la source (69 tests dans `supplier-invoices-list-page.test.ts`, 31 neufs depuis
   `d266a3142`), cases cochées conformes à ce qui a tourné.

## Interdits

Lecture seule : ni `git commit`, `add`, `merge`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree`, ni `sed -i`, redirection,
fichier temporaire, `python3`, `cargo`, `npm`, `npx`, `vitest`, `playwright`, `docker`, `make`, `curl`, `scripts/prepare-release.sh` ni autre
script mutant. Aucune écriture GitHub. Aucun sous-agent.

## Livrable

Décompte **C / H / M / L**, chaque finding avec sévérité, fichier, ligne, extrait cité et correctif proposé ; puis les axes **exercés** et
**non exercés**. Un « 0 finding » sans cette liste ne compte pas. Un CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF`.
