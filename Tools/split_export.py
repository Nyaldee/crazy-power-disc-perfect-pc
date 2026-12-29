"""Découpe une sortie de DecompileAt.java en un fichier par fonction.

`cases.py` lit le premier `switch` d'un fichier : chaque cerveau, physique ou
lecture des entrées doit donc être seul dans le sien. Plutôt que de lancer
Ghidra une fois par fonction, on les exporte ensemble puis on découpe.

Usage : python -I Tools/split_export.py <export.c> <préfixe> <nom>...
Les noms suivent l'ordre des fonctions dans l'export : <préfixe><nom>.c
  ex. python -I Tools/split_export.py kind3.c work/ brain3 brain3p1 phys3 phys3p1
"""
import re
import sys


def main():
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    source, prefix, names = sys.argv[1], sys.argv[2], sys.argv[3:]
    text = open(source, encoding="utf-8").read()
    parts = re.split(r"(?m)^(?=// \S+ @ [0-9a-f]{8}$)", text)[1:]
    if len(parts) != len(names):
        sys.exit(f"{len(parts)} fonctions dans l'export, {len(names)} noms donnés")
    for name, part in zip(names, parts):
        with open(f"{prefix}{name}.c", "w", encoding="utf-8", newline="\n") as f:
            f.write(part)
        print(name, part.splitlines()[0], part.count("\n"))


if __name__ == "__main__":
    main()
