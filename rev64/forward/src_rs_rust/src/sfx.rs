//! sfx — 原版 14 WAV 音效播放（业务真值：事件→WAV，对齐 C evt55_sfx + sfx_wav）
//! WAV 用 include_bytes! 编进 so（200K），落地到 app 私有目录后用 MediaPlayer 播放。
// ★ ROUND_15 D2-N2：wav_bytes 提到模块级（平台无关）——桌面判据可直接调它验证
//   match 臂覆盖真实 WAV 字节，不再只验 assets 目录文件存在（自证假绿）。
//   桌面 lib 编译仅测试消费此函数，故 allow(dead_code)（android 生产路径必用）。
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn wav_bytes(name: &str) -> Option<&'static [u8]> {
    match name {
        "move" => Some(include_bytes!("../assets/wav/data_junqi_move.wav")),
        "eat" => Some(include_bytes!("../assets/wav/data_junqi_eat.wav")),
        "bomb" => Some(include_bytes!("../assets/wav/data_junqi_bomb.wav")),
        "flag" => Some(include_bytes!("../assets/wav/data_junqi_flag.wav")),
        "dead" => Some(include_bytes!("../assets/wav/data_junqi_dead.wav")),
        "flip" => Some(include_bytes!("../assets/wav/data_junqi_flip.wav")),
        "win" => Some(include_bytes!("../assets/wav/data_junqi_win.wav")),
        "lose" => Some(include_bytes!("../assets/wav/data_junqi_lose.wav")),
        "draw" => Some(include_bytes!("../assets/wav/data_junqi_draw.wav")),
        "over" => Some(include_bytes!("../assets/wav/data_junqi_over.wav")),
        "select" => Some(include_bytes!("../assets/wav/data_junqi_select.wav")),
        "start" => Some(include_bytes!("../assets/wav/data_junqi_start.wav")),
        "close" => Some(include_bytes!("../assets/wav/data_ui_close.wav")),
        "pop" => Some(include_bytes!("../assets/wav/data_ui_pop.wav")),
        _ => None,
    }
}

#[cfg(target_os = "android")]
mod imp {
    use jni::objects::{GlobalRef, JValue};
    use jni::JNIEnv;

    /// ★ JNI-09 根治：MediaPlayer 显式 release（旧实现靠 finalizer，长跑累积 native 播放器）。
    ///   有界池 = 最多 8 个存活播放器；超出时 release 最旧的（短音效早已播完，不打断当前音）。
    ///   OnDestroy 调 release_all 清池，避免跨 Activity 残留。
    const MP_POOL_MAX: usize = 8;
    struct SharedGlobalRef(GlobalRef);
    unsafe impl Send for SharedGlobalRef {}
    unsafe impl Sync for SharedGlobalRef {}
    static MP_POOL: std::sync::Mutex<Vec<SharedGlobalRef>> = std::sync::Mutex::new(Vec::new());

    /// Activity 销毁时释放全部播放器（必须先于 GlobalRef drop，否则 native 播放器随 GC 才回收）
    pub fn release_all(env: &mut JNIEnv) {
        let pool = match MP_POOL.lock() {
            Ok(mut p) => std::mem::take(&mut *p),
            Err(e) => std::mem::take(&mut *e.into_inner()),
        };
        for SharedGlobalRef(mp) in pool {
            let _ = env.call_method(&mp, "release", "()V", &[]);
            if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
        }
    }


    /// 播放事件音效：WAV 字节 include_bytes 编进 so → 写 app 私有目录 → MediaPlayer.setDataSource(path)
    /// ★ 不依赖 APK assets 的 STORE/压缩（旧 openFd 方案因 WAV 被压缩抛 FileNotFoundException，
    ///   异常未清 → 后续 JNI abort 崩溃）。每步失败先清 pending 异常再返回，音效失败只静默跳过，
    ///   绝不把异常带出到主链（音效非核心功能）。
    /// volume: 0-100（原版 AudioManager.getMinVolume/getMaxVolume + setStereoVolume 语义；
    ///   正向走 MediaPlayer，对应 MediaPlayer.setVolume(float,float)，0..1 线性映射）
    pub fn play(env: &mut JNIEnv, _context: &jni::objects::JObject<'_>, sfx_name: &str, volume: u8) -> bool {
        let wav = match super::wav_bytes(sfx_name) { Some(b) => b, None => return false };
        // ① 写 WAV 字节到私有目录（纯 Rust，无 JNI）
        // ★ F-13 / D1-02（观察项，不改行为）：固定路径 jq_sfx_{name}.wav 按名复用，理论上同名事件
        //   连播会并发覆盖。实锤无真实并发风险：① 全部 play() 调用点（OnTouch/OnTimer/OnEvent）都在
        //   App 主线程 Handler 上串行（App.smali m_handler 主线程，渲染线程 wgpu_thread 不调 sfx）；
        //   ② 同名 WAV 字节完全相同（include_bytes 同源），重写后内容恒等；③ prepare() 同步完成，
        //   play() 返回前文件已解码，下一播再覆盖不影响已在播的 MediaPlayer。维持按 name 分名
        //   （不加序号，避免 cache 临时文件堆积）；若将来新增非主线程调用点，需改为序号/线程分名。
        let path = format!("/data/user/0/com.qwsaeda.junqirs/cache/jq_sfx_{}.wav", sfx_name);
        if std::fs::write(&path, wav).is_err() { return false; }
        // ② MediaPlayer.setDataSource(String path) + prepare + start，全在 local frame 内，失败清异常
        let result = env.with_local_frame(8, |env| -> Result<bool, jni::errors::Error> {
            let clear = |env: &mut JNIEnv| { if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); } };
            let mp_cls = match env.find_class("android/media/MediaPlayer") {
                Ok(c) => c, Err(_) => { clear(env); return Ok(false); }
            };
            let mp = match env.new_object(&mp_cls, "()V", &[]) {
                Ok(o) => o, Err(_) => { clear(env); return Ok(false); }
            };
            let path_obj = match env.new_string(&path) {
                Ok(s) => s, Err(_) => { clear(env); return Ok(false); }
            };
            // ★ ROUND_13 D1-N1：失败路径必须 release 刚创建的 MediaPlayer——
            //   旧版 setDataSource/prepare/setVolume/start 失败直接 return，泄漏一个 mp
            //   （每次失败累积；音效虽非核心但泄漏不可接受）。成功路径 mp 入 MP_POOL 由池管理。
            let fail = |env: &mut JNIEnv| {
                let _ = env.call_method(&mp, "release", "()V", &[]);
                clear(env);
                Ok(false)
            };
            let ok_ds = env.call_method(&mp, "setDataSource", "(Ljava/lang/String;)V",
                &[JValue::Object(&path_obj)]).is_ok();
            if !ok_ds { return fail(env); }
            let ok_prep = env.call_method(&mp, "prepare", "()V", &[]).is_ok();
            if !ok_prep { return fail(env); }
            // ★ 音量路由（原版 setStereoVolume 对应 MediaPlayer.setVolume(float,float)）
            //   ROUND_05 D1-01：setVolume 结果必须检查 + 清异常——旧 `let _ =` 丢弃结果，
            //   pending 异常带入 start() → 后续 JNI 调用 "No pending exception expected" abort。
            let vol = (volume.min(100) as f32) / 100.0;
            let ok_vol = env.call_method(&mp, "setVolume", "(FF)V",
                &[JValue::Float(vol), JValue::Float(vol)]).is_ok();
            if !ok_vol { return fail(env); }
            let ok_start = env.call_method(&mp, "start", "()V", &[]).is_ok();
            if !ok_start { return fail(env); }
            // ★ 有界池：超上限先 release 最旧播放器（不打断当前音），再把当前 MediaPlayer 收进池。
            //   任一步失败静默跳过（音效非核心链路，绝不带异常出 with_local_frame）。
            if let Ok(mut pool) = MP_POOL.lock() {
                while pool.len() >= MP_POOL_MAX {
                    let SharedGlobalRef(old) = pool.remove(0);
                    let _ = env.call_method(&old, "release", "()V", &[]);
                    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
                }
                // ★ ROUND_15 D3-N1：new_global_ref 入池失败时，mp 已 start 但未入池 ——
                //   既不归池管理亦未 release → 泄漏。失败即 release 补漏（ROUND_13 只修了
                //   setDataSource/prepare/setVolume/start 失败分支，漏了入池失败这一支）。
                match env.new_global_ref(&mp) {
                    Ok(g) => pool.push(SharedGlobalRef(g)),
                    Err(_) => {
                        let _ = env.call_method(&mp, "release", "()V", &[]);
                        clear(env);
                    }
                }
            }
            Ok(true)
        });
        result.unwrap_or(false)
    }
}
#[cfg(target_os = "android")]
pub use imp::{play, release_all};
#[cfg(not(target_os = "android"))]
pub fn play<E, C>(_env: E, _context: C, _name: &str, _volume: u8) -> bool { false }
#[cfg(not(target_os = "android"))]
pub fn release_all<E>(_env: E) {}

#[cfg(test)]
mod audio_route_tests {
    /// 原版 data/config/sound.xml（SPAK 解包 data_config_sound.xml 真值）声效名覆盖判据：
    /// Junqi SoundSet 12 项 + Ui SoundSet 3 项（Click 资源缺失，用 pop 替代）。
    /// 正向 wav_bytes 必须覆盖所有可落地名，防音频路由退化成"假按钮"。
    #[test]
    fn sound_xml_names_covered() {
        // wav_bytes 是 android 私有函数，桌面用文件存在性验证（assets/wav 目录）
        let junqi = ["start","flip","select","move","eat","flag","dead","bomb","win","lose","draw","over"];
        let ui = ["close", "pop"]; // click.wav 原版 SPAK 解包缺失，用 pop 替代
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/wav/");
        for n in junqi.iter().chain(ui.iter()) {
            let p = format!("{}data_{}_{}.wav", dir, if ui.contains(n) { "ui" } else { "junqi" }, n);
            assert!(std::path::Path::new(&p).exists(), "sound.xml 音效 {} 缺 wav: {}", n, p);
            // ★ ROUND_15 D2-N2：再验 wav_bytes 的 match 臂真返回非空字节——
            //   旧版只验文件存在，若 match 臂漏名/返回空仍 PASS（自证假绿）。
            let bytes = super::wav_bytes(n).unwrap_or_else(|| panic!("wav_bytes match 臂缺音效 {}", n));
            assert!(bytes.len() > 44, "音效 {} 的 WAV 字节过短（{}B，疑空 match 臂）", n, bytes.len());
        }
    }

    /// 音量线性映射（原版 setStereoVolume 对应 MediaPlayer.setVolume 0..1）
    #[test]
    fn volume_mapping_linear() {
        let vol = |v: u8| (v.min(100) as f32) / 100.0;
        assert!((vol(0) - 0.0).abs() < 1e-6);
        assert!((vol(50) - 0.5).abs() < 1e-6);
        assert!((vol(100) - 1.0).abs() < 1e-6);
        assert!((vol(200) - 1.0).abs() < 1e-6); // clamp
    }
}
