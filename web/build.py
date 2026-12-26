#!/usr/bin/env python3
"""Build the playground into one self-contained HTML file: web/dist/playground.html.

Needs the wasm32-unknown-unknown target and a wasm-bindgen CLI whose version
matches Cargo.lock."""
import base64, gzip, pathlib, re, subprocess

root = pathlib.Path(__file__).resolve().parent.parent
run = lambda *a: subprocess.run(a, cwd=root, check=True)
run("cargo", "build", "--release", "-p", "showcase", "--target", "wasm32-unknown-unknown")
out = root / "web" / "dist"
run("wasm-bindgen", "--target", "web", "--no-typescript", "--out-dir", str(out),
    "target/wasm32-unknown-unknown/release/showcase.wasm")
glue = (out / "showcase.js").read_text()
glue = re.sub(r"^export \{[^}]*\};?\s*$", "", glue, flags=re.M)
glue = re.sub(r"^export (default )?", "", glue, flags=re.M)
glue = glue.replace("new URL('showcase_bg.wasm', import.meta.url)", "undefined")
wasm = base64.b64encode(gzip.compress((out / "showcase_bg.wasm").read_bytes(), 9)).decode()
html = (root / "web" / "template.html").read_text().replace("/*GLUE*/", glue).replace("/*WASM*/", wasm)
(out / "playground.html").write_text(html)
print(f"web/dist/playground.html  {len(html) / 1e6:.2f} MB")
