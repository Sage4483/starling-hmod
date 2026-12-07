#!/usr/bin/env bash
# 生成本仓库（hmod 线）的签名密钥。**私钥永远不进仓库**，脚本只提供生成动作。
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="${1:?用法: make_keystore.sh <keystore 路径> [别名]}"
alias="${2:-starling-hmod}"

case "$(realpath -m "$out")" in
  "$root"/*) echo "拒绝：keystore 不能放在仓库目录里（$root）" >&2; exit 1 ;;
esac
if [ -e "$out" ]; then echo "已存在：$out（要换钥匙请先确认轮换规则，换错会导致老用户无法升级）" >&2; exit 1; fi

pw="${KEYSTORE_PASSWORD:-$(python3 -c 'import secrets,string;print("".join(secrets.choice(string.ascii_letters+string.digits) for _ in range(20)))')}"
mkdir -p "$(dirname "$out")"
keytool -genkeypair -keystore "$out" -storepass "$pw" -keypass "$pw" -alias "$alias" \
  -keyalg RSA -keysize 2048 -validity 10000 \
  -dname "CN=Starling hmod, OU=WASM sandbox line, O=Sage4483, C=CN"

cat > "$out.txt" <<EOF
alias    : $alias
storepass: $pw
keypass  : $pw
EOF
chmod 600 "$out" "$out.txt"
echo "已生成：$out"
keytool -list -v -keystore "$out" -storepass "$pw" -alias "$alias" | grep -E "SHA256:|Valid" | head -3
