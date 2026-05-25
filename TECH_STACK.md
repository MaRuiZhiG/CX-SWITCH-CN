# CX-SWITCH-CN 技术栈与环境规范

> 本文档用于前后端开发对齐，确保团队成员使用一致的技术版本和开发环境。

---

## 一、开发环境要求

### 操作系统支持
| 平台 | 最低版本 |
|------|---------|
| Windows | 10+ (推荐 11) |
| macOS | 12 Monterey+ |
| Linux | Ubuntu 22.04+ / Debian 11+ / Fedora 34+ |

### 必装工具

| 工具 | 版本要求 | 安装方式 |
|------|---------|---------|
| Node.js | **22.12.0** (LTS) | https://nodejs.org 或 nvm |
| pnpm | **10.12.x** | `npm install -g pnpm@10` |
| Rust | **1.95** | https://rustup.rs |
| Tauri CLI | **2.8+** | `cargo install tauri-cli` |
| Git | 2.40+ | 系统包管理器 |

### 平台特定依赖

**Windows:**
- Visual Studio Build Tools 2022 (C++ 桌面开发工作负载)
- WebView2 Runtime (Windows 10 需手动安装，Windows 11 自带)

**macOS:**
- Xcode Command Line Tools: `xcode-select --install`

**Linux (Ubuntu/Debian):**
```bash
sudo apt install libgtk-3-dev libwebkit2gtk-4.1-dev \
  libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
  build-essential pkg-config patchelf \
  libssl-dev libayatana-appindicator3-dev
```

---

## 二、后端技术栈（成员 A 负责）

### 语言与运行时
| 项目 | 版本 |
|------|------|
| Rust | 1.95 |
| Edition | 2021 |
| Toolchain 文件 | `rust-toolchain.toml` |

### 核心框架
| 框架/库 | 版本 | 用途 |
|---------|------|------|
| **Tauri** | 2.8.2 | 桌面应用框架 |
| tauri-build | 2.4.0 | 构建脚本 |
| **Axum** | 0.7 | 内嵌 HTTP 代理服务器 |
| **Tokio** | 1 | 异步运行时 |
| **Hyper** | 1.0 | HTTP 底层库 |
| hyper-util | 0.1 | Hyper 工具集 |
| **Reqwest** | 0.12 | HTTP 客户端（调用国产大模型 API） |
| Tower | 0.4 | 中间件框架 |
| tower-http | 0.5 | HTTP 中间件（CORS、日志等） |

### 数据与序列化
| 库 | 版本 | 用途 |
|---|------|------|
| **rusqlite** | 0.31 | SQLite 数据库 |
| **Serde** | 1.0 | 序列化/反序列化 |
| serde_json | 1.0 | JSON 处理 |
| serde_yaml | 0.9 | YAML 配置解析 |
| chrono | 0.4 | 时间处理 |
| uuid | 1.11 | UUID 生成 |

### 安全与网络
| 库 | 版本 | 用途 |
|---|------|------|
| rustls | 0.23 | TLS 实现 |
| tokio-rustls | 0.26 | 异步 TLS |
| hyper-rustls | 0.27 | Hyper TLS 集成 |
| webpki-roots | 0.26 | 根证书 |
| sha2 | 0.10 | 哈希算法 |
| base64 | 0.22 | Base64 编解码 |

### 工具库
| 库 | 版本 | 用途 |
|---|------|------|
| anyhow | 1.0 | 错误处理 |
| thiserror | 2.0 | 自定义错误类型 |
| log | 0.4 | 日志接口 |
| regex | 1.10 | 正则表达式 |
| url | 2.5 | URL 解析 |
| futures | 0.3 | Future 工具 |
| zip | 2.2 | 压缩/解压 |

### Tauri 插件
| 插件 | 版本 | 用途 |
|------|------|------|
| tauri-plugin-log | 2 | 日志 |
| tauri-plugin-opener | 2 | 打开文件/URL |
| tauri-plugin-process | 2 | 进程管理 |
| tauri-plugin-updater | 2 | 自动更新 |
| tauri-plugin-dialog | 2 | 系统对话框 |
| tauri-plugin-store | 2 | 本地存储 |
| tauri-plugin-deep-link | 2 | 深度链接（OAuth 回调） |
| tauri-plugin-window-state | 2 | 窗口状态保存 |
| tauri-plugin-single-instance | 2 | 单实例运行 |

### 平台特定依赖
| 库 | 平台 | 用途 |
|---|------|------|
| winreg | 0.52 | Windows 注册表读写 |
| webkit2gtk | 2.0.1 | Linux WebView |
| objc2 | 0.5 | macOS Objective-C 桥接 |
| objc2-app-kit | 0.2 | macOS AppKit |

---

## 三、前端技术栈（成员 B 负责）

### 核心框架
| 框架/库 | 版本 | 用途 |
|---------|------|------|
| **React** | ^18.2.0 | UI 框架 |
| **TypeScript** | ^5.3.0 | 类型安全 |
| **Vite** | ^7.3.0 | 构建工具 + 开发服务器 |
| @vitejs/plugin-react | ^4.2.0 | React Vite 插件 |

### UI 组件与样式
| 库 | 版本 | 用途 |
|---|------|------|
| **Tailwind CSS** | ^3.4.17 | 原子化 CSS |
| **shadcn/ui** | (基于 Radix UI) | 组件库 |
| @radix-ui/react-dialog | ^1.1.15 | 对话框 |
| @radix-ui/react-select | ^2.2.6 | 下拉选择 |
| @radix-ui/react-tabs | ^1.1.13 | 标签页 |
| @radix-ui/react-tooltip | ^1.2.8 | 提示框 |
| @radix-ui/react-checkbox | ^1.3.3 | 复选框 |
| @radix-ui/react-dropdown-menu | ^2.1.16 | 下拉菜单 |
| @radix-ui/react-accordion | ^1.2.12 | 手风琴 |
| class-variance-authority | ^0.7.1 | 组件变体管理 |
| tailwind-merge | ^3.3.1 | Tailwind 类名合并 |
| **lucide-react** | ^0.542.0 | 图标库 |
| **framer-motion** | ^12.23.25 | 动画 |
| **sonner** | ^2.0.7 | Toast 通知 |
| cmdk | ^1.1.1 | 命令面板 |

### 状态管理与数据
| 库 | 版本 | 用途 |
|---|------|------|
| **@tanstack/react-query** | ^5.90.3 | 服务端状态管理 + 缓存 |
| @tanstack/react-virtual | ^3.13.23 | 虚拟列表 |

### 表单与校验
| 库 | 版本 | 用途 |
|---|------|------|
| **react-hook-form** | ^7.65.0 | 表单管理 |
| @hookform/resolvers | ^5.2.2 | 校验器适配 |
| **zod** | ^4.1.12 | Schema 校验 |

### 国际化
| 库 | 版本 | 用途 |
|---|------|------|
| **i18next** | ^25.5.2 | 国际化框架 |
| **react-i18next** | ^16.0.0 | React i18n 绑定 |

### 代码编辑器（配置预览用）
| 库 | 版本 | 用途 |
|---|------|------|
| codemirror | ^6.0.2 | 编辑器核心 |
| @codemirror/lang-json | ^6.0.2 | JSON 语法高亮 |
| @codemirror/lang-javascript | ^6.2.4 | JS 语法高亮 |
| @codemirror/lang-markdown | ^6.5.0 | Markdown 语法 |

### 图表（用量统计）
| 库 | 版本 | 用途 |
|---|------|------|
| **recharts** | ^3.5.1 | 数据可视化 |

### 搜索
| 库 | 版本 | 用途 |
|---|------|------|
| flexsearch | ^0.8.212 | 全文搜索 |

### Tauri 前端 API
| 库 | 版本 | 用途 |
|---|------|------|
| **@tauri-apps/api** | ^2.8.0 | Tauri 核心 API |
| @tauri-apps/plugin-dialog | ^2.4.0 | 对话框 |
| @tauri-apps/plugin-process | ^2.0.0 | 进程 |
| @tauri-apps/plugin-store | ^2.0.0 | 本地存储 |
| @tauri-apps/plugin-updater | ^2.0.0 | 自动更新 |

### 配置文件解析
| 库 | 版本 | 用途 |
|---|------|------|
| smol-toml | ^1.4.2 | TOML 解析 |
| jsonc-parser | ^3.2.1 | JSONC 解析（带注释的 JSON） |

---

## 四、测试工具

### 前端测试
| 工具 | 版本 | 用途 |
|------|------|------|
| **Vitest** | ^2.0.5 | 单元测试框架 |
| @testing-library/react | ^16.0.1 | React 组件测试 |
| @testing-library/jest-dom | ^6.6.3 | DOM 断言 |
| jsdom | ^25.0.0 | 浏览器环境模拟 |
| MSW | ^2.11.6 | API Mock |

### 后端测试
| 工具 | 说明 |
|------|------|
| `cargo test` | Rust 内置测试框架 |
| `cargo bench` | 性能基准测试 |

### 代码质量
| 工具 | 版本 | 用途 |
|------|------|------|
| Prettier | ^3.6.2 | 代码格式化 |
| ESLint | (随 Vite 配置) | JS/TS 代码检查 |
| clippy | (随 Rust 工具链) | Rust 代码检查 |
| rustfmt | (随 Rust 工具链) | Rust 格式化 |

---

## 五、构建与发布

### 开发命令
```bash
# 安装前端依赖
pnpm install

# 启动开发模式（前端 + Tauri 窗口）
pnpm tauri dev

# 仅启动前端开发服务器
pnpm dev

# Rust 编译检查
cd src-tauri && cargo check

# 运行前端测试
pnpm test

# 运行后端测试
cd src-tauri && cargo test

# 代码格式化
pnpm format
cd src-tauri && cargo fmt

# 代码检查
cd src-tauri && cargo clippy
```

### 生产构建
```bash
# 构建发布版本（生成安装包）
pnpm tauri build

# 输出位置：
# Windows: src-tauri/target/release/bundle/msi/
# macOS:   src-tauri/target/release/bundle/dmg/
# Linux:   src-tauri/target/release/bundle/appimage/
```

### CI/CD
- **平台**: GitHub Actions
- **触发**: Push tag (v*) 时自动构建三平台安装包
- **产物**: Windows .msi, macOS .dmg, Linux .AppImage + .deb

---

## 六、项目目录结构（预期）

```
CX-SWITCH-CN/
├── src/                          # 前端源码 (成员 B)
│   ├── components/
│   │   ├── providers/            # 供应商相关组件
│   │   │   ├── ChineseProviderCard.tsx
│   │   │   ├── ChineseProviderList.tsx
│   │   │   ├── OneClickSetupDialog.tsx
│   │   │   └── forms/
│   │   │       └── ChineseProviderForm.tsx
│   │   ├── cli-tools/            # CLI 工具配置组件
│   │   │   ├── CLIToolCard.tsx
│   │   │   ├── CLIToolConfigDialog.tsx
│   │   │   └── CLIToolsPanel.tsx
│   │   └── proxy/                # 代理/故障转移组件
│   │       └── SimplifiedFailoverPanel.tsx
│   ├── i18n/
│   │   └── locales/
│   │       ├── en.json
│   │       └── zh-CN.json        # 中文翻译
│   ├── lib/
│   │   └── api/
│   │       └── chineseProviders.ts  # Tauri 命令封装
│   └── ...
├── src-tauri/                    # 后端源码 (成员 A)
│   ├── src/
│   │   ├── commands/
│   │   │   └── provider.rs      # 供应商 CRUD 命令
│   │   ├── proxy/
│   │   │   ├── mod.rs
│   │   │   ├── providers/       # 国产大模型适配器
│   │   │   │   ├── mod.rs
│   │   │   │   ├── deepseek.rs
│   │   │   │   ├── moonshot.rs
│   │   │   │   ├── zhipu.rs
│   │   │   │   ├── tongyi.rs
│   │   │   │   ├── baichuan.rs
│   │   │   │   ├── minimax.rs
│   │   │   │   ├── baidu_ernie.rs
│   │   │   │   └── iflytek_spark.rs
│   │   │   ├── circuit_breaker.rs
│   │   │   └── failover_switch.rs
│   │   ├── services/
│   │   │   ├── baidu_oauth_service.rs
│   │   │   ├── claude_code_config.rs
│   │   │   ├── codex_config.rs
│   │   │   └── gemini_cli_config.rs
│   │   ├── database/
│   │   │   ├── schema.rs
│   │   │   └── migration.rs
│   │   └── provider_defaults.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
├── pnpm-lock.yaml
├── vite.config.ts
├── tailwind.config.js
├── tsconfig.json
├── rust-toolchain.toml           # 指定 Rust 1.95
├── .node-version                 # 指定 Node 22.12.0
├── DEVELOP_PLAN.md               # 项目实施计划
└── TECH_STACK.md                 # 本文档
```

---

## 七、前后端接口约定

### 序列化约定

Rust 后端使用 `snake_case`，TypeScript 前端使用 `camelCase`。通过 Serde 宏自动转换：

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    pub id: String,
    pub api_key: String,  // → JSON: "apiKey"
}
```

### API Key 安全存储

API Key 不以明文存储在 SQLite 中。使用 `tauri-plugin-store` 加密存储敏感凭证，数据库仅保存 Key 引用 ID。前端通过 Tauri IPC（进程内通信）传输，不经网络。

---

### Tauri Commands（18 个，按领域分组）

命名统一使用 `snake_case`，返回类型统一使用 `Result<T, CommandError>`。

#### 供应商管理（6 个）

```rust
#[tauri::command]
async fn add_chinese_provider(config: ChineseProviderConfig) -> Result<Provider, CommandError> {}

#[tauri::command]
async fn get_chinese_provider(provider_id: String) -> Result<Provider, CommandError> {}

#[tauri::command]
async fn update_chinese_provider(provider_id: String, config: ChineseProviderConfig) -> Result<Provider, CommandError> {}

#[tauri::command]
async fn delete_chinese_provider(provider_id: String) -> Result<(), CommandError> {}

#[tauri::command]
async fn list_chinese_providers() -> Result<Vec<Provider>, CommandError> {}

#[tauri::command]
async fn test_chinese_provider(provider_id: String) -> Result<TestResult, CommandError> {}
```

#### 代理服务器生命周期（3 个）

```rust
#[tauri::command]
async fn start_proxy(port: Option<u16>) -> Result<ProxyStatus, CommandError> {}

#[tauri::command]
async fn stop_proxy() -> Result<(), CommandError> {}

#[tauri::command]
async fn get_proxy_status() -> Result<ProxyStatus, CommandError> {}
```

> 代理端口默认 `7878`，可通过 `port` 参数或应用设置自定义，避免端口冲突。

#### 故障转移配置（3 个）

```rust
#[tauri::command]
async fn get_failover_config() -> Result<FailoverConfig, CommandError> {}

#[tauri::command]
async fn update_failover_config(config: FailoverConfig) -> Result<FailoverConfig, CommandError> {}

#[tauri::command]
async fn set_provider_priority(provider_ids: Vec<String>) -> Result<(), CommandError> {}
```

#### CLI 工具配置（4 个）

```rust
#[tauri::command]
async fn detect_cli_tools() -> Result<Vec<CLIToolStatus>, CommandError> {}

#[tauri::command]
async fn configure_cli_tool(tool_name: String, provider_id: String) -> Result<ConfigResult, CommandError> {}

#[tauri::command]
async fn backup_cli_config(tool_name: String) -> Result<BackupResult, CommandError> {}

#[tauri::command]
async fn restore_cli_config(tool_name: String, backup_path: String) -> Result<ConfigResult, CommandError> {}
```

#### 百度 OAuth 专用（2 个）

```rust
#[tauri::command]
async fn baidu_oauth_status(provider_id: String) -> Result<BaiduOAuthStatus, CommandError> {}

#[tauri::command]
async fn baidu_oauth_refresh_token(provider_id: String) -> Result<BaiduTokenInfo, CommandError> {}
```

---

### 前端调用示例

```typescript
import { invoke } from '@tauri-apps/api/core';

// 供应商 CRUD
const provider = await invoke<Provider>('add_chinese_provider', { config });
const detail = await invoke<Provider>('get_chinese_provider', { providerId });
const updated = await invoke<Provider>('update_chinese_provider', { providerId, config });
await invoke('delete_chinese_provider', { providerId });
const providers = await invoke<Provider[]>('list_chinese_providers');
const testResult = await invoke<TestResult>('test_chinese_provider', { providerId });

// 代理服务器
const status = await invoke<ProxyStatus>('start_proxy', { port: 7878 });
await invoke('stop_proxy');
const proxyStatus = await invoke<ProxyStatus>('get_proxy_status');

// 故障转移
const failoverCfg = await invoke<FailoverConfig>('get_failover_config');
await invoke<FailoverConfig>('update_failover_config', { config: failoverCfg });
await invoke('set_provider_priority', { providerIds: ['id1', 'id2', 'id3'] });

// CLI 工具
const tools = await invoke<CLIToolStatus[]>('detect_cli_tools');
const cfgResult = await invoke<ConfigResult>('configure_cli_tool', { toolName, providerId });
const backup = await invoke<BackupResult>('backup_cli_config', { toolName });
await invoke<ConfigResult>('restore_cli_config', { toolName, backupPath });

// 百度 OAuth
const oauthStatus = await invoke<BaiduOAuthStatus>('baidu_oauth_status', { providerId });
await invoke<BaiduTokenInfo>('baidu_oauth_refresh_token', { providerId });
```

---

### Tauri Events（实时推送）

后端通过 Tauri Event 向前端推送实时状态，前端使用 `listen()` 订阅：

| 事件名 | Payload 类型 | 触发时机 |
|--------|-------------|---------|
| `proxy:status-changed` | `ProxyStatus` | 代理启动/停止/异常 |
| `proxy:request-log` | `RequestLogEntry` | 每次代理请求完成 |
| `failover:triggered` | `FailoverEvent` | 供应商切换 |
| `failover:provider-down` | `ProviderHealthEvent` | 供应商健康检查失败 |
| `failover:provider-recovered` | `ProviderHealthEvent` | 供应商恢复可用 |
| `baidu-oauth:token-refreshed` | `BaiduTokenInfo` | 百度 Token 自动刷新 |
| `baidu-oauth:token-expired` | `{ providerId: string }` | 百度 Token 过期 |

```typescript
import { listen } from '@tauri-apps/api/event';

const unlisten = await listen<ProxyStatus>('proxy:status-changed', (event) => {
  updateProxyUI(event.payload);
});

await listen<FailoverEvent>('failover:triggered', (event) => {
  showNotification(`已切换到: ${event.payload.toProvider}`);
});
```

---

### 数据类型定义（前后端共享）

#### 供应商类型 (`src/lib/types/chinese-provider.ts`)

```typescript
type ChineseProviderType =
  | 'deepseek'
  | 'moonshot'
  | 'zhipu'
  | 'baichuan'
  | 'minimax'
  | 'tongyi'
  | 'baidu_ernie'
  | 'iflytek_spark';

/** 供应商创建/更新配置（表单提交用） */
interface ChineseProviderConfig {
  name: string;                    // 显示名称
  type: ChineseProviderType;       // 供应商类型
  apiKey: string;                  // API Key
  secretKey?: string;              // Secret Key（百度专用）
  baseUrl: string;                 // API 基础 URL
  models: string[];                // 可用模型列表
  defaultModel: string;            // 默认模型
  region?: 'china' | 'singapore' | 'us';  // 区域（通义千问）
}

/** 供应商完整实体（数据库返回） */
interface Provider {
  id: string;                      // UUID
  name: string;
  type: ChineseProviderType;
  baseUrl: string;
  models: string[];
  defaultModel: string;
  region?: 'china' | 'singapore' | 'us';
  status: ProviderStatus;
  isEnabled: boolean;
  priority: number;                // 故障转移优先级（越小越优先）
  createdAt: string;               // ISO 8601
  updatedAt: string;               // ISO 8601
  lastTestedAt?: string;
  lastTestLatencyMs?: number;
}

type ProviderStatus = 'active' | 'inactive' | 'error' | 'untested';
```

#### 代理类型 (`src/lib/types/proxy.ts`)

```typescript
interface ProxyStatus {
  running: boolean;
  port: number;
  uptime?: number;                 // 秒
  totalRequests: number;
  activeConnections: number;
  startedAt?: string;              // ISO 8601
}

interface RequestLogEntry {
  id: string;
  timestamp: string;
  method: string;
  path: string;
  providerId: string;
  providerName: string;
  model: string;
  statusCode: number;
  latencyMs: number;
  tokensUsed?: number;
  isStreaming: boolean;
  error?: string;
}
```

#### 故障转移类型 (`src/lib/types/failover.ts`)

```typescript
/** 简化版故障转移配置（仅 6 项） */
interface FailoverConfig {
  enabled: boolean;                // 是否启用
  maxFailures: number;             // 连续失败阈值（默认 3）
  timeoutMs: number;               // 请求超时（默认 30000）
  retryCount: number;              // 重试次数（默认 1）
  cooldownSeconds: number;         // 冷却时间（默认 60）
  healthCheckIntervalSeconds: number; // 健康检查间隔（默认 30）
}

interface FailoverEvent {
  timestamp: string;
  fromProviderId: string;
  fromProvider: string;
  toProviderId: string;
  toProvider: string;
  reason: string;
  consecutiveFailures: number;
}

interface ProviderHealthEvent {
  providerId: string;
  providerName: string;
  status: ProviderStatus;
  timestamp: string;
  error?: string;
}
```

#### CLI 工具类型 (`src/lib/types/cli-tools.ts`)

```typescript
interface CLIToolStatus {
  name: string;                    // claude-code / codex / gemini-cli
  installed: boolean;
  configPath: string;
  currentProvider?: string;
  version?: string;
  configuredViaApp: boolean;       // 是否通过本应用配置
}

interface ConfigResult {
  success: boolean;
  backupPath?: string;
  error?: string;
}

interface BackupResult {
  success: boolean;
  backupPath: string;
  originalPath: string;
  timestamp: string;
}
```

#### 百度 OAuth 类型 (`src/lib/types/baidu-oauth.ts`)

```typescript
interface BaiduOAuthStatus {
  connected: boolean;
  tokenValid: boolean;
  expiresAt?: string;
  lastRefreshedAt?: string;
  error?: string;
}

interface BaiduTokenInfo {
  accessToken: string;
  expiresAt: string;
  remainingSeconds: number;
}
```

#### 通用类型 (`src/lib/types/common.ts`)

```typescript
interface TestResult {
  success: boolean;
  latencyMs: number;
  model: string;
  error?: string;
}

/** 统一错误格式 */
interface CommandError {
  code: string;                    // 错误码
  message: string;                 // 中文错误描述
  details?: Record<string, unknown>;
}
```

---

### 统一错误码

| 错误码 | 含义 |
|--------|------|
| `PROVIDER_NOT_FOUND` | 供应商不存在 |
| `PROVIDER_AUTH_FAILED` | API Key 认证失败 |
| `PROVIDER_TIMEOUT` | 请求超时 |
| `PROVIDER_RATE_LIMITED` | 触发速率限制 |
| `PROXY_ALREADY_RUNNING` | 代理已在运行 |
| `PROXY_NOT_RUNNING` | 代理未启动 |
| `PROXY_PORT_IN_USE` | 端口被占用 |
| `CLI_TOOL_NOT_FOUND` | CLI 工具未安装 |
| `CLI_CONFIG_WRITE_FAILED` | 配置写入失败 |
| `BACKUP_NOT_FOUND` | 备份文件不存在 |
| `BAIDU_OAUTH_FAILED` | 百度 OAuth 认证失败 |
| `BAIDU_TOKEN_EXPIRED` | 百度 Token 已过期 |
| `FAILOVER_NO_AVAILABLE` | 无可用备用供应商 |
| `INTERNAL_ERROR` | 内部错误 |

---

### SSE/流式响应支持

代理服务器支持 SSE 流式转发，这是 AI CLI 工具的核心使用场景：

```
CLI 工具 → POST /v1/chat/completions (stream: true)
         → 代理服务器 (Axum, localhost:7878)
         → 上游供应商 API
         ← SSE: data: {"choices":[...]}
         ← SSE: data: [DONE]
```

**关键设计**:
1. **透传模式** — chunked transfer 逐块转发，不缓冲完整响应
2. **协议兼容** — OpenAI 兼容供应商原生支持 `text/event-stream`
3. **百度特殊处理** — ERNIE API 流式格式需适配器转换为标准 `data: {...}\n\n`
4. **超时策略** — 流式请求独立超时：首字节 30s，块间 60s
5. **故障转移限制** — 传输中不触发故障转移，仅连接建立阶段可切换

---

## 八、版本锁定文件

项目根目录需包含以下版本锁定文件：

| 文件 | 内容 |
|------|------|
| `rust-toolchain.toml` | `[toolchain]\nchannel = "1.95"` |
| `.node-version` | `22.12.0` |
| `pnpm-lock.yaml` | pnpm 自动生成，提交到 Git |
| `src-tauri/Cargo.lock` | Cargo 自动生成，提交到 Git |

---

## 九、Git 工作流

### 分支策略
```
main          ← 稳定发布分支
├── dev       ← 开发主分支（两人合并到此）
├── feat/A-*  ← 成员 A 功能分支
└── feat/B-*  ← 成员 B 功能分支
```

### 提交规范 (Conventional Commits)
```
feat: 添加 DeepSeek 供应商适配器
fix: 修复百度 OAuth token 刷新失败
docs: 更新中文用户文档
style: 调整供应商卡片间距
refactor: 重构代理路由逻辑
test: 添加 Moonshot 适配器单元测试
chore: 升级 Tauri 到 2.8.2
```

### PR 流程
1. 从 `dev` 创建功能分支
2. 开发完成后提 PR 到 `dev`
3. 另一位成员 Code Review
4. 通过后合并（Squash Merge）
5. 每周五从 `dev` 合并到 `main`（如果稳定）
