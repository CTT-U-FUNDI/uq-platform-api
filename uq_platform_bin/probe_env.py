# -*- coding: utf-8 -*-
"""Sonde de capacites reelles pour le module KYC (a lancer: python probe_env.py)"""
import sys, os, json, importlib

R = {}

def cap(nom, fn):
    try:
        R[nom] = fn()
    except Exception as e:
        R[nom] = f"ERREUR: {type(e).__name__}: {e}"

# --- 1. ONNX Runtime + modeles presents ---
def probe_onnx():
    import onnxruntime as ort
    out = {"onnxruntime": ort.__version__, "providers": ort.get_available_providers(), "modeles": {}}
    base = os.path.join("uq_platform_bin", "models", "small")
    for m in ("det.onnx", "rec.onnx"):
        p = os.path.join(base, m)
        if not os.path.exists(p):
            out["modeles"][m] = "ABSENT"
            continue
        try:
            s = ort.InferenceSession(p, providers=["CPUExecutionProvider"])
            out["modeles"][m] = {
                "entrees": [{"nom": i.name, "forme": i.shape, "type": i.type} for i in s.get_inputs()],
                "sorties": [{"nom": o.name, "forme": o.shape, "type": o.type} for o in s.get_outputs()],
            }
        except Exception as e:
            out["modeles"][m] = f"ECHEC: {e}"
    return out

cap("onnx", probe_onnx)

# --- 2. OpenCV : cascades + YuNet + FaceRecognizerSF ---
def probe_cv2():
    import cv2
    out = {"version": cv2.__version__}
    out["cascades"] = sorted([f for f in os.listdir(cv2.data.haarcascades) if f.endswith(".xml")])[:12]
    out["a_yunet"] = hasattr(cv2, "FaceDetectorYN")
    out["a_sface"] = hasattr(cv2, "FaceRecognizerSF")
    out["a_lbph"] = hasattr(cv2, "face")
    out["recon_dir"] = os.path.isdir(getattr(cv2, "data", None).__str__()) if hasattr(cv2, "data") else False
    return out

cap("cv2", probe_cv2)

# --- 3. Decodage image + numpy ---
def probe_img():
    import numpy as np, PIL
    from PIL import Image
    return {"numpy": np.__version__, "pillow": PIL.__version__,
            "resize_lanczos": hasattr(Image, "Resampling")}

cap("img", probe_img)

# --- 4. Internet (indispensable pour telecharger YuNet/SFace) ---
def probe_net():
    import urllib.request
    res = {}
    for nom, url in [
        ("github_raw", "https://raw.githubusercontent.com/opencv/opencv_zoo/main/README.md"),
        ("pypi", "https://pypi.org/simple/"),
        ("huggingface", "https://huggingface.co"),
    ]:
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "uq-probe"})
            with urllib.request.urlopen(req, timeout=8) as r:
                res[nom] = f"OK {r.status}"
        except Exception as e:
            res[nom] = f"KO {type(e).__name__}"
    return res

cap("internet", probe_net)

# --- 5. Tesseract / pytesseract ---
def probe_ocr():
    import shutil
    return {"binaire_tesseract": shutil.which("tesseract"),
            "pytesseract": importlib.util.find_spec("pytesseract") is not None,
            "easyocr": importlib.util.find_spec("easyocr") is not None,
            "paddleocr": importlib.util.find_spec("paddleocr") is not None}

cap("ocr", probe_ocr)

print(json.dumps(R, indent=2, ensure_ascii=False))
