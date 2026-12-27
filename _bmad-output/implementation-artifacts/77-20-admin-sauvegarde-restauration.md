# Story 77-20 : chapitre « Sauvegarde et restauration » en langage clair (#1507)

Status: in-progress

*Fiche en cours, ouverte le 2026-12-27, branche `docs/77-20-sauvegarde-restauration`. Aucune ligne du chapitre n'est encore réécrite.*

## Où reprendre

1. **Fait** : lecture du chapitre entier (1017 lignes), des consignes `e77-dev-commun*.md`, du guide de rédaction et du modèle 77-5. **Rien n'est vérifié au code.** À faire : relevé des règles, réécriture, note « Déjà réécrits » (`a-propos-de-ce-manuel.tex`), contrôles.
2. **Étiquettes à garder** : les douze `\label` du chapitre ; le mot *Compatibilité* et les titres « Restaurer sur une nouvelle machine » et « La sauvegarde de sécurité pré-import » sont cités par `mise-a-jour-de-kesh.tex` et `le-serveur-mcp.tex` ; l'avis R1215 reste en tête (cité par R1216 à R1218). Garder R1263 à R1268 et R1776 ; les autres marqueurs vont de R2400 à R2549. Chercher encore ce que citent les gardes de `crates/` (recherche non faite).
3. **Legs de la 77-24** : la restauration d'un dump (`:102-128`) efface la base sans sauvegarder l'état actuel, d'où une étape 0 à ajouter (#2045, état à relire) ; le chapitre possède toutes les procédures de copie des sauvegardes. **Legs de la 77-17** : les renvois à `sec:reverse-proxy` visent la section du proxy en général, non l'exemple Nginx.
4. **Plan envisagé** : chemin courant d'abord (quoi sauvegarder et quand, sauvegarde automatique, export, copie hors du disque, restauration, vérification), puis cas particuliers (dump, Synology, avant mise à jour, test annuel, répétition d'une clôture) ; mentions de version vers l'annexe.
5. **Conflits prévus** : numéros de version et deux phrases (release du 29 décembre) ; phrase sur les contacts archivés (`:911`, branche « Réactiver un contact », citée aussi par `depannage.tex:259`).
