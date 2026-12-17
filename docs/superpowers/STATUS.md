# Spec 与 Plan 状态追踪表（活跃项）

> **用途：** `docs/superpowers/` 下所有**活跃** spec / plan 的唯一事实源。新建、状态变化、执行完成、归档时更新。
>
> **维护规则（必须更新本文件的时机）：**
> 1. brainstorming 结束、新建 spec → 加入「活跃 Spec」，状态 `Active`（未确认范围的技术候选用 `Draft`）
> 2. writing-plans 结束、从 spec 衍生 plan → spec 改 `Confirmed`，plan 加入「实施 Plan」，状态 `Pending`，填写所属 Spec
> 3. 开始执行 plan（executing-plans / subagent-driven-development）→ 状态改 `In Progress`，记录分支名
> 4. plan 执行完成 → 状态改 `Completed`，记录合并 commit / 分支 / 验证结果
> 5. spec / plan 暂停 → 状态改 `Paused`，备注写原因与重开条件
> 6. spec 被取代或方案废弃 / 重复 → 移入「Superseded / Archived」区，状态 `Superseded` / `Abandoned` / `Duplicate`，备注写原因与替代者
> 7. 完成归档 → 从活跃表移除（「Superseded / Archived」区的行改链到 `archive/<id>/`），登记到 [ARCHIVE.md](ARCHIVE.md)
>
> **提交约定：** 本文件与被追踪的 spec / plan 必须出现在**同一次提交**里，绝不让注册表落后于现实。
>
> **Owner 约定：** 文件创建者负责在同一次提交里更新本表。

---

## 活跃 Spec（设计 / 需求文档）

| ID | 文件 | 状态 | 创建日期 | 备注 |
|---|---|---|---|---|
| — | — | — | — | 暂无活跃 spec |

---

## 实施 Plan（任务拆解）

| ID | 文件 | 状态 | 所属 Spec | 备注 |
|---|---|---|---|---|
| — | — | — | — | 暂无活跃 plan |

---

## Superseded / Archived（待归档）

> 被取代、废弃或重复的 spec / plan 先移到这里保留一行，再按 AGENTS.md §5.8 归档；不静默删除。

| ID | 原文件 | 状态 | 日期 | 原因 / 替代者 |
|---|---|---|---|---|
| — | — | — | — | 暂无 |

---

## 状态图例

- 📝 **Draft** — 草案 / 技术候选，范围未确认，不作为实施依据
- 🟢 **Active** — 正在设计 / 待确认的 spec，仍在推进
- ✅ **Confirmed** — Spec 设计已确认，可据此写 plan；不等于批准实施
- ⏳ **Pending** — Plan 已创建，未启动
- 🔄 **In Progress** — 已开始执行
- ✔️ **Completed** — 所有任务完成、验证通过，等待归档（临时态，不是已发布）
- ⛔ **Blocked** — 无法推进，需要人工介入
- ⏸️ **Paused** — 暂缓，备注写原因与重开条件
- 🚫 **Abandoned** — 中途停止或放弃，备注写明原因
- 🔁 **Superseded** — 被新 spec / plan 取代，备注链接替代者
- 🔂 **Duplicate** — 与保留项重复，备注指向保留项
- 📦 **Archived** — 已归档；归档项不再出现在本表，见 [ARCHIVE.md](ARCHIVE.md)

---

## 归档

已完成 / 废弃 / 被取代 / 重复的项统一登记到 [ARCHIVE.md](ARCHIVE.md)，正文移入 `archive/<id>/`。
`Completed` 只是等待归档的临时态；归档也不等于已交付，交付状态写在备注里（待发布 / 已交付 + 版本）。
