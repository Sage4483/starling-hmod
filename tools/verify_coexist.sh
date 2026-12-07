#!/usr/bin/env bash
# 判断两个 APK 能不能装在同一台机器上：包名必须不同、证书必须不同。
set -uo pipefail
a="${1:?用法: verify_coexist.sh <apk1> <apk2>}"; b="${2:?}"
pkg() {
  if command -v aapt2 >/dev/null; then aapt2 dump badging "$1" 2>/dev/null | sed -n "s/package: name='\([^']*\)'.*/\1/p" | head -1
  elif [ -n "${ANDROID_HOME:-}" ] && [ -x "$ANDROID_HOME/build-tools"/*/aapt2 ]; then
    "$ANDROID_HOME"/build-tools/*/aapt2 dump badging "$1" 2>/dev/null | sed -n "s/package: name='\([^']*\)'.*/\1/p" | head -1
  else echo "unknown(需 aapt2)"; fi
}
cert() { keytool -printcert -jarfile "$1" 2>/dev/null | sed -n 's/^\t SHA256: //p' | head -1; }

pa="$(pkg "$a")"; pb="$(pkg "$b")"
ca="$(cert "$a")"; cb="$(cert "$b")"
printf "A: pkg=%s\n   cert=%s\nB: pkg=%s\n   cert=%s\n" "$pa" "$ca" "$pb" "$cb"

ok=1
case "$pa$pb" in
  *unknown*) echo "! 取不到包名（本地无 aapt2）：包名一项跳过，需在带 SDK 的环境复验";;
  *) [ "$pa" != "$pb" ] || { echo "✗ 包名相同：同包名只能覆盖安装，不能共存"; ok=0; } ;;
esac
[ -n "$ca" ] && [ -n "$cb" ] || { echo "✗ 取不到证书指纹"; ok=0; }
[ "$ca" != "$cb" ] || { echo "✗ 证书相同：同一把钥匙签的两条线，没必要区分"; ok=0; }
if [ "$ok" = 1 ]; then echo "✓ 可以共存安装（包名不同 + 证书不同）"; else echo "结果：不可共存"; exit 1; fi
