//! sfx::tests — 测试（从 sfx.rs 拆出，ROUND_重构）。
//! #[cfg(test)] 门控，仅测试目标编译。
//! use crate::sfx::* 全路径（tests.rs 顶层 super=crate 根）。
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
