# 签名与共存安装

## 先说结论：只换签名不够，必须同时换包名

Android 判定共存只看两件事：

| 条件 | 结果 |
|---|---|
| 包名相同 + 证书相同 | 正常覆盖升级 |
| 包名相同 + 证书不同 | **装不上**（INSTALL_FAILED_UPDATE_INCOMPATIBLE），必须先卸载旧的 |
| 包名不同 + 证书不同 | 两套并存，各自独立数据目录 |
| 包名不同 + 证书相同 | 也能共存，但没必要，且钥匙一旦泄露两条线一起完蛋 |

所以本仓库的包 = **新包名 + 新证书**，两样都改。

## 本仓库（hmod 线）的固定身份

```
applicationId : io.github.juanluci.starling.hmod
证书 CN       : Starling hmod / OU=WASM sandbox line / O=Sage4483
算法          : RSA 2048, validity 10000 天
对比全模组包  : io.github.juanluci.starling（CN=Starling ZH）
```

包名靠上游现成的变体机制实现：`packaging/0003-hmod-variant.patch` 给 `build_apk.py` 加了
`--hmod` 开关与 `VARIANTS["hmod"] = (".hmod", " hmod")`，产出的 APK 就是 `.hmod` 包名、
标签写成 `Starling hmod`，与 `.dev` / `.preview` 是同一套机制。

## 怎么构建

```bash
# 1. 打上游 v0.9.0 树
# 2. 应用补丁（在仓库根目录）
git apply -p1 packaging/0003-hmod-variant.patch
# 3. 用本线的钥匙签，并走 --hmod 变体
export HORIZON_ANDROID_KEYSTORE=/path/outside/repo/starling-hmod.keystore
export HORIZON_ANDROID_KEY_ALIAS=starling-hmod
export HORIZON_ANDROID_STORE_PASSWORD=...   # 见 keystore 旁的 KEYSTORE.txt
python3 packaging/android/build_apk.py --profile fast --hmod --abi arm64-v8a
```

## 私钥纪律（这条不能松）

- 私钥与密码**永远不进仓库**，只在本地离线保管（`tools/make_keystore.sh` 会拒绝在仓库目录里生成）。
- CI 里用 secrets 注入：`KEYSTORE_B64`、`KEYSTORE_PASSWORD`、`KEY_ALIAS`，跑之前 base64 解到 `/tmp`。
- **同一条线永不换钥匙**：换钥匙 = 老用户无法覆盖升级，只能卸载重装（数据丢失）。只有"要共存"时才另起一把。
- 备份至少两处离线介质；密码和 keystore 分开存。

## 发版前自检

```bash
bash tools/verify_coexist.sh 旧的-全模组包.apk 新的-hmod包.apk
```

必须看到 `✓ 可以共存安装（包名不同 + 证书不同）`。判定规则就是上面那张表，脚本只做机械核对，不做模糊判断。

## 与旧包的兼容边界

- 共存 ≠ 共享数据：hmod 线有独立的游戏目录、模组目录、登录状态，旧包里的世界/进程不会自动搬过去，需要手动导出。
- 两条线各自签名、各自升级；同一台机器可以同时装全模组包和 hmod 包做对照测试。
