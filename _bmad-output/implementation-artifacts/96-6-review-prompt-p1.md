# Prompt — revue de code P1 de la story 96-6, passe complète

Revue de code adversariale (`bmad-code-review`), passe complète, **Opus**, contexte frais, en français, de la story 96-6 (#1959, P2) : un administrateur ajoute, corrige ou efface le numéro IDE de la société dans *Paramètres → Organisation*, avec le contrôle de l'assistant.

## À lire

Worktree `kesh-96-6`, branche `story/96-6-ide-de-la-societe`. Diff : `git diff 2c09ce5b0..HEAD` (la fiche et ses trois validations sont avant `2c09ce5b0`). Fiche `96-6-ide-de-la-societe.md` (§ Dev Agent Record : écarts, mutations, captures). Règles : `CLAUDE.md`, `docs/agents-orchestration.md`. Journaux et captures : `kesh-gate-logs/s96-6/`.

Décisions de Guy du 2026-12-08 : l'IDE est facultatif ; l'effacement est permis ; la clé `ideNumber` est exigée dans le corps (`null` ou vide efface, absente est refusée). Décision de l'orchestrateur : l'écran est un cinquième bloc de la page, sans composant, ni props, ni `$effect`.

## Axes, chacun à déclarer exercé ou non exercé

1. Données et pièces : la route ne change que `ide_number` ; un PDF figé garde ses octets ; une clé absente n'efface jamais ; le verrou optimiste, le no-op (KF-004) et l'audit (`{before, after}`, `null` jamais confondu avec absent) ; la forme se juge avant la lecture de la société.
2. Droits : Administrateur en session seul ; clé d'API refusée (`require_not_pat`) ; Comptable et Consultation 403 ; les registres (`admin_pat_denied_e2e`, `audit_route_registry`, `audit_acteur_garde`) et leurs compteurs, tous recomptés depuis la source, y compris ceux que la fiche ne nommait pas (`sans_ecriture`, répartition `(15, 45)`).
3. DRY : `normalize_company_ide` partagé avec l'assistant sans changer son comportement (vide ou blanc donne `None`, messages et ordre inchangés) ; aucune copie du contrôle.
4. Écran : le cinquième bloc est-il « exactement comme celui du nom » aux neuf sites de la fiche (imports, champs, `syncOpenBlocks`, état, ouverture et fermeture, enregistrement, `companyBlocksDirty`, balisage, commentaires) ? Aucun contrôle de forme local, aucun `maxlength`, saisie rognée, `null` si vide ; conflit 409 avec la valeur montrée ; pas de conflit parasite dans les deux sens ; lecture seule pendant l'envoi ; garde de navigation ; « - » seul jamais un effacement ni un « déjà enregistré » (`normalizeIde`). Y a-t-il un site que `syncOpenBlocks` ou la garde oublie ?
5. Tests : chacun peut-il rougir ? Les mutations M1 à M13 de la fiche (journal `kesh-gate-logs/s96-6/mutations.txt`) font-elles rougir un test nommé ? La mutation M4 a été jouée en déplaçant le contrôle après `update_in_tx` (le déplacer juste après la lecture de la société ne change aucun ordre observable, le verrou étant dans `update_in_tx`) : est-ce honnête ?
6. Quatre locales (`fr-CH`, `de-CH`, `it-CH`, `en-CH`) : parité, textes, `sitesTotal` (4288) recompté.
7. **Manuel** (`docs/manual/fr/`, `.tex` seulement, aucun PDF commité ; les PDF publiés se lisent aplatis, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, pour trouver les phrases devenues fausses) : chaque règle visible de la fiche T6 y figure-t-elle (`facturation.tex` § *Corriger l'adresse, le nom et le numéro IDE*, `onboarding.tex`, `premier-demarrage.tex`, `securite.tex` : « 162 des 170 ») et rien n'y est faux ? `grep` du symptôme : « ne se modifie », « IDE ». Les manuels DE, IT et EN ne sont pas touchés (traductions à venir).
8. Captures (`kesh-gate-logs/s96-6/`) : regarde-les (thème clair, données inventées, aucun IDE réel).
9. La fiche dit-elle vrai : décomptes recomptés avec leur périmètre, écarts à la fiche, File List.

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/s96-6/revue-P1.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `mariadb`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris ; aucune redirection hors de ce rapport. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Sévérités et réponse

CRITICAL (écriture ou donnée fausse, faille), HIGH (comportement faux visible, règle sans manuel), MEDIUM, LOW ; un cas rare sans effet sur les comptes ni les données est au plus LOW. Réponse en moins de 30 lignes : décompte C/H/M/L, findings avec preuve et correctif, **axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
