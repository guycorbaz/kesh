#!/usr/bin/env python3
"""Coupe, assemblage et recoupe des manuels LaTeX de Kesh, un fichier par chapitre.

Story 77-0 (Epic 77, #1507). Le manuel utilisateur (`docs/manual/fr/user-manual.tex`) et le
manuel d'administration (`docs/manual/fr/admin-manual.tex`) sont des fichiers maîtres : ils
gardent le préambule, la page de garde, la table des matières et la queue (`\\clearpage`,
`\\keshversionnote`, `\\end{document}`), et une ligne `\\input{chapitres/<manuel>/<nom>}` par
chapitre. Chaque chapitre (un `\\section`, précédé de sa bannière `%%───`) vit dans
`docs/manual/fr/chapitres/<manuel>/<nom>.tex`.

La liste des chapitres est fermée et tenue dans un seul fichier, `docs/manual/chapitres.txt` :
une ligne `<manuel>/<nom>` par chapitre, dans l'ordre du maître ; les lignes vides et celles
qui commencent par `#` sont ignorées. Les noms ne dépendent pas du titre : ils sont attribués
par position.

Lancement (bibliothèque standard seule, `python3 -I`) :

    python3 -I scripts/manuel-decoupe.py couper <utilisateur|administration> [--racine DIR]
    python3 -I scripts/manuel-decoupe.py assembler <maître.tex>
    python3 -I scripts/manuel-decoupe.py recouper <utilisateur|administration> <monolithe.tex> [--racine DIR]

- `couper` lit le maître monolithique du dépôt et écrit les chapitres et le maître court.
- `assembler` écrit sur la sortie standard le texte du maître dont chaque ligne
  `\\input{chapitres/…}` est remplacée par le contenu du fichier, octet pour octet (le saut de
  ligne de la ligne `\\input` part avec elle ; rien n'est ajouté ni retiré). Une référence
  monolithique (sans `\\input`) se rend telle quelle.
- `recouper` (report d'une branche, `docs/manual/README.md`) récrit le maître en entier et les
  chapitres à partir d'un monolithe fusionné.

`couper` et `recouper` refusent (code 2) : un marqueur de conflit (`<<<<<<<`, `=======`,
`>>>>>>>` en tête de ligne), un nombre de `\\section` différent du nombre de lignes de la liste
pour ce manuel (l'attribution des noms est positionnelle : un chapitre ajouté ou retiré pendant
un report se fait à la main), un `\\section` sans bannière `%%───` juste au-dessus, une queue
sans `\\clearpage`. Avant d'écrire, ils vérifient que l'assemblage du résultat redonne le
monolithe octet pour octet.

Ni ce script ni son test ne tournent en CI : la garde permanente est G29
(`crates/kesh-api/tests/textes_coherents.rs`).

Code de sortie : 0 succès, 1 échec interne de l'auto-contrôle, 2 emploi ou refus.
"""

from __future__ import annotations

import argparse
import os
import re
import sys

MANUELS = {
    "utilisateur": "user-manual.tex",
    "administration": "admin-manual.tex",
}
SECTION = re.compile(rb"^\s*\\section\{")
# Même règle que `ligne_input` (crates/kesh-api/tests/common/manuel.rs) : ligne entière, fin de
# ligne Unix ; une ligne `\input` en CRLF n'est pas reconnue (elle reste telle quelle).
INPUT = re.compile(rb"^\\input\{(chapitres/[^}]*)\}\n?$")
CONFLIT = re.compile(rb"^(<<<<<<<|=======|>>>>>>>)")
BANNIERE = "%%─".encode("utf-8")


class Refus(Exception):
    """Refus d'emploi : code 2."""


def racine_par_defaut() -> str:
    """La racine du dépôt qui porte ce script (`scripts/..`), défaut de `--racine`."""
    return os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))


def lire_liste(racine: str, manuel: str) -> list[str]:
    """Les noms de chapitre du manuel, dans l'ordre de `docs/manual/chapitres.txt`."""
    chemin = os.path.join(racine, "docs", "manual", "chapitres.txt")
    try:
        with open(chemin, "rb") as f:
            brut = f.read()
    except OSError as e:
        raise Refus(f"liste des chapitres illisible : {chemin} ({e})")
    if b"\r" in brut:
        raise Refus(f"{chemin} : un retour chariot (\\r) dans la liste")
    noms = []
    for ligne in brut.decode("utf-8").split("\n"):
        ligne = ligne.strip()
        if not ligne or ligne.startswith("#"):
            continue
        m, _, nom = ligne.partition("/")
        if m == manuel:
            noms.append(nom)
    if not noms:
        raise Refus(f"{chemin} : aucun chapitre pour le manuel « {manuel} »")
    if len(set(noms)) != len(noms):
        raise Refus(f"{chemin} : un nom en double pour le manuel « {manuel} »")
    return noms


def lignes_unix(texte: bytes) -> list[bytes]:
    """Les lignes de `texte`, saut de ligne compris, découpées sur `\\n` seul — comme
    `split_inclusive('\\n')` côté Rust (`splitlines` couperait aussi sur `\\r`, `\\x0b`, `\\x0c`…)."""
    morceaux = texte.split(b"\n")
    lignes = [m + b"\n" for m in morceaux[:-1]]
    if morceaux[-1]:
        lignes.append(morceaux[-1])
    return lignes


def assembler_octets(texte: bytes, dossier: str) -> bytes:
    """Remplace chaque ligne `\\input{chapitres/…}` par le contenu du fichier (`.tex` ajouté
    si le nom n'a pas d'extension), saut de ligne de la ligne `\\input` compris. Lève
    OSError si un fichier manque ou est illisible."""
    sortie = []
    for ligne in lignes_unix(texte):
        m = INPUT.match(ligne)
        if not m:
            sortie.append(ligne)
            continue
        rel = m.group(1).decode("utf-8")
        if not os.path.splitext(rel)[1]:
            rel += ".tex"
        with open(os.path.join(dossier, rel), "rb") as f:
            sortie.append(f.read())
    return b"".join(sortie)


def decouper(monolithe: bytes, manuel: str, noms: list[str]) -> tuple[bytes, list[tuple[str, bytes]]]:
    """(maître court, [(nom, contenu)]) pour un monolithe ; lève Refus."""
    lignes = lignes_unix(monolithe)
    for n, l in enumerate(lignes, start=1):
        if CONFLIT.match(l):
            raise Refus(f"ligne {n} : marqueur de conflit ; résoudre la fusion avant de recouper")
    sections = [i for i, l in enumerate(lignes) if SECTION.match(l)]
    if len(sections) != len(noms):
        raise Refus(
            f"{len(sections)} \\section dans le monolithe, {len(noms)} lignes « {manuel}/… » dans "
            "docs/manual/chapitres.txt : un chapitre ajouté ou retiré se reporte à la main "
            "(maître, liste et fichier), puis G29 et la preuve d'identité le contrôlent"
        )
    debuts = []
    for i in sections:
        if i == 0 or not lignes[i - 1].startswith(BANNIERE):
            raise Refus(f"ligne {i + 1} : \\section sans bannière %%─── juste au-dessus")
        debuts.append(i - 1)
    queue = max((i for i, l in enumerate(lignes) if l.rstrip(b"\r\n") == b"\\clearpage"), default=-1)
    if queue <= sections[-1]:
        raise Refus("aucun \\clearpage après le dernier \\section : la queue du maître est introuvable")
    bornes = debuts + [queue]
    chapitres = [(nom, b"".join(lignes[bornes[k]:bornes[k + 1]])) for k, nom in enumerate(noms)]
    maitre = b"".join(lignes[:debuts[0]])
    maitre += b"".join(f"\\input{{chapitres/{manuel}/{nom}}}\n".encode("utf-8") for nom in noms)
    maitre += b"".join(lignes[queue:])
    return maitre, chapitres


def ecrire(racine: str, manuel: str, monolithe: bytes) -> int:
    """Coupe `monolithe` selon la liste du manuel, vérifie que l'assemblage du résultat le
    redonne octet pour octet (sinon code 1, rien d'écrit), puis écrit les chapitres et le
    maître court sous `racine`. Lève Refus (code 2) sur un monolithe refusé."""
    noms = lire_liste(racine, manuel)
    maitre, chapitres = decouper(monolithe, manuel, noms)
    fr = os.path.join(racine, "docs", "manual", "fr")
    dossier = os.path.join(fr, "chapitres", manuel)
    # Auto-contrôle avant toute écriture : l'assemblage redonne le monolithe.
    contenus = dict(chapitres)
    rendu = []
    for ligne in lignes_unix(maitre):
        m = INPUT.match(ligne)
        rendu.append(contenus[m.group(1).decode("utf-8").rsplit("/", 1)[1]] if m else ligne)
    if b"".join(rendu) != monolithe:
        print("auto-contrôle : l'assemblage ne redonne pas le monolithe ; rien n'est écrit", file=sys.stderr)
        return 1
    os.makedirs(dossier, exist_ok=True)
    for nom, contenu in chapitres:
        with open(os.path.join(dossier, nom + ".tex"), "wb") as f:
            f.write(contenu)
    with open(os.path.join(fr, MANUELS[manuel]), "wb") as f:
        f.write(maitre)
    print(f"{manuel} : {len(chapitres)} chapitres écrits dans {os.path.relpath(dossier, racine)}")
    return 0


def lire_octets(chemin: str) -> bytes:
    """Le contenu d'un fichier ; un fichier absent ou illisible est un refus (code 2)."""
    try:
        with open(chemin, "rb") as f:
            return f.read()
    except OSError as e:
        raise Refus(f"lecture impossible : {chemin} ({e.strerror})")


def cmd_couper(args: argparse.Namespace) -> int:
    """`couper <manuel>` : coupe le maître monolithique du dépôt."""
    chemin = os.path.join(args.racine, "docs", "manual", "fr", MANUELS[args.manuel])
    return ecrire(args.racine, args.manuel, lire_octets(chemin))


def cmd_recouper(args: argparse.Namespace) -> int:
    """`recouper <manuel> <monolithe>` : récrit le maître et les chapitres depuis un
    monolithe fusionné (report d'une branche)."""
    return ecrire(args.racine, args.manuel, lire_octets(args.monolithe))


def cmd_assembler(args: argparse.Namespace) -> int:
    """`assembler <maître>` : le texte du manuel entier sur la sortie standard ; un maître ou
    un chapitre absent ou illisible est un refus (code 2)."""
    texte = lire_octets(args.maitre)
    try:
        rendu = assembler_octets(texte, os.path.dirname(os.path.abspath(args.maitre)))
    except OSError as e:
        raise Refus(f"fichier de chapitre absent ou illisible : {e.filename} ({e.strerror})")
    sys.stdout.buffer.write(rendu)
    return 0


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sp = p.add_subparsers(dest="commande", required=True)
    c = sp.add_parser("couper")
    c.add_argument("manuel", choices=sorted(MANUELS))
    c.add_argument("--racine", default=racine_par_defaut())
    a = sp.add_parser("assembler")
    a.add_argument("maitre")
    r = sp.add_parser("recouper")
    r.add_argument("manuel", choices=sorted(MANUELS))
    r.add_argument("monolithe")
    r.add_argument("--racine", default=racine_par_defaut())
    args = p.parse_args()
    try:
        return {"couper": cmd_couper, "assembler": cmd_assembler, "recouper": cmd_recouper}[args.commande](args)
    except Refus as e:
        print(f"manuel-decoupe : {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
