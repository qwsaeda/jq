//! save::layouts — 布局存档库（datah_017「载入布局」/ datah_020「保存布局」的数据层）。
//!
//! 布局格式（第一手）：**原版 30 字节布局**（与 `gametest::init_from_layout_30` 同构，
//!   `JQ_DEFAULT_LAY` 即此格式）→ 保存的布局可直接载入开局，无需转换。
//!
//! 存储（**自设计格式，登记为设计决定**）：目录下每布局一个文件 `<名称>.lay`，
//!   内容 = 恰 30 字节。名称约束见 [`valid_name`]（防路径穿越）。
//! 落盘语义：**原子写**（tmp + rename，与存档一致）——写一半崩溃不留半截坏档。

use std::path::{Path, PathBuf};

/// 原版布局字节数（30 = 12 行 × 5 列中每方半场 15 格 × 2 方镜像，见 init_from_layout_30）。
pub const LAYOUT_BYTES: usize = 30;
/// 布局文件扩展名（自设计）。
pub const LAYOUT_EXT: &str = "lay";
/// 名称最大字符数（自设计，防超长文件名）。
pub const MAX_NAME_CHARS: usize = 24;

/// 布局名称合法性：非空、≤ [`MAX_NAME_CHARS`] 字符、无路径分隔符/控制字符、
/// 不以 '.' 开头（防隐藏文件与 ".."）。
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= MAX_NAME_CHARS
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0', '\n', '\r', '\t'])
}

/// 布局存档库（目录下的 `<名称>.lay` 集合）。
pub struct LayoutStore {
    dir: PathBuf,
}

impl LayoutStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path_of(&self, name: &str) -> Option<PathBuf> {
        if !valid_name(name) {
            return None;
        }
        Some(self.dir.join(format!("{}.{}", name, LAYOUT_EXT)))
    }

    /// 全部布局名称（按名排序；目录不存在 = 空）。
    pub fn list(&self) -> Vec<String> {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        let mut names: Vec<String> = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) != Some(LAYOUT_EXT) {
                    return None;
                }
                p.file_stem().and_then(|x| x.to_str()).map(|x| x.to_string())
            })
            .collect();
        names.sort();
        names
    }

    /// 保存（覆盖同名；原子写 tmp+rename）。名称非法/IO 失败 → Err。
    pub fn save(&self, name: &str, layout: &[u8; LAYOUT_BYTES]) -> std::io::Result<()> {
        let p = self.path_of(name).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "非法布局名称")
        })?;
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{}.{}.tmp", name, LAYOUT_EXT));
        std::fs::write(&tmp, layout)?;
        std::fs::rename(&tmp, &p)
    }

    /// 载入。文件缺失/长度非 30 → Err。
    pub fn load(&self, name: &str) -> std::io::Result<[u8; LAYOUT_BYTES]> {
        let p = self.path_of(name).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "非法布局名称")
        })?;
        let data = std::fs::read(&p)?;
        if data.len() != LAYOUT_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("布局文件长度 {} ≠ {}", data.len(), LAYOUT_BYTES),
            ));
        }
        let mut out = [0u8; LAYOUT_BYTES];
        out.copy_from_slice(&data);
        Ok(out)
    }

    pub fn rename(&self, from: &str, to: &str) -> std::io::Result<()> {
        let a = self.path_of(from).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "非法布局名称")
        })?;
        let b = self.path_of(to).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "非法布局名称")
        })?;
        if b.exists() {
            return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "目标名称已存在"));
        }
        std::fs::rename(a, b)
    }

    pub fn delete(&self, name: &str) -> std::io::Result<()> {
        let p = self.path_of(name).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "非法布局名称")
        })?;
        std::fs::remove_file(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "jq_layouts_{}_{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    const L1: [u8; LAYOUT_BYTES] = [
        3, 7, 6, 5, 8, 10, 0, 9, 0, 1, 2, 10, 0, 9, 5,
        4, 0, 6, 0, 7, 8, 3, 4, 9, 11, 11, 12, 11, 8, 7,
    ];

    #[test]
    fn save_load_roundtrip_and_list() {
        let dir = tmpdir("rt");
        let st = LayoutStore::new(&dir);
        assert!(st.list().is_empty());
        st.save("默认布局", &L1).unwrap();
        let mut l2 = L1;
        l2[0] = 1;
        st.save("aaa", &l2).unwrap();
        assert_eq!(st.list(), vec!["aaa".to_string(), "默认布局".to_string()], "列表按名排序");
        assert_eq!(st.load("默认布局").unwrap(), L1);
        assert_eq!(st.load("aaa").unwrap(), l2);
        // 覆盖保存
        st.save("aaa", &L1).unwrap();
        assert_eq!(st.load("aaa").unwrap(), L1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_and_delete() {
        let dir = tmpdir("rn");
        let st = LayoutStore::new(&dir);
        st.save("old", &L1).unwrap();
        st.rename("old", "new").unwrap();
        assert_eq!(st.list(), vec!["new".to_string()]);
        assert!(st.load("old").is_err(), "旧名不存在");
        st.save("other", &L1).unwrap();
        assert!(st.rename("new", "other").is_err(), "目标已存在须拒（不覆盖）");
        st.delete("new").unwrap();
        assert_eq!(st.list(), vec!["other".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_names_and_bad_files_rejected() {
        let dir = tmpdir("bad");
        let st = LayoutStore::new(&dir);
        for bad in ["", "a/b", "a\\b", "..", ".hidden", "x\ny"] {
            assert!(!valid_name(bad), "名称 {:?} 应非法", bad);
            assert!(st.save(bad, &L1).is_err());
        }
        assert!(valid_name("我的布局-1"), "中文/连字符应合法");
        assert!(!valid_name(&"长".repeat(MAX_NAME_CHARS + 1)), "超长应非法");
        // 长度非 30 的文件 → load Err（不静默截断）
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("short.lay"), [1u8, 2, 3]).unwrap();
        assert!(st.load("short").is_err(), "长度非 30 必须报错");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
