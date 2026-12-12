# 77-10a — prompt de la passe P3 ciblée (lentille unique)

Passe ciblée, contexte frais, modèle Haiku (P2 : Sonnet). Porte sur le seul commit de la dernière remédiation, `a65ce0c94` (LOW de la P2), diff aplati : `kesh-gate-logs/e77/77-10a/diff-p3-ciblee.patch`.

**Lentille : exactitude des phrases nouvelles contre le code et contre l'ancien texte.** Pour chaque ligne ajoutée ou modifiée du diff :
1. la règle qu'elle énonce est-elle vraie au code (frontend `frontend/src/lib/features/bank-import/`, backend `crates/kesh-import/`, `crates/kesh-api/src/routes/bank_import*`) ou à l'ancien texte de `origin/main` quand la règle n'a pas d'autre source ;
2. la phrase restreint-elle ou élargit-elle la règle (« Avec Auto-détection », « seule exception », « même avec un caractère spécial ») ;
3. le marqueur `% R…` et la ligne d'inventaire correspondante disent-ils la même chose.

Lecture seule : rien n'est écrit dans le dépôt, ni `cargo`, ni `make`, ni `scripts/prepare-release.sh`. Toute absence affirmée se vérifie par `grep -nF`.

Rapport : `kesh-gate-logs/e77/77-10a/revue-P3-ciblee.md` — décompte par sévérité, findings avec fichier:ligne et ligne lue, axes exercés et non exercés.
