# -*- coding: utf-8 -*-
"""Sonde 2 : inspecte reellement les modeles ONNX (architecture -> famille de modele)."""
import os, json
import numpy as np
import onnxruntime as ort

CANDIDATS = [
    "models/small/det.onnx",
    "models/small/rec.onnx",
    "../models/small/det.onnx",
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "models", "small", "det.onnx"),
]

print("=== chemins candidats ===")
for c in CANDIDATS:
    print(f"  {'OK ' if os.path.exists(c) else 'KO '} {c}")

BASE = None
for c in ("models/small", "../models/small"):
    if os.path.exists(os.path.join(c, "det.onnx")):
        BASE = c
        break
print(f"\nBASE retenue : {BASE}")

if BASE:
    for m in ("det.onnx", "rec.onnx"):
        p = os.path.join(BASE, m)
        print(f"\n=== {p} ({os.path.getsize(p)/1e6:.1f} Mo) ===")
        try:
            s = ort.InferenceSession(p, providers=["CPUExecutionProvider"])
            for i in s.get_inputs():
                print(f"  ENTREE  {i.name:20s} shape={i.shape} type={i.type}")
            for o in s.get_outputs():
                print(f"  SORTIE  {o.name:20s} shape={o.shape} type={o.type}")

            # Test rapide avec une image aleatoire adaptee a la forme d'entree
            shape = s.get_inputs()[0].shape
            h = shape[2] if isinstance(shape[2], int) else 640
            w = shape[3] if isinstance(shape[3], int) else 640
            x = np.random.rand(1, 3, h, w).astype(np.float32) * 255.0
            y = s.run(None, {s.get_inputs()[0].name: x})
            print(f"  INFERENCE OK -> {len(y)} sortie(s)")
            for k, arr in enumerate(y):
                a = np.asarray(arr)
                print(f"    sortie[{k}] shape={a.shape} dtype={a.dtype} min={a.min():.3f} max={a.max():.3f}")
        except Exception as e:
            print(f"  ECHEC: {type(e).__name__}: {e}")

    # dict.txt -> alphabet du recognizer
    dp = os.path.join(BASE, "dict.txt")
    if os.path.exists(dp):
        txt = open(dp, encoding="utf-8").read()
        lignes = txt.splitlines()
        print(f"\n=== dict.txt === {len(lignes)} lignes, {len(txt)} caracteres")
        print(f"  10 premieres : {lignes[:10]}")
        print(f"  5 dernieres  : {lignes[-5:]}")
