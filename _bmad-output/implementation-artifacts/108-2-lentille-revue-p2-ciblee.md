# 108-2 — Lentille de la revue P2 (passe ciblée)

Passe ciblée, une seule lentille, en contexte frais, sur **le seul commit de la dernière remédiation** : `611f066de` (lot des six LOW de la revue P1), diff aplati `/home/gcorbaz/devel/kesh-gate-logs/e108/108-2-lot-low.diff` (`fccc7ac77..611f066de`).

**Lentille : « ce que le lot vient d'écrire est-il juste ? »**

1. Les `data-testid` neufs `contact-empty-row` et `product-empty-row` sont-ils posés sur la seule ligne de liste vide (jamais sur la ligne « … » de chargement ni sur une ligne d'erreur), dans les deux pages, pour tous les rôles ? La spec E2E les attend-elle avant chaque capture, et cible-t-elle encore un libellé traduit quelque part ?
2. Le commentaire de `canWrite` déplacé décrit-il encore exactement le code qu'il précède ?
3. Le manuel (`docs/manual/fr/`, `.tex` du diff) : la puce R1749 dit-elle exactement ce que le code fait (quels boutons, quels rôles), la puce R1750 renvoie-t-elle bien à R1749 sans répéter la règle, la typographie suit-elle `guide-de-redaction.md` ? Vérifie contre le code des pages, et contre le PDF actuel aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour qu'aucune phrase ancienne ne contredise la nouvelle.
4. La fiche (Dev Agent Record, Change Log) n'affirme-t-elle que ce qui a tourné (journaux de `kesh-gate-logs/e108/108-2/`) ?

Sévérité CRITICAL/HIGH/MEDIUM/LOW, preuve `grep -nF` copiée pour toute présence ou absence. Liste des axes **exercés et non exercés**. Lecture seule.
