#!/usr/bin/env python3
"""CUP key helper for Ignis (ML-DSA-44, the algorithm Chromium 159's components/client_update_protocol/cup.cc verifies).

  cup_key_tool.py gen --version 1 --out-dir keys/       make a key pair: cup1.private.pem (mode 600), cup1.public.pem, cup1.public.der
  cup_key_tool.py cc  --pub keys/cup1.public.pem --version 1
        prints the C++ that replaces kCupKeyVersion / kCupPublicKey in components/update_client/request_sender.cc
  cup_key_tool.py check --source components/update_client/request_sender.cc --pub keys/cup1.public.pem --version 1
        exits 0 only if that source file pins exactly this key and version (use it in CI before building a release)

The private key must live in a KMS/HSM or on the signing host only; the server reads it from the path in releases.json.
"""
import argparse
import os
import re
import subprocess
import sys

HEADER = bytes.fromhex("30820532300b06096086480165030403110382052100")      # SPKI prefix of an ML-DSA-44 key (22 bytes)


def pub_der(path):
    return subprocess.run(["openssl", "pkey", "-pubin", "-in", path, "-outform", "DER"] if path.endswith(".pem") else ["cat", path],
                          capture_output=True, check=True).stdout


def cc(der, version):
    assert len(der) == 1334 and der.startswith(HEADER), "not an ML-DSA-44 SubjectPublicKeyInfo"
    rows = ["    " + " ".join("0x%02x," % b for b in der[i:i + 12]) for i in range(0, len(der), 12)]
    return ("// This is a ML-DSA-44 SubjectPublicKeyInfo.\nconstexpr int kCupKeyVersion = %d;\n"
            "constexpr auto kCupPublicKey = std::to_array<uint8_t>({\n%s\n});\n" % (version, "\n".join(rows)))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    g = sub.add_parser("gen")
    g.add_argument("--version", type=int, required=True)
    g.add_argument("--out-dir", required=True)
    c = sub.add_parser("cc")
    c.add_argument("--pub", required=True)
    c.add_argument("--version", type=int, required=True)
    k = sub.add_parser("check")
    k.add_argument("--source", required=True)
    k.add_argument("--pub", required=True)
    k.add_argument("--version", type=int, required=True)
    a = ap.parse_args()
    if a.cmd == "gen":
        os.makedirs(a.out_dir, exist_ok=True)
        priv = os.path.join(a.out_dir, "cup%d.private.pem" % a.version)
        if os.path.exists(priv):
            sys.exit("refusing to overwrite " + priv)
        old = os.umask(0o077)
        subprocess.run(["openssl", "genpkey", "-algorithm", "ML-DSA-44", "-out", priv], check=True)
        os.umask(old)
        pem = os.path.join(a.out_dir, "cup%d.public.pem" % a.version)
        subprocess.run(["openssl", "pkey", "-in", priv, "-pubout", "-out", pem], check=True)
        der = pub_der(pem)
        open(os.path.join(a.out_dir, "cup%d.public.der" % a.version), "wb").write(der)
        print("private key (keep secret):", priv, "\npublic key:", pem, "(%d bytes DER)" % len(der))
    elif a.cmd == "cc":
        print(cc(pub_der(a.pub), a.version), end="")
    else:
        src = open(a.source).read()
        m = re.search(r"kCupKeyVersion = (\d+);.*?kCupPublicKey = std::to_array<uint8_t>\(\{(.*?)\}\);", src, re.S)
        if not m:
            sys.exit("source has no kCupPublicKey")
        pinned = bytes(int(x, 16) for x in re.findall(r"0x([0-9a-fA-F]{2})", m.group(2)))
        ok = int(m.group(1)) == a.version and pinned == pub_der(a.pub)
        print("pinned key version %s, %d bytes: %s" % (m.group(1), len(pinned), "MATCHES" if ok else "DOES NOT MATCH"))
        sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
