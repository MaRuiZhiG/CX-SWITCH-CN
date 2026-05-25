# CX-SWITCH-CN 项目实施计划

## Context

**问题**: 国内开发者想用 DeepSeek、通义千问等国产大模型配合 Claude Code、Codex 等 AI CLI 工具，但现有方案（如 ccx）配置太复杂——需要手动编辑 .env、50+ 配置参数、熔断器故障等问题。

**目标**: 基于 cc-switch（Tauri 2 桌面应用）fork，创建 CX-SWITCH-CN——一个"傻瓜式一站服务"，让非技术用户也能一键配置国产大模型到 AI CLI 工具。

**核心差异**:
- cc-switch = 配置管理器（管理 CLI 工具设置）
- ccx = API 代理网关（协议转接，但太复杂）
- **CX-SWITCH-CN = cc-switch 的易用性 + ccx 的代理能力**，内嵌代理服务器，全中文界面

## 技术架构

```
┌─────────────────────────────────────────────────┐
│  CX-SWITCH-CN 桌面应用 (Tauri 2)                │
│                                                   │
│  ┌──────────────┐       ┌──────────────────┐    │
│  │ React 前端    │◄─────►│ Rust 后端         │    │
│  │ (TypeScript)  │ IPC   │ (Tauri Commands) │    │
│  └──────────────┘       └──────────────────┘    │
│                                  │               │
│                     ┌────────────▼────────────┐  │
│                     │ 内嵌代理服务器 (Axum)    │  │
│                     │ localhost:7878           │  │
│                     └────────────┬────────────┘  │
└──────────────────────────────────┼───────────────┘
                                   │
          ┌────────┬────────┬──────┼──────┬────────┐
          ▼        ▼        ▼      ▼      ▼        ▼
       DeepSeek  通义千问  智谱GLM  Kimi  文心一言  ...
```

## 支持的国产大模型

| 供应商 | 兼容性 | 认证方式 | 难度 |
|--------|--------|---------|------|
| DeepSeek | OpenAI兼容 | Bearer Token | 低 |
| 月之暗面/Kimi | OpenAI兼容 | Bearer Token | 低 |
| 智谱GLM | OpenAI兼容 | Bearer Token | 低 |
| 百川智能 | OpenAI兼容 | Bearer Token | 低 |
| MiniMax | OpenAI兼容 | Bearer Token | 低 |
| 通义千问 | OpenAI兼容(DashScope) | Bearer Token | 低 |
| 百度文心一言 | 需OAuth 2.0 | Client Credentials | 中 |
| 讯飞星火 | 需验证兼容性 | API Key | 中 |

---

## 团队分工

### 成员 A：后端工程师（Rust/代理/API集成）
- Rust 后端开发、内嵌代理服务器
- 国产大模型 API 适配器
- 认证机制（OAuth、Token管理）
- CLI 工具自动配置写入
- 简化版故障转移/熔断器
- 数据库扩展
- 构建打包（Windows/macOS/Linux 安装包）

### 成员 B：前端工程师（React/UI/集成）
- React/TypeScript UI 组件开发
- 中文本地化（zh-CN 全量翻译）
- 一键配置向导流程
- CLI 工具配置面板
- 简化版故障转移 UI
- 用户测试与 Bug 修复
- 用户文档与视频教程

---

## 周计划

### 第1周：基础搭建

**成员 A（后端）**:
1. Fork cc-switch 仓库，搭建 Rust 开发环境，验证构建
2. 研究 8 个国产大模型 API，注册测试账号，获取 API Key
3. 扩展数据库 schema（provider 表增加中国供应商字段）
4. 在 `provider_defaults.rs` 添加中国供应商元数据（图标、颜色、默认URL）

**成员 B（前端）**:
1. Fork 仓库，搭建 Node.js/pnpm 环境，验证前端运行
2. 审计现有 UI 组件结构（providers/forms/i18n）
3. 创建 `zh-CN.json` 完整中文翻译文件
4. 设计中国供应商 UI 线框图

**周末同步**: 确认 API 调研结果、UI 设计方向、优先级排序

---

### 第2周：核心供应商集成

**成员 A（后端）**:
1. 实现 6 个 OpenAI 兼容适配器（每个一个 `.rs` 文件）：
   - `deepseek.rs` → `https://api.deepseek.com`
   - `moonshot.rs` → `https://api.moonshot.cn`
   - `zhipu.rs` → `https://open.bigmodel.cn/api/paas/v4`
   - `baichuan.rs` → `https://api.baichuan-ai.com`
   - `minimax.rs` → `https://api.minimax.chat`
   - `tongyi.rs` → `https://dashscope.aliyuncs.com/compatible-mode/v1`
2. 注册适配器到代理路由模块
3. 编写单元测试

**成员 B（前端）**:
1. 开发 `ChineseProviderCard.tsx`（供应商卡片组件）
2. 开发 `ChineseProviderList.tsx`（供应商列表，支持筛选）
3. 开发 `ChineseProviderForm.tsx`（统一配置表单）
4. 开发 `OneClickSetupDialog.tsx`（一键配置向导 5 步流程）

**周末同步**: 用真实 API Key 端到端测试 6 个供应商

---

### 第3周：复杂认证 + 前后端打通

**成员 A（后端）**:
1. 实现百度文心一言 OAuth 2.0 适配器：
   - Token 获取：`https://aip.baidubce.com/oauth/2.0/token`
   - Token 缓存与自动刷新（过期前 5 分钟刷新）
   - 请求/响应格式转换
2. 实现讯飞星火适配器（如果 OpenAI 兼容则简单；否则推迟到 v1.1）
3. 创建 Tauri 命令接口供前端调用

**成员 B（前端）**:
1. 创建 Tauri 命令 TypeScript 封装层（`chineseProviders.ts`）
2. 将一键配置向导连接到后端接口
3. 实现百度 OAuth 专用 UI（输入 API Key + Secret Key，显示连接状态）
4. 完善错误处理和中文提示信息

**周末同步**: 端到端测试全部 7-8 个供应商，验证 OAuth 流程

---

### 第4周：CLI 工具自动配置

**成员 A（后端）**:
1. 实现 CLI 配置写入服务：
   - `claude_code_config.rs` → 写入 `~/.claude/config.json`
   - `codex_config.rs` → 写入 `~/.codex/config.json`
   - `gemini_cli_config.rs` → 写入 Gemini CLI 配置
2. 自动检测 CLI 工具安装状态
3. 配置文件备份/恢复机制

**成员 B（前端）**:
1. 开发 `CLIToolCard.tsx`（CLI 工具卡片，显示安装状态）
2. 开发 `CLIToolConfigDialog.tsx`（配置对话框，预览变更）
3. 开发 `CLIToolsPanel.tsx`（批量配置面板）
4. 集成测试：添加供应商 → 配置 CLI → 终端验证

**周末同步**: 完整工作流测试，验证备份恢复功能

---

### 第5周：故障转移 + 测试打磨

**成员 A（后端）**:
1. 实现简化版故障转移（仅 6 个配置项，不是 ccx 的 50+）：
   - 启用/禁用、失败阈值、超时时间、重试次数
2. 供应商优先级队列（拖拽排序）
3. 全面集成测试（故障转移场景、性能测试）
4. Bug 修复

**成员 B（前端）**:
1. 开发 `SimplifiedFailoverPanel.tsx`（开关 + 拖拽排序 + 简单滑块）
2. 用户验收测试（找 2-3 个非技术用户测试）
3. UI 打磨（加载状态、错误提示、成功动画）
4. Bug 修复

**周末同步**: 全功能系统测试，确定 v1.0 发布范围

---

### 第6周：文档 + 打包发布

**成员 A（后端）**:
1. Windows 安装包（Tauri WiX）+ 代码签名（避免杀毒误报）
2. macOS .dmg 安装包
3. Linux AppImage / .deb 包
4. GitHub Release 发布 + 自动更新配置
5. 撰写 Release Notes

**成员 B（前端）**:
1. 编写中文用户文档：
   - 快速开始指南（附截图）
   - 各供应商配置详解
   - CLI 工具配置指南
   - 故障排除
2. 录制 5 分钟视频教程
3. 编写 README（中英文）
4. 准备社交媒体推广（V2EX、知乎、Twitter）

**最终发布**: GitHub Release v1.0.0

---

## 关键风险与应对

| 风险 | 概率 | 应对方案 |
|------|------|---------|
| 百度 OAuth 太复杂 | 中 | 推迟到 v1.1，先支持 7 个供应商 |
| Windows 杀毒误报 | 高 | 购买代码签名证书 |
| API 文档不完整 | 中 | 先做 5 个确定兼容的，其余推迟 |
| 讯飞星火不兼容 | 中 | 如非 OpenAI 兼容，推迟到 v1.1 |
| 进度延迟 | 低 | 最小 v1.0 = 5 个供应商 + CLI 配置 |

## 验收标准

- 至少 7 个国产大模型供应商可用
- 一键配置流程 < 2 分钟
- CLI 工具自动配置可用（Claude Code、Codex、Gemini CLI）
- 100% 中文界面
- Windows/macOS/Linux 安装包
- 代理延迟 < 50ms
- 非技术用户 10 分钟内完成安装配置

## 关键文件（基于 cc-switch 源码）

**后端修改**:
- `src-tauri/src/provider_defaults.rs` — 供应商注册
- `src-tauri/src/commands/provider.rs` — 供应商 CRUD
- `src-tauri/src/proxy/` — 代理层（新增中国适配器）
- `src-tauri/src/database/schema.rs` — 数据库扩展

**前端修改**:
- `src/components/providers/` — 供应商 UI 组件
- `src/components/providers/forms/` — 配置表单
- `src/i18n/locales/zh-CN.json` — 中文翻译
- `src/lib/api/` — Tauri 命令封装
