"""Pack a folder into the payload onefile/launcher.rs carries.

    python onefile/pack.py <folder> <payload file>

Prints the payload's content id. Layout, little-endian: "ABZ1", u32 count, then
per file u16 name length, name, u32 size, u32 packed size, u32 CRC-32, raw
DEFLATE data.
"""
import hashlib
import pathlib
import struct
import sys
import zlib


def main():
    root, out = map(pathlib.Path, sys.argv[1:])
    files = sorted(p for p in root.rglob('*') if p.is_file())
    if not files:
        sys.exit(f'nothing to pack in {root}')
    body = bytearray(b'ABZ1' + struct.pack('<I', len(files)))
    for path in files:
        name = path.relative_to(root).as_posix().encode()
        data = path.read_bytes()
        deflate = zlib.compressobj(9, zlib.DEFLATED, -15)
        packed = deflate.compress(data) + deflate.flush()
        body += struct.pack('<H', len(name)) + name
        body += struct.pack('<III', len(data), len(packed), zlib.crc32(data)) + packed
    out.write_bytes(body)
    print(hashlib.sha256(body).hexdigest()[:16])


main()
