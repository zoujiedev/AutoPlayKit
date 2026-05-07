# ADR-0004: 所有坐标必须声明坐标空间

## 状态
Accepted

## 背景
大量自动化脚本要求固定桌面分辨率和游戏分辨率，例如 1920x1080，本质原因是它们强绑定绝对屏幕坐标。AutoPlayKit 目标是通用 SDK，必须从设计上避免固定分辨率依赖。

## 决策
AutoPlayKit 的核心 API 不接受无语义裸坐标。所有识别区域和动作坐标必须声明 `CoordinateSpace`。

至少支持：
- Screen。
- Window。
- Client。
- Normalized。
- Game。
- Grid。

动作执行前必须通过 `CoordinateTransformer` 转换为实际屏幕坐标。

## 影响
正面影响：
- 支持窗口移动。
- 支持不同游戏分辨率。
- 支持 DPI 和多显示器扩展。
- 降低后续多布局适配成本。

负面影响：
- 第一阶段 API 和实现更复杂。
- Adapter 作者需要理解坐标空间。

## 替代方案
- 先使用绝对坐标：实现快，但后续返工严重。
- 只使用归一化坐标：简单，但无法覆盖游戏地图/网格和校准场景。

## 关联文档
- [需求澄清](../00_product/requirements.md)
- [术语表](../00_product/glossary.md)
