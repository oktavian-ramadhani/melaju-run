#!/usr/bin/env python3
"""One-time AI portrait/subject background removal using direct ONNX Runtime inference.

Uses only onnxruntime, numpy, Pillow, and pooch (avoiding numba/pymatting JIT hangs on Windows)
and preserves exact EXIF-transposed dimensions so the transparent cutout layer aligns 1:1
with the original background photo inside CSS object-fit: cover.
"""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

import numpy as np
import onnxruntime as ort
import pooch
from PIL import Image, ImageOps


MODELS: dict[str, dict[str, str]] = {
    "birefnet-general-lite": {
        "url": "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx",
        "hash": "md5:4fab47adc4ff364be1713e97b7e66334",
        "size": "1024",
    },
    "isnet-general-use": {
        "url": "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx",
        "hash": "md5:fc16ebd8b0c10d971d3513d564d01e29",
        "size": "1024",
    },
    "u2net_human_seg": {
        "url": "https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2net_human_seg.onnx",
        "hash": "md5:c09ddc2e0104f800e3e1bb4652583d1f",
        "size": "320",
    },
}


def resolve_model_path(model_name: str) -> Path:
    cfg = MODELS.get(model_name, MODELS["birefnet-general-lite"])
    cache_dir = Path(os.environ.get("U2NET_HOME") or (Path.home() / ".u2net"))
    cache_dir.mkdir(parents=True, exist_ok=True)
    fname = f"{model_name}.onnx"
    target = cache_dir / fname
    if target.is_file() and target.stat().st_size > 1_000_000:
        return target
    downloaded = pooch.retrieve(
        url=cfg["url"],
        known_hash=cfg["hash"],
        fname=fname,
        path=str(cache_dir),
        progressbar=False,
    )
    return Path(downloaded)


def normalize_tensor(img_rgb: Image.Image, target_size: int) -> np.ndarray:
    resized = img_rgb.resize((target_size, target_size), Image.Resampling.LANCZOS)
    arr = np.asarray(resized, dtype=np.float32) / 255.0
    mean = np.array([0.485, 0.456, 0.406], dtype=np.float32)
    std = np.array([0.229, 0.224, 0.225], dtype=np.float32)
    normed = (arr - mean) / std
    chw = np.transpose(normed, (2, 0, 1))
    return np.expand_dims(chw, axis=0).astype(np.float32)


def run_single_model(input_path: Path, output_path: Path, model_name: str) -> None:
    cfg = MODELS.get(model_name, MODELS["birefnet-general-lite"])
    target_size = int(cfg["size"])
    model_path = resolve_model_path(model_name)

    with Image.open(input_path) as raw_img:
        transposed = ImageOps.exif_transpose(raw_img).convert("RGBA")
        width, height = transposed.size
        tensor = normalize_tensor(transposed.convert("RGB"), target_size)

    sess_opts = ort.SessionOptions()
    sess = ort.InferenceSession(str(model_path), sess_options=sess_opts, providers=["CPUExecutionProvider"])
    input_name = sess.get_inputs()[0].name
    outputs = sess.run(None, {input_name: tensor})

    logits = outputs[0][:, 0, :, :]
    if model_name.startswith("birefnet"):
        pred = 1.0 / (1.0 + np.exp(-np.clip(logits, -30.0, 30.0)))
    else:
        pred = logits

    pred = np.squeeze(pred)
    mi = float(np.min(pred))
    ma = float(np.max(pred))
    norm_mask = (pred - mi) / max(ma - mi, 1e-6)
    mask_img = Image.fromarray((norm_mask * 255.0).clip(0, 255).astype(np.uint8), mode="L")
    mask_resized = mask_img.resize((width, height), Image.Resampling.LANCZOS)

    cut_rgba = transposed.copy()
    cut_rgba.putalpha(mask_resized)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    cut_rgba.save(output_path, format="PNG", optimize=True)


def remove_background(input_path: Path, output_path: Path, preferred_model: str) -> str:
    order = [preferred_model] + [m for m in MODELS if m != preferred_model]
    last_err: Exception | None = None
    for model_name in order:
        try:
            run_single_model(input_path, output_path, model_name)
            return model_name
        except Exception as exc:  # noqa: BLE001
            last_err = exc
    raise RuntimeError(f"All ONNX cutout models failed: {last_err}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Fast direct-ONNX portrait background removal.")
    parser.add_argument("input_path", type=Path)
    parser.add_argument("output_path", type=Path)
    parser.add_argument("--model", default="birefnet-general-lite")
    args = parser.parse_args()

    if not args.input_path.is_file():
        print(f"Input file not found: {args.input_path}", file=sys.stderr)
        return 2

    try:
        used_model = remove_background(args.input_path, args.output_path, args.model)
    except Exception as exc:  # noqa: BLE001
        print(str(exc), file=sys.stderr)
        return 1

    print(f"OK model={used_model} output={args.output_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
