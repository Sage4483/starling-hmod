#!/usr/bin/env python3
"""把 wasm + horizon-mod.toml 打成一个 .hmod（zip，固定时间戳保证可重现）。"""
import sys, zipfile

id_, wasm, manifest, out = sys.argv[1:5]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    for arc, path in (("horizon-mod.toml", manifest), ("mod.wasm", wasm)):
        zi = zipfile.ZipInfo(arc, date_time=(1980, 1, 1, 0, 0, 0))
        zi.compress_type = zipfile.ZIP_DEFLATED
        z.writestr(zi, open(path, "rb").read())
print(f"{out}: {id_} ok")
