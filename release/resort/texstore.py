"""texstore.py: our pictures in the game's texture stores (".ttpf"), put in by copying.

A picture of ours ships as a ".tex" file: every size of it, already in the game's block format and packed the way a store holds it. Nothing has to be
encoded on the player's PC. Before this, 461 PNGs went through an encoder that uses one core: hours for the first start (29 December 2026, a teammate's
report), and it had to be repeated because the start file gave up after an hour. Copying the three stores with our pictures in takes a minute.

The layout of a store follows the public source of vicerpf 0.7.0 (MIT, src/ttpf.rs), and so do the rules for changing one: chunk words in ascending
virtual order, a picture of the same form keeps its virtual place, a new one goes to the end, the tables grow by whole 4 KiB. `same` compares two
stores picture by picture; the test beside this file checks a store written here against one written by vicerpf itself.

    Store(path)                     the tables of a store, checked
    take(store, key, note)          one picture out of a store as the bytes of a ".tex" file
    Tex(path)                       a ".tex" file: only its first lines are read until its bytes are needed
    write(store, texs, out)         a new store with these pictures in it, checked after writing
"""
import array
import hashlib
import json
import sys
import zlib
from bisect import bisect_left, bisect_right
from pathlib import Path

MAGIC = b'LTX1'
ZLIB = 8                        # a packed chunk's codec; 0 is a plain one
BLOCK = 1 << 24


class Bad(Exception):
    """A file that is not what it should be."""


def vstart(w):
    return (w >> 18) & 0x3FFFFF000


def off(w):
    return (w & 0xFFFFFF) << 8


def codec(w):
    return (w >> 26) & 15


def pad(w):
    return w >> 52


def u32(b, at):
    return int.from_bytes(b[at:at + 4], 'little')


def words_of(b):
    a = array.array('Q')
    a.frombytes(b)
    if sys.byteorder != 'little':
        a.byteswap()
    return a


def bytes_of(a):
    if sys.byteorder != 'little':
        a = array.array('Q', a)
        a.byteswap()
    return a.tobytes()


class Store:
    """A store's tables: the chunk words, and the index of its pictures (a form of 16 bytes and a key each, in the order of the keys)."""

    def __init__(self, path):
        self.path = Path(path)
        size = self.path.stat().st_size
        with open(self.path, 'rb') as f:
            h = f.read(16)
            if h[:4] != b'RDS5' or len(h) < 16:
                raise Bad('%s is not a texture store' % self.path.name)
            n = u32(h, 4)
            if not 3 <= n < 1 << 24:
                raise Bad('%s: a table of %d words' % (self.path.name, n))
            raw = f.read(8 * n)
            if len(raw) != 8 * n:
                raise Bad('%s ends inside its table' % self.path.name)
            w = self.words = words_of(raw)
            if size >= 1 << 32 or off(w[n - 1]) != size:
                raise Bad('%s: its table says %d bytes, the file has %d' % (self.path.name, off(w[n - 1]), size))
            self.first = off(w[1])
            f.seek(0)
            self.head = f.read(self.first)
        self.n = n
        self.starts = [vstart(x) for x in w[1:]]
        for k in range(1, n - 1):
            a, b = w[k], w[k + 1]
            if self.starts[k] <= self.starts[k - 1] or off(b) <= off(a) or pad(a) >= off(b) - off(a) or codec(a) > ZLIB:
                raise Bad('%s: chunk %d is out of order' % (self.path.name, k))
        at = self.at = (w[0] & 0xFFFFFFFF) << 8
        e = self.head[at:at + 16]
        if self.first < 16 + 8 * n or e[:4] != b'ETPF' or not e[5] & 2:
            raise Bad('%s has no index where it should be' % self.path.name)
        self.count = c = u32(e, 8)
        if c >= 1 << 20 or at + 16 + 24 * c > self.first:
            raise Bad('%s: an index of %d pictures' % (self.path.name, c))
        self.descs = [self.head[at + 16 + 16 * i:at + 32 + 16 * i] for i in range(c)]
        self.keys = list(words_of(self.head[at + 16 + 16 * c:at + 16 + 24 * c]))
        self.where = {k: i for i, k in enumerate(self.keys)}
        self._long = None

    def page(self, i):
        """Where picture i starts in the virtual room."""
        return (u32(self.descs[i], 8) & 0x1FFFFF) << 12

    def long(self, i):
        """The virtual length of picture i: the shortest way to a next picture among all of its form (after one of ours a chunk nobody reads may follow)."""
        if self._long is None:
            order = sorted(self.page(j) for j in range(self.count))
            end = self.starts[-1]
            self._long = {}
            for j in range(self.count):
                v = self.page(j)
                q = bisect_right(order, v)
                gap = (order[q] if q < len(order) else end) - v
                form = self.descs[j][:8]
                if gap > 0 and gap < self._long.get(form, 1 << 62):
                    self._long[form] = gap
        return self._long[self.descs[i][:8]]

    def chunk(self, v):
        """The number of the word whose chunk starts at virtual place v (the end word for the end)."""
        q = bisect_left(self.starts, v)
        if q == len(self.starts) or self.starts[q] != v:
            raise Bad('%s: no chunk starts at %x' % (self.path.name, v))
        return q + 1

    def chunks(self, i):
        """The words of picture i: the first, and the one after the last."""
        v = self.page(i)
        return self.chunk(v), self.chunk(v + self.long(i))


def form_of(desc):
    """Width, height, format number and tile mode of a picture's form, for people."""
    a, b = u32(desc, 0), u32(desc, 4)
    return (a & 0x3FFF) + 1, ((a >> 14) & 0x3FFF) + 1, (b & 0x3FF) >> 3, (b >> 24) & 15


def take(st, key, note, f=None):
    """The bytes of a ".tex" file for picture `key` of store `st`. `note`: the checksum of the PNG it was made from."""
    i = st.where.get(key)
    if i is None:
        raise Bad('%s has no picture %016x' % (st.path.name, key))
    k0, k1 = st.chunks(i)
    own = f is None
    f = f or open(st.path, 'rb')
    try:
        rows, blob = [], []
        for k in range(k0, k1):
            w, nxt = st.words[k], st.words[k + 1]
            v = vstart(nxt) - vstart(w)
            f.seek(off(w))
            raw = f.read(off(nxt) - off(w) - pad(w))
            if codec(w) == ZLIB:
                d = zlib.decompressobj()
                if len(d.decompress(raw)) != v or not d.eof:
                    raise Bad('%016x: chunk %d does not unpack to %d bytes' % (key, k, v))
                raw = raw[:len(raw) - len(d.unused_data)]
            elif codec(w) == 0:
                raw = zlib.compress(raw[:v], 9)
            else:
                raise Bad('%016x is packed in the game\'s own way: it is not one of ours' % key)
            rows.append([v, len(raw)])
            blob.append(raw)
    finally:
        if own:
            f.close()
    return tex_bytes(key, st.path.name, bytes(st.descs[i]), rows, b''.join(blob), note)


def tex_bytes(key, store, desc, rows, blob, note):
    w, h, fmt, tile = form_of(desc)
    desc = desc[:8] + (u32(desc, 8) & ~0x1FFFFF).to_bytes(4, 'little') + desc[12:]        # its place in a store is not part of it
    head = json.dumps({'key': '%016x' % key, 'store': store, 'size': [w, h], 'format': fmt, 'tile': tile, 'form': desc.hex(), 'chunks': rows,
                       'png': note, 'sum': hashlib.sha256(blob).hexdigest()}, separators=(',', ':')).encode()
    return MAGIC + len(head).to_bytes(4, 'little') + head + blob


class Tex:
    """A ".tex" file. Its head is read at once, its bytes when they are asked for, and then they are checked."""

    def __init__(self, path):
        self.path = Path(path)
        with open(self.path, 'rb') as f:
            m = f.read(8)
            if m[:4] != MAGIC:
                raise Bad('%s is not a picture for a store' % self.path.name)
            n = u32(m, 4)
            if n > 1 << 20:
                raise Bad('%s is damaged' % self.path.name)
            q = json.loads(f.read(n))
        self.at = 8 + n
        self.key, self.store, self.size = int(q['key'], 16), q['store'], tuple(q['size'])
        self.desc = bytes.fromhex(q['form'])
        self.chunks = [(int(v), int(c)) for v, c in q['chunks']]
        self.png, self.sum = q['png'], q['sum']
        self.long = sum(v for v, _ in self.chunks)
        self.stored = sum(c for _, c in self.chunks)
        if len(self.desc) != 16 or not self.chunks or self.path.stat().st_size != self.at + self.stored or any(v % 4096 for v, _ in self.chunks):
            raise Bad('%s is damaged' % self.path.name)

    def blob(self):
        with open(self.path, 'rb') as f:
            f.seek(self.at)
            b = f.read(self.stored)
        if len(b) != self.stored or hashlib.sha256(b).hexdigest() != self.sum:
            raise Bad('%s is damaged' % self.path.name)
        return b


def index_at(n):
    """Where the index goes after a table of n words (the game reads the 16 bytes after the table too; the index starts on 256 bytes)."""
    return (16 + 8 * n + 16 + 255) // 256 * 256


def write(st, texs, out, tell=None):
    """A store like `st` with the pictures `texs` in it, at `out`. A picture of the same form keeps its place, any other goes to the end; an old one of
    another form is taken out of the index and its chunks stay unread. Everything else keeps its bytes. Returns (kept places, added)."""
    n, w = st.n, st.words
    place, adds, gone = {}, [], set()
    seen = set()
    for t in texs:
        if t.key in seen:
            raise Bad('%016x comes twice' % t.key)
        seen.add(t.key)
        i = st.where.get(t.key)
        if i is not None:
            if st.descs[i][:8] == t.desc[:8]:
                k0, k1 = st.chunks(i)
                if [vstart(w[k + 1]) - vstart(w[k]) for k in range(k0, k1)] == [v for v, _ in t.chunks]:
                    place[k0] = t
                    continue
            gone.add(i)
        adds.append(t)
    head = bytearray(st.head)
    total = n + sum(len(t.chunks) for t in adds)
    v = end = st.starts[-1]
    if adds:
        rows = [(st.keys[i], st.descs[i]) for i in range(st.count) if i not in gone]
        for t in adds:
            rows.append((t.key, t.desc[:8] + ((u32(t.desc, 8) & ~0x1FFFFF) | v >> 12).to_bytes(4, 'little') + t.desc[12:]))
            v += t.long
        rows.sort(key=lambda r: r[0])
        if len(rows) > 0xFFFF:
            raise Bad('a store holds at most 65,535 pictures')
        at, new = st.at, index_at(total)
        q = bytearray(new)
        q[:16] = head[:16]
        q += head[at:at + 16]
        q[new + 8:new + 12] = len(rows).to_bytes(4, 'little')
        q += b''.join(d for _, d in rows) + b''.join(k.to_bytes(8, 'little') for k, _ in rows) + head[at + 16 + 24 * st.count:]
        grown = max(0, len(q) - len(head))
        q += bytes(len(head) + (grown + 0xFFF) // 0x1000 * 0x1000 - len(q))
        head = q
    words = array.array('Q', w)
    pos, plan, k = len(head), [], 1
    while k < n - 1:
        t = place.get(k)
        if t is None:
            a, b = off(w[k]), off(w[k + 1])
            words[k] = (w[k] & ~0xFFFFFF) | pos >> 8
            if plan and plan[-1][0] == 'copy' and plan[-1][2] == a:
                plan[-1][2] = b
            else:
                plan.append(['copy', a, b])
            pos += b - a
            k += 1
            continue
        fill = []
        for j, (_, c) in enumerate(t.chunks):
            p = (off(w[k + j + 1]) - (pos + c)) & 0xFFF              # the chunks after it keep their place within a 4 KiB page
            words[k + j] = (w[k + j] & 0x000FFFFFC0000000) | p << 52 | ZLIB << 26 | pos >> 8
            fill.append(p)
            pos += c + p
        plan.append(['tex', t, fill])
        k += len(t.chunks)
    if adds:
        words.pop()
        for t in adds:
            fill = []
            for long, c in t.chunks:
                p = -c & 0xFF
                words.append((end >> 12) << 30 | p << 52 | ZLIB << 26 | pos >> 8)
                fill.append(p)
                pos += c + p
                end += long
            plan.append(['tex', t, fill])
        words.append((w[n - 1] & ~0x000FFFFFC0FFFFFF) | (end >> 12) << 30 | pos >> 8)
        words[0] = (w[0] & ~0xFFFFFFFF) | index_at(total) >> 8
        head[4:8] = len(words).to_bytes(4, 'little')
        head[8:16] = ((int.from_bytes(head[8:16], 'little') & ~0xFFFFFFFFFF) | end).to_bytes(8, 'little')
    else:
        words[n - 1] = (w[n - 1] & ~0xFFFFFF) | pos >> 8
    if pos >= 1 << 32:
        raise Bad('the store would be %d bytes, and the game reads places of 32 bits' % pos)
    if end >> 12 >= 1 << 21:
        raise Bad("the store's virtual room would pass 8 GiB")
    head[16:16 + 8 * len(words)] = bytes_of(words)
    out = Path(out)
    buf = memoryview(bytearray(BLOCK))
    done = 0
    with open(st.path, 'rb', buffering=0) as src, open(out, 'wb', buffering=0) as dst:
        put_all(dst, head)
        for what in plan:
            if what[0] == 'copy':
                src.seek(what[1])
                left = what[2] - what[1]
                while left:
                    m = src.readinto(buf[:min(left, BLOCK)])
                    if not m:
                        raise Bad('%s ended early' % st.path.name)
                    put_all(dst, buf[:m])
                    left -= m
                    done += m
                    if tell:
                        tell(done, pos)
                continue
            t, fill, b, at = what[1], what[2], what[1].blob(), 0
            q = bytearray()
            for (_, c), p in zip(t.chunks, fill):
                q += b[at:at + c] + bytes(p)
                at += c
            put_all(dst, q)
            done += len(q)
            if tell:
                tell(done, pos)
    check(out, texs)
    return len(place), len(adds)


def put_all(f, b):
    b = memoryview(b)
    while b:
        b = b[f.write(b):]


def check(path, texs):
    """The store just written, read again: its tables as the game reads them, and each picture's packed bytes."""
    st = Store(path)
    with open(path, 'rb') as f:
        for t in texs:
            i = st.where.get(t.key)
            if i is None or st.descs[i][:8] != t.desc[:8]:
                raise Bad('%016x is not in the new store' % t.key)
            k = st.chunk(st.page(i))
            got = hashlib.sha256()
            for j, (v, c) in enumerate(t.chunks):
                x, y = st.words[k + j], st.words[k + j + 1]
                if vstart(y) - vstart(x) != v or off(y) - off(x) - pad(x) != c or codec(x) != ZLIB:
                    raise Bad('%016x stands wrong in the new store' % t.key)
                f.seek(off(x))
                got.update(f.read(c))
            if got.hexdigest() != t.sum:
                raise Bad('%016x does not read back as written' % t.key)


def same(a, b, keys=None):
    """The keys whose pictures differ between two stores: other form, or other bytes once unpacked (packed ones of the game's own kind as they are)."""
    a, b, out = Store(a), Store(b), []
    with open(a.path, 'rb') as fa, open(b.path, 'rb') as fb:
        for key in sorted(set(a.where) | set(b.where)) if keys is None else keys:
            i, j = a.where.get(key), b.where.get(key)
            if i is None or j is None or a.descs[i][:8] != b.descs[j][:8]:
                out.append(key)
                continue
            if unpacked(a, i, fa) != unpacked(b, j, fb):
                out.append(key)
    return out


def unpacked(st, i, f):
    k0, k1 = st.chunks(i)
    h = hashlib.sha256()
    for k in range(k0, k1):
        w, nxt = st.words[k], st.words[k + 1]
        v = vstart(nxt) - vstart(w)
        f.seek(off(w))
        raw = f.read(off(nxt) - off(w) - pad(w))
        h.update(zlib.decompressobj().decompress(raw) if codec(w) == ZLIB else raw[:v] if codec(w) == 0 else raw)
    return h.digest()
