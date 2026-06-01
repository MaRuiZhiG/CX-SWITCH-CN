import { invoke } from "@tauri-apps/api/core";
import type {
  ChineseProvider,
  ChineseProviderActivationStatus,
  ChineseProviderAppType,
  ChineseProviderConfig,
  ChineseProviderFailoverBinding,
  ChineseProviderProxyBinding,
  ChineseProviderTestResult,
} from "@/lib/types/chinese-provider";

export const chineseProvidersApi = {
  async list(): Promise<ChineseProvider[]> {
    return await invoke("list_chinese_providers");
  },

  async get(providerId: string): Promise<ChineseProvider> {
    return await invoke("get_chinese_provider", { providerId });
  },

  async add(config: ChineseProviderConfig): Promise<ChineseProvider> {
    return await invoke("add_chinese_provider", { config });
  },

  async update(
    providerId: string,
    config: ChineseProviderConfig,
  ): Promise<ChineseProvider> {
    return await invoke("update_chinese_provider", { providerId, config });
  },

  async delete(providerId: string): Promise<void> {
    return await invoke("delete_chinese_provider", { providerId });
  },

  async test(providerId: string): Promise<ChineseProviderTestResult> {
    return await invoke("test_chinese_provider", { providerId });
  },

  async sync(
    providerId: string,
    appType: ChineseProviderAppType,
  ): Promise<ChineseProviderProxyBinding> {
    return await invoke("sync_chinese_provider_to_proxy", {
      providerId,
      appType,
    });
  },

  async listProxyBindings(
    providerId?: string,
  ): Promise<ChineseProviderProxyBinding[]> {
    return await invoke("list_chinese_provider_proxy_bindings", { providerId });
  },

  async activate(
    providerId: string,
    appType: ChineseProviderAppType,
  ): Promise<ChineseProviderActivationStatus> {
    return await invoke("activate_chinese_provider_proxy", {
      providerId,
      appType,
    });
  },

  async getActivationStatus(
    providerId: string,
    appType: ChineseProviderAppType,
  ): Promise<ChineseProviderActivationStatus> {
    return await invoke("get_chinese_provider_activation_status", {
      providerId,
      appType,
    });
  },

  async listFailoverBindings(
    providerId?: string,
  ): Promise<ChineseProviderFailoverBinding[]> {
    return await invoke("list_chinese_provider_failover_bindings", {
      providerId,
    });
  },
};
