#!/usr/bin/env python3
"""Valide des fichiers XML contre le XSD eCH-0217 2.0.0, réseau coupé.

Usage : python3 -I validate.py <répertoire des XSD> <fichier.xml>...
Code 0 si tous valides, 1 si l'un ne l'est pas, 2 en cas d'usage ou de schéma illisible.
Les imports (http://www.ech.ch/xmlns/.../<fichier>.xsd) se résolvent sur les copies locales du
répertoire donné ; tout import non résolu localement est une erreur, jamais un accès au réseau.
Lancé par les tests ignorés de kesh-vat (tests/xsd.rs), avec lxml.
"""
import sys
from pathlib import Path

from lxml import etree


def schema(xsd_dir: Path):
    class Local(etree.Resolver):
        def resolve(self, url, pubid, context):
            p = xsd_dir / url.rsplit("/", 1)[-1]
            if url.endswith(".xsd") and p.is_file():
                return self.resolve_filename(str(p), context)
            raise OSError(f"import non résolu localement : {url}")

    parser = etree.XMLParser(no_network=True, resolve_entities=False)
    parser.resolvers.add(Local())
    return etree.XMLSchema(etree.parse(str(xsd_dir / "eCH-0217-2-0-0.xsd"), parser))


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    s = schema(Path(argv[1]))
    ok = True
    for f in argv[2:]:
        doc = etree.parse(f, etree.XMLParser(no_network=True, resolve_entities=False))
        if s.validate(doc):
            print(f"valide : {f}")
        else:
            ok = False
            print(f"INVALIDE : {f}")
            for e in s.error_log:
                print(f"  ligne {e.line} : {e.message}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
