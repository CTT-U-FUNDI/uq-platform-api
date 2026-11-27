# -*- coding: utf-8 -*-
"""Calibration fine : separe les lettres ambigues (I/L/S/T) en croisant plusieurs polices,
puis valide le dictionnaire final sur des mots complets.
Met a jour models/small/charset.json. 100% gratuit, aucune dependance payante."""
import os, json
import numpy as np
import cv2
import onnxruntime as ort
from PIL import Image, ImageDraw, ImageFont

RACINE = os.path.dirname(os.path.abspath(__file__))
OCR = os.path.join(RACINE, "models", "small")
sess = ort.InferenceSession(os.path.join(OCR, "rec.onnx"), providers=["CPUExecutionProvider"])

POLICES = [p for p in [
    "C:/Windows/Fonts/arial.ttf", "C:/Windows/Fonts/calibri.ttf",
    "C:/Windows/Fonts/tahoma.ttf", "C:/Windows/Fonts/verdana.ttf",
    "C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/consola.ttf",
    "C:/Windows/Fonts/times.ttf", "C:/Windows/Fonts/georgia.ttf",
] if os.path.exists(p)]

def rec_image(pil):
    arr = cv2.cvtColor(np.array(pil.convert("RGB")), cv2.COLOR_RGB2BGR)
    h, w = arr.shape[:2]
    nw = max(16, min(1600, int(round(48 * w / h))))
    rs = cv2.resize(arr, (nw, 48))
    x = rs[:, :, ::-1].astype(np.float32) / 255.0
    x = ((x - 0.5) / 0.5).transpose(2, 0, 1)[None].astype(np.float32)
    o = sess.run(None, {"x": x})[0][0]
    return o.argmax(axis=1), o.max(axis=1)

def rendre(texte, police, taille):
    f = ImageFont.truetype(police, taille)
    bb = f.getbbox(texte)
    larg = max(8, bb[2] - bb[0]) + 20
    im = Image.new("L", (larg, 70), 255)
    ImageDraw.Draw(im).text((10 - bb[0], 10 - bb[1]), texte, fill=0, font=f)
    return im.convert("RGB")

def majorite(caractere):
    """Vote majoritaire sur (police, taille) -> indice le plus frequent."""
    votes = {}
    for pol in POLICES:
        for taille in (36, 44, 52):
            idx, conf = rec_image(rendre(caractere, pol, taille))
            nz = [(int(i), float(c)) for i, c in zip(idx, conf) if i != 0]
            if len(nz) == 1:
                votes.setdefault(nz[0][0], []).append(nz[0][1])
    if not votes:
        return None, 0, {}
    classement = sorted(votes.items(), key=lambda kv: (-len(kv[1]), -float(np.mean(kv[1]))))
    meilleur = classement[0][0]
    return meilleur, len(classement[0][1]), {k: len(v) for k, v in classement}

print(f"polices utilisees : {len(POLICES)}")
# ═══ 1. Separer les ambigues ═══
print("\n=== SEPARATION des lettres ambigues (vote multi-police) ===")
ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
table = {}
conflits = []
for c in ALPHABET:
    idx, nb, detail = majorite(c)
    if idx is None:
        print(f"  '{c}' : AUCUN vote")
        continue
    if idx in table and table[idx] != c:
        conflits.append((idx, table[idx], c, detail))
        print(f"  CONFLIT index {idx} : '{table[idx]}' vs '{c}'  detail={detail}")
        continue
    table[idx] = c
    print(f"  '{c}' -> {idx:5d}  ({nb} votes)  {detail if len(detail)>1 else ''}")

print(f"\n  conflits restants : {len(conflits)}")

# ═══ 2. Ponctuation / symboles (vote aussi) ═══
print("\n=== SYMBOLES ===")
for c in "0123456789 /-.:,()#'\"&%*@[]!?;=_+":
    idx, nb, detail = majorite(c)
    if idx is None:
        continue
    if idx in table and table[idx] != c:
        print(f"  index {idx:5d} deja pris par '{table[idx]}' -> '{c}' ecarte (votes {nb})")
        continue
    table[idx] = c
    print(f"  '{c}' -> {idx:5d} ({nb} votes)")
for c in "ÉÈÀÇÔÎÛËÏÜÂÊéèàçôî":
    idx, nb, detail = majorite(c)
    if idx and idx not in table:
        table[idx] = c
        print(f"  '{c}' -> {idx:5d} ({nb} votes)")

# ═══ 3. VALIDATION ═══
print("\n=== VALIDATION sur mots complets ===")
MOTS = ["MUTOMBO", "JEAN", "KINSHASA", "REPUBLIQUE", "DEMOCRATIQUE", "DU", "CONGO",
        "15/03/1990", "123456789", "RDC", "CARTE", "IDENTITE", "NATIONALE",
        "NOM", "PRENOM", "SEXE", "PASSEPORT", "PERMIS", "CONDUIRE", "ELIEZER",
        "DESTIN", "SUD-KIVU", "KABARE", "KALEMI", "NATIONALITE", "CONGOLAISE",
        "DATE", "NAISSANCE", "LIEU", "NUMERO", "DOCUMENT", "EXPIRATION"]
ok, total, echecs = 0, 0, []
for mot in MOTS:
    votes = []
    for pol in POLICES[:3]:
        idx, conf = rec_image(rendre(mot, pol, 44))
        votes.append("".join(table.get(int(i), "?") for i in idx if i != 0))
    lu = max(set(votes), key=votes.count)
    total += 1
    if lu == mot:
        ok += 1
    else:
        echecs.append((mot, lu))
    print(f"  {'OK ' if lu == mot else 'KO '} '{mot}' -> '{lu}'")

print(f"\n  RESULTAT : {ok}/{total}")
if echecs:
    print("  echecs :")
    for a, b in echecs:
        for i, (x, y) in enumerate(zip(a, b)):
            if x != y:
                print(f"    '{a}' : position {i} attendu '{x}' lu '{y}'")

charset = {"blank": 0}
charset.update({str(k): v for k, v in sorted(table.items())})
sortie = {
    "n_classes": int(sess.get_outputs()[0].shape[-1]),
    "blank_index": 0,
    "taille_table": len(table),
    "charset": charset,
    "validation": {"reussis": ok, "total": total, "echecs": [{"attendu": a, "lu": b} for a, b in echecs]},
}
dest = os.path.join(OCR, "charset.json")
json.dump(sortie, open(dest, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(f"\n  ecrit : {dest}  ({len(table)} caracteres)")
