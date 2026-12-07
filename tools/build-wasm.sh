#!/usr/bin/env bash
# 构建全部 hmod：cargo -> wasm -> ABI 校验 -> 打包 .hmod
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
loader="${LOADER:-starling}"
out="${OUT:-$root/dist/$loader}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/$loader}"
mkdir -p "$out"

for d in "$root"/mods/*/; do
  id="$(basename "$d")"
  if [ "$loader" = "sunrise" ]; then
    feat="--features hmod-abi/sunrise"
  else
    feat=""
  fi
  ( cd "$d" && cargo build --release --target wasm32-unknown-unknown --quiet $feat )
  wasm="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/hmod_${id//-/_}.wasm"
  python3 "$root/tools/check_wasm_abi.py" "$wasm"
  python3 "$root/tools/pack_hmod.py" "$id" "$wasm" "$d/horizon-mod.toml" "$out/$id.hmod"
done

echo "加载器：$loader  产物："
ls -l "$out"
