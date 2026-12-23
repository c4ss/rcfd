#!/usr/bin/env python3
"""F-992 (ADR 1373): nothing personal and no token in what the studio-web job uploads. The repository is public.

    python scripts/check_studio_artifacts.py PATH...

Reads every file under the paths, also inside zip files (a Playwright trace) and inside a zip embedded in a page (the
Playwright report), and looks for:

- the value of each variable of this process whose name says it is a secret (NAMES), plain, escaped, and in base64;
- the known forms of keys (FORMS);
- the value of RUNNER_TRACKING_ID, which every process of a hosted job inherits: it is there only in a dump of the
  environment;
- the name and the address of the author and the committer of HEAD, and a home folder of anyone but the image's user.

Exit 1 on a finding (the file and the kind are printed, never the value), 2 when there is nothing to read. It reads text:
words inside a picture are not seen.
"""
import base64
import io
import json
import os
import re
import subprocess
import sys
import urllib.parse
import zipfile

NAMES = re.compile(r"TOKEN|SECRET|PASSWORD|CREDENTIAL|PRIVATE_KEY", re.I)
FORMS = {
    "a GitHub token": rb"\b(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{40,})",
    "the checkout's credential": rb"x-access-token:|eC1hY2Nlc3MtdG9rZW46",
    "a cloud access key": rb"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b",
    "a model service key": rb"\bsk-(?:ant|proj)-[A-Za-z0-9_-]{20,}",
    "a private key": rb"-----BEGIN [A-Z ]*PRIVATE KEY-----",
    "an authorization header": rb"(?i)\bauthorization[\"']?\s*[:=]\s*[\"']?(?:bearer|basic)\s+[A-Za-z0-9+/=._-]{16,}",
}
HOME = re.compile(rb"(?i)(?:[a-z]:(?:\\|/|%5c|%2f)+users(?:\\|/|%5c|%2f)+|/home/|/Users/)([A-Za-z0-9._~-]+)")
# the hosted images' users, Windows' own folders, and the placeholders of the Studio's unit tests
USERS = {b"runner", b"runneradmin", b"runner~1", b"public", b"default", b"u", b"a", b"me"}
EMBEDDED = re.compile(rb"data:application/zip;base64,([A-Za-z0-9+/=]+)")
DEPTH = 5


def forms_of(value):
    """The byte strings under which `value` can stand in a text: plain, JSON-escaped, URL-encoded, and the part of its base64
    that does not depend on what stands before and after it, for each of the three offsets."""
    raw = value.encode()
    out = {raw, json.dumps(value)[1:-1].encode(), urllib.parse.quote(value, safe="").encode()}
    for k in range(3):
        b = base64.b64encode(b"\0" * k + raw)
        out.add(b[(k * 8 + 5) // 6 : (len(raw) + k) * 8 // 6])
    return {f for f in out if len(f) >= 6}


def wanted(env, people):
    """[(kind, byte strings)] of the exact values to look for."""
    out = [(f"the value of {n}", forms_of(v)) for n, v in sorted(env.items()) if NAMES.search(n) and len(v) >= 8]
    if len(env.get("RUNNER_TRACKING_ID", "")) >= 8:
        out.append(("the job's environment", forms_of(env["RUNNER_TRACKING_ID"])))
    out += [("the name or address of the commit's author", forms_of(p)) for p in sorted(people) if len(p) >= 5]
    return out


def people_of_head():
    r = subprocess.run(["git", "log", "-1", "--format=%an%n%ae%n%cn%n%ce"], capture_output=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit("check_studio_artifacts: no commit to read the author from")
    # the web interface commits as GitHub <noreply@github.com>, which is nobody
    return {p for p in r.stdout.split("\n") if p and p not in ("GitHub", "noreply@github.com")}


def look(name, data, values, depth=0):
    """[(file, kind)] of the file `name` with the bytes `data`; the name is read too."""
    text = name.encode() + b"\n" + data
    found = [(name, kind) for kind, fs in values if any(f in text for f in fs)]
    found += [(name, kind) for kind, form in FORMS.items() if re.search(form, text)]
    if any(u.lower() not in USERS for u in HOME.findall(text)):
        found.append((name, "a home folder of a person"))
    inner = [data] if data[:4] == b"PK\x03\x04" else []
    inner += [base64.b64decode(m) for m in EMBEDDED.findall(data)]
    for z in inner:
        if depth == DEPTH:
            found.append((name, f"zip files nested deeper than {DEPTH}, not read"))
            continue
        with zipfile.ZipFile(io.BytesIO(z)) as f:
            for i in f.infolist():
                found += look(f"{name}!{i.filename}", f.read(i), values, depth + 1)
    return found


def files_of(paths):
    for p in paths:
        if os.path.isfile(p):
            yield p
        for root, _, names in os.walk(p):
            yield from (os.path.join(root, n) for n in sorted(names))


def main(argv, env=None, people=None):
    values = wanted(os.environ if env is None else env, people_of_head() if people is None else people)
    n, size, found = 0, 0, []
    for p in files_of(argv):
        with open(p, "rb") as f:
            data = f.read()
        n, size = n + 1, size + len(data)
        found += look(p, data, values)
    for name, kind in found:
        print(f"check_studio_artifacts: {name}: {kind}")
    print(f"check_studio_artifacts: {n} files, {size} bytes read; {len(values)} values looked for; {len(found)} finding(s)")
    return 2 if n == 0 else 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
