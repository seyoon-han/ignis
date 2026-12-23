#!/usr/bin/env python3
"""Pack a directory (or an existing zip) into a CRX3 file signed with YOUR package key.

The updater and the browser's component updater only accept CRX3 packages whose proof key is the
one pinned in the build (`crx_pkhash` in chrome/updater/branding.gni).  Format and signature input
follow components/crx_file/crx3.proto and crx_verifier.cc:

    "Cr24" | u32le 3 | u32le header_size | CrxFileHeader | zip archive
    every proof signs  "CRX3 SignedData\\0" | u32le len(signed_header) | signed_header | archive
    signed_header = SignedData{crx_id = first 16 bytes of sha256(SPKI of the proof key)}

Uses only the standard library and the `openssl` CLI.  A test key is made with:
    openssl ecparam -name prime256v1 -genkey -noout -out pkg.pem        (ecdsa, default)
    openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out pkg.pem   (use --alg rsa)

    make_crx3.py pack --dir payload/ --key pkg.pem --out ignis.crx3 [--alg ecdsa|rsa]
    make_crx3.py pkhash --key pkg.pem          # prints crx_pkhash (base64) and the extension-style id
"""
import argparse
import base64
import hashlib
import os
import struct
import subprocess
import sys
import zipfile

CONTEXT = b"CRX3 SignedData\x00"


def varint(n):
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        out.append(b | (0x80 if n else 0))
        if not n:
            return bytes(out)


def field(number, payload):                    # wire type 2: length delimited
    return varint(number << 3 | 2) + varint(len(payload)) + payload


def spki_der(key_path):
    return subprocess.run(["openssl", "pkey", "-in", key_path, "-pubout", "-outform", "DER"],
                          capture_output=True, check=True).stdout


def sign(key_path, data):
    """RSA: PKCS#1 v1.5 + SHA-256; EC: ECDSA P-256 + SHA-256 (DER).  Both are what crx_verifier.cc checks."""
    return subprocess.run(["openssl", "dgst", "-sha256", "-sign", key_path], input=data,
                          capture_output=True, check=True).stdout


def zip_dir(directory):
    """Deterministic zip (fixed timestamps, sorted names), keeps the executable bit of install scripts."""
    import io
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for root, dirs, files in os.walk(directory):
            dirs.sort()
            for name in sorted(files):
                full = os.path.join(root, name)
                info = zipfile.ZipInfo(os.path.relpath(full, directory).replace(os.sep, "/"), (2020, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                info.external_attr = (os.stat(full).st_mode & 0o777) << 16
                with open(full, "rb") as f:
                    z.writestr(info, f.read())
    return buf.getvalue()


def build_crx3(archive, key_path, alg="ecdsa"):
    spki = spki_der(key_path)
    crx_id = hashlib.sha256(spki).digest()[:16]
    signed_header = field(1, crx_id)                                  # SignedData.crx_id
    message = CONTEXT + struct.pack("<I", len(signed_header)) + signed_header + archive
    proof = field(1, spki) + field(2, sign(key_path, message))        # AsymmetricKeyProof
    header = field(2 if alg == "rsa" else 3, proof) + field(10000, signed_header)
    return b"Cr24" + struct.pack("<II", 3, len(header)) + header + archive


def pkhash(key_path):
    spki = spki_der(key_path)
    digest = hashlib.sha256(spki).digest()
    ext_id = "".join(chr(ord("a") + int(c, 16)) for c in digest[:16].hex())
    return base64.b64encode(digest).decode(), ext_id


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("pack")
    p.add_argument("--dir")
    p.add_argument("--zip")
    p.add_argument("--key", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--alg", choices=["ecdsa", "rsa"], default="ecdsa")
    h = sub.add_parser("pkhash")
    h.add_argument("--key", required=True)
    args = ap.parse_args(argv)
    if args.cmd == "pkhash":
        b64, ext_id = pkhash(args.key)
        print("crx_pkhash (base64 sha256 of the SPKI) =", b64)
        print("extension-style id of the key          =", ext_id)
        return 0
    if bool(args.dir) == bool(args.zip):
        ap.error("give exactly one of --dir / --zip")
    archive = zip_dir(args.dir) if args.dir else open(args.zip, "rb").read()
    crx = build_crx3(archive, args.key, args.alg)
    with open(args.out, "wb") as f:
        f.write(crx)
    print("wrote %s  size=%d  sha256=%s" % (args.out, len(crx), hashlib.sha256(crx).hexdigest()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
