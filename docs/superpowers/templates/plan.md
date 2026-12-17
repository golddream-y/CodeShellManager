# <标题> Implementation Plan

> **For agentic workers:** 逐任务执行；推荐 `subagent-driven-development`，或由当前会话按 `executing-plans` 执行。用 `- [ ]` 跟踪每一步。

- **Plan ID：** `P-<AREA>-<NNN>`
- **Spec：** [<spec 文件>](../specs/<spec>.md)（默认必填；单行修复等小改动写「无，原因：<...>」）
- **前置确认：** spec 已由用户确认（<日期 / 结论>）；未确认不得开始实施
- **证据文件：** `plans/<plan>-evidence.md`（需要留存验证输出时使用，归档时汇总进执行日志）
- **分支：** `<feat|fix|chore|docs>/<short-name>`
- **状态：** Pending

**Goal:** <一句话说明完成后用户能做什么。>

**Architecture:** <改哪些 crate / 模块，数据与控制流怎么走，依赖方向是否仍然合法。>

**Tech Stack:** Rust 2024 / rust-version 1.97、egui + wgpu（仅 `csm-ui` 与 `apps/*`）、既有测试框架。

---

## 文件结构

| 文件 | 职责 | 动作 |
|---|---|---|
| `crates/<crate>/src/<file>.rs` | <职责> | 新建 / 修改（<行号或函数>） |
| `crates/<crate>/tests/<test>.rs` | <覆盖的行为> | 新建 |

---

### Task 1: <任务名>

**Files:**
- Create: `crates/<crate>/src/<file>.rs`
- Test: `crates/<crate>/tests/<test>.rs`

- [ ] **Step 1: 先写失败测试**

```rust
// <测试文件路径>
#[test]
fn <name>() {
    // <断言目标行为>
}
```

Run: `cargo +1.97 test -p <crate> --test <test>`
Expected: FAIL — <失败原因，例如函数尚不存在>

- [ ] **Step 2: 写最小实现**

```rust
// <实现文件路径>
```

- [ ] **Step 3: 验证**

Run: `cargo +1.97 test -p <crate> && cargo +1.97 clippy -p <crate> --all-targets -- -D warnings`
Expected: PASS，无新增 warning

- [ ] **Step 4: 提交**

```sh
git add <files>
git commit -m "<what changed>"
```

---

## 收尾

- [ ] 全量门禁：`cargo +1.97 test --workspace --no-fail-fast`、`cargo +1.97 clippy --workspace --all-targets -- -D warnings`、`cargo +1.97 xtask ci`
- [ ] 更新 [STATUS.md](../STATUS.md)：plan 改 `Completed`，记录分支与合并 commit
- [ ] 确认没有把 fork 专属文件带进上游 PR（见根 [AGENTS.md](../../../AGENTS.md)）
- [ ] 询问用户是否归档；归档时写 `archive/<id>/execution-log.md`（合并本目录所有 plan 的记录，按时间倒序），更新 ARCHIVE，并从 STATUS 主表移除

## 自审

- [ ] 每个任务都有明确的文件、步骤与验证命令
- [ ] 没有 `unwrap` / `expect` / `panic!` 用在外部输入路径上（测试除外）
- [ ] 没有在 egui 帧代码里做 I/O、spawn 或等锁
- [ ] 新增用户可见动作是 `ToolSpec`，并已跑 `cargo xtask tools`
- [ ] 分层未被打破，`cargo xtask layers` 通过
- [ ] 颜色 / 尺寸 / 间距来自主题 token
