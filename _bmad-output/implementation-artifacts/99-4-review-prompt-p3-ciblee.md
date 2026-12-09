# Prompt de la revue de code P3 ciblée — story 99-4 (#1984)

Passe **ciblée**, **modèle Haiku** (la P2 ciblée était Sonnet), contexte frais, sur **le seul commit** `d55f3fb6d` (remédiation par
l'orchestrateur des trois LOW de la P2). Diff aplati : `git show d55f3fb6d`. Aucun code de production n'y change : vérifie-le
(`git show --stat d55f3fb6d`).

## Lentille

1. `crates/kesh-api/tests/invoice_echeancier_e2e.rs`, fin de `list_invoices_payment_filter_is_readable_by_consultation` : l'assertion
   `GET /api/v1/users` → 403 avec le jeton Consultation prouve-t-elle que le rôle a changé (un Admin y aurait 200 : vérifie au code de la route
   ou de `rbac_e2e.rs`, `grep -nF "/api/v1/users"`) ?
2. `frontend/tests/e2e/invoices-paiement.spec.ts`, test AC14 : l'intitulé et le commentaire disent-ils exactement ce que mesure la sonde
   (seulement les `<label>`) ?
3. `docs/manual/fr/chapitres/utilisateur/facturation.tex`, R514 : chaque phrase fait-elle 25 mots au plus ? Dit-elle les deux sens et la
   sortie, conformément au code (`frontend/src/routes/(app)/invoices/+page.svelte`, options `disabled`) ?
4. La fiche (`_bmad-output/implementation-artifacts/99-4-factures-clients-filtre-paiement.md`, dernières lignes du Change Log) dit-elle ce que
   fait le commit, sans plus ?

## Interdits

Lecture seule : ni `git commit`, `add`, `checkout`, `stash`, `reset`, `push`, ni `sed -i`, redirection, fichier temporaire, `python3`, `cargo`,
`npm`, `npx`, `docker`, `make`, `curl`, `scripts/prepare-release.sh` ni autre script mutant. Aucune écriture GitHub. Aucun sous-agent.

## Livrable

Décompte **C / H / M / L**, chaque finding avec sévérité, fichier, ligne, extrait cité et correctif ; puis axes **exercés** et **non exercés**.
Un CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
