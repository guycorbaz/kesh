# 101-9b — prompt de la validation P2 (passe complète, Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/101-9-ecart-facture-seule, partie de epic/101-corrections-0270). Fiche : `_bmad-output/implementation-artifacts/101-9b-ecart-facture-seule.md` (lis-la en entier ; la fiche sœur `101-9a-seuil-ecart-reglable.md` et l'ancienne `101-9-ecart-facture-seule.md` pour le contexte). Lis d'abord `CLAUDE.md` en entier (§ Qualité du code, § Migration breaking policy, § Review Iteration Rule, « Toute règle visible s'écrit au manuel »).

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni test, ni `npm`, ni `cargo`, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

Décisions de Guy qui font foi (2026-12-11) : seuil réglable par l'administrateur seul, de 0 à 1 CHF, 0,05 par défaut ; un changement n'agit que sur les écritures futures, jamais sur les passées ; release v0.27.0 (migration).

Décisions de Guy du 2026-12-11 qui font foi : compte proposé au-delà du seuil — client qui paie moins : pertes sur créances ; client qui paie plus : frais de rappel seulement si la facture en porte ; fournisseur payé plus : frais bancaires ; fournisseur payé moins : rien ; sous le seuil : arrondi. Cliquer « Enregistrer » vaut acceptation du compte proposé (« Compte proposé par Kesh ; vous pouvez le changer »). Liste des propositions : une ligne à écart porte une marque d'avertissement ; on valide d'un coup les lignes sans marque, puis on traite chaque ligne marquée, qui perd sa marque et se valide comme les autres. Le serveur ne lit jamais le seuil (invariant). Les points marqués « reco. » sont des recommandations de l'orchestrateur, révisables.

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Prémisses au code** : chemins, lignes, routes, types (`invoice_group`, `supplier_invoice_group`), composants ; `GET …/group-candidates` donne-t-il les frais de rappel et le plafond d'une facture proposée sans champ d'API neuf (T0) ? (sortie `grep -nF` copiée).
2. **Correctif P1** : la facture seule se règle avec un écart sans perdre ni fausser d'écriture ; écritures générées justes (débit, crédit, comptes, montants, TVA) pour chaque sens et chaque partie (client, fournisseur).
3. **Appariement** : rien n'est créé ni tranché d'office (« un appariement automatique propose, il ne crée jamais ») ; une ligne marquée cochée est refusée avec sa raison, jamais retirée en silence ; § Pattern batch — FailedProposal per-proposal respecté.
4. **Contrat de l'API** : inchangé, ou changement annoncé et classé (§ Versions de l'API).
5. **Tests et mutations** : chaque AC a un test qui rougirait sans lui ; aucun test vrai par construction.
6. **Manuel** : chaque règle visible a sa tâche au manuel ; marqueurs R1220 à R1228, R1234, R1237 à R1240 libres (`git grep "% R12"` sur toutes les branches `origin/epic/*` et `origin/story/*`).
7. **i18n** : clés neuves dans les quatre locales, `sitesTotal`.
8. **Découpage et dépendance** : quatre modules, dépendance à la 9a exacte ; la partie « liste des propositions » serait-elle mieux dans une 9c ?

## Complément de la passe 2

Décisions Q-e à Q-i (2026-12-11), qui remplacent celles ci-dessus là où elles diffèrent : client qui paie moins au-delà du seuil → paiement (`accept` type `invoice`) puis « Solder le reste » (`write-off` `bad_debt`, TVA corrigée), un seul clic ; client qui paie plus → aucun compte proposé, ligne d'écriture sur un compte choisi par l'utilisateur, le manuel nomme un passif du plan PME officiel (2030) ; la liste des propositions est sortie en 101-9c. Axe supplémentaire : **atomicité** de l'enchaînement à deux transactions (échec du second appel, version de la facture, double clic, droits). Le rapport de la P1 (`validation-P1-9b.md`) se lit APRÈS ta propre lecture.
