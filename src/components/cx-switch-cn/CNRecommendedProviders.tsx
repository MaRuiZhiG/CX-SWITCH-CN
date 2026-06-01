import { ArrowRight, Rocket, Sparkles } from "lucide-react";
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
  ChineseProviderConfig,
  ChineseProviderType,
} from "@/lib/types/chinese-provider";

export interface RecommendedProviderPreset {
  type: ChineseProviderType;
  vendorName: string;
  title: string;
  baseUrl: string;
  model: string;
  description: string;
  badge: string;
}

interface CNRecommendedProvidersProps {
  presets: RecommendedProviderPreset[];
  onQuickStart: (draft: ChineseProviderConfig) => void;
}

export function buildDraftFromPreset(
  preset: RecommendedProviderPreset,
): ChineseProviderConfig {
  return {
    name: `${preset.title} 官方源`,
    type: preset.type,
    apiKey: "",
    secretKey: "",
    baseUrl: preset.baseUrl,
    models: [preset.model],
    defaultModel: preset.model,
    region: "",
  };
}

export function CNRecommendedProviders({
  presets,
  onQuickStart,
}: CNRecommendedProvidersProps) {
  return (
    <section data-testid="cx-switch-cn-recommended" className="space-y-5">
      <div className="flex flex-col gap-3 lg:flex-row lg:items-end lg:justify-between">
        <div className="space-y-2">
          <p
            className="text-sm font-medium tracking-[0.16em] uppercase"
            style={{ color: "#122E8A" }}
          >
            推荐供应商
          </p>
          <h3 className="text-3xl font-semibold tracking-[-0.03em] text-slate-900">
            从模板开始，避免手动填写接口信息
          </h3>
        </div>
        <div
          className="flex items-center gap-2 self-start rounded-full border px-4 py-2 text-sm"
          style={{
            borderColor: "rgba(18,46,138,0.12)",
            backgroundColor: "rgba(255,255,255,0.58)",
            color: "#122E8A",
          }}
        >
          <Sparkles className="h-4 w-4" />
          模型矩阵
        </div>
      </div>

      <div className="grid gap-5 lg:grid-cols-3">
        {presets.map((preset, index) => (
          <Card
            key={preset.type}
            className="relative overflow-hidden border-0 shadow-[0_18px_44px_rgba(18,46,138,0.10)] transition-transform duration-200 hover:-translate-y-1"
            style={{ backgroundColor: "rgba(255,255,255,0.78)" }}
          >
            <div
              data-testid={index === 0 ? "cx-switch-cn-card-rail" : undefined}
              className="absolute inset-x-0 top-0 h-1.5"
              style={{
                background:
                  index === 0
                    ? "#122E8A"
                    : "linear-gradient(90deg, rgba(18,46,138,0.28), rgba(18,46,138,0.08))",
              }}
            />
            <CardHeader className="space-y-4 pb-5 pt-7">
              <div className="flex items-center justify-between gap-3">
                <Badge
                  variant="outline"
                  className="rounded-full px-3 py-1 text-xs"
                  style={{
                    borderColor: "rgba(18,46,138,0.18)",
                    color: "#122E8A",
                    backgroundColor: "rgba(245,239,234,0.92)",
                  }}
                >
                  {preset.badge}
                </Badge>
                <div className="flex items-center gap-2 text-xs text-slate-500">
                  <span>01</span>
                  <span
                    className="h-px w-8"
                    style={{ backgroundColor: "rgba(18,46,138,0.18)" }}
                  />
                  <span>{String(index + 1).padStart(2, "0")}</span>
                </div>
              </div>

              <div className="space-y-3">
                <div
                  className="inline-flex rounded-full p-2.5"
                  style={{
                    backgroundColor: "rgba(18,46,138,0.08)",
                    color: "#122E8A",
                  }}
                >
                  <Rocket className="h-4 w-4" />
                </div>
                <div className="space-y-2">
                  <CardTitle className="text-[2rem] font-semibold tracking-[-0.04em] text-slate-900">
                    {preset.vendorName}
                  </CardTitle>
                  <CardDescription className="min-h-[48px] text-sm leading-6 text-slate-600">
                    {preset.description}
                  </CardDescription>
                </div>
              </div>
            </CardHeader>

            <CardContent className="space-y-5">
              <div
                className="rounded-[24px] border p-4"
                style={{
                  borderColor: "rgba(18,46,138,0.10)",
                  background:
                    "linear-gradient(180deg, rgba(18,46,138,0.06) 0%, rgba(245,239,234,0.88) 100%)",
                }}
              >
                <div className="text-xs font-medium uppercase tracking-[0.14em] text-slate-500">
                  Default Model
                </div>
                <div className="mt-2 font-medium text-slate-900">
                  {preset.model}
                </div>
                <div className="mt-1 truncate text-sm text-slate-600">
                  {preset.baseUrl}
                </div>
              </div>

              <Button
                className="h-11 w-full rounded-full text-sm font-semibold hover:opacity-95"
                style={{ backgroundColor: "#122E8A", color: "#F5EFEA" }}
                onClick={() => onQuickStart(buildDraftFromPreset(preset))}
              >
                接入 {preset.vendorName}
                <ArrowRight className="h-4 w-4" />
              </Button>
            </CardContent>
          </Card>
        ))}
      </div>
    </section>
  );
}
