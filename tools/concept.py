#!/usr/bin/env python3
"""Generate concept art for art direction (never shipped): concept.py NAME SIZE PROMPT"""
import base64
import json
import sys
import urllib.error
import urllib.request

from keys import ROOT, key

name, size, prompt = sys.argv[1:4]
request = urllib.request.Request(
    "https://api.openai.com/v1/images/generations",
    data=json.dumps({"model": "gpt-image-2.6-sunburst", "prompt": prompt, "size": size}).encode(),
    headers={"Authorization": f"Bearer {key('OPENAI_API_KEY')}", "Content-Type": "application/json"},
)
try:
    payload = json.load(urllib.request.urlopen(request, timeout=280))
except urllib.error.HTTPError as error:
    sys.exit(f"{error.code}: {error.read().decode()[:600]}")
target = ROOT / "out/concept" / f"{name}.png"
target.write_bytes(base64.b64decode(payload["data"][0]["b64_json"]))
print("wrote", target)
