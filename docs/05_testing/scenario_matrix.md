# 运行场景矩阵

## 目的
记录 AutoPlayKit 需要考虑的典型运行场景，后续用于测试策略和验收标准设计。

## 场景分类

| 分类 | 场景 | 阶段 |
| --- | --- | --- |
| BaseScene | 大厅、玩法选择、塔防入口、战斗中、结算页 | Phase 1 |
| Overlay | 奖励弹窗、确认框、活动广告 | Phase 2 |
| Interruption | 加载、可跳过剧情、不可跳过剧情、对话 | Phase 2-3 |
| WaitState | 匹配中、等待队友、倒计时 | Phase 3 |
| BlockedReason | 体力不足、次数用完、背包满、等级不足 | Phase 2-3 |
| SystemState | 窗口失焦、目标窗口消失、游戏崩溃 | Phase 1-2 |
| SessionState | 登录、服务器选择、角色选择、断线重连 | Phase 4-5 |
| SpatialState | 角色位置、镜头、遮挡、卡墙 | Phase 3-5 |
| Layout | 窗口模式、无边框、全屏、多分辨率、DPI | Phase 1-3 |
| Safety | 停止热键、运行超时、连续失败熔断 | Phase 1-2 |

## 当前阶段
Phase 0。

## 关联文档
- [需求澄清](../00_product/requirements.md)
- [测试策略](test_strategy.md)
- [Phase 1 测试计划](phase1_test_plan.md)
