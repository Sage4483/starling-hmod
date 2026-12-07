#!/usr/bin/env bash
# 构建全部 hmod：cargo -> wasm -> ABI 校验 -> 打包 .hmod
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="${OUT:-$root/dist}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
mkdir -p "$out"

for d in "$root"/mods/*/; do
  id="$(basename "$d")"
  ( cd "$d" && cargo build --release --target wasm32-unknown-unknown --quiet )
  wasm="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/hmod_${id//-/_}.wasm"
  python3 "$root/tools/check_wasm_abi.py" "$wasm"
  python3 "$root/tools/pack_hmod.py" "$id" "$wasm" "$d/horizon-mod.toml" "$out/$id.hmod"
done

echo "产物："
ls -l "$out"
