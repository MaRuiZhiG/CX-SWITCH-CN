import { useMemo, useState } from "react";
import { toast } from "sonner";
import { CNProviderHero } from "@/components/cx-switch-cn/CNProviderHero";
import {
  buildDraftFromPreset,
  CNRecommendedProviders,
  type RecommendedProviderPreset,
} from "@/components/cx-switch-cn/CNRecommendedProviders";
import { CNProviderInventory } from "@/components/cx-switch-cn/CNProviderInventory";
import { CNProviderSetupWizard } from "@/components/cx-switch-cn/CNProviderSetupWizard";
import {
  useActivateChineseProviderMutation,
  useChineseProviderFailoverBindingsQuery,
  useChineseProviderProxyBindingsQuery,
  useChineseProvidersQuery,
  useCreateChineseProviderMutation,
  useTestChineseProviderMutation,
} from "@/lib/query/chineseProviders";
import type {
  ChineseProviderActivationStatus,
  ChineseProviderAppType,
  ChineseProviderConfig,
  ChineseProviderTestResult,
} from "@/lib/types/chinese-provider";

const recommendedPresets: RecommendedProviderPreset[] = [
  {
    type: "deepseek",
    vendorName: "DeepSeek",
    title: "DeepSeek",
    baseUrl: "https://api.deepseek.com",
    model: "deepseek-chat",
    description: "适合作为第一个国内通用模型源，接口稳定，接入成本低。",
    badge: "推荐首接",
  },
  {
    type: "moonshot",
    vendorName: "Moonshot",
    title: "Moonshot",
    baseUrl: "https://api.moonshot.cn/v1",
    model: "moonshot-v1-8k",
    description: "适合需要长上下文和 Kimi 系列模型能力的工作流。",
    badge: "长上下文",
  },
  {
    type: "zhipu",
    vendorName: "智谱",
    title: "Zhipu",
    baseUrl: "https://open.bigmodel.cn/api/paas/v4",
    model: "glm-4-flash",
    description: "适合希望保留国内厂商模型选型空间的团队。",
    badge: "模型补位",
  },
];

const createEmptyDraft = (): ChineseProviderConfig =>
  buildDraftFromPreset(recommendedPresets[0]);

export function CXSwitchCnPage() {
  const { data: providers = [] } = useChineseProvidersQuery();
  const { data: proxyBindings = [] } = useChineseProviderProxyBindingsQuery();
  const { data: failoverBindings = [] } =
    useChineseProviderFailoverBindingsQuery();
  const createMutation = useCreateChineseProviderMutation();
  const testMutation = useTestChineseProviderMutation();
  const activateMutation = useActivateChineseProviderMutation();

  const [draft, setDraft] = useState<ChineseProviderConfig>(createEmptyDraft);
  const [lastTestResult, setLastTestResult] = useState<
    ChineseProviderTestResult | undefined
  >(undefined);
  const [activationByKey, setActivationByKey] = useState<
    Record<string, ChineseProviderActivationStatus | undefined>
  >({});

  const activeCount = useMemo(
    () => providers.filter((provider) => provider.status === "active").length,
    [providers],
  );

  const notifyActivated = (appType: ChineseProviderAppType) => {
    toast.success(
      `${appType === "claude" ? "Claude" : "Codex"} 已切换到当前供应商`,
    );
  };

  const handleQuickStart = (nextDraft: ChineseProviderConfig) => {
    setLastTestResult(undefined);
    setDraft(nextDraft);
  };

  const handleStartWizard = () => {
    setLastTestResult(undefined);
    setDraft(createEmptyDraft());
  };

  const handleActivateExisting = async (
    providerId: string,
    appType: ChineseProviderAppType,
  ) => {
    try {
      const status = await activateMutation.mutateAsync({ providerId, appType });
      setActivationByKey((prev) => ({
        ...prev,
        [`${providerId}:${appType}`]: status,
      }));
      notifyActivated(appType);
    } catch (error) {
      toast.error(
        error instanceof Error ? error.message : "激活失败，请检查代理与凭据",
      );
    }
  };

  const handleWizardSubmit = async (appType: ChineseProviderAppType) => {
    try {
      const created = await createMutation.mutateAsync({
        ...draft,
        models: draft.models.length > 0 ? draft.models : [draft.defaultModel],
      });
      const testResult = await testMutation.mutateAsync(created.id);
      setLastTestResult(testResult);
      const status = await activateMutation.mutateAsync({
        providerId: created.id,
        appType,
      });
      setActivationByKey((prev) => ({
        ...prev,
        [`${created.id}:${appType}`]: status,
      }));
      notifyActivated(appType);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "接入失败，请重试");
    }
  };

  const busy =
    createMutation.isPending ||
    testMutation.isPending ||
    activateMutation.isPending;

  return (
    <div
      data-testid="cx-switch-cn-shell"
      className="flex flex-1 flex-col overflow-y-auto"
    >
      <div className="flex flex-col gap-8">
        <CNProviderHero
          providerCount={providers.length}
          activeCount={activeCount}
          onStartWizard={handleStartWizard}
        />
        <CNRecommendedProviders
          presets={recommendedPresets}
          onQuickStart={handleQuickStart}
        />
        <CNProviderSetupWizard
          draft={draft}
          busy={busy}
          testResult={lastTestResult}
          onDraftChange={setDraft}
          onSubmit={handleWizardSubmit}
        />
        <CNProviderInventory
          providers={providers}
          proxyBindings={proxyBindings}
          failoverBindings={failoverBindings}
          activationByKey={activationByKey}
          onActivate={handleActivateExisting}
        />
      </div>
    </div>
  );
}
