#!/usr/bin/env python3
"""Generate a CycloneDX 1.5 SBOM (JSON) from `cargo metadata` output.

Stdlib-only by design (runners have python3; no extra install needed).
Deterministic: components sorted by purl, no timestamps, no local paths,
serialNumber derived from the sorted component purls. The output must
never contain absolute local paths or secrets; package source strings
from cargo metadata are registry URLs only.

Usage:
  python3 scripts/generate-sbom.py [output.cdx.json]
  python3 scripts/generate-sbom.py --metadata-file cargo-metadata.json out.cdx.json

Without --metadata-file, runs `cargo metadata --locked --format-version 1`.
Exit 0 = SBOM written; nonzero = fail-closed (nothing written on error paths
that are detected before serialization completes).
"""

import argparse
import hashlib
import json
import subprocess
import sys
import uuid


def purl_for(pkg):
    return "pkg:cargo/%s@%s" % (pkg["name"], pkg["version"])


def load_metadata(path):
    if path:
        with open(path, "r", encoding="utf-8") as fh:
            return json.load(fh)
    proc = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        sys.stderr.write("cargo metadata failed: %s\n" % proc.stderr)
        sys.exit(1)
    return json.loads(proc.stdout)


def validate_sbom(path):
    """Strict structural validation (not an official schema validation)."""
    try:
        with open(path, "r", encoding="utf-8") as fh:
            bom = json.load(fh)
    except Exception as exc:  # noqa: BLE001 - fail closed with message
        sys.stderr.write("SBOM is not valid JSON: %s\n" % exc)
        return 1
    errors = []
    if bom.get("bomFormat") != "CycloneDX":
        errors.append("bomFormat != CycloneDX")
    if bom.get("specVersion") != "1.5":
        errors.append("specVersion != 1.5")
    serial = bom.get("serialNumber", "")
    if not (isinstance(serial, str) and serial.startswith("urn:uuid:")):
        errors.append("serialNumber missing or not a urn:uuid")
    if bom.get("version") != 1:
        errors.append("version != 1")
    comps = bom.get("components")
    if not isinstance(comps, list) or not comps:
        errors.append("components missing or empty")
        comps = []
    refs = []
    for comp in comps:
        if not comp.get("name") or not comp.get("version"):
            errors.append("component without name/version: %r" % comp)
        if not comp.get("purl"):
            errors.append("component without purl: %r" % comp)
        if comp.get("bom-ref"):
            refs.append(comp["bom-ref"])
    if len(set(refs)) != len(refs):
        errors.append("duplicate bom-ref values")
    known = set(refs)
    for dep in bom.get("dependencies", []):
        if dep.get("ref") not in known:
            errors.append("dependency ref unknown: %r" % dep.get("ref"))
        for target in dep.get("dependsOn", []):
            if target not in known:
                errors.append("dependsOn ref unknown: %r" % target)
    raw = json.dumps(bom)
    for bad in ("C:\\", "D:\\", "/Users/", "/home/"):
        if bad in raw:
            errors.append("local absolute path leaked: %r" % bad)
    if errors:
        for err in errors:
            sys.stderr.write("SBOM validation error: %s\n" % err)
        return 1
    print("SBOM structural validation PASS (%d components)" % len(comps))
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("output", nargs="?", default="SBOM.cdx.json")
    ap.add_argument("--metadata-file", default=None)
    ap.add_argument("--validate", metavar="PATH", default=None,
                    help="structurally validate an existing SBOM and exit")
    args = ap.parse_args()
    if args.validate:
        return validate_sbom(args.validate)

    meta = load_metadata(args.metadata_file)
    packages = meta.get("packages", [])
    if not packages:
        sys.stderr.write("cargo metadata contained no packages\n")
        return 1

    by_id = {}
    components = []
    for pkg in packages:
        purl = purl_for(pkg)
        by_id[pkg["id"]] = purl
        comp = {
            "type": "library",
            "bom-ref": purl,
            "name": pkg["name"],
            "version": pkg["version"],
            "purl": purl,
        }
        if pkg.get("license"):
            comp["licenses"] = [{"expression": pkg["license"]}]
        if pkg.get("checksum"):
            comp["hashes"] = [{"alg": "SHA-256", "content": pkg["checksum"]}]
        desc = (pkg.get("description") or "").strip()
        if desc:
            comp["description"] = desc
        components.append(comp)
    components.sort(key=lambda c: c["bom-ref"])

    digest = hashlib.sha256(
        "\n".join(c["bom-ref"] for c in components).encode("utf-8")
    ).hexdigest()
    serial = "urn:uuid:%s" % uuid.uuid5(uuid.NAMESPACE_OID, digest)

    workspace_members = set(meta.get("workspace_members", []))
    root_components = [
        c for c in components if any(
            p["id"] in workspace_members and purl_for(p) == c["bom-ref"]
            for p in packages
        )
    ]

    deps = []
    resolve = meta.get("resolve") or {}
    for node in resolve.get("nodes", []):
        ref = by_id.get(node.get("id"))
        if not ref:
            continue
        depends_on = sorted(
            by_id[d] for d in node.get("dependencies", []) if d in by_id
        )
        entry = {"ref": ref}
        if depends_on:
            entry["dependsOn"] = depends_on
        deps.append(entry)
    deps.sort(key=lambda d: d["ref"])

    bom = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": serial,
        "version": 1,
        "metadata": {
            "tools": [
                {"vendor": "quand", "name": "generate-sbom.py", "version": "1"}
            ],
        },
        "components": components,
        "dependencies": deps,
    }
    if root_components:
        bom["metadata"]["component"] = dict(root_components[0], type="application")

    text = json.dumps(bom, indent=2, sort_keys=False) + "\n"
    # Fail-closed sanity: a local absolute path must never leak into an SBOM.
    for bad in ("C:\\", "D:\\", "/Users/", "/home/"):
        if bad in text:
            sys.stderr.write("refusing to write SBOM containing local path %r\n" % bad)
            return 1
    with open(args.output, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
    print("SBOM written: %s (%d components)" % (args.output, len(components)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
