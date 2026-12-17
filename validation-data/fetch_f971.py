#!/usr/bin/env python3
"""Fetch and verify the source of F-971 (ADR 1119): the accepted version of Banerjee and Kennedy (2014), whose Table 1 is
transcribed in reference/f971_banerjee_kennedy_2014_table1.csv. Its host is not on the fetch host list of manifest.json, so
it has this script. Standard library only; writes data/f971-banerjee-kennedy-2014-rotating-beam/ (git-ignored).
Exit status: 0 ok, 1 size or checksum mismatch (the file is not kept)."""
import hashlib
import os
import sys
import urllib.request

URL = "https://openaccess.city.ac.uk/id/eprint/14355/3/JSV-2014%20Coriolis%20paper-RB%20-DK.pdf"
SHA256 = "31328abfc0e3036f07e9a52258b6556474616bbb18bb6f27fb5b1d0e37d783c6"
BYTES = 500324

dest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data", "f971-banerjee-kennedy-2014-rotating-beam")
path = os.path.join(dest, "banerjee-kennedy-2014-accepted.pdf")
os.makedirs(dest, exist_ok=True)
req = urllib.request.Request(URL, headers={"User-Agent": "Mozilla/5.0 (rcfd-fetch/1)"})
with urllib.request.urlopen(req, timeout=120) as r:
    body = r.read()
digest = hashlib.sha256(body).hexdigest()
if len(body) != BYTES or digest != SHA256:
    print(f"MISMATCH: {len(body)} bytes, sha256 {digest} (expected {BYTES}, {SHA256})")
    sys.exit(1)
with open(path, "wb") as f:
    f.write(body)
print(f"ok {path} {BYTES} bytes sha256 {SHA256}")
