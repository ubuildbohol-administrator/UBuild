"""Checks backend/Cargo.lock against https://osv.dev. Sends only the names and versions of public packages."""
import json, pathlib, sys, tomllib, urllib.request

# Known and accepted, with the reason. Remove an entry once it no longer applies.
ACCEPTED = {
    "RUSTSEC-2026-0543": "chrono is unmaintained, not vulnerable. Move to `time` or `jiff` (sqlx and utoipa support must match) when convenient.",
}
lock = tomllib.loads((pathlib.Path(__file__).parent.parent / "backend/Cargo.lock").read_text(encoding="utf-8"))
packages = [p for p in lock["package"] if p.get("source")]
body = {"queries": [{"package": {"ecosystem": "crates.io", "name": p["name"]}, "version": p["version"]} for p in packages]}
request = urllib.request.Request("https://api.osv.dev/v1/querybatch", json.dumps(body).encode(), {"content-type": "application/json"})
results = json.load(urllib.request.urlopen(request, timeout=30))["results"]
assert len(results) == len(packages)
found = [(p["name"], p["version"], v["id"]) for p, r in zip(packages, results) for v in r.get("vulns", []) if v["id"] not in ACCEPTED]
print(f"{len(packages)} packages, {len(found)} new advisories, {len(ACCEPTED)} accepted", *found, sep="\n")
sys.exit(bool(found))
