//! strings — 原版 UI 文案真值（对齐 C jq_strings.h，源自原版 .rodata GBK 字符串池）
//! 范围 = 人机对战相关文案；砍掉域（联网/账号/蓝牙）文案不纳入。
//! ★ 业务对齐原则：对齐文案内容（业务真值），不照搬 C 的字符串表实现。

// ---- 终局文案 ----
pub const BLUE_WIN: &str = "蓝方胜利！";   // JQ_STR_BlueWin
pub const RED_WIN: &str = "红方胜利！";    // JQ_STR_RedWin
pub const DRAW: &str = "和棋！";           // JQ_STR_Draw
pub const LOSE: &str = "失败！";           // JQ_STR_Lose
pub const GAME_OVER: &str = "游戏已结束";  // JQ_STR_GameOver

// ---- 玩法文案（难度弹窗模式标签）----
pub const GAME_TYPE_FLIP: &str = "翻棋 - 暗棋"; // JQ_STR_GameType1
pub const GAME_TYPE_LAY: &str = "布局 - 暗棋";  // JQ_STR_GameType3

// ---- 布局错误文案 ----
pub const LEI_ERROR: &str = "地雷只能放在最后两行"; // JQ_STR_LeiError
pub const QI_ERROR: &str = "军旗只能放在大本营";   // JQ_STR_QiError
pub const LAY_ERROR: &str = "还有未摆放的棋子";    // JQ_STR_LayError

// ---- 退出/悔棋确认 ----
pub const EXIT_CONFIRM: &str = "真的要退出吗？";     // JQ_STR_ExitConfirm
pub const REGRET_CONFIRM: &str = "您真的要悔棋吗？"; // JQ_STR_RegretConfirm

/// 终局结果 → 原版文案（业务对齐：事件结果映射到正确文案）
pub fn result_text(blue_win: bool, red_win: bool, draw: bool) -> &'static str {
    if draw { DRAW }
    else if blue_win { BLUE_WIN }
    else if red_win { RED_WIN }
    else { LOSE }
}

/// ★ 2026-12-09 原版游戏规则正文（datah_079 Rule TransTextBox 运行时填充的内容）。
///   出处：`rev64/dist/spak_res/data_junqi_rulelay.txt`（明棋）/ `data_junqi_ruleflip.txt`（暗棋），
///   GBK 原文逐字保留（仅去 {yellow} 颜色标记），第一手业务资源。
pub const ORIG_RULES_LAY: &str = r#"棋盘：
    行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯。
    棋子落点包括结点、行营、大本营，行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子，军旗必须放在大本营中，进入任何大本营的棋子不能再移动。

棋子布局限制：
    炸弹不能放在第一行，地雷只能放在最后两行，军旗只能放在大本营。

玩法：
    将25枚棋子摆放在自己范围内的兵站和大本营中。杀光对方所有能移动的棋子则获得胜利；或者扛走对方的军旗，也能获得胜利。

吃子规则：
    司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵，炸弹与任何棋子相遇时，双方都消失，包括军旗。
    地雷小于工兵，大于所有其他棋子。任何棋子都能扛军旗。

胜负判决：
    棋子被吃光、军旗被扛、无棋可走都会被判负。
    连续 70 步没有吃子，判和。
    双方总步数达到 1000 步，判和。"#;
pub const ORIG_RULES_FLIP: &str = r#"棋盘：
    行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯。
    棋子落点包括结点、行营、大本营，行营、大本营是个安全岛，进入以后，敌方棋子不能吃其中的棋子；大本营的地雷、军旗可以吃。

玩法：
    两个玩家轮流翻棋，先手玩家翻出第一个棋子后，则确定该玩家持此种颜色的棋子。杀光对方所有能移动的棋子则获得胜利；或者一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，也能获得胜利。
 
吃子规则：
    司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵，炸弹与任何棋子相遇时，双方都消失。
    地雷和军旗只有工兵能吃。工兵挖完地雷后才能扛军旗。

胜负判决：
    棋子被吃光、军旗被扛、无棋可走都会被判负。
    连续 70 步没有吃子，判和。
    双方总步数达到 1000 步，判和。"#;

#[cfg(test)]
mod tests {
    use super::*;

    // 原版文案真值锚定（防误改）
    #[test]
    fn strings_match_original() {
        assert_eq!(BLUE_WIN, "蓝方胜利！");
        assert_eq!(RED_WIN, "红方胜利！");
        assert_eq!(DRAW, "和棋！");
        assert_eq!(GAME_TYPE_FLIP, "翻棋 - 暗棋");
        assert_eq!(QI_ERROR, "军旗只能放在大本营");
    }

    // 终局结果→文案映射
    #[test]
    fn result_text_mapping() {
        assert_eq!(result_text(true, false, false), BLUE_WIN);
        assert_eq!(result_text(false, true, false), RED_WIN);
        assert_eq!(result_text(false, false, true), DRAW);
    }
}
