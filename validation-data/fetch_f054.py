#!/usr/bin/env python3
"""Fetch and verify the sources of F-054 and F-129 (ADR 1201): the Sandia/TUD piloted CH4/air flames C to F of the TNF
Workshop archive and the NIST-JANAF tables of CH4, O2, N2, CO2 and H2O. Their hosts are not on the fetch host list of
manifest.json and neither source grants redistribution, so nothing is vendored and they have this script (manifest
datasets f054-tnf-sandia-piloted-ch4-air and f054-nist-janaf-ch4-air-products). Standard library only; writes
data/<dataset id>/ (git-ignored), or under --data DIR. Checks read the files there at run time and skip when absent.
Exit status: 0 ok, 1 size or checksum mismatch (that file is not kept)."""
import hashlib
import os
import sys
import urllib.request

TNF = "f054-tnf-sandia-piloted-ch4-air"
JANAF = "f054-nist-janaf-ch4-air-products"
FILES = [
    (TNF, "SandiaPilotDoc21.pdf", "https://tnfworkshop.org/wp-content/uploads/2019/02/SandiaPilotDoc21.pdf",
     204895, "4e748acd113f3d72fe814be6e5b1e27154577b5040951d59a015e9d287209f72"),
    (TNF, "pmCDEF.zip", "https://tnfworkshop.org/wp-content/uploads/2019/02/pmCDEF.zip",
     8053410, "83089b2f0bb59101c15b275e2e3d073feea2900646a46f3cf957c963a1258dc4"),
    (JANAF, "C-067.txt", "https://janaf.nist.gov/tables/C-067.txt",
     3882, "e8a42df0abf0ce2b706feba0ecf13d8da31f5b5dd1713657838e20384b81fa1f"),
    (JANAF, "O-029.txt", "https://janaf.nist.gov/tables/O-029.txt",
     2937, "47bd5d4d600e962b0ca18c30016364762ce9d4ff1a07f39ff300648635f7e648"),
    (JANAF, "N-023.txt", "https://janaf.nist.gov/tables/N-023.txt",
     2938, "e15d0f159ff4790511769075427bcdd3a3c04328209d40ddadd8726656f19621"),
    (JANAF, "C-095.txt", "https://janaf.nist.gov/tables/C-095.txt",
     3785, "b9ecbb3758246a5d992e8313f281b81a7b33ddce20ae611dd5e8419e7b970aea"),
    (JANAF, "H-064.txt", "https://janaf.nist.gov/tables/H-064.txt",
     3725, "8d68b9985b337c4d2918741a0d597799bf7b0205c00433a1f251c126ec0d65cb"),
]

args = sys.argv[1:]
data = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data")
if args[:1] == ["--data"] and len(args) == 2:
    data = args[1]
elif args:
    sys.exit("usage: fetch_f054.py [--data DIR]")
rc = 0
for ds, name, url, size, sha in FILES:
    path = os.path.join(data, ds, name)
    if os.path.exists(path) and os.path.getsize(path) == size:
        with open(path, "rb") as f:
            if hashlib.sha256(f.read()).hexdigest() == sha:
                print(f"ok (present) {path}")
                continue
    req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (rcfd-fetch/1)"})
    with urllib.request.urlopen(req, timeout=300) as r:
        body = r.read()
    digest = hashlib.sha256(body).hexdigest()
    if len(body) != size or digest != sha:
        print(f"MISMATCH {name}: {len(body)} bytes, sha256 {digest} (expected {size}, {sha})")
        rc = 1
        continue
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(body)
    print(f"ok {path} {size} bytes sha256 {sha}")
sys.exit(rc)
