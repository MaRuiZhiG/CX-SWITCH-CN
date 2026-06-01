import { useEffect, useState } from "react";
import { Check, Loader2, Sparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import type {
  ChineseProviderAppType,
  ChineseProviderConfig,
  ChineseProviderTestResult,
  ChineseProviderType,
} from "@/lib/types/chinese-provider";

interface CNProviderSetupWizardProps {
  draft: ChineseProviderConfig;
  busy: boolean;
  testResult?: ChineseProviderTestResult;
  onDraftChange: (draft: ChineseProviderConfig) => void;
  onSubmit: (targetApp: ChineseProviderAppType) => void;
}

const providerTypeLabels: Record<ChineseProviderType, string> = {
  deepseek: "DeepSeek",
  moonshot: "Moonshot",
  zhipu: "智谱",
  baichuan: "百川",
  minimax: "MiniMax",
  tongyi: "通义",
  baidu_ernie: "文心一言",
  iflytek_spark: "讯飞星火",
};

const inputSurfaceClassName =
  "border-0 shadow-none focus-visible:ring-0 focus-visible:outline-none";

export function CNProviderSetupWizard({
  draft,
  busy,
  testResult,
  onDraftChange,
  onSubmit,
}: CNProviderSetupWizardProps) {
  const [targetApp, setTargetApp] = useState<ChineseProviderAppType>("claude");
  const [modelsText, setModelsText] = useState(draft.models.join("\n"));

  useEffect(() => {
    setModelsText(draft.models.join("\n"));
  }, [draft.models]);

  return (
    <Card
      className="border-0 shadow-[0_18px_48px_rgba(18,46,138,0.08)]"
      style={{ backgroundColor: "rgba(255,255,255,0.70)" }}
    >
      <CardHeader className="space-y-3 pb-6">
        <div
          className="flex items-center gap-2 text-sm font-medium"
          style={{ color: "#122E8A" }}
        >
          <Sparkles className="h-4 w-4" />
          接入向导
        </div>
        <CardTitle className="text-4xl font-semibold tracking-[-0.04em] text-slate-900">
          5 步完成接入
        </CardTitle>
        <CardDescription className="max-w-3xl text-base leading-7 text-slate-600">
          选择供应商、填写凭据、指定目标工具、测试连通性，然后立即激活。
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-6 lg:grid-cols-[1.14fr_0.86fr]">
        <div className="space-y-5">
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="cn-provider-name">名称</Label>
              <div
                className="rounded-[20px] border px-4 py-2"
                style={{
                  borderColor: "rgba(18,46,138,0.10)",
                  backgroundColor: "#F5EFEA",
                }}
              >
                <Input
                  id="cn-provider-name"
                  className={inputSurfaceClassName}
                  value={draft.name}
                  onChange={(event) =>
                    onDraftChange({ ...draft, name: event.target.value })
                  }
                />
              </div>
            </div>
            <div className="space-y-2">
              <Label>供应商类型</Label>
              <div
                className="rounded-[20px] border px-1 py-1"
                style={{
                  borderColor: "rgba(18,46,138,0.10)",
                  backgroundColor: "#F5EFEA",
                }}
              >
                <Select
                  value={draft.type}
                  onValueChange={(value) =>
                    onDraftChange({
                      ...draft,
                      type: value as ChineseProviderType,
                    })
                  }
                >
                  <SelectTrigger className={inputSurfaceClassName}>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {Object.entries(providerTypeLabels).map(([value, label]) => (
                      <SelectItem key={value} value={value}>
                        {label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
            </div>
          </div>

          <div className="space-y-2">
            <Label htmlFor="cn-api-key">API Key</Label>
            <div
              className="rounded-[20px] border px-4 py-2"
              style={{
                borderColor: "rgba(18,46,138,0.10)",
                backgroundColor: "#F5EFEA",
              }}
            >
              <Input
                id="cn-api-key"
                type="password"
                className={inputSurfaceClassName}
                value={draft.apiKey}
                onChange={(event) =>
                  onDraftChange({ ...draft, apiKey: event.target.value })
                }
                placeholder="输入 API Key"
              />
            </div>
          </div>

          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="cn-base-url">Base URL</Label>
              <div
                className="rounded-[20px] border px-4 py-2"
                style={{
                  borderColor: "rgba(18,46,138,0.10)",
                  backgroundColor: "#F5EFEA",
                }}
              >
                <Input
                  id="cn-base-url"
                  className={inputSurfaceClassName}
                  value={draft.baseUrl}
                  onChange={(event) =>
                    onDraftChange({ ...draft, baseUrl: event.target.value })
                  }
                />
              </div>
            </div>
            <div className="space-y-2">
              <Label htmlFor="cn-default-model">默认模型</Label>
              <div
                className="rounded-[20px] border px-4 py-2"
                style={{
                  borderColor: "rgba(18,46,138,0.10)",
                  backgroundColor: "#F5EFEA",
                }}
              >
                <Input
                  id="cn-default-model"
                  className={inputSurfaceClassName}
                  value={draft.defaultModel}
                  onChange={(event) =>
                    onDraftChange({ ...draft, defaultModel: event.target.value })
                  }
                />
              </div>
            </div>
          </div>

          <div className="space-y-2">
            <Label htmlFor="cn-models">模型列表</Label>
            <div
              className="rounded-[24px] border px-4 py-3"
              style={{
                borderColor: "rgba(18,46,138,0.10)",
                backgroundColor: "#F5EFEA",
              }}
            >
              <Textarea
                id="cn-models"
                className={`${inputSurfaceClassName} min-h-[120px] resize-none bg-transparent p-0`}
                value={modelsText}
                onChange={(event) => {
                  const nextText = event.target.value;
                  setModelsText(nextText);
                  onDraftChange({
                    ...draft,
                    models: nextText
                      .split(/\r?\n/)
                      .map((item) => item.trim())
                      .filter(Boolean),
                  });
                }}
              />
            </div>
          </div>
        </div>

        <div
          className="space-y-5 rounded-[32px] border p-6"
          style={{
            borderColor: "rgba(18,46,138,0.12)",
            background:
              "linear-gradient(180deg, rgba(18,46,138,0.06) 0%, rgba(245,239,234,0.96) 100%)",
          }}
        >
          <div className="space-y-2">
            <Label>目标工具</Label>
            <div
              className="rounded-[20px] border px-1 py-1"
              style={{
                borderColor: "rgba(18,46,138,0.10)",
                backgroundColor: "rgba(255,255,255,0.86)",
              }}
            >
              <Select
                value={targetApp}
                onValueChange={(value) =>
                  setTargetApp(value as ChineseProviderAppType)
                }
              >
                <SelectTrigger className={inputSurfaceClassName}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="claude">Claude</SelectItem>
                  <SelectItem value="codex">Codex</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>

          <div
            className="rounded-[28px] border p-5"
            style={{
              borderColor: "rgba(18,46,138,0.12)",
              backgroundColor: "rgba(255,255,255,0.84)",
            }}
          >
            <div className="text-sm font-medium text-slate-900">执行结果</div>
            {testResult ? (
              <div className="mt-4 space-y-2 text-sm text-slate-700">
                <div
                  className="flex items-center gap-2"
                  style={{ color: "#122E8A" }}
                >
                  <Check className="h-4 w-4" />
                  连接测试通过
                </div>
                <div>模型: {testResult.model}</div>
                <div>延迟: {testResult.latencyMs} ms</div>
              </div>
            ) : (
              <div className="mt-4 text-sm leading-6 text-slate-600">
                提交后将自动创建供应商、测试连接，并激活到目标工具。
              </div>
            )}
          </div>

          <Button
            className="h-12 w-full rounded-full text-sm font-semibold hover:opacity-95"
            style={{ backgroundColor: "#122E8A", color: "#F5EFEA" }}
            onClick={() => onSubmit(targetApp)}
            disabled={busy || !draft.name || !draft.apiKey || !draft.baseUrl}
          >
            {busy ? (
              <>
                <Loader2 className="h-4 w-4 animate-spin" />
                测试并激活中
              </>
            ) : (
              "测试并激活"
            )}
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}
