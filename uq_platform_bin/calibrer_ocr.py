# -*- coding: utf-8 -*-
"""Calibration OCR : retrouve la table index -> caractere du modele rec.onnx
en lui presentant chaque caractere imprimable et en lisant l'indice de sortie.
Ecrit le resultat dans models/small/charset.json
"""
import os, json
import numpy as np
import cv2
import onnxruntime as ort
from PIL import Image, ImageDraw, ImageFont

RACINE = os.path.dirname(os.path.abspath(__file__))
OCR = os.path.join(RACINE, "models", "small")
REC = os.path.join(OCR, "rec.onnx")
FONT = "C:/Windows/Fonts/arial.ttf"

print("chargement du modele...")
sess = ort.InferenceSession(REC, providers=["CPUExecutionProvider"])
N_CLASSES = sess.get_outputs()[0].shape[-1]
print(f"classes = {N_CLASSES}")

def rec_image(pil_img):
    """Renvoie (indices, confiances) pour une image PIL RGB contenant une ligne de texte."""
    arr = cv2.cvtColor(np.array(pil_img.convert("RGB")), cv2.COLOR_RGB2BGR)
    h, w = arr.shape[:2]
    nw = max(16, min(1600, int(round(48 * w / h))))
    rs = cv2.resize(arr, (nw, 48))
    x = rs[:, :, ::-1].astype(np.float32) / 255.0
    x = ((x - 0.5) / 0.5).transpose(2, 0, 1)[None].astype(np.float32)
    out = sess.run(None, {"x": x})[0][0]
    return out.argmax(axis=1), out.max(axis=1)

def rendre(texte, taille=48):
    """Rend un texte isole, bien cadre, sur fond blanc."""
    f = ImageFont.truetype(FONT, taille)
    bbox = f.getbbox(texte)
    largeur = max(8, bbox[2] - bbox[0]) + 16
    im = Image.new("L", (largeur, 64), 255)
    ImageDraw.Draw(im).text((8 - bbox[0], 8 - bbox[1]), texte, fill=0, font=f)
    return im.convert("RGB")

# ═══ 1. Calibrer les chiffres (connus par la sonde precedente) ═══
print("\n=== 1. CHIFFRES ===")
table = {}
for d in "0123456789":
    idx, conf = rec_image(rendre(d, 52))
    nz = [(int(i), float(c)) for i, c in zip(idx, conf) if i != 0]
    if len(nz) == 1:
        table[nz[0][0]] = d
        print(f"  '{d}' -> index {nz[0][0]:5d}  conf={nz[0][1]:.3f}")
    else:
        print(f"  '{d}' -> AMBIGU {[x[0] for x in nz]}")

# ═══ 2. Calibrer les lettres ═══
print("\n=== 2. LETTRES ===")
for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ":
    idx, conf = rec_image(rendre(c, 52))
    nz = [(int(i), float(cc)) for i, cc in zip(idx, conf) if i != 0]
    if len(nz) == 1 and nz[0][0] not in table:
        table[nz[0][0]] = c
    elif len(nz) == 1:
        table.setdefault(nz[0][0], c)
    else:
        print(f"  '{c}' -> AMBIGU {[x[0] for x in nz]}")
lettres = sorted((k, v) for k, v in table.items() if v.isalpha())
print(f"  {len(lettres)} lettres calibrees : {''.join(v for _, v in lettres)}")

# ═══ 3. Calibrer la ponctuation utile ═══
print("\n=== 3. PONCTUATION ===")
for c in " /-.:,()#+'\"&%*@[]<>!?;=_":
    try:
        idx, conf = rec_image(rendre(c, 52))
    except Exception as e:
        print(f"  '{c}' -> erreur {e}")
        continue
    nz = [(int(i), float(cc)) for i, cc in zip(idx, conf) if i != 0]
    if len(nz) == 1:
        table.setdefault(nz[0][0], c)
        print(f"  '{c}' -> index {nz[0][0]:5d}  conf={nz[0][1]:.3f}")
    else:
        print(f"  '{c}' -> INDETERMINE ({len(nz)} indices)")

# ═══ 4. Accents / caracteres specifiques ═══
print("\n=== 4. ACCENTS ===")
for c in "ÉÈÀÇÔÎÛËÏÜÂÊ":
    idx, conf = rec_image(rendre(c, 52))
    nz = [(int(i), float(cc)) for i, cc in zip(idx, conf) if i != 0]
    if len(nz) == 1 and nz[0][0] not in table:
        table[nz[0][0]] = c
        print(f"  '{c}' -> index {nz[0][0]:5d}")
    else:
        print(f"  '{c}' -> deja pris ou ambigu")

# ═══ 5. VALIDATION : relecture de mots complets ═══
print("\n=== 5. VALIDATION sur mots complets ===")
MOTS = ["MUTOMBO", "JEAN", "KINSHASA", "REPUBLIQUE", "DEMOCRATIQUE", "CONGO",
        "15/03/1990", "123456789", "RDC", "M", "CARTE", "NATIONALE",
        "NOM", "PRENOM", "SEXE", "PASSEPORT", "PERMIS", "ELIEZER", "DESTIN"]
ok_total, essais = 0, 0
for mot in MOTS:
    idx, conf = rec_image(rendre(mot, 44))
    lu = "".join(table.get(int(i), "?") for i in idx if i != 0)
    essais += 1
    juste = lu == mot
    ok_total += juste
    print(f"  {'OK ' if juste else 'KO '} attendu='{mot}' lu='{lu}' conf={conf.mean():.3f}")

# ═══ 6. SAUVEGARDE ═══
charset = {str(k): v for k, v in sorted(table.items())}
sortie = {
    "n_classes": int(N_CLASSES),
    "blank_index": 0,
    "taille_table": len(charset),
    "charset": charset,
    "validation": {"reussis": ok_total, "total": essais},
}
dest = os.path.join(OCR, "charset.json")
json.dump(sortie, open(dest, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(f"\n=== SAUVEGARDE ===")
print(f"  {dest}")
print(f"  {len(charset)} caracteres mappes | validation {ok_total}/{essais}")
print(f"  indices : {min(table)} .. {max(table)}")
