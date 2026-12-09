# Prompt de la revue de code P1 — story 99-4 (filtre de paiement des factures clients, #1984)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais**. Le développement (Sonnet 5.5) a livré sur la branche
`story/99-4-factures-clients-filtre-paiement`, qui a d'abord fusionné la 98-4 (tableau commun) en `16838c243`. Modules : `kesh-api`
(route et service de `GET /api/v1/invoices`), catalogues, frontend `features/invoices` et la page des factures, manuel, `docs/api-external.md`.
**Ni migration, ni `kesh-db`, ni schéma MCP** ; un paramètre de requête **facultatif** ajouté (`paymentStatus`), donc sans rupture.

## Mission

Relis en relecteur adversarial ce que la **story seule** ajoute :

```sh
git diff 16838c243...HEAD -- . ':(exclude)_bmad-output'
git log --oneline 16838c243..HEAD
```

Commits : `aaccb5e3b` (API, service, écran, i18n, tests ; **dernier commit de code de production** — vérifie-le), `dd2b073c8` (compteur),
`b23ae5d9c` (manuel, api-external, E2E, recette visuelle, fiche). Les tests ne sont pas commités rouges séparément (écart déclaré) : juge la
preuve qu'ils rougiraient, à partir des mutations M1 à M13 du Dev Agent Record.

Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Versions de l'API*, § *Les cas rares s'écrivent, ils ne se codent pas*, § *Priorités des
défauts*, § *Recette visuelle*, § *Toute règle visible s'écrit au manuel*), puis la fiche
`_bmad-output/implementation-artifacts/99-4-factures-clients-filtre-paiement.md` en entier (comportement voulu, AC, angles morts, réponses
de Guy Q1 à Q3 au Change Log, Dev Agent Record).

## Captures (à ouvrir)

`/home/gcorbaz/devel/kesh-gate-logs/s99-4/avant-apres.html` et ses images (avant et après en fr et de, après en it et en). Les listes
déroulées sont rendues par `size=4` : dis si une capture trompe sur l'écran réel.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC** : la ligne de code et le test qui tiennent chacun ; un AC sans test qui rougirait est un finding. Vérifie au code les
   mutations M1 à M13 (M6, M7, M8, M12 côté Rust) et l'équivalence déclarée de M3.
2. **Le serveur** : parsing de `paymentStatus` (valeurs `all|unpaid|overdue|paid`, casse, vide, répétée, inconnue → 400 et son corps) ;
   **cohérence exacte du filtre avec l'échéancier** (même définition d'« impayée », « en retard » — date du jour suisse, la nuit comprise
   (`jour_suisse_nuit_e2e`) —, « payée », factures partiellement payées, avoirs, factures annulées) ; combinaison avec `status`, la recherche,
   le tri, la pagination et le total (`total` compte-t-il après filtre ?) ; refus `status` = draft|cancelled avec paiement ≠ `all` (400
   `VALIDATION_ERROR`, clé FTL des quatre langues) ; les clés d'API (en lecture) et les rôles ; aucune requête N+1 ni perte d'index évidente.
   Le comportement sans le paramètre est-il **identique** à avant (aucune rupture) ?
3. **Le contrat documenté** : `docs/api-external.md` dit-il exactement ce que fait le code (valeurs, défaut, refus, codes) ? La liste des
   routes ou une garde (`textes_coherents`, guide de l'API) devait-elle changer ailleurs ?
4. **L'écran** : `invoice-list-filters.ts`, la page : écriture dans l'adresse dans les deux branches de `syncUrl`, lecture d'un lien
   incohérent (le paiement l'emporte, Q1), options grisées de façon croisée, remise de `offset` à 0, conservation des autres paramètres,
   courses (changement rapide, retour arrière, rechargement), `data-testid="invoice-empty-list"` ajouté (écart déclaré).
5. **i18n** : libellés DE, IT, EN (« Zahlung », « Pagamento », « Payment ») et les quatre options reprises de l'échéancier (Q2) ; les cinq
   clés dans `REPLIS_A_SITE_UNIQUE` (114, commentaire corrigé aux deux sites) ; `sitesTotal` 4340 recompté depuis la source ;
   `lint-i18n-ownership`.
6. **Le manuel** : R459 mise à jour et R510 à R517 (`facturation.tex`) contre le code, règle par règle ; une règle visible absente ;
   numéros libres sur toutes les branches (`git grep -I "% R51[0-9]" $(git for-each-ref --format='%(refname)' refs/heads refs/remotes)` —
   attention, la 99-3 prend R500 à R506) ; une phrase devenue fausse ailleurs, **dans les deux manuels français et les trois autres langues,
   PDF compris, aplatis avant de greper** : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` (sortie standard
   seulement). Aucun PDF dans le diff.
7. **Tests et E2E** : `invoice_echeancier_e2e.rs`, `jour_suisse_nuit_e2e.rs`, `services_rollout.rs`, les tests Vitest, `invoices-paiement.spec.ts`
   (8 tests) et `invoices-settle-version.spec.ts` réécrit : sonde positive avant chaque assertion d'absence ; dépendance à l'heure ou à l'état
   de la base ; un test réécrit qui prouverait moins qu'avant.
8. **Propagation** : grep de `paymentStatus`, `payment_status`, `invoice-payment-filter`, `invoice-empty-list` sur tout le dépôt (code, MCP,
   tests, E2E, manuels, `docs/`) ; aucun chemin de la station ni donnée réelle dans un fichier versionné (`grep -rn "/home/" <fichiers du diff>`).
9. **Chiffres du Dev Agent Record** recomptés depuis la source, avec leur périmètre.

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree` ; pas de `sed -i`,
  de redirection (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `vitest`, `playwright`, `docker`,
  `make`, `curl` ; pas de `scripts/prepare-release.sh` ni d'autre script mutant ; `pdftotext` vers la sortie standard seulement.
- Aucune écriture sur GitHub (`gh` en lecture seule). Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le correctif proposé ;
puis la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe. Un finding CRITICAL ou HIGH
qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté. Un cas rare qui ne fausse ni les comptes ni les données s'écrit, il ne
se code pas. Les LOW hors périmètre (autre module) se listent à part.
