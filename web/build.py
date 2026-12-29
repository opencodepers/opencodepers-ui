#!/usr/bin/env python3
"""Build the showcase into a reproducible, self-contained browser HTML file."""
import base64
import gzip
import pathlib
import re
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parent.parent


def run(*args: str) -> str:
    try:
        result = subprocess.run(args, cwd=root, check=True, text=True, capture_output=True)
    except subprocess.CalledProcessError as error:
        if error.stdout:
            print(error.stdout, end="")
        if error.stderr:
            print(error.stderr, file=sys.stderr, end="")
        raise
    return result.stdout


# wasm-bindgen's CLI and Rust crate versions must match exactly.
lockfile = (root / "Cargo.lock").read_text()
match = re.search(
    r'\[\[package\]\]\s+name = "wasm-bindgen"\s+version = "([^"]+)"',
    lockfile,
)
if not match:
    raise SystemExit("Could not find wasm-bindgen in Cargo.lock.")
expected_version = match.group(1)
try:
    cli_version = run("wasm-bindgen", "--version").strip().split()[-1]
except (FileNotFoundError, IndexError):
    raise SystemExit(
        f"Install wasm-bindgen-cli {expected_version}: "
        f"cargo install wasm-bindgen-cli --version {expected_version} --locked"
    )
if cli_version != expected_version:
    raise SystemExit(
        f"wasm-bindgen CLI is {cli_version}, but Cargo.lock requires {expected_version}. "
        f"Run: cargo install wasm-bindgen-cli --version {expected_version} --locked"
    )

run(
    "cargo",
    "build",
    "--locked",
    "--release",
    "-p",
    "showcase",
    "--target",
    "wasm32-unknown-unknown",
)

out = root / "web" / "dist"
out.mkdir(parents=True, exist_ok=True)
run(
    "wasm-bindgen",
    "--target",
    "web",
    "--no-typescript",
    "--out-dir",
    str(out),
    "target/wasm32-unknown-unknown/release/showcase.wasm",
)

glue = (out / "showcase.js").read_text()
glue = re.sub(r"^export \{[^}]*\};?\s*$", "", glue, flags=re.M)
glue = re.sub(r"^export (default )?", "", glue, flags=re.M)
glue = glue.replace("new URL('showcase_bg.wasm', import.meta.url)", "undefined")
packed = gzip.compress((out / "showcase_bg.wasm").read_bytes(), compresslevel=9, mtime=0)
wasm = base64.b64encode(packed).decode("ascii")
template = (root / "web" / "template.html").read_text()
if "/*GLUE*/" not in template or "/*WASM*/" not in template:
    raise SystemExit("web/template.html is missing a build placeholder.")
html = template.replace("/*GLUE*/", glue).replace("/*WASM*/", wasm)
artifact = out / "playground.html"
artifact.write_text(html)
print(f"{artifact.relative_to(root)}  {len(html) / 1e6:.2f} MB")
