#!/usr/bin/env bash
# rebuild_rust_apk.sh — src_rs_rust（Rust 64 位正向）换 so 一条龙
# 对齐 rebuild_rs_apk.sh（C 版）：Rust 交叉编译 so → 注入 dec_rs → STORE → zipalign → 双签 → 装机 → 对账
# 用法：
#   bash rev64/tools/rebuild_rust_apk.sh            # 编译 Rust so → 打包 → 签名 → 装 → 对账
#   bash rev64/tools/rebuild_rust_apk.sh --no-install  # 不装机（设备不可达时仅出 APK）
set -uo pipefail

ROOT=/disk/workspaces/jq
RUST=$ROOT/rev64/forward/src_rs_rust
WORK=/tmp/opencode/jq_apk
DECRS=$WORK/dec_rs        # com.qwsaeda.junqirs 构建树（smali/manifest 对齐 qwsaeda）
OUTAPK=$ROOT/dist/phase_rs_rust.apk
NDK_CLANG=/tmp/opencode/android-ndk-r25b/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang
export PATH="$HOME/.cargo/bin:$PATH"

log(){ echo "[rebuild_rust_apk] $*"; }

[ -d "$RUST" ] || { log "★ src_rs_rust 缺失"; exit 1; }
[ -d "$DECRS" ] || { log "★ dec_rs 构建树缺失: $DECRS（需 apktool d 解包，包名 com.qwsaeda.junqirs）"; exit 1; }

# ★ ROUND_26 D6-01 / ROUND_35 D1-N1：rm -f $RSO 在 cargo 锁外删共享 release 产物；
#   与 G1/G2 并发 cargo build/test 同 target 时可在对方链接瞬间删 so → 产物守卫假 FAIL。
#   用 flock 串行化整个构建段。
#
# ★ ROUND_35 死锁根治（G4 超时 40 分钟实证）：旧版 `exec 8>lock; flock 8` 的锁 fd 8
#   会被脚本内启动的 **adb fork-server 继承**（daemon 化继承父 fd）→ 锁永不释放 →
#   后续 rebuild 在 flock 8 上无限死等。改用 **外层 flock self-reexec**：
#   锁由外层 `flock` 进程持有，脚本主体（及其 adb 子进程）不持有锁 fd，
#   故 adb daemon 继承不到 → 锁在脚本退出时释放。
LOCK_FILE="$WORK/rebuild_rust.lock"
if [ "${JQ_RUST_LOCKED:-}" != "1" ]; then
  mkdir -p "$WORK"
  # ★ ROUND_51f 工具链 P0 根治（审计实测踩中）：原 `flock -w 300` **不带 -o** →
  #   flock 执行的脚本体**继承锁 fd** → 脚本体启动的 **adb fork-server 继承该 fd** →
  #   adb daemon 存活期间锁**永不释放** → 后续每次 rebuild 都在 flock 上等满 300s 失败
  #   （实测：日志 0 行、EXIT=1；`fuser rebuild_rust.lock` → 持有者 = adb daemon）。
  #   这正是 ROUND_35 记的那类死锁，但当时的修法（外层 self-reexec）**没挡住 fd 继承**。
  #   正解：`flock -o`（--close）—— flock 父进程**继续持锁**，而**子进程（脚本体 → adb）不继承 fd**
  #   → 互斥语义不变，锁随脚本退出即释放。
  exec flock -w 300 -o "$LOCK_FILE" env JQ_RUST_LOCKED=1 bash "$0" "$@"
fi
log "已获构建锁（外层 flock self-reexec）"

# [0/6] 交叉编译 Rust so（arm64 cdylib，14 JNI 符号）
log "=== [0/6] 交叉编译 Rust so（aarch64-linux-android）==="
cd "$RUST"
RSO=$RUST/target/aarch64-linux-android/release/libjunqi_rs.so
# ★ 门禁假绿根治：先删旧产物，使后续 -f 守卫真正有意义（否则 cargo 失败仍注入旧 so）
rm -f "$RSO"
set -o pipefail
cargo build --target aarch64-linux-android --release 2>&1 | grep -E "^error|Finished" | head -5
BUILD_RC=${PIPESTATUS[0]}
[ "$BUILD_RC" -eq 0 ] || { log "★ Rust so 编译失败（cargo rc=$BUILD_RC）"; exit 1; }
[ -f "$RSO" ] || { log "★ Rust so 编译失败（产物缺失）"; exit 1; }
# 14 符号门禁（对齐 C so_link_check）
NSYM=$(nm -D "$RSO" 2>/dev/null | grep -cE "Java_com_qwsaeda_App_")
[ "$NSYM" -ge 14 ] || { log "★ 14 JNI 符号缺失（实 $NSYM）"; exit 1; }
log "Rust so OK：$(du -h "$RSO" | cut -f1)，JNI 导出 $NSYM 符号"

# [1/6] 注入 so（dec_rs lib/arm64-v8a/）
log "=== [1/6] 注入 Rust so → dec_rs ==="
LIBDIR=$DECRS/lib/arm64-v8a
mkdir -p "$LIBDIR"
cp "$RSO" "$LIBDIR/libjunqi.so"
rm -f "$LIBDIR/libjunqi_rs.so"
log "so 注入：$LIBDIR/libjunqi.so（$(md5sum "$LIBDIR/libjunqi.so" | cut -d' ' -f1)，替换 C so）"

# [1.5/6] Java 层防御补丁（surfaceDestroyed 空守卫 + predictive back），幂等
log "=== [1.5/6] patch_rust_app_guards（P0 切后台崩溃 + P1 返回键失效）==="
# ★ ROUND_05 D2-01：查 rc——补丁失败（锚点漂移/assert）必须中止打包，禁止静默产出缺守卫 APK
set -o pipefail
bash "$ROOT/rev64/tools/patch_rust_app_guards.sh" "$DECRS" 2>&1 | tail -6
PATCH_RC=${PIPESTATUS[0]}
[ "$PATCH_RC" -eq 0 ] || { log "★ Java 层防御补丁失败（rc=$PATCH_RC），中止打包"; exit 1; }

# [2/6] apktool 重编
log "=== [2/6] apktool b dec_rs → 源 APK ==="
cd "$DECRS"
SRCAPK=$WORK/rs_rust_src.apk
rm -f "$SRCAPK"
set -o pipefail
apktool b . -o "$SRCAPK" 2>&1 | tail -2
APKB_RC=${PIPESTATUS[0]}
[ "$APKB_RC" -eq 0 ] || { log "★ apktool b 失败（rc=$APKB_RC）"; exit 1; }
[ -f "$SRCAPK" ] || { log "★ apktool b 失败（产物缺失）"; exit 1; }

# [3/6] STORE + zipalign（.so/.arsc 未压缩 + 4 字节对齐，targetSdk≥31 必须）
log "=== [3/6] STORE + zipalign ==="
STORED=$WORK/rs_rust_stored.apk
ALIGNED=$WORK/rs_rust_aligned.apk
# ★ ROUND_05 D2-02/03：先删旧中间产物——旧实现失败时复用陈旧 APK，产物存在判据假绿
rm -f "$STORED" "$ALIGNED"
# ★ 2026-11-22 审计 RJNI-001：改用仓库单一真源，消除 /tmp WORK 副本漂移
#   （旧用 $WORK/store_compressed.py 副本，改仓库版不生效 → WAV 仍 DEFLATE）
set -o pipefail
python3 "$ROOT/rev64/tools/store_compressed.py" "$SRCAPK" "$STORED" 2>&1 | tail -2
STORE_RC=${PIPESTATUS[0]}
[ "$STORE_RC" -eq 0 ] && [ -f "$STORED" ] || { log "★ STORE 转换失败（rc=$STORE_RC）"; exit 1; }
# zipalign（.so 4 字节，-p 4 png 16k 对齐）；主命令失败回退基础对齐，回退也失败则中止
if ! zipalign -f -p 4 4194304 "$STORED" "$ALIGNED" 2>&1 | tail -1; then
  zipalign -f -p 4 "$STORED" "$ALIGNED" 2>&1 | tail -1
fi
[ -f "$ALIGNED" ] || { log "★ zipalign 失败（无对齐产物）"; exit 1; }
# ★ STORE 后置校验：.so/.arsc 必须未压缩（compress=0），否则装机失败（AGENTS 重打包三件套）
# unzip -v 字段：$1=原始大小 $2=方法(Stored/Deflating) $3=压缩后大小 $4=压缩率
BAD_STORE=$(unzip -v "$ALIGNED" 2>/dev/null | grep -E '\.(so|arsc)$' | awk '$2!="Stored"' | head -3)
[ -z "$BAD_STORE" ] || { log "★ STORE 校验失败：以下项被压缩 $BAD_STORE"; exit 1; }
log "STORE 校验 PASS（.so/.arsc 均 compress=0）"

# [4/6] 双签（v1+v2，apksigner 工具，对齐 C rebuild_rs_apk.sh + 防管道吞码 PIPESTATUS）
log "=== [4/6] v1+v2 双签（apksigner）==="
set -o pipefail
apksigner sign --v1-signing-enabled true --v2-signing-enabled true \
  --ks "$ROOT/junqi.keystore" --ks-pass pass:junqi2026 \
  --ks-key-alias junqi --key-pass pass:junqi2026 "$ALIGNED" 2>&1 | tail -2
sign_rc=${PIPESTATUS[0]}
[ $sign_rc -ne 0 ] && { log "★ 签名失败（apksigner rc=$sign_rc）"; exit 1; }
mv -f "$ALIGNED" "$OUTAPK"
if ! apksigner verify --verbose "$OUTAPK" 2>&1 | grep -qE "Verified using v[0-9] scheme .*: true"; then
    log "★ 验签失败"; apksigner verify --verbose "$OUTAPK" 2>&1 | head -6; exit 1;
fi
# ★ ROUND_58 D2-03 P1 根治：旧判据只 grep【任一】scheme true 即过 → v2 被关也放行
#   （对齐 AGENTS「重打包三件套」红线：v1+v2 双签，缺一不可）。
#   修：分别断言 v1 与 v2 两行均为 true，缺任一即 FAIL。
VERIFY_OUT=$(apksigner verify --verbose "$OUTAPK" 2>&1)
for sch in v1 v2; do
    if ! echo "$VERIFY_OUT" | grep -qE "Verified using $sch scheme .*: true"; then
        log "★ 验签失败：$sch scheme 未验证通过（要求 v1+v2 双签）"
        echo "$VERIFY_OUT" | head -8; exit 1;
    fi
done
log "APK：$OUTAPK（$(du -h "$OUTAPK" | cut -f1)）+ 双签验证 PASS"

# [5/6] 装机（设备可达时；--no-install 或设备不可达跳过）
if [ "${1:-}" = "--no-install" ]; then
    log "=== [5/6] --no-install 跳过装机 ==="
else
    log "=== [5/6] 装机 10.0.182.152:5555 ==="
    timeout 5 adb connect 10.0.182.152:5555 2>&1 | head -1
    if adb -s 10.0.182.152:5555 install -r "$OUTAPK" 2>&1 | grep -q "Success"; then
        log "装机 Success"
    else
        # ★ 2026-11-22 审计 RTEST-006（P1）：装机失败旧版只 log 不置码 → 脚本仍 exit 0
        #   "完成"，把装失败当成功。现置标志，末尾 exit 1（--no-install 模式不适用）。
        log "★ 装机失败（设备不可达/安装错误）——APK 已出，设备可达后手动 adb install"
        INSTALL_FAILED=1
    fi
fi

# [6/6] 对账（设备 so 哈希 = 本地）
if [ "${1:-}" != "--no-install" ]; then
    log "=== [6/6] so 哈希对账 ==="
    LOCAL_MD5=$(md5sum "$RSO" | cut -d' ' -f1)
    DEV_SO=$(adb -s 10.0.182.152:5555 shell "pm path com.qwsaeda.junqirs" 2>/dev/null | head -1 | sed 's/package://')
    if [ -n "$DEV_SO" ]; then
        DEV_MD5=$(adb -s 10.0.182.152:5555 shell "unzip -p $DEV_SO lib/arm64-v8a/libjunqi.so 2>/dev/null | md5sum" | cut -d' ' -f1)
        if [ "$LOCAL_MD5" = "$DEV_MD5" ]; then
            log "对账 PASS（$LOCAL_MD5）"
        else
            log "★ 对账 FAIL（本地 $LOCAL_MD5 / 设备 $DEV_MD5）——设备非本次交付 so，阻断"
            exit 1
        fi
    else
        log "（设备不可达，对账 PENDING）"
    fi
fi

log "完成：$OUTAPK（Rust so $(md5sum "$RSO" | cut -d' ' -f1)）"
# ★ RTEST-006：装机失败必须让脚本非零退出（与 --no-install 软失败区分）
[ "${INSTALL_FAILED:-0}" = "1" ] && { log "★ 脚本失败：装机未成功（APK 已出，未装机验证）"; exit 1; }
exit 0
