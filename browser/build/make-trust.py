#!/usr/bin/env python3
"""make-trust.py DIR [--sequence N] [entry ...]: the trust list of your own builds of the runtime.

The runtime reads a small signed list beside itself, `ignis-iwa-trust`: games that may no longer start, keys that were
changed, names of publishers. It believes only the key whose public half is compiled into it (GN argument
`ignis_iwa_trust_public_key`). This script makes that key for you at its first run:

    DIR/private.hex       the key. Whoever has it can block games on every runtime you built. Keep it to yourself.
    DIR/public.hex        for args.gn (build.py puts it in)
    DIR/ignis-iwa-trust   the signed list, to lie beside the browser's program, or in Ignis.app/Contents/Resources

Entries: "block <bundle id>", "rotate <bundle id> <base64 key>", "name <bundle id> <name of the publisher>".
A list replaces an older one only with a higher --sequence.

Ed25519 as written down in RFC 8032, with Python's own numbers, so that nothing has to be installed. It is slow and its
time depends on the key: right for a list you sign now and then on your own computer, wrong for a server.
"""
import argparse, hashlib, os, pathlib, secrets

P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P


def add(a, b):
    A, B = (a[1] - a[0]) * (b[1] - b[0]) % P, (a[1] + a[0]) * (b[1] + b[0]) % P
    C, E = 2 * a[3] * b[3] * D % P, 2 * a[2] * b[2] % P
    e, f, g, h = B - A, E - C, E + C, B + A
    return e * f % P, g * h % P, f * g % P, e * h % P


def times(s, point):
    out = (0, 1, 1, 0)
    while s:
        if s & 1:
            out = add(out, point)
        point, s = add(point, point), s >> 1
    return out


def packed(point):
    z = pow(point[2], P - 2, P)
    x, y = point[0] * z % P, point[1] * z % P
    return (y | (x & 1) << 255).to_bytes(32, 'little')


def root(y):
    """The even x of the point with this y."""
    x2 = (y * y - 1) * pow(D * y * y + 1, P - 2, P) % P
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P:
        x = x * pow(2, (P - 1) // 4, P) % P
    return P - x if x & 1 else x


GY = 4 * pow(5, P - 2, P) % P
G = (root(GY), GY, 1, root(GY) * GY % P)
number = lambda *parts: int.from_bytes(hashlib.sha512(b''.join(parts)).digest(), 'little') % L


def sign(seed, text):
    h = hashlib.sha512(seed).digest()
    a = int.from_bytes(h[:32], 'little') & (1 << 254) - 8 | 1 << 254
    public = packed(times(a, G))
    r = number(h[32:], text)
    first = packed(times(r, G))
    return public, first + ((r + number(first, public, text) * a) % L).to_bytes(32, 'little')


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('dir', type=pathlib.Path)
    p.add_argument('--sequence', type=int, default=1)
    p.add_argument('entries', nargs='*')
    o = p.parse_args()
    if o.sequence < 1:
        p.error('--sequence starts at 1')
    # The first example of RFC 8032: this computer's arithmetic is right.
    seed = bytes.fromhex('9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60')
    assert sign(seed, b'')[0].hex() == 'd75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a'
    o.dir.mkdir(parents=True, exist_ok=True)
    key = o.dir / 'private.hex'
    if not key.exists():
        with os.fdopen(os.open(key, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'w') as f:
            f.write(secrets.token_hex(32) + '\n')
        print(f'new key in {key}: keep it to yourself')
    text = f'IGNIS-IWA-TRUST-V1\n{o.sequence}\n' + ''.join(e + '\n' for e in o.entries)
    public, signature = sign(bytes.fromhex(key.read_text().strip()), text.encode())
    (o.dir / 'ignis-iwa-trust').write_bytes(signature + text.encode())
    (o.dir / 'public.hex').write_text(public.hex() + '\n')
    print(f'sequence {o.sequence}, public key {public.hex()}')


if __name__ == '__main__':
    main()
