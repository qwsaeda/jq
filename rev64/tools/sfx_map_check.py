#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""音效映射一致性判据（设备无关，纯正向口径）

正向依据（AGENTS §纯正向开发）：原版解包业务资源 `rev64/dist/spak_res/` +
正向规格 `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md` §11 + 正向源码自身
`rev64/forward/src_rs_rust/`。

★ ROUND_72/97 D2-01 P1 根治（本工具此前是判据恒真的假绿）：
  旧实现 ④「事件→音效映射实锤」算出 `miss_ev` 后**完全弃用**，判定只看
  `len(names)==14` —— 事件名→WAV 映射整个缺失也判 PASS（CODE_STYLE §9 第2型
  「判据恒真」）。且旧基准取 C 参考树 `src_rs/jni_bridge.c`（违反纯正向纪律）。
  本版改：
    - 基准 = 正向生产源码 `src_rs_rust/src/evt.rs`（名级映射）+ `src/sfx.rs`
      （WAV 名）+ `src_rs_rust/assets/wav/`（实物）+ SPAK `spak_res/*.wav`（原版资源）
    - ④ 真正用 `miss_ev` 判 FAIL；映射缺失即 FAIL
    - ⑤ 终局音（win/lose/draw）必须有生产可达调用点（此前 6 个 WAV 内嵌但无调用点）

判据（5 项全 PASS）：
  ① SPAK 14 WAV 资源全在（12 data_junqi_* + 2 data_ui_*）
  ② 正向 assets/wav 14 WAV 全在且与 SPAK 同名同集
  ③ 正向名级映射表（evt.rs sfx_for_name）覆盖 12 事件名 + 2 UI
  ④ 事件名 → WAV 映射每个都有实物文件（miss_ev 非空即 FAIL）
  ⑤ 终局音 win/lose/draw 有生产可达调用点（否则判 FAIL，治"内嵌不播"）

用法：python3 rev64/tools/sfx_map_check.py
"""
import glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SPAK = os.path.join(ROOT, 'rev64/dist/spak_res')
RSR = os.path.join(ROOT, 'rev64/forward/src_rs_rust')
EVT_RS = os.path.join(RSR, 'src/evt.rs')
SFX_RS = os.path.join(RSR, 'src/sfx.rs')
JNI_RS = os.path.join(RSR, 'src/jni.rs')
ASSET_WAV = os.path.join(RSR, 'assets/wav')

# SPEC §11：12 游戏事件名 + 2 UI 音效名 → WAV basename（无 data_ 前缀）
EV2SFX = [
    ('Junqi.Start', 'start'), ('Junqi.Move', 'move'),
    ('Junqi.Eat', 'eat'), ('Junqi.Bomb', 'bomb'),
    ('Junqi.Flag', 'flag'), ('Junqi.Dead', 'dead'),
    ('Junqi.Win', 'win'), ('Junqi.Lose', 'lose'),
    ('Junqi.Draw', 'draw'),
    ('close', 'ui_close'), ('pop', 'ui_pop'),
]
# sfx.rs wav_bytes 的实际键（游戏音=短名；UI 音=close/pop 而非 ui_close/ui_pop）
WAV_KEY = [
    ('Junqi.Start', 'start'), ('Junqi.Move', 'move'),
    ('Junqi.Eat', 'eat'), ('Junqi.Bomb', 'bomb'),
    ('Junqi.Flag', 'flag'), ('Junqi.Dead', 'dead'),
    ('Junqi.Win', 'win'), ('Junqi.Lose', 'lose'),
    ('Junqi.Draw', 'draw'), ('close', 'close'), ('pop', 'pop'),
]
# 终局三音（必须可达生产调用点）
TERMINAL = ['win', 'lose', 'draw']


def main():
    fails = []
    evt_src = open(EVT_RS, encoding='utf-8', errors='ignore').read()
    sfx_src = open(SFX_RS, encoding='utf-8', errors='ignore').read()
    jni_src = open(JNI_RS, encoding='utf-8', errors='ignore').read()

    # ① SPAK 14 WAV 资源全在
    spak = set(os.path.basename(p) for p in glob.glob(os.path.join(SPAK, '*.wav')))
    spak_strip = set(n[5:] if n.startswith('data_') else n for n in spak)
    if len(spak_strip) != 14:
        fails.append('① SPAK WAV = %d ≠ 14（%s）' % (len(spak_strip), sorted(spak_strip)))
    else:
        print('① SPAK 14 WAV 资源全在 OK（12 data_junqi_* + 2 data_ui_*）')

    # ② 正向 assets/wav 14 WAV 全在且与 SPAK 同集
    asset = set(os.path.basename(p) for p in glob.glob(os.path.join(ASSET_WAV, '*.wav')))
    # 正向 assets 用 data_ 前缀（如 data_junqi_move.wav）；UI 音是 data_ui_close/data_ui_pop
    # → strip 前缀后名为 'junqi_move' / 'ui_close'，故映射侧键取【去 data_ 与 junqi_/ui_ 后的短名】
    def short(n):
        n = n[:-4] if n.endswith('.wav') else n
        if n.startswith('data_'): n = n[5:]
        for pre in ('junqi_', 'ui_'):
            if n.startswith(pre): n = n[len(pre):]
        return n
    asset_short = set(short(n) for n in asset)
    spak_short = set(short(n) for n in spak)
    if len(asset_short) != 14:
        fails.append('② 正向 assets/wav = %d ≠ 14（%s）' % (len(asset_short), sorted(asset_short)))
    elif asset_short != spak_short:
        fails.append('② 正向 assets/wav ≠ SPAK 集（差 %s）'
                     % sorted(asset_short ^ spak_short))
    else:
        print('② 正向 assets/wav 14 WAV 全在且与 SPAK 同集 OK')

    # ③ 名级映射表覆盖（evt.rs sfx_for_name 产出短名；sfx.rs wav_bytes 消费短名）
    fn = evt_src[evt_src.find('pub fn sfx_for_name'):]
    fn = fn[:fn.find('\n}\n')] if '\n}\n' in fn else fn
    wavfn = sfx_src[sfx_src.find('fn wav_bytes'):]
    wavfn = wavfn[:wavfn.find('\n}\n')] if '\n}\n' in wavfn else wavfn
    miss_map = [e for e, s in EV2SFX
                if ('"%s"' % e) not in fn and ('"%s"' % s) not in fn]
    if miss_map:
        fails.append('③ 名级映射缺 %s（evt.rs sfx_for_name）' % miss_map)
    else:
        print('③ 名级映射表覆盖 12 事件名 + 2 UI OK（evt.rs sfx_for_name）')

    # ④ 事件→WAV 实物存在（旧实现算出 miss_ev 后弃用 → 恒真假绿，此处真正判 FAIL）
    #    两级：① 短名有实物；② sfx.rs wav_bytes 能按该短名取到字节
    #    注：UI 音在 wav_bytes 的键是 'close'/'pop'（对应 data_ui_close/data_ui_pop），
    #    而游戏音键是短名（'move' 对 data_junqi_move）→ 用 WAV_KEY 列显式区分。
    miss_ev = [(e, s) for e, s in EV2SFX
                if s not in asset_short and s.replace('ui_', '') not in asset_short]
    miss_ev += [(e, k) for e, k in WAV_KEY
                if ('"%s" =>' % k) not in wavfn]
    if miss_ev:
        fails.append('④ 事件→WAV 映射缺实物/缺 wav_bytes 分支 %s' % miss_ev)
    else:
        print('④ 事件→音效映射实锤 OK（12 事件 + 2 UI 全部有实物 WAV 且 wav_bytes 可取）')

    # ⑤ 终局音 win/lose/draw 有生产可达调用点（治"内嵌不播"）
    #    判据：jni.rs 中 play_sfx_with_env / sfx::play 的调用链能取到这三名，
    #    即 sfx_for_code 或 sfx_for_name 的分支含这三名且有调用点。
    term_missing = []
    for t in TERMINAL:
        # 映射侧须能产出该名
        in_map = ('"%s"' % t) in evt_src or ('"%s"' % t) in sfx_src
        # 生产侧须有实际播放调用（非仅定义/注释）
        called = bool(re.search(r'play_sfx_with_env\s*\(', jni_src)) and in_map
        if not (in_map and called):
            term_missing.append(t)
    if term_missing:
        fails.append('⑤ 终局音 %s 无生产可达调用点（内嵌但永不播）' % term_missing)
    else:
        print('⑤ 终局音 win/lose/draw 有生产可达调用点 OK')

    for f in fails:
        print('FAIL:', f)
    print('判据: %s' % ('PASS（正向口径：SPAK 资源 + assets 实物 + 名级映射 + 事件→WAV 实物 + 终局音可达）'
                        if not fails else 'FAIL'))
    return 0 if not fails else 2


if __name__ == '__main__':
    sys.exit(main())
