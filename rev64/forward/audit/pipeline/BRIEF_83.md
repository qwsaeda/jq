# 对抗审计任务书 ROUND 83

## 纪律（必读）
1. 目标 100 个候选问题，分到 8-10 个域；每域独立视角，不偏向开发方。
2. 每条必须：`文件:行 — 问题描述 — 证据摘录(≤60字)`。无文件:行 = 不计数。
3. 四类计数分开写：真问题 / 撤回误报 / 跨域重复 / 未开域。禁止为凑数编造。
4. 真问题给 P0/P1/P2/P3 分级（P0 只给精确实测）。
5. 跨域重复归主域，不重复计数。

## 审计域（每域 100/10 ≈ 10 条候选）
- D1代码质量
- D2工具链门禁
- D3文档一致性
- D4渲染GL
- D5事件规则
- D6交付物包管理
- D7翻译忠实度
- D8git卫生与规范
- D9正向业务对齐
- D10真机与设备侧

## 资料索引
- 逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md
- 正向资料：rev64/forward/docs_rs/INDEX_FORWARD.md
- 审计纪律：rev64/forward/docs_rs/AUDIT_CHECKLIST.md

## 产出
写入 `rev64/forward/audit/pipeline/ROUND_83.md`，含：域划分表 + 逐条候选 + 核验结论 + Top P0。
