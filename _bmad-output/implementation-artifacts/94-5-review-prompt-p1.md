# Prompt — revue de code P1 de la story 94-5, passe complète

Passe complète, contexte frais, en français, sur `git diff cb1fed9eb..6216cae05` (branche `story/94-5-crates-dette-et-gardes`). Fiche : `94-5-crates-dette-et-gardes.md`. Dix issues : #571, #829, #1099, #1100, #1105, #1452, #1524, #1533, #1760, #1927.

Trois lectures successives : le diff seul, sans la fiche (défauts, régressions) ; les cas limites de chaque branche changée ; la fiche, critère par critère.

## Axes, chacun à déclarer exercé ou non exercé

1. **Copies de production réunies** (#571, #829, #1100, #1524, #1533) : le comportement est-il identique avant et après, refus, codes d'erreur, ordre des gardes, verrous, audit et isolation par société compris ? Un site oublié reste-t-il sur l'ancienne copie ?
2. **Révocation des clés** (#1524, `TableCle`) : le nom de table vient-il d'un ensemble clos, jamais d'une entrée ? Les deux tables gardent-elles chacune leurs effets ?
3. **Gardes** (#1099, #1105, #1452, #1760) : chaque garde a-t-elle rougi sur une faute réelle ? Que laisse-t-elle passer (sites non résolus) ? `PLANCHER_APPELS_DE_REJEU` vaut 70 pour 77 appels vus : la valeur tient-elle son rôle d'anti-muet ? D9 et D10 n'ont que des sondes, sans mutation de production : est-ce suffisant ?
4. **Témoin déplacé** : `mcp_prompts_lexical::versions_jamais_reecrites` cherche désormais le SQL dans `revocation_cle.rs` ; la garde protège-t-elle encore ce que son nom annonce ?
5. **Textes du rappel de niveau 3** (#1927) : quatre langues, conformes au texte arrêté par Guy ; aucun effet sur un modèle que l'utilisateur a modifié.
6. **Manuel** (`docs/manual/fr/chapitres/`) contre le code : chaque règle visible y figure et dit vrai ; les emplois restants de « mise en demeure » sont-ils justes ? PDF aplatis par `pdftotext f - | tr '\n' ' ' | tr -s ' '` ; ils ne se régénèrent qu'à la release.
7. **Propagation** : grep des symptômes corrigés sur tout le dépôt (code, doc-comments, tests, quatre locales, `docs/`).
8. **Fiche** : décomptes, tâches cochées, File List et Notes de version exactes. Les captures de la recette visuelle sont prises à part : axe à déclarer non exercé.

## Interdits

Lecture seule : aucun fichier écrit sauf le rapport `kesh-gate-logs/e94/94-5/revue-P1.md` ; aucun `git` qui écrit, `gh` d'écriture, `cargo`, `npm`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence cite une sortie `grep -nF` ou `sed -n`.

## Réponse

Moins de 40 lignes : décompte C/H/M/L, findings avec preuve, conséquence et correctif, axes exercés ou non.
