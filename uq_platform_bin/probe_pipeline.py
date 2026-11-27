# -*- coding: utf-8 -*-
"""Validation reelle : YuNet (visage) + SFace (embedding) + PaddleOCR (det+rec) sur une vraie carte d'ID."""
import os, sys, json, math
import numpy as np
import cv2

RACINE = os.path.dirname(os.path.abspath(__file__))          # uq_platform_bin
REPO = os.path.dirname(RACINE)                                # UQ_Platform

def lire_image(chemin):
    """cv2.imread ne gere pas les chemins non-ASCII sous Windows -> imdecode."""
    return cv2.imdecode(np.fromfile(chemin, dtype=np.uint8), cv2.IMREAD_COLOR)

def premier_existant(*candidats):
    for c in candidats:
        if os.path.exists(c):
            return c
    return candidats[0]

IMG = premier_existant(
    os.path.join(REPO, "test_images", "carte id.png"),
    os.path.join(RACINE, "test_images", "carte id.png"),
)
FACE_DIR = os.path.join(RACINE, "models", "face")
OCR_DIR = os.path.join(RACINE, "models", "small")

rapport = {}

# ═══ 1. IMAGE ═══
img = lire_image(IMG)
print(f"=== IMAGE {IMG} ===")
if img is None:
    print("  ECHEC de lecture")
    sys.exit(1)
h, w = img.shape[:2]
print(f"  taille = {w}x{h}  canaux={img.shape[2]}")
rapport["image"] = {"w": w, "h": h}

# ═══ 2. YUNET — detection de visage ═══
print("\n=== YUNET (detection visage) ===")
yunet_path = os.path.join(FACE_DIR, "face_detection_yunet_2023mar.onnx")
yunet = cv2.FaceDetectorYN.create(yunet_path, "", (320, 320), 0.6, 0.3, 5000)
yunet.setInputSize((w, h))
ok, faces = yunet.detect(img)
print(f"  detect() ok={ok}")
if faces is not None and len(faces):
    print(f"  {len(faces)} visage(s) :")
    for i, f in enumerate(faces):
        x, y, fw, fh = f[:4]
        score = f[-1]
        print(f"    #{i} bbox=({x:.0f},{y:.0f},{fw:.0f},{fh:.0f}) score={score:.4f} landmarks={f[4:14].reshape(5,2).tolist()}")
    rapport["yunet"] = {"nb": len(faces), "scores": [float(f[-1]) for f in faces]}
else:
    print("  aucun visage detecte (normal si la photo d'identite est petite/floue)")
    rapport["yunet"] = {"nb": 0}

# ═══ 3. SFACE — embedding + comparaison ═══
print("\n=== SFACE (embedding 128D + similarite) ===")
sface_path = os.path.join(FACE_DIR, "face_recognition_sface_2021dec.onnx")
try:
    reco = cv2.FaceRecognizerSF.create(sface_path, "")
    if faces is not None and len(faces):
        # alignCrop attend le format Yunet
        aligned = reco.alignCrop(img, faces[0])
        print(f"  alignCrop -> {aligned.shape}")
        emb = reco.feature(aligned)
        print(f"  feature -> shape={emb.shape} norme={np.linalg.norm(emb):.4f}")
        # auto-comparaison : doit donner ~1.0
        sim = reco.match(emb, emb, cv2.FaceRecognizerSF_FR_COSINE)
        print(f"  match(emb,emb) COSINE = {sim:.6f}  (doit valoir ~1.0)")
        # comparaison avec une version transformee : doit baisser
        flipped = cv2.flip(aligned, 1)
        emb2 = reco.feature(flipped)
        sim2 = reco.match(emb, emb2, cv2.FaceRecognizerSF_FR_COSINE)
        sim2n = reco.match(emb, emb2, cv2.FaceRecognizerSF_FR_NORM_L2)
        print(f"  match(emb,emb_miroir) COSINE = {sim2:.6f} | L2 = {sim2n:.6f}")
        rapport["sface"] = {"dim": int(emb.shape[1]), "auto_cosine": float(sim),
                            "miroir_cosine": float(sim2), "miroir_l2": float(sim2n)}
    else:
        # pas de visage : tester sur une sous-image arbitraire pour verifier que le modele tourne
        crop = cv2.resize(img[0:112, 0:112], (112, 112))
        emb = reco.feature(crop)
        print(f"  (aucun visage) feature sur crop arbitraire -> {emb.shape}")
        rapport["sface"] = {"dim": int(emb.shape[1]), "note": "pas de visage sur la carte"}
except Exception as e:
    print(f"  ECHEC: {type(e).__name__}: {e}")
    rapport["sface"] = f"ECHEC: {e}"

# ═══ 4. PADDLE OCR — detection de texte ═══
print("\n=== PADDLE OCR — det.onnx ===")
import onnxruntime as ort
sess_det = ort.InferenceSession(os.path.join(OCR_DIR, "det.onnx"), providers=["CPUExecutionProvider"])

def normaliser_det(im, taille=640):
    """Preprocess PaddleOCR det : resize cote max + normalisation ImageNet."""
    hh, ww = im.shape[:2]
    ratio = taille / max(hh, ww)
    nh, nw = max(32, int(round(hh * ratio / 32) * 32)), max(32, int(round(ww * ratio / 32) * 32))
    resized = cv2.resize(im, (nw, nh))
    x = resized[:, :, ::-1].astype(np.float32) / 255.0   # BGR->RGB
    mean = np.array([0.485, 0.456, 0.406], dtype=np.float32)
    std = np.array([0.229, 0.224, 0.225], dtype=np.float32)
    x = (x - mean) / std
    x = x.transpose(2, 0, 1)[None].astype(np.float32)
    return x, (nh, nw), (hh, ww)

x, (nh, nw), orig = normaliser_det(img)
try:
    prob = sess_det.run(None, {"x": x})[0]
    print(f"  entree {x.shape} -> sortie {prob.shape} min={prob.min():.4f} max={prob.max():.4f}")
    mask = (prob[0, 0] > 0.3).astype(np.uint8)
    print(f"  pixels texte (seuil 0.3) = {int(mask.sum())} / {mask.size} ({100*mask.sum()/mask.size:.2f}%)")
    rapport["ocr_det"] = {"shape": list(prob.shape), "pixels_texte": int(mask.sum())}
except Exception as e:
    print(f"  ECHEC det: {type(e).__name__}: {e}")
    rapport["ocr_det"] = f"ECHEC: {e}"

# ═══ 5. PADDLE OCR — reconnaissance (rec.onnx) ═══
print("\n=== PADDLE OCR — rec.onnx ===")
sess_rec = ort.InferenceSession(os.path.join(OCR_DIR, "rec.onnx"), providers=["CPUExecutionProvider"])
dict_path = os.path.join(OCR_DIR, "dict.txt")
chars = open(dict_path, encoding="utf-8").read().split("\n")
n_classes = sess_rec.get_outputs()[0].shape[-1]
print(f"  dict.txt = {len(chars)} entrees | classes modele = {n_classes}")
print(f"  -> il faut {n_classes - 1} caracteres (+ blank CTC)")
if len(chars) != n_classes - 1:
    print(f"  /!\\ MISMATCH : dict.txt inadapte au modele (ecart {n_classes - 1 - len(chars)})")

# test inference rec sur un crop
crop = img[0:48, 0:160]
crop = cv2.resize(crop, (160, 48))
xc = crop[:, :, ::-1].astype(np.float32) / 255.0
xc = ((xc - 0.5) / 0.5).transpose(2, 0, 1)[None].astype(np.float32)
try:
    out = sess_rec.run(None, {"x": xc})[0]
    print(f"  entree {xc.shape} -> sortie {out.shape}")
    idx = out[0].argmax(axis=1)
    conf = out[0].max(axis=1)
    print(f"  indices CTC bruts (avant dedup) = {idx[:30].tolist()}")
    print(f"  confiance moyenne = {conf.mean():.4f}")
    rapport["ocr_rec"] = {"sortie": list(out.shape), "idx": idx[:20].tolist()}
except Exception as e:
    print(f"  ECHEC rec: {type(e).__name__}: {e}")
    rapport["ocr_rec"] = f"ECHEC: {e}"

print("\n=== RAPPORT JSON ===")
print(json.dumps(rapport, indent=2, ensure_ascii=True))
