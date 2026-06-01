import { Settings, Sparkles, Wrench } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { cn } from "@/lib/utils";

interface CXSwitchCnShellProps {
  currentSection: "home" | "providers" | "settings";
  onOpenHome: () => void;
  onOpenProviders: () => void;
  onOpenSettings: () => void;
  children: React.ReactNode;
}

const navItems = [
  {
    key: "home" as const,
    label: "接入首页",
    description: "推荐供应商、快速接入与激活流程",
    icon: Sparkles,
  },
  {
    key: "providers" as const,
    label: "供应商管理",
    description: "保留原有 provider 管理与切换能力",
    icon: Wrench,
  },
  {
    key: "settings" as const,
    label: "系统设置",
    description: "应用设置、导入导出与桌面能力入口",
    icon: Settings,
  },
];

export function CXSwitchCnShell({
  currentSection,
  onOpenHome,
  onOpenProviders,
  onOpenSettings,
  children,
}: CXSwitchCnShellProps) {
  const onSelect = (key: (typeof navItems)[number]["key"]) => {
    if (key === "home") {
      onOpenHome();
      return;
    }
    if (key === "providers") {
      onOpenProviders();
      return;
    }
    onOpenSettings();
  };

  return (
    <div
      data-testid="cx-switch-cn-product-shell"
      className="flex min-h-0 flex-1 flex-col"
      style={{ backgroundColor: "#F5EFEA" }}
    >
      <div className="mx-auto flex w-full max-w-7xl flex-1 flex-col gap-6 px-6 pb-10 pt-6">
        <Card
          className="overflow-hidden border-0 shadow-[0_24px_60px_rgba(18,46,138,0.12)]"
          style={{
            background:
              "linear-gradient(135deg, rgba(245,239,234,0.95) 0%, rgba(255,255,255,0.92) 48%, rgba(215,225,255,0.72) 100%)",
          }}
        >
          <CardContent className="flex flex-col gap-6 px-6 py-6 lg:flex-row lg:items-end lg:justify-between">
            <div className="space-y-3">
              <p
                className="text-xs font-semibold uppercase tracking-[0.22em]"
                style={{ color: "#122E8A" }}
              >
                CX-SWITCH-CN
              </p>
              <div className="space-y-2">
                <h1
                  data-testid="cx-switch-cn-product-title"
                  className="text-3xl font-semibold tracking-[-0.04em] sm:text-4xl"
                  style={{ color: "#122E8A" }}
                >
                  面向中国区模型源接入的独立桌面工作台
                </h1>
                <p className="max-w-3xl text-sm leading-7 text-slate-600 sm:text-base">
                  当前产品壳已经切换为你的品牌入口，底层继续复用原有
                  provider、settings 与桌面能力。第一阶段先保留最重要的接入、
                  切换和设置路径，后续再逐步接回高级能力。
                </p>
              </div>
            </div>
            <div className="flex flex-wrap gap-3">
              {navItems.map((item) => {
                const active = currentSection === item.key;
                const Icon = item.icon;
                return (
                  <Button
                    key={item.key}
                    type="button"
                    variant="outline"
                    onClick={() => onSelect(item.key)}
                    className={cn(
                      "h-auto min-w-[190px] justify-start rounded-[24px] border px-4 py-3 text-left shadow-none",
                      active && "shadow-[0_16px_32px_rgba(18,46,138,0.10)]",
                    )}
                    style={{
                      borderColor: active
                        ? "rgba(18,46,138,0.24)"
                        : "rgba(18,46,138,0.12)",
                      backgroundColor: active
                        ? "rgba(18,46,138,0.08)"
                        : "rgba(255,255,255,0.76)",
                      color: "#122E8A",
                    }}
                  >
                    <div className="flex items-start gap-3">
                      <span
                        className="mt-0.5 rounded-full p-2"
                        style={{
                          backgroundColor: active
                            ? "rgba(18,46,138,0.14)"
                            : "rgba(18,46,138,0.08)",
                        }}
                      >
                        <Icon className="h-4 w-4" />
                      </span>
                      <span className="flex flex-col">
                        <span className="text-sm font-semibold">
                          {item.label}
                        </span>
                        <span className="mt-1 text-xs leading-5 text-slate-600">
                          {item.description}
                        </span>
                      </span>
                    </div>
                  </Button>
                );
              })}
            </div>
          </CardContent>
        </Card>

        <div className="min-h-0 flex-1">{children}</div>
      </div>
    </div>
  );
}
