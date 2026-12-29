"""Extrait les fichiers du jeu de l'image CD (.bin, MODE2/2352) dans
Tools/work/disc/, pour les étudier : l'exécutable à donner à decompile.bat,
et les images et les sons déjà décodés (-100 par octet, voir
../docs/formats.md), avec l'extension de leur vrai format : .suk -> .ogg,
.ghp -> .bmp ou .jpg.

Même chemin que le portage (src/disc.rs) : ISO9660 pour situer l'installeur
CPDP_MBB.EXE, puis le ZIP auto-extractible qu'il contient. Rien n'est exécuté,
l'image n'est que lue. Le dossier de sortie est vidé à chaque extraction.
Usage : python -I Tools/extract.py <image.bin>"""
import io
import shutil
import struct
import sys
import zipfile
from pathlib import Path, PurePosixPath

# Secteur physique d'un CD MODE2/2352 : 24 octets d'en-tête (synchro, en-tête,
# sous-en-tête) puis 2048 octets de données (Mode 2 Forme 1).
SECTOR = 2352
HEADER = 24
USER = 2048

INSTALLER = b"CPDP_MBB.EXE"
# Seuls les .ghp et les .suk sont brouillés, dans cpdp_data/ comme dans data/
# (MBB2) ; les autres fichiers (key.bin, save.txt, icônes...) sont en clair.
OBFUSCATED = {".ghp", ".suk"}
SIGNATURES = [(b"OggS", ".ogg"), (b"BM", ".bmp"), (b"\xff\xd8\xff", ".jpg")]


class DiscFile(io.RawIOBase):
    """Un fichier de l'image, lu à travers les secteurs comme un fichier
    ordinaire : zipfile peut alors l'ouvrir sans tout copier."""

    def __init__(self, image, lba, size):
        self.image, self.lba, self.size, self.pos = image, lba, size, 0

    def readable(self):
        return True

    def seekable(self):
        return True

    def tell(self):
        return self.pos

    def seek(self, offset, whence=io.SEEK_SET):
        base = {io.SEEK_SET: 0, io.SEEK_CUR: self.pos, io.SEEK_END: self.size}[whence]
        self.pos = max(0, base + offset)
        return self.pos

    def readinto(self, buf):
        n = min(len(buf), self.size - self.pos)
        done = 0
        while done < n:
            sector, inner = divmod(self.pos + done, USER)
            chunk = min(USER - inner, n - done)
            self.image.seek((self.lba + sector) * SECTOR + HEADER + inner)
            buf[done:done + chunk] = self.image.read(chunk)
            done += chunk
        self.pos += n
        return n


def read_sector(image, lba):
    image.seek(lba * SECTOR + HEADER)
    return image.read(USER)


def find_installer(image):
    """LBA et taille de CPDP_MBB.EXE, à la racine de l'ISO9660."""
    pvd = read_sector(image, 16)
    if pvd[1:6] != b"CD001":
        sys.exit("Pas une image ISO9660 MODE2/2352 (CD001 absent au secteur 16).")
    root_lba, root_size = struct.unpack_from("<I", pvd, 158)[0], struct.unpack_from("<I", pvd, 166)[0]
    root = b"".join(read_sector(image, root_lba + i) for i in range(-(-root_size // USER)))
    p = 0
    while p < root_size:
        length = root[p]
        if length == 0:
            # Fin des entrées de ce secteur : la suite est au secteur suivant.
            p = (p // USER + 1) * USER
            continue
        name = root[p + 33:p + 33 + root[p + 32]].split(b";")[0]
        if name == INSTALLER:
            return struct.unpack_from("<I", root, p + 2)[0], struct.unpack_from("<I", root, p + 10)[0]
        p += length
    sys.exit(f"{INSTALLER.decode()} introuvable dans l'image.")


def entry_path(info):
    """Chemin de l'entrée : les noms non UTF-8 sont en Shift-JIS, et un chemin
    qui sortirait du dossier de sortie est refusé."""
    name = info.filename
    if not info.flag_bits & 0x800:
        name = name.encode("cp437").decode("cp932")
    path = PurePosixPath(name)
    if path.is_absolute() or ".." in path.parts:
        sys.exit(f"Entrée refusée : {name}")
    return path


def decoded(path, data):
    """Un .ghp ou un .suk décodé (-100), renommé d'après son vrai format ;
    tel quel si le format décodé n'est pas reconnu."""
    plain = bytes((b - 100) & 0xFF for b in data)
    for magic, suffix in SIGNATURES:
        if plain.startswith(magic):
            return path.with_suffix(suffix), plain
    print(f"  format inconnu, gardé tel quel : {path}")
    return path, data


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(__file__).resolve().parent / "work" / "disc"
    if out.exists():
        shutil.rmtree(out)
    with open(sys.argv[1], "rb") as image:
        lba, size = find_installer(image)
        with zipfile.ZipFile(io.BufferedReader(DiscFile(image, lba, size), USER)) as archive:
            count = 0
            for info in archive.infolist():
                if info.is_dir():
                    continue
                path = entry_path(info)
                data = archive.read(info)
                if path.suffix.lower() in OBFUSCATED:
                    path, data = decoded(path, data)
                target = out.joinpath(*path.parts)
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
                count += 1
    print(f"{count} fichiers extraits dans {out}")
    for exe in sorted(out.rglob("*.exe")):
        print(f"  exécutable : {exe.relative_to(out)}")


if __name__ == "__main__":
    main()
