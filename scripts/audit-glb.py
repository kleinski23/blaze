"""List every GLB with size, triangles and textures, and whether the game or workspace mentions it.

Run from the project root: python scripts/audit-glb.py [root ...]
A file counts as mentioned when its stem appears as a whole word in src/, web/ or desktop/ text files.
Names built at runtime (format!("farm/flora/{name}.glb")) still show up when the stem is listed in data.
"""
import glob, json, os, re, struct, sys

roots = sys.argv[1:] or ["assets/farm", "assets/swordsman"]
text = ""
for pat in ("src/**/*.rs", "web/**/*.js", "web/**/*.json", "web/**/*.html", "desktop/*.cjs"):
    for f in glob.glob(pat, recursive=True):
        text += open(f, encoding="utf-8", errors="ignore").read() + "\n"

def info(path):
    b = open(path, "rb").read()
    n = struct.unpack("<I", b[12:16])[0]
    j = json.loads(b[20:20 + n])
    tris = sum(j["accessors"][p["indices"]]["count"] // 3 if "indices" in p else 0
               for m in j.get("meshes", []) for p in m["primitives"])
    tex = 0
    for i in j.get("images", []):
        v = j["bufferViews"][i["bufferView"]] if "bufferView" in i else None
        tex += v["byteLength"] if v else 0
    return len(b), tris, tex

rows = []
for r in roots:
    for f in glob.glob(r + "/**/*.glb", recursive=True):
        try:
            size, tris, tex = info(f)
        except Exception as e:
            size, tris, tex = os.path.getsize(f), -1, 0
        stem = os.path.splitext(os.path.basename(f))[0]
        used = bool(re.search(r"(?<![\w-])" + re.escape(stem) + r"(?![\w-])", text))
        rows.append((f.replace("\\", "/"), size, tris, tex, used))

rows.sort(key=lambda r: -r[1])
mb = lambda n: n / 1e6
print(f"{len(rows)} files, {mb(sum(r[1] for r in rows)):.1f} MB, {sum(max(r[2],0) for r in rows):,} tris")
unused = [r for r in rows if not r[4]]
print(f"not mentioned: {len(unused)} files, {mb(sum(r[1] for r in unused)):.1f} MB\n")
print("== by folder (MB, files, unmentioned MB) ==")
by = {}
for f, s, t, x, u in rows:
    d = os.path.dirname(f); a = by.setdefault(d, [0, 0, 0]); a[0] += s; a[1] += 1; a[2] += 0 if u else s
for d, a in sorted(by.items(), key=lambda kv: -kv[1][0])[:15]:
    print(f"{mb(a[0]):7.1f} {a[1]:4d} {mb(a[2]):7.1f}  {d}")
print("\n== top 25 by size (MB, ktris, tex MB, used) ==")
for f, s, t, x, u in rows[:25]:
    print(f"{mb(s):6.1f} {t/1000:7.1f} {mb(x):5.1f} {'yes' if u else 'NO '}  {f}")
print("\n== top 25 by triangles ==")
for f, s, t, x, u in sorted(rows, key=lambda r: -r[2])[:25]:
    print(f"{t/1000:7.1f}k {mb(s):6.1f}MB {'yes' if u else 'NO '}  {f}")
