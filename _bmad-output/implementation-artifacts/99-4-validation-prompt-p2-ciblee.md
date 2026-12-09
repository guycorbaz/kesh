# Prompt — passe ciblée (Haiku) sur la remédiation de la validation P1 de la fiche `99-4-factures-clients-filtre-paiement` (#1984)

Tu relis, **en lecture seule**, **le seul commit de remédiation** de la fiche `_bmad-output/implementation-artifacts/99-4-factures-clients-filtre-paiement.md` (dernier commit de la branche `story/99-4-factures-clients-filtre-paiement`, worktree `kesh-99-4` ; `git show HEAD`). Modèle : Haiku. Contexte frais. Une seule lentille : **chaque correction est-elle exacte au code et cohérente dans toute la fiche ?** Langue : français.

Les sept corrections (Change Log, entrée « Validation P1 (Opus) ») : L1 garde i18n `i18n-repli-divergent-actif.test.ts` ; L2 AC4 vide sans précédent ; L3 `services_rollout.rs` (`ac324b_d_e_f_la_liste_des_factures_par_la_route`, `ac324b_a_les_refus_de_la_liste_et_de_l_echeancier`) et doc-comment de `lister` (`crates/kesh-api/src/services/factures.rs:249-250`, « cinq refus » à six) ; L4 mention en ligne dans `docs/api-external.md` (`:671`) ; L5 Q2 en confirmation et R515 « Brouillon ou Annulée » ; L6 angle mort du lien suivi depuis la page ; L7 fiche validée sur la 98-4 non fusionnée.

## Interdits

Aucun fichier écrit : le rapport se rend dans ta réponse. Ni `cargo`, `npm`/`npx`, `make`, aucun `scripts/*` (dont `scripts/prepare-release.sh`), ni `docker`, `sqlx`, ni `git commit|checkout|stash|restore|reset|push|merge|rebase|worktree`, ni `gh` en écriture, ni `sed -i`, `tee`, ni `>` ou `>>` vers un fichier du dépôt. Rien dans `~/kesh/`. Permis : `git show|diff|log|grep`, `grep -nF`, `sed -n`, `cat`. Pas de sous-agent.

## À vérifier

1. Pour chaque correction, **lire la prémisse au code** (`grep -nF`) : le fichier de test `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` existe et porte bien la règle citée ; les deux tests de `services_rollout.rs` existent sous ces noms ; `factures.rs:249-250` dit bien « cinq refus » ; `docs/api-external.md:671` porte bien la forme « (Depuis la v0.2x.y, #… ; ajout, aucun contrat existant ne change.) ».
2. **Propagation** : grep de chaque symptôme corrigé sur la fiche entière (`i18n-un-repli-par-cle`, « même repli », « cinq refus », « annexe », « comme pour `?paused=` », « Brouillon et un paiement », « trois questions ») : aucun site ancien ne subsiste, aucune contradiction (Q2 « confirmation » vs résumé « trois questions », Constat, AC15, T3).
3. Le Change Log dit-il vrai (sept LOW, sévérités, correctifs) ? Aucun chemin de la station (`/home/…`) ni mot-clé de fermeture introduit.

Pour chaque finding : sévérité, preuve (`chemin:ligne`), remède minimal. **Termine par les axes exercés et non exercés** ; un « 0 finding » sans cette liste ne compte pas.
