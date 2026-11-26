#!/bin/bash
# patch_rust_app_guards.sh — Rust 正向 app（com.qwsaeda）Java 层防御补丁（幂等）
#
# 修复两处 happy-path 测不到、真实使用必中招的缺陷：
#   1. GLView.surfaceDestroyed 空指针崩溃（P0）：setRenderer 已移除 → mGLThread 永不创建，
#      surfaceCreated/Changed 有 if-eqz 守卫，唯独 surfaceDestroyed 漏了 → 切后台/锁屏时 NPE。
#      修：补 if-eqz v0, :cond_no_thread_destroyed（与另两个回调一致）。
#   2. manifest predictive back 致返回键失效（P1）：enableOnBackInvokedCallback=true +
#      targetSdk 35 → Android 13+ 不把 BACK 派发到 onKeyDown → native OnKey 退出确认链失效。
#      修：删除 enableOnBackInvokedCallback 属性（恢复 KEYCODE_BACK 派发）。
#
# 用法：bash rev64/tools/patch_rust_app_guards.sh [dec树路径]
# 幂等：已修过的树跳过。rebuild_rust_apk.sh 打包前调用即可。
# ★ ROUND_05 D2-01：set -u → set -eu——Python assert 失败/锚点漂移必须终止脚本，
#   否则 P0 surfaceDestroyed 守卫静默缺失，rebuild 仍报打包成功（CODE_STYLE §9 静默降级）。
set -eu
DECRS=/tmp/opencode/jq_apk/dec_rs
TREE=${1:-$DECRS}

# ★ ROUND_58 D2-01 P1 根治：补丁目标文件缺失 = P0/P1 守卫【静默缺失】，
#   旧实现只在 else 分支 echo "✗ ... 不存在" 而【不置退出码】→ 脚本末尾仍
#   echo "✓ 完成" 并 exit 0 → rebuild_rust_apk.sh 拿到 rc=0 继续打包 → 交付物
#   缺 P0 守卫而全程无报错（CODE_STYLE §9 第3型 静默降级）。
#   修：缺失即 exit 1（文件缺失是打包前置不满足，不是"跳过"）。
GLVIEW="$TREE/smali/com/qwsaeda/GLView.smali"
MANIFEST="$TREE/AndroidManifest.xml"

# 1. GLView.surfaceDestroyed 空守卫
if [ -f "$GLVIEW" ]; then
  if grep -q "cond_no_thread_destroyed" "$GLVIEW"; then
    echo "  ✓ $GLVIEW surfaceDestroyed 已有空守卫（跳过）"
  else
    python3 - "$GLVIEW" << 'PYEOF'
import sys
f = sys.argv[1]; s = open(f).read()
old = '''    .line 113
    iget-object v0, p0, Lcom/qwsaeda/GLView;->mGLThread:Lcom/qwsaeda/GLView$GLThread;

    invoke-virtual {v0}, Lcom/qwsaeda/GLView$GLThread;->surfaceDestroyed()V

    .line 114
    return-void'''
new = '''    .line 113
    iget-object v0, p0, Lcom/qwsaeda/GLView;->mGLThread:Lcom/qwsaeda/GLView$GLThread;

    if-eqz v0, :cond_no_thread_destroyed
    invoke-virtual {v0}, Lcom/qwsaeda/GLView$GLThread;->surfaceDestroyed()V

    :cond_no_thread_destroyed
    .line 114
    return-void'''
assert old in s, "surfaceDestroyed 锚点未找到（GLView.smali 结构漂移？）"
open(f, 'w').write(s.replace(old, new, 1))
print("  ✓ surfaceDestroyed 空守卫已补")
PYEOF
  fi
else
  echo "  ✗ $GLVIEW 不存在（补丁目标缺失 = P0/P1 守卫静默缺失，终止打包）" >&2
  exit 1
fi

# 2. manifest 删除 enableOnBackInvokedCallback
if [ -f "$MANIFEST" ]; then
  if grep -q "enableOnBackInvokedCallback" "$MANIFEST"; then
    python3 - "$MANIFEST" << 'PYEOF'
import sys, re
f = sys.argv[1]; s = open(f).read()
s2 = re.sub(r'\s*android:enableOnBackInvokedCallback="true"', '', s)
assert s2 != s, "enableOnBackInvokedCallback 删除失败"
open(f, 'w').write(s2)
print("  ✓ enableOnBackInvokedCallback 已删除（恢复 BACK 派发）")
PYEOF
  else
    echo "  ✓ $MANIFEST 无 predictive back（跳过）"
  fi
else
  echo "  ✗ $MANIFEST 不存在（补丁目标缺失 = P0/P1 守卫静默缺失，终止打包）" >&2
  exit 1
fi

# 3. s_native_ok 12 处空守卫（AUDIT_DEEP_39 P2）：
#    现状 `sget s_native_ok; if-gtz v0,:cond; :cond; invoke-native` —— 标签紧邻 if，
#    s_native_ok<=0 时也会 fall-through 到 native 调用（so 加载失败必崩）。
#    修：在 if-gtz 与标签之间按【所在方法返回类型】插入早退：
#      V → return-void / Z,I → const/4 v0,0 + return v0 / 对象 → const/4 v0,0 + return-object v0
#    gtz 跳到标签继续调 native；<=0 落早退。幂等：已插 `native_ok_guard_fixed` 标记则跳过。
APP="$TREE/smali/com/qwsaeda/App.smali"
if [ -f "$APP" ]; then
  if grep -q "native_ok_guard_fixed" "$APP"; then
    echo "  ✓ $APP s_native_ok 早退守卫已补（跳过）"
  else
    python3 - "$APP" << 'PYEOF'
import sys, re
f = sys.argv[1]
lines = open(f).read().split('\n')
out, i, fixed = [], 0, 0
ret_for = {'V':'return-void', 'Z':'const/4 v0, 0x0\n    return v0',
           'I':'const/4 v0, 0x0\n    return v0',
           'J':'const-wide/16 v0, 0x0\n    return-wide v0'}
while i < len(lines):
    line = lines[i]
    out.append(line)
    # 匹配 sget + 空行 + if-gtz + 空行 + :cond（5 行窗口）
    if ('sget v0, Lcom/qwsaeda/App;->s_native_ok:I' in line and i + 4 < len(lines)
            and 'if-gtz v0,' in lines[i+2] and lines[i+4].strip().startswith(':cond')):
        label = re.search(r':cond_\w+', lines[i+2]).group(0)
        # 反查所在方法返回类型
        rtype = None
        for j in range(i, -1, -1):
            m = re.match(r'\s*\.method .*\).*?([^\s]+)$', lines[j])
            if m:
                rtype = m.group(1); break
        if rtype and rtype.startswith('L'):
            early = 'const/4 v0, 0x0\n    return-object v0'
        else:
            early = ret_for.get(rtype)
        if early is None:
            raise SystemExit('未知返回类型 %s @ line %d' % (rtype, i+1))
        out.append(lines[i+1])                       # 空行
        out.append(lines[i+2])                       # if-gtz
        out.append('    # native_ok_guard_fixed（so 加载失败早退）')
        out.append('    ' + early)
        out.append(lines[i+3])                       # 空行
        out.append(lines[i+4])                       # :cond
        i += 5
        fixed += 1
        continue
    i += 1
assert fixed >= 10, 's_native_ok 守卫插入数异常: %d（期望 >=10）' % fixed
open(f, 'w').write('\n'.join(out))
print('  ✓ s_native_ok 早退守卫已补 %d 处' % fixed)
PYEOF
  fi
else
  echo "  ✗ $APP 不存在（补丁目标缺失 = P0/P1 守卫静默缺失，终止打包）" >&2
  exit 1
fi

echo "✓ patch_rust_app_guards 完成"
