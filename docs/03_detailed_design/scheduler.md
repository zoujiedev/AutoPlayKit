# Scheduler 详细设计

## 目的
定义 AutoPlayKit 后续如何支持定时任务、周期任务和任务编排，同时明确 Scheduler 不属于 Phase 1 最小闭环。

## 背景
游戏自动化常见需求包括每日任务、周常任务、限时活动和定时执行。参考项目中已有轻量 daily/interval 调度思路。AutoPlayKit 应预留调度模块，但第一阶段重点仍是场景导航和任务接管。

## 职责
Scheduler 负责：
- 注册自动化任务计划。
- 判断任务是否到期。
- 触发 Runtime 执行目标任务。
- 记录上次执行时间和执行结果。
- 避免同一周期重复执行。
- 后续支持任务依赖和任务队列。

## 不负责
Scheduler 不负责：
- 不识别 Scene。
- 不执行导航细节。
- 不处理具体任务业务。
- 不绕过 TaskRunner。
- 不保证游戏已登录或可用。

## 任务计划模型
```text
ScheduledTask {
  id: string
  name: string
  target: TaskTarget
  enabled: boolean
  schedule: ScheduleRule
  policy?: SchedulePolicy
}

TaskTarget {
  sceneId?: string
  handlerId?: string
  params?: object
}
```

## ScheduleRule
Phase 2+ 可支持：
```text
DailyRule {
  type: daily
  time: HH:mm
}

IntervalRule {
  type: interval
  minutes: number
}

ManualRule {
  type: manual
}
```

Phase 5 可扩展：
- cron。
- 活动时间窗口。
- 周常。
- 依赖任务。

## 执行流程
```text
Scheduler tick
  -> load task state
  -> find due tasks
  -> for each due task:
       create RunRequest
       runtime.navigator.goTo(target scene)
       if handover:
         taskRunner.run(handler)
       record result
```

## 去重和幂等
Scheduler 需要记录：
- task id。
- schedule window。
- last started at。
- last finished at。
- last result。

每日任务建议使用日期 key 去重：
```text
taskId + localDate
```

## 错误处理
```text
ScheduleInvalid
TaskAlreadyRunning
TaskNotDue
TaskDisabled
TaskRunFailed
TaskSkipped
```

## Trace 要求
调度触发应记录：
- scheduled_task_due。
- scheduled_task_started。
- scheduled_task_completed。
- scheduled_task_skipped。

## 边界情况
- 游戏未启动。
- 登录状态不可用。
- 到期时已有任务运行。
- 上一次任务失败是否重试。
- 每日刷新时间和本地日期不同。
- 活动未开放。

## Phase 1 设计取舍
Phase 1 不实现 Scheduler。

理由：
- Phase 1 目标是最小运行闭环。
- Scheduler 依赖稳定的 Navigator 和 TaskRunner。
- 过早加入调度会扩大测试范围。

## 测试点
- daily 到期判断。
- interval 到期判断。
- 同一周期不重复执行。
- disabled task 不执行。
- 任务失败记录结果。

## 当前阶段
Phase 0：详细设计初版。

Scheduler 建议 Phase 2 或 Phase 5 开始实现，具体取决于是否需要每日任务场景。

## 待确认问题
- Scheduler 是 Phase 2 还是 Phase 5。
- 是否需要 cron。
- 是否需要任务持久化状态。

## 关联文档
- [TaskRunner 设计](task_runner.md)
- [阶段计划](../06_project_plan/phase_plan.md)
