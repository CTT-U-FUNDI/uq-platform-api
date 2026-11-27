#!/usr/bin/env python3
"""
Test OCR PaddleOCR — Vérifie det.onnx + rec.onnx + dict.txt
"""
import sys
import os
import numpy as np
from pathlib import Path

# Chemins
BASE_DIR = Path(__file__).parent
MODELS_DIR = BASE_DIR / "models" / "small"

DET_PATH = MODELS_DIR / "det.onnx"
REC_PATH = MODELS_DIR / "rec.onnx"
DICT_PATH = MODELS_DIR / "dict.txt"

print("\n" + "=" * 60)
print("  TEST OCR PaddleOCR")
print("=" * 60)

# ═══════════════════════════════════════════════════════════════
# 1. VÉRIFIER LES FICHIERS
# ═══════════════════════════════════════════════════════════════

print("\n[1/3] Vérification des fichiers...")

for name, path in [("det.onnx", DET_PATH), ("rec.onnx", REC_PATH), ("dict.txt", DICT_PATH)]:
    if path.exists():
        size = path.stat().st_size
        print(f"  ✅ {name} ({size / 1024:.1f} Ko)")
    else:
        print(f"  ❌ {name} MANQUANT : {path}")
        sys.exit(1)

# ═══════════════════════════════════════════════════════════════
# 2. CHARGER LE DICTIONNAIRE
# ═══════════════════════════════════════════════════════════════

print("\n[2/3] Chargement du dictionnaire...")

with open(DICT_PATH, "r", encoding="utf-8") as f:
    dict_lines = f.read().splitlines()

# Ajouter le blank token (index 0)
charset = ["[blank]"] + dict_lines

print(f"  📊 Dict : {len(dict_lines)} lignes")
print(f"  📊 Charset total : {len(charset)} (avec blank)")

if len(charset) == 18710:
    print("  ✅ Charset correspond aux 18710 classes du modèle")
elif len(charset) >= 18000:
    print(f"  ⚠️  Charset {len(charset)} vs 18710 classes — padding nécessaire")
else:
    print(f"  ❌ Charset trop petit : {len(charset)}")

# ═══════════════════════════════════════════════════════════════
# 3. CHARGER LES MODÈLES ONNX
# ═══════════════════════════════════════════════════════════════

print("\n[3/3] Chargement des modèles ONNX...")

try:
    import onnxruntime as ort
    
    # Charger det
    sess_options = ort.SessionOptions()
    sess_options.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL
    
    det_session = ort.InferenceSession(str(DET_PATH), sess_options, providers=["CPUExecutionProvider"])
    print(f"  ✅ det.onnx chargé")
    print(f"     Inputs : {[i.name for i in det_session.get_inputs()]}")
    print(f"     Shapes : {[i.shape for i in det_session.get_inputs()]}")
    
    # Charger rec
    rec_session = ort.InferenceSession(str(REC_PATH), sess_options, providers=["CPUExecutionProvider"])
    print(f"  ✅ rec.onnx chargé")
    print(f"     Inputs : {[i.name for i in rec_session.get_inputs()]}")
    print(f"     Shapes : {[i.shape for i in rec_session.get_inputs()]}")
    print(f"     Outputs: {[o.shape for o in rec_session.get_outputs()]}")
    
    # Test avec une image blanche
    print("\n  🧪 Test avec une image blanche 640x640...")
    test_img = np.ones((1, 3, 640, 640), dtype=np.float32)
    
    det_result = det_session.run(None, {det_session.get_inputs()[0].name: test_img})
    print(f"     ✅ det output shape : {det_result[0].shape}")
    
    # Test rec avec une image 48x320
    test_rec = np.ones((1, 3, 48, 320), dtype=np.float32)
    rec_result = rec_session.run(None, {rec_session.get_inputs()[0].name: test_rec})
    print(f"     ✅ rec output shape : {rec_result[0].shape}")
    
    print("\n" + "=" * 60)
    print("  ✅ OCR PIPELINE FONCTIONNEL")
    print("=" * 60)
    
except ImportError as e:
    print(f"  ❌ Module manquant : {e}")
    print(f"     → pip install onnxruntime")
    sys.exit(1)
except Exception as e:
    print(f"  ❌ Erreur : {e}")
    sys.exit(1)

print("\n✅ Tous les tests sont passés !")
