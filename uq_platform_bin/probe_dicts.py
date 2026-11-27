# -*- coding: utf-8 -*-
"""Sonde 4 : (a) trouver le dictionnaire exact du modele rec, (b) verifier une police TrueType,
(c) telecharger de vraies photos de visage pour tester YuNet/SFace."""
import os, sys, json, urllib.request, glob

RACINE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(RACINE)
R = {}

def telecharger(url, dest, taille_attendue=None, timeout=180):
    req = urllib.request.Request(url, headers={"User-Agent": "uq-kyc"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        data = r.read()
    if taille_attendue and len(data) != taille_attendue:
        return None, f"taille {len(data)} != {taille_attendue}"
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    open(dest, "wb").write(data)
    return len(data), None

# ═══ (a) DICTIONNAIRE PP-OCRv5 ═══
print("=== Dictionnaires PaddleOCR candidats ===")
CANDIDATS_DICT = [
    ("ppocrv5_dict", "https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/dict/ppocrv5_dict.txt"),
    ("ppocr_keys_v1", "https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/ppocr_keys_v1.txt"),
    ("latin_dict", "https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/main/ppocr/utils/dict/latin_dict.txt"),
]
os.makedirs(os.path.join(RACINE, "models", "dicts"), exist_ok=True)
for nom, url in CANDIDATS_DICT:
    dest = os.path.join(RACINE, "models", "dicts", nom + ".txt")
    try:
        n, err = telecharger(url, dest)
        if err:
            print(f"  {nom:16s} ECHEC {err}")
            R[nom] = err
            continue
        lignes = open(dest, encoding="utf-8").read().split("\n")
        if lignes and lignes[-1] == "":
            lignes = lignes[:-1]
        R[nom] = len(lignes)
        verdict = "  <<< CORRESPOND (18709)" if len(lignes) == 18709 else ""
        print(f"  {nom:16s} {len(lignes):6d} entrees{verdict}")
    except Exception as e:
        print(f"  {nom:16s} ECHEC {type(e).__name__}: {e}")

# ═══ (b) POLICE TRUETYPE ═══
print("\n=== Polices TrueType utilisables (Windows) ===")
polices = []
for motif in ("C:/Windows/Fonts/arial.ttf", "C:/Windows/Fonts/calibri.ttf",
              "C:/Windows/Fonts/consola.ttf", "C:/Windows/Fonts/tahoma.ttf",
              "C:/Windows/Fonts/verdana.ttf", "C:/Windows/Fonts/segoeui.ttf"):
    if os.path.exists(motif):
        polices.append(motif)
print(f"  trouvees : {polices}")
R["polices"] = polices

# ═══ (c) VRAIES PHOTOS DE VISAGE (test YuNet + SFace) ═══
print("\n=== Photos de visage de test ===")
dossier_visages = os.path.join(RACINE, "models", "test_faces")
os.makedirs(dossier_visages, exist_ok=True)
SOURCES = [
    ("visage_a.jpg", "https://raw.githubusercontent.com/opencv/opencv/4.x/samples/data/lena.jpg"),
    ("visage_b.jpg", "https://raw.githubusercontent.com/opencv/opencv_zoo/main/models/face_detection_yunet/example_outputs/yunet_selfie.jpg"),
    ("visage_c.jpg", "https://raw.githubusercontent.com/opencv/opencv_zoo/main/models/face_recognition_sface/example_outputs/sface_face1.jpg"),
    ("visage_d.jpg", "https://raw.githubusercontent.com/opencv/opencv_zoo/main/models/face_recognition_sface/example_outputs/sface_face2.jpg"),
]
for nom, url in SOURCES:
    dest = os.path.join(dossier_visages, nom)
    try:
        n, err = telecharger(url, dest, timeout=60)
        if err:
            print(f"  {nom:14s} ECHEC {err}")
            continue
        entete = open(dest, "rb").read(4)
        est_lfs = entete[:3] == b"ver"
        print(f"  {nom:14s} {n:8d} octets  entete={entete!r}  {'(pointeur LFS)' if est_lfs else ''}")
        if est_lfs:
            os.remove(dest)
    except Exception as e:
        print(f"  {nom:14s} ECHEC {type(e).__name__}: {e}")

R["visages_telecharges"] = sorted(os.path.basename(p) for p in glob.glob(os.path.join(dossier_visages, "*.jpg")))

print("\n=== RAPPORT ===")
print(json.dumps(R, indent=2, ensure_ascii=True))
