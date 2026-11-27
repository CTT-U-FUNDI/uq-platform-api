# -*- coding: utf-8 -*-
"""Sonde 5 : (a) metadonnees ONNX du recognizer, (b) YuNet/SFace sur une vraie photo,
(c) OCR de bout en bout sur une image synthetique dont on connait le texte."""
import os, json
import numpy as np
import cv2
import onnxruntime as ort
from PIL import Image, ImageDraw, ImageFont

RACINE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(RACINE)
FACE = os.path.join(RACINE, "models", "face")
OCR = os.path.join(RACINE, "models", "small")

def lire_image(p):
    return cv2.imdecode(np.fromfile(p, dtype=np.uint8), cv2.IMREAD_COLOR)

# ═══ (a) METADONNEES ONNX ═══
print("=== METADONNEES du modele rec.onnx ===")
sess = ort.InferenceSession(os.path.join(OCR, "rec.onnx"), providers=["CPUExecutionProvider"])
meta = sess.get_modelmeta()
def g(obj, nom, defaut="?"):
    return getattr(obj, nom, defaut)
print(f"  producer     : {g(meta,'producer_name')} {g(meta,'producer_version','')}")
print(f"  domain       : {g(meta,'domain')}  version={g(meta,'version')}")
print(f"  description  : {g(meta,'description')!r}")
print(f"  graph name   : {g(meta,'graph_name')!r}")
cmap = g(meta, "custom_metadata_map", {}) or {}
print(f"  custom keys  : {list(cmap.keys())}")
for k, v in cmap.items():
    apercu = v if len(v) < 300 else v[:300] + f"...(len={len(v)})"
    print(f"    {k} = {apercu}")

# ═══ (b) YUNET + SFACE sur une VRAIE photo ═══
print("\n=== YUNET + SFACE sur visage_a.jpg (vraie photo) ===")
p = os.path.join(RACINE, "models", "test_faces", "visage_a.jpg")
img = lire_image(p)
print(f"  image {img.shape[1]}x{img.shape[0]}")
yun = cv2.FaceDetectorYN.create(os.path.join(FACE, "face_detection_yunet_2023mar.onnx"), "", (320, 320), 0.6, 0.3, 5000)
yun.setInputSize((img.shape[1], img.shape[0]))
ok, faces = yun.detect(img)
print(f"  visages detectes : {0 if faces is None else len(faces)}")
if faces is not None and len(faces):
    for i, f in enumerate(faces):
        print(f"    #{i} bbox=({f[0]:.0f},{f[1]:.0f},{f[2]:.0f},{f[3]:.0f}) score={f[-1]:.4f}")
    reco = cv2.FaceRecognizerSF.create(os.path.join(FACE, "face_recognition_sface_2021dec.onnx"), "")
    aligned = reco.alignCrop(img, faces[0])
    e1 = reco.feature(aligned)
    print(f"  embedding={e1.shape} norme={np.linalg.norm(e1):.3f}")
    print(f"  auto-cosine      = {reco.match(e1, e1, cv2.FaceRecognizerSF_FR_COSINE):.6f}")
    # meme visage legerement modifie (luminosite) -> doit rester eleve
    mod = cv2.convertScaleAbs(aligned, alpha=1.2, beta=15)
    e2 = reco.feature(mod)
    print(f"  cosine(lum +20%) = {reco.match(e1, e2, cv2.FaceRecognizerSF_FR_COSINE):.6f}   (doit rester > 0.36)")
    # autre visage : on prend un recadrage different (epaule) -> doit etre plus bas
    autre = cv2.resize(img[img.shape[0]//2:, :img.shape[1]//2], (112, 112))
    e3 = reco.feature(autre)
    print(f"  cosine(autre)    = {reco.match(e1, e3, cv2.FaceRecognizerSF_FR_COSINE):.6f}")
    # seuil officiel SFace cosine = 0.363
    print(f"  seuil SFace officiel cosine = 0.363")

# ═══ (c) OCR BOUT EN BOUT sur image synthetique ═══
print("\n=== OCR BOUT EN BOUT sur image synthetique ===")
TEXTE = ["MUTOMBO", "JEAN", "15/03/1990", "KINSHASA", "RDC", "123456789"]
W, H = 900, 300
im = Image.new("RGB", (W, H), "white")
dr = ImageDraw.Draw(im)
f = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 38)
for i, t in enumerate(TEXTE):
    dr.text((30, 15 + i * 45), t, fill="black", font=f)
synth = cv2.cvtColor(np.array(im), cv2.COLOR_RGB2BGR)
print(f"  texte attendu : {TEXTE}")

sess_det = ort.InferenceSession(os.path.join(OCR, "det.onnx"), providers=["CPUExecutionProvider"])
def det_carte(im, taille=640):
    hh, ww = im.shape[:2]
    ratio = taille / max(hh, ww)
    nh = max(32, int(round(hh * ratio / 32) * 32)); nw = max(32, int(round(ww * ratio / 32) * 32))
    rs = cv2.resize(im, (nw, nh))
    x = rs[:, :, ::-1].astype(np.float32) / 255.0
    x = ((x - np.array([0.485,0.456,0.406], np.float32)) / np.array([0.229,0.224,0.225], np.float32))
    return sess_det.run(None, {"x": x.transpose(2,0,1)[None].astype(np.float32)})[0], (nh, nw), (hh, ww)

prob, (nh, nw), (hh, ww) = det_carte(synth)
binaire = (prob[0, 0] > 0.3).astype(np.uint8) * 255
binaire = cv2.resize(binaire, (ww, hh), interpolation=cv2.INTER_LINEAR)
n, labels, stats, _ = cv2.connectedComponentsWithStats(binaire, 4)
boites = []
for i in range(1, n):
    x, y, bw, bh, aire = stats[i]
    if aire < 20: continue
    boites.append((x, y, bw, bh))
# fusionner les composants sur la meme ligne
boites.sort(key=lambda b: (b[1] // 20, b[0]))
print(f"  detections brutes (composants) = {len(boites)}")
for b in boites[:12]:
    print(f"    boite x={b[0]:4d} y={b[1]:4d} w={b[2]:4d} h={b[3]:3d}")

# OCR de chaque LIGNE entiere (plus robuste que les composants)
sess_rec = ort.InferenceSession(os.path.join(OCR, "rec.onnx"), providers=["CPUExecutionProvider"])
CLASSES = 18710

def rec_ligne(crop):
    h, w = crop.shape[:2]
    nw = max(16, int(round(48 * w / h)))
    nw = min(nw, 1600)
    rs = cv2.resize(crop, (nw, 48))
    x = rs[:, :, ::-1].astype(np.float32) / 255.0
    x = ((x - 0.5) / 0.5).transpose(2, 0, 1)[None].astype(np.float32)
    return sess_rec.run(None, {"x": x})[0][0]   # (T, C)

# lignes connues : on decoupe par bandes horizontales
for i, t in enumerate(TEXTE):
    y0, y1 = 5 + i * 45, 5 + i * 45 + 48
    crop = synth[max(0,y0):min(H,y1), 20:520]
    if crop.size == 0: continue
    out = rec_ligne(crop)
    idx = out.argmax(axis=1)
    conf = out.max(axis=1)
    # dedup CTC : on garde les indices non nuls
    utiles = [(int(k), float(c)) for k, c in zip(idx, conf) if k != 0]
    print(f"  ligne '{t:12s}' -> indices non-blancs={[u[0] for u in utiles][:12]} conf_moy={conf.mean():.3f}")

print("\n=== YUNET sur l'image synthetique (doit detecter 0) ===")
yun.setInputSize((W, H))
ok, f2 = yun.detect(synth)
print(f"  visages = {0 if f2 is None else len(f2)}  (attendu 0 : pas de visage)")
