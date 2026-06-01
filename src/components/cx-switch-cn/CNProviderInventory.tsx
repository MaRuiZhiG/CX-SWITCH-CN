import { useEffect, useState } from "react";
import {
  CheckCircle2,
  ChevronDown,
  CircleDot,
  Gauge,
  ShieldCheck,
  Zap,
} from "lucide-react";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import type {
  ChineseProvider,
  ChineseProviderActivationStatus,
  ChineseProviderAppType,
  ChineseProviderFailoverBinding,
  ChineseProviderProxyBinding,
} from "@/lib/types/chinese-provider";

interface CNProviderInventoryProps {
  providers: ChineseProvider[];
  proxyBindings: ChineseProviderProxyBinding[];
  failoverBindings: ChineseProviderFailoverBinding[];
  activationByKey: Record<string, ChineseProviderActivationStatus | undefined>;
  onActivate: (providerId: string, appType: ChineseProviderAppType) => void;
}

const statusLabelMap: Record<ChineseProvider["status"], string> = {
  active: "可用",
  inactive: "未启用",
  error: "异常",
  untested: "未测试",
};

const statusStyleMap: Record<ChineseProvider["status"], React.CSSProperties> = {
  active: {
    backgroundColor: "rgba(18,46,138,0.10)",
    color: "#122E8A",
  },
  inactive: {
    backgroundColor: "rgba(15,23,42,0.08)",
    color: "#334155",
  },
  error: {
    backgroundColor: "rgba(190,24,93,0.10)",
    color: "#9D174D",
  },
  untested: {
    backgroundColor: "rgba(217,119,6,0.12)",
    color: "#B45309",
  },
};

export function CNProviderInventory({
  providers,
  proxyBindings,
  failoverBindings,
  activationByKey,
  onActivate,
}: CNProviderInventoryProps) {
  const [expandedId, setExpandedId] = useState<string | null>(
    providers[0]?.id ?? null,
  );

  useEffect(() => {
    if (!providers.length) {
      setExpandedId(null);
      return;
    }
    if (!providers.some((provider) => provider.id === expandedId)) {
      setExpandedId(providers[0].id);
    }
  }, [expandedId, providers]);

  return (
    <section className="space-y-4">
      <div className="space-y-2">
        <p
          className="text-sm font-medium tracking-[0.16em] uppercase"
          style={{ color: "#122E8A" }}
        >
          我的供应商
        </p>
        <h3 className="text-3xl font-semibold tracking-[-0.03em] text-slate-900">
          默认只看结果，需要时再展开高级状态
        </h3>
      </div>

      {providers.length === 0 ? (
        <Card
          className="border border-dashed shadow-none"
          style={{
            borderColor: "rgba(18,46,138,0.18)",
            backgroundColor: "rgba(255,255,255,0.46)",
          }}
        >
          <CardContent className="flex flex-col items-center gap-3 py-12 text-center">
            <CircleDot className="h-10 w-10" style={{ color: "#122E8A" }} />
            <div>
              <p className="text-lg font-medium text-slate-900">还没有国内供应商</p>
              <p className="mt-1 text-sm text-slate-600">
                先从上方推荐模板接入一个，再测试并切换到 Claude 或 Codex。
              </p>
            </div>
          </CardContent>
        </Card>
      ) : (
        <div className="space-y-4">
          {providers.map((provider) => {
            const providerProxyBindings = proxyBindings.filter(
              (binding) => binding.providerId === provider.id,
            );
            const providerFailoverBindings = failoverBindings.filter(
              (binding) => binding.providerId === provider.id,
            );
            const claudeStatus = activationByKey[`${provider.id}:claude`];
            const codexStatus = activationByKey[`${provider.id}:codex`];
            const isExpanded = expandedId === provider.id;

            return (
              <Collapsible
                key={provider.id}
                open={isExpanded}
                onOpenChange={(open) => setExpandedId(open ? provider.id : null)}
              >
                <Card
                  className="overflow-hidden border-0 shadow-[0_16px_40px_rgba(18,46,138,0.08)]"
                  style={{ backgroundColor: "rgba(255,255,255,0.70)" }}
                >
                  <CardHeader className="gap-5 sm:flex-row sm:items-start sm:justify-between">
                    <div className="space-y-4">
                      <div className="flex flex-wrap items-center gap-2">
                        <CardTitle className="text-2xl font-semibold tracking-[-0.03em] text-slate-900">
                          {provider.name}
                        </CardTitle>
                        <Badge
                          className="border-0"
                          style={statusStyleMap[provider.status]}
                        >
                          {statusLabelMap[provider.status]}
                        </Badge>
                        <Badge
                          variant="outline"
                          style={{
                            borderColor: "rgba(18,46,138,0.16)",
                            color: "#122E8A",
                          }}
                        >
                          {provider.type}
                        </Badge>
                      </div>
                      <CardDescription className="text-sm leading-6 text-slate-600">
                        默认模型 {provider.defaultModel}
                        {provider.lastTestLatencyMs
                          ? ` · 最近测试 ${provider.lastTestLatencyMs}ms`
                          : " · 尚未完成测试"}
                      </CardDescription>
                      <div className="flex flex-wrap gap-2">
                        <Button
                          size="sm"
                          className="rounded-full px-4"
                          style={{ backgroundColor: "#122E8A", color: "#F5EFEA" }}
                          onClick={() => onActivate(provider.id, "claude")}
                        >
                          <ShieldCheck className="h-4 w-4" />
                          切到 Claude
                        </Button>
                        <Button
                          size="sm"
                          variant="outline"
                          className="rounded-full px-4"
                          style={{
                            borderColor: "rgba(18,46,138,0.18)",
                            color: "#122E8A",
                            backgroundColor: "rgba(245,239,234,0.72)",
                          }}
                          onClick={() => onActivate(provider.id, "codex")}
                        >
                          <Zap className="h-4 w-4" />
                          切到 Codex
                        </Button>
                      </div>
                    </div>

                    <CollapsibleTrigger asChild>
                      <Button
                        variant="ghost"
                        size="sm"
                        className="rounded-full px-4"
                        style={{ color: "#122E8A" }}
                      >
                        高级状态
                        <ChevronDown
                          className={`h-4 w-4 transition-transform ${isExpanded ? "rotate-180" : ""}`}
                        />
                      </Button>
                    </CollapsibleTrigger>
                  </CardHeader>
                  <CollapsibleContent>
                    <CardContent
                      className="grid gap-4 border-t pt-6 lg:grid-cols-3"
                      style={{
                        borderColor: "rgba(18,46,138,0.08)",
                        backgroundColor: "rgba(245,239,234,0.75)",
                      }}
                    >
                      <div
                        className="rounded-[24px] border p-4"
                        style={{
                          borderColor: "rgba(18,46,138,0.10)",
                          backgroundColor: "rgba(255,255,255,0.82)",
                        }}
                      >
                        <div className="flex items-center gap-2 text-sm font-medium text-slate-900">
                          <ShieldCheck className="h-4 w-4" style={{ color: "#122E8A" }} />
                          激活状态
                        </div>
                        <div className="mt-3 space-y-2 text-sm text-slate-600">
                          <div>Claude: {claudeStatus?.activated ? "已激活" : "未激活"}</div>
                          <div>Codex: {codexStatus?.activated ? "已激活" : "未激活"}</div>
                        </div>
                      </div>
                      <div
                        className="rounded-[24px] border p-4"
                        style={{
                          borderColor: "rgba(18,46,138,0.10)",
                          backgroundColor: "rgba(255,255,255,0.82)",
                        }}
                      >
                        <div className="flex items-center gap-2 text-sm font-medium text-slate-900">
                          <Gauge className="h-4 w-4" style={{ color: "#122E8A" }} />
                          代理同步
                        </div>
                        <div className="mt-3 space-y-2 text-sm text-slate-600">
                          {providerProxyBindings.length > 0 ? (
                            providerProxyBindings.map((binding) => (
                              <div key={`${binding.providerId}:${binding.appType}`}>
                                {binding.appType}: {binding.proxyProviderName}
                              </div>
                            ))
                          ) : (
                            <div>尚未生成桥接代理</div>
                          )}
                        </div>
                      </div>
                      <div
                        className="rounded-[24px] border p-4"
                        style={{
                          borderColor: "rgba(18,46,138,0.10)",
                          backgroundColor: "rgba(255,255,255,0.82)",
                        }}
                      >
                        <div className="flex items-center gap-2 text-sm font-medium text-slate-900">
                          <CheckCircle2 className="h-4 w-4" style={{ color: "#122E8A" }} />
                          故障转移
                        </div>
                        <div className="mt-3 space-y-2 text-sm text-slate-600">
                          {providerFailoverBindings.length > 0 ? (
                            providerFailoverBindings.map((binding) => (
                              <div key={`${binding.providerId}:${binding.appType}`}>
                                {binding.appType}: {binding.inFailoverQueue ? "已入队" : "未入队"}
                              </div>
                            ))
                          ) : (
                            <div>当前未加入 failover 队列</div>
                          )}
                        </div>
                      </div>
                    </CardContent>
                  </CollapsibleContent>
                </Card>
              </Collapsible>
            );
          })}
        </div>
      )}
    </section>
  );
}
