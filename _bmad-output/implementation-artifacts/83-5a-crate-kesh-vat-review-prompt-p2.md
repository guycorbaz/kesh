# Revue de code P2 de la story 83-5a (passe complète, contexte frais, autre modèle que la P1)

Tu fais une revue de code adversariale, en lecture seule, de la crate Rust `kesh-vat` (décompte de TVA suisse au
format eCH-0217 2.0.0). Réponds en français.

**Code** : `crates/kesh-vat/**` à `HEAD` du worktree `<worktree>`, soit le développement
(`87346e42a`) et la remédiation de la revue P1 (`898860e19`, `git -C <worktree> show
898860e19`). La P1 a rendu 4 MEDIUM et 6 LOW, tous remédiés (Change Log de la fiche). **Relis d'abord la
remédiation** : a-t-elle introduit un défaut (montants calculés bornés, arithmétique contrôlée, paramètres `rule` et
`method`, déplacement de l'exemple officiel, nouveaux tests) ? Puis la crate entière, avec les trois lentilles. **Fiche (contrat)** :
`<worktree>/_bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md` (décisions D1 à
D17, AC1 à AC12, bloc API). **Norme** (texte extrait) : `/tmp/ech0217-fr.txt` ; XSD :
`<copie locale des XSD>/eCH-0217-2-0-0.xsd`. Ne lis PAS
`…/compta2025/tva-gen/entrees/` (données réelles).

Mène **trois lentilles** et nomme-les dans le rapport :
1. **Chasseur aveugle** (le diff seul, sans la fiche) : défauts de logique, débordements, `unwrap`/`expect`
   atteignables, `panic` possible dans du code de bibliothèque, erreurs de signe, échappement XML, écrivain qui
   produirait un XML invalide pour une entrée que les contrôles laissent passer.
2. **Chasseur de cas limites** : parcours de chaque branche — montants négatifs, nuls, aux bornes (`MAX_ABS_CENTS`,
   `i64::MIN`), taux 0 ou 100, listes vides, 100 et 101 lignes, période d'un jour, 29 février, horodatage négatif,
   UID au contrôle 10, codes d'activité techniques, ligne 383 de taux mélangés et de signes mélangés (une ligne
   positive, une négative), `business_checks = false` avec des entrées hors bornes, `payable_tax` fourni avec
   débordement. Chaque cas non traité, ou traité faux, est un finding.
3. **Auditeur d'acceptation** : chaque AC (AC1 à AC12) et chaque décision (D1 à D17) est-il tenu par le code **et**
   par un test qui rougirait si on le cassait ? Un test qui passerait à vide, ou qui ne peut pas rougir, est un
   finding. Les données de test sont-elles toutes synthétiques ? La documentation (`///`, doc de module) dit-elle
   vrai ?

**Rapport** : findings avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), fichier et ligne, preuve (code lu, calcul
fait), correctif proposé. Puis le décompte. Puis les axes réellement exercés et ceux qui ne l'ont pas été.

**Interdits** : n'écris, ne modifie, ne crée ni ne supprime aucun fichier. N'exécute ni cargo, ni python3, ni aucun
script du dépôt (en particulier pas le script de préparation de release), ni docker, ni gh, ni curl ; git en lecture
seulement (show, log, diff). Lis avec l'outil de lecture, grep, sed -n. Un calcul se fait à la main et se montre.
