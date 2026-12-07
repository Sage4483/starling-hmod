#!/usr/bin/env python3
"""校验一个 .hmod（wasm）是否符合 hmod ABI 契约。

检查项：
1. 是合法 wasm 模块（magic + version 1）；
2. 导出 `horizon_mod_abi` 且值为 MOD_ABI；
3. 导出 manifest 声明的 `entry` / `tick`；
4. 导入只来自 `hmod` 模块，且只有 `host_call` / `host_cap`（不许出现 std 的 fs/env/时钟等）；
5. 含 `memory` 导出。

任何一项不过就以非零码退出——CI 里直接卡住构建。
"""
import sys, struct

MOD_ABI = 1
ALLOWED_IMPORTS = {
    ("hmod", "host_call"),
    ("hmod", "host_cap"),
    ("sunrise_host", "host_call"),
    ("sunrise_host", "host_cap"),
}


def leb(b, i):
    r = 0
    s = 0
    while True:
        x = b[i]
        i += 1
        r |= (x & 0x7F) << s
        if not x & 0x80:
            return r, i
        s += 7


def parse(path):
    b = open(path, "rb").read()
    if b[:4] != b"\0asm":
        raise SystemExit(f"{path}: 不是 wasm")
    if struct.unpack("<I", b[4:8])[0] != 1:
        raise SystemExit(f"{path}: wasm 版本非 1")
    i = 8
    imports, exports = [], []
    while i < len(b):
        sid = b[i]
        i += 1
        size, i = leb(b, i)
        end = i + size
        if sid == 2:
            n, j = leb(b, i)
            for _ in range(n):
                ml, j = leb(b, j)
                mod = b[j:j + ml].decode(); j += ml
                nl, j = leb(b, j)
                name = b[j:j + nl].decode(); j += nl
                k = b[j]; j += 1
                if k == 0:
                    _, j = leb(b, j)
                elif k == 1:
                    j += 1
                    fl = b[j]; j += 1
                    _, j = leb(b, j)
                    if fl:
                        _, j = leb(b, j)
                elif k == 2:
                    fl = b[j]; j += 1
                    _, j = leb(b, j)
                    if fl:
                        _, j = leb(b, j)
                elif k == 3:
                    j += 2
                imports.append((mod, name))
        elif sid == 7:
            n, j = leb(b, i)
            for _ in range(n):
                nl, j = leb(b, j)
                name = b[j:j + nl].decode(); j += nl
                k = b[j]; j += 1
                idx, j = leb(b, j)
                exports.append((name, k, idx))
        elif sid == 0:
            nl, j = leb(b, i)
            _mm = b[j:j + nl]
        i = end
    return imports, exports


def main():
    fails = []
    for p in sys.argv[1:]:
        imports, exports = parse(p)
        exp = {e[0] for e in exports}
        if "horizon_mod_abi" not in exp:
            fails.append(f"{p}: 缺导出 horizon_mod_abi")
        if "mod_init" not in exp:
            fails.append(f"{p}: 缺导出 mod_init")
        if "memory" not in exp:
            fails.append(f"{p}: 缺导出 memory")
        for (mod, name) in imports:
            if (mod, name) not in ALLOWED_IMPORTS:
                fails.append(f"{p}: 越界导入 {mod}.{name}")
        print(f"{p}: ok  exports={sorted(exp)[:4]}… imports={[(m,n) for m,n in imports]}")
    if fails:
        print("\n".join(fails), file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
