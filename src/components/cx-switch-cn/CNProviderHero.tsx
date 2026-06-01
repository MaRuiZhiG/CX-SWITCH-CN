import { ShieldCheck, Sparkles, Wand2 } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";

interface CNProviderHeroProps {
  providerCount: number;
  activeCount: number;
  onStartWizard: () => void;
}

export function CNProviderHero({
  providerCount,
  activeCount,
  onStartWizard,
}: CNProviderHeroProps) {
  return (
    <Card
      className="overflow-hidden border-0 shadow-[0_24px_60px_rgba(18,46,138,0.20)]"
      style={{
        background:
          "linear-gradient(135deg, #122E8A 0%, #173A9B 58%, #214CB8 100%)",
        color: "#F5EFEA",
      }}
    >
      <CardContent className="relative px-7 py-8 sm:px-10 sm:py-10">
        <div
          className="absolute inset-y-0 right-0 hidden w-[38%] lg:block"
          style={{
            background:
              "radial-gradient(circle at top, rgba(245,239,234,0.22), transparent 62%)",
          }}
        />
        <div className="relative grid gap-8 lg:grid-cols-[1.45fr_0.8fr]">
          <div className="space-y-4">
            <Badge
              className="w-fit rounded-full border-0 px-4 py-1 text-xs font-medium tracking-[0.18em] uppercase hover:opacity-100"
              style={{
                backgroundColor: "rgba(245,239,234,0.16)",
                color: "#F5EFEA",
              }}
            >
              国内供应商接入
            </Badge>
            <div className="space-y-3">
              <h2 className="max-w-3xl text-4xl font-semibold leading-tight tracking-[-0.04em] sm:text-5xl">
                用一页完成中国区模型源接入、测试和切换
              </h2>
              <p
                className="max-w-2xl text-base leading-7"
                style={{ color: "rgba(245,239,234,0.80)" }}
              >
                面向 Claude 和 Codex 的接入工作台。先用推荐模板完成基础配置，再逐步扩展代理、
                故障转移和同步状态。
              </p>
            </div>
            <div className="flex flex-wrap items-center gap-4 pt-1">
              <Button
                data-testid="cx-switch-cn-primary-cta"
                onClick={onStartWizard}
                className="h-12 rounded-full px-6 text-sm font-semibold shadow-[0_14px_30px_rgba(7,18,58,0.28)] hover:opacity-95"
                style={{ backgroundColor: "#122E8A", color: "#F5EFEA" }}
              >
                <Wand2 className="h-4 w-4" />
                一键接入向导
              </Button>
              <div
                className="flex items-center gap-2 rounded-full border px-4 py-2 text-sm"
                style={{
                  borderColor: "rgba(245,239,234,0.18)",
                  backgroundColor: "rgba(245,239,234,0.08)",
                  color: "#F5EFEA",
                }}
              >
                <ShieldCheck className="h-4 w-4" style={{ color: "#D7E1FF" }} />
                后端托管真实密钥，前端只负责接入流程
              </div>
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-1">
            <div
              className="rounded-[28px] border p-5 backdrop-blur"
              style={{
                borderColor: "rgba(245,239,234,0.14)",
                backgroundColor: "rgba(245,239,234,0.08)",
              }}
            >
              <div
                className="flex items-center gap-2 text-sm"
                style={{ color: "rgba(245,239,234,0.78)" }}
              >
                <Sparkles className="h-4 w-4" style={{ color: "#F5EFEA" }} />
                已接入供应商
              </div>
              <div className="mt-4 text-4xl font-semibold tracking-[-0.04em]">
                {providerCount}
              </div>
            </div>
            <div
              className="rounded-[28px] border p-5 backdrop-blur"
              style={{
                borderColor: "rgba(245,239,234,0.14)",
                backgroundColor: "rgba(245,239,234,0.08)",
              }}
            >
              <div
                className="flex items-center gap-2 text-sm"
                style={{ color: "rgba(245,239,234,0.78)" }}
              >
                <ShieldCheck className="h-4 w-4" style={{ color: "#F5EFEA" }} />
                最近可用源
              </div>
              <div className="mt-4 text-4xl font-semibold tracking-[-0.04em]">
                {activeCount}
              </div>
            </div>
          </div>
        </div>
      </CardContent>
    </Card>
  );
}
