export type ChineseProviderType =
  | "deepseek"
  | "moonshot"
  | "zhipu"
  | "baichuan"
  | "minimax"
  | "tongyi"
  | "baidu_ernie"
  | "iflytek_spark";

export type ChineseProviderAppType = "claude" | "codex";

export type ChineseProviderStatus = "active" | "inactive" | "error" | "untested";

export interface ChineseProviderConfig {
  name: string;
  type: ChineseProviderType;
  apiKey: string;
  secretKey?: string;
  baseUrl: string;
  models: string[];
  defaultModel: string;
  region?: string;
}

export interface ChineseProvider {
  id: string;
  name: string;
  type: ChineseProviderType;
  baseUrl: string;
  models: string[];
  defaultModel: string;
  region?: string;
  status: ChineseProviderStatus;
  isEnabled: boolean;
  priority: number;
  createdAt: string;
  updatedAt: string;
  lastTestedAt?: string;
  lastTestLatencyMs?: number;
}

export interface ChineseProviderTestResult {
  success: boolean;
  latencyMs: number;
  model: string;
  error?: string;
}

export interface ChineseProviderProxyBinding {
  providerId: string;
  appType: ChineseProviderAppType;
  proxyProviderId: string;
  proxyProviderName: string;
  syncedAt: string;
}

export interface ChineseProviderActivationStatus {
  providerId: string;
  appType: ChineseProviderAppType;
  proxyProviderId: string;
  proxyProviderName?: string;
  isSynced: boolean;
  isCurrent: boolean;
  isProxyRunning: boolean;
  isTakeoverEnabled: boolean;
  activated: boolean;
}

export interface ChineseProviderFailoverBinding {
  providerId: string;
  appType: ChineseProviderAppType;
  proxyProviderId: string;
  proxyProviderName: string;
  inFailoverQueue: boolean;
  autoFailoverEnabled: boolean;
}
