//! ui::rules_text — datah_079 规则正文的排版（换行/分页），纯逻辑无渲染依赖。
//!
//! 文本来源（第一手）：`strings::ORIG_RULES_LAY` / `ORIG_RULES_FLIP`
//! = `rev64/dist/spak_res/data_junqi_rulelay.txt` / `data_junqi_ruleflip.txt`（GBK 原文）。
//!
//! 换行/分页口径（**设计参数**，原文未定义排版）：
//!   - 正文框 datah_079 `Rule` TransTextBox = 局部 (30,80)-(410,515) → 380×435（720 基准）；
//!   - 字号 22 基准像素 → 每行约 17 个全角字（17×22=374 ≤ 380）；
//!   - 行高 28 → 每页 15 行（15×28=420 ≤ 435）。

use crate::strings::{ORIG_RULES_FLIP, ORIG_RULES_LAY};

/// 每行最大字符数（设计参数，见模块注释）。
pub const RULES_CHARS_PER_LINE: usize = 17;
/// 每页行数（设计参数，见模块注释）。
pub const RULES_LINES_PER_PAGE: usize = 15;

/// 规则正文按行序排版后的行列表（原文逐字保留；空行保留作段间距）。
pub fn rules_lines(flip: bool) -> Vec<String> {
    wrap(if flip { ORIG_RULES_FLIP } else { ORIG_RULES_LAY })
}

/// 按固定字宽换行（中文全角≈字号宽；ASCII 偏宽保守，只影响折行位置不影响内容）。
fn wrap(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let mut line = String::new();
        let mut n = 0usize;
        for ch in raw.chars() {
            if n >= RULES_CHARS_PER_LINE && !ch.is_whitespace() {
                out.push(std::mem::take(&mut line));
                n = 0;
            }
            line.push(ch);
            n += 1;
        }
        out.push(line);
    }
    out
}

/// 总页数（至少 1 页）。
pub fn rules_page_count(flip: bool) -> usize {
    let n = rules_lines(flip).len();
    n.div_ceil(RULES_LINES_PER_PAGE).max(1)
}

/// 某页的行（越界页钳到最后一页，页号回绕由调用方处理）。
pub fn rules_page_lines(flip: bool, page: usize) -> Vec<String> {
    let all = rules_lines(flip);
    let pages = rules_page_count(flip);
    let p = page.min(pages - 1);
    all.into_iter()
        .skip(p * RULES_LINES_PER_PAGE)
        .take(RULES_LINES_PER_PAGE)
        .collect()
}

/// 下一页页号（循环）。
pub fn rules_next_page(flip: bool, page: usize) -> usize {
    (page + 1) % rules_page_count(flip)
}
