# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### オーケストレーション: a session, the orchestrator (司令塔), gives work to sessions of other agents and models.

orchestration-title = 编排

## The launch form (src/ui/launcher/orchestration.rs)

orchestration-about = 此会话将成为编排者，把工作分派给其他智能体和模型的会话，并汇总结果。
orchestration-commander-model = 编排者的模型
orchestration-launch = 以编排模式启动…

## The limits work goes to another model for (src/trial/orchestration/handoff.rs)

orchestration-limit = { $agent } { $limit }
orchestration-limit-of-account = { $agent }（{ $account }）{ $limit }
orchestration-limit-of-model = { $model } 限额
orchestration-reached = 已达到 { $limit }。
orchestration-used = 已使用 { $limit }的 { $percent }%。
orchestration-near = 即将达到 { $limit }。
orchestration-as-reached = 因为已达到 { $limit }
orchestration-as-used = 因为已使用 { $limit }的 { $percent }%
orchestration-as-near = 因为即将达到 { $limit }
orchestration-resets = 将于 { $reset }。
orchestration-reset-done = 现已重置。
orchestration-stays-once-usable = 恢复可用后，可以在此对话中继续
orchestration-stays-after-reset = 重置后，可以在此对话中继续
orchestration-stays = 可以直接在此对话中继续
orchestration-not-switched = “不切换”：{ $stays }

## The card that asks which model goes on (src/ui/composer/handoff.rs)

orchestration-handoff = 编排者交接
orchestration-handoff-about = 点击“交接并继续”后，所选模型会成为新的编排者，接手各步骤的进度和正在进行的工作，并继续下去。此对话会保留。
orchestration-handoff-none = 目前没有可以接手的模型：所有模型要么不可用，要么剩余用量不多。此对话会保留。
orchestration-handoff-best = 推荐
orchestration-handoff-keep = 不切换
orchestration-handoff-go = 交接并继续
orchestration-handoff-going = 正在交接…
orchestration-handoff-failed = 操作失败。请重试。
orchestration-handoff-notice = “{ $session }”的交接：{ $says }
orchestration-rerouted = 已从 { $from } 切换到 { $to }
orchestration-trust = 文件夹信任确认
orchestration-trust-asks = 要信任此文件夹并启动“{ $name }”吗？
orchestration-trust-about = 信任后，Claude Code 可以读写此文件夹中的文件并运行命令。文件夹中的设置和 hooks 可能会在不询问你的情况下运行。Claude Code 会记住你的选择，以后不再询问。
orchestration-trust-changed = Claude Code 的警告有变化，因此尚未信任此文件夹。请查看新的警告，然后重新回答。
orchestration-trust-refusing = “不信任”：不启动此任务，并告知编排者
orchestration-trust-refuse = 不信任
orchestration-trust-go = 信任并启动
orchestration-trust-going = 正在启动…
orchestration-trust-notice = “{ $name }”的文件夹信任：{ $says }

## Why a model cannot be used (src/trial/orchestration/settings.rs)

orchestration-not-installed = 未安装 { $agent }
orchestration-logged-out = 未登录 { $agent }
orchestration-untold = 无法检查 { $agent } 的状态
orchestration-no-account = 此 API 连接不存在

## 設定 (src/ui/settings/orchestration.rs)

orchestration-value = { $count } 个角色 · { $changed }
orchestration-value-built-in = 内置
orchestration-value-changed = 已更改
orchestration-needs-update = 需要更新
orchestration-old-hub = 需要能保存这些设置的 Gasho 服务器（gasho-hub）。更新 gasho-hub 后，即可在这里更改。
orchestration-old-daemon = 所有工作服务器上的 gasho-daemon 都不支持这些设置。更新 gasho-daemon 后，即可在这里更改。
orchestration-not-saved-yet = 这里显示的内容尚未保存。你的其他设备和 gasho-daemon 仍使用之前的设置。
orchestration-not-kept = 无法保存：{ $why }
orchestration-discard = 放弃更改
orchestration-save-again = 重新保存
orchestration-reset = 恢复默认
orchestration-reset-ask = 要清除所有编排设置，并恢复为内置的默认设置吗？你添加的角色和修改过的特点也会被清除。
orchestration-reset-confirm = 恢复为内置的默认设置

## Its orchestrator

orchestration-commander = 编排者
orchestration-commander-about = 在“启动新会话”中开启“编排”时，预先选中的模型
orchestration-commander-none = 不指定（启动时选择）
orchestration-own-model = 默认模型
orchestration-model-of = { $agent } · { $model }
orchestration-model-of-api = { $agent } · { $model }（API 连接）
orchestration-api-of = { $agent } 的 API 连接

## Its roles

orchestration-roles = 各角色的模型
orchestration-roles-about = 编排者所分派工作的角色。从上到下，由第一个可用的候选模型担任。此设置在所有设备上都相同。
orchestration-role = 角色
orchestration-role-model = 模型
orchestration-role-and-model = 角色和模型
orchestration-role-own = 自定义
orchestration-role-changed = 已更改
orchestration-role-no-model = 目前没有可用的模型
orchestration-role-others = 另有 { $count } 个
orchestration-passed = { $model }：{ $why }
orchestration-unread = gasho-daemon 会在首次向 { $agent } 分派工作时读取其模型列表
orchestration-unread-short = 尚不确定是否可用
orchestration-role-reset = 将此角色恢复为内置设置
orchestration-role-delete = 删除此角色
orchestration-candidate-add = 添加模型…
orchestration-candidate-remove = 从候选中移除
orchestration-role-new = 添加角色
orchestration-role-new-name = 角色名称（例如：翻译）
orchestration-role-new-model = 选择模型…
orchestration-role-new-add = 添加
orchestration-role-no-name = 请输入角色名称。
orchestration-role-there = “{ $name }”已存在。
orchestration-role-pick-model = 请为此角色选择模型。
orchestration-role-too-many = 更改和添加的角色合计最多 { $max } 个。

## The Effort of a role

orchestration-effort-recommended = 推荐
orchestration-effort-recommended-of = 推荐（{ $levels }）
orchestration-effort-range = { $usual }–{ $hard }
orchestration-effort-fixed = 固定
orchestration-effort-as-role = 与角色相同
orchestration-effort-fixed-about = 无论编排者如何决定，都以此档位运行。如果模型没有此档位，则使用相近的档位。
orchestration-effort-about = 由编排者根据工作的难度决定。
orchestration-effort-usual-about = 通常为 { $usual }。编排者也可能根据工作进行调整。
orchestration-effort-range-about = 通常为 { $usual }，难度高的工作为 { $hard }。编排者也可能进行调整。

## What the models are good at

orchestration-models = 模型的特点
orchestration-models-about = 编排者为工作选择模型时，会参考这些内容。此设置在所有设备上都相同。
orchestration-models-others = 其他模型（{ $count }）
orchestration-models-none = 尚未填写特点
orchestration-tags = 擅长（用“、”分隔）
orchestration-tags-example = 例如：高速、调研
orchestration-tags-too-many = 擅长的事项最多 { $max } 项。
orchestration-tag-too-long = 擅长的事项每项最多 { $max } 个字符。
orchestration-note = 备注
orchestration-note-example = 例如：擅长审查 Rust 代码
orchestration-model-reset = 恢复内置设置
orchestration-model-clear = 清除特点

## Where little of a limit is left (src/ui/settings/orchestration/limits.rs)

orchestration-limits = 剩余用量不多时
orchestration-limits-about = 设置用量达到限额的多大比例时切换到其他模型，以免因达到限额而停止。分派的工作会自动切换；编排者则会先询问你。此设置在所有设备上都相同。
orchestration-limits-worker = 分派的工作
orchestration-limits-worker-about = 用量达到此比例后，工作会自动切换到该角色的下一个候选模型
orchestration-limits-commander-about = 用量达到此比例后，会在对话中询问你是否交接给其他模型
orchestration-limits-default = { $share }%（默认）
