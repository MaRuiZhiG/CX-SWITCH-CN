import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CXSwitchCnPage, CXSwitchCnShell } from "@/components/cx-switch-cn";

const toastSuccessMock = vi.fn();
const toastErrorMock = vi.fn();

vi.mock("sonner", () => ({
  toast: {
    success: (...args: unknown[]) => toastSuccessMock(...args),
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}));

const renderPage = () => {
  const client = new QueryClient();
  return render(
    <QueryClientProvider client={client}>
      <CXSwitchCnShell
        currentSection="home"
        onOpenHome={vi.fn()}
        onOpenProviders={vi.fn()}
        onOpenSettings={vi.fn()}
      >
        <CXSwitchCnPage />
      </CXSwitchCnShell>
    </QueryClientProvider>,
  );
};

describe("CXSwitchCnPage", () => {
  it("renders a product shell that treats cx-switch-cn as the primary app", async () => {
    const client = new QueryClient();
    render(
      <QueryClientProvider client={client}>
        <CXSwitchCnShell
          currentSection="home"
          onOpenHome={vi.fn()}
          onOpenProviders={vi.fn()}
          onOpenSettings={vi.fn()}
        >
          <CXSwitchCnPage />
        </CXSwitchCnShell>
      </QueryClientProvider>,
    );

    expect(
      await screen.findByTestId("cx-switch-cn-product-shell"),
    ).toBeInTheDocument();
    expect(
      screen.getByTestId("cx-switch-cn-product-title"),
    ).toHaveTextContent("面向中国区模型源接入的独立桌面工作台");
    expect(
      screen.getByRole("button", { name: /供应商管理/ }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: /系统设置/ }),
    ).toBeInTheDocument();
  });

  it("uses the cream and deep-blue ccswitch-inspired theme", async () => {
    renderPage();

    const shell = await screen.findByTestId("cx-switch-cn-product-shell");
    const primaryCta = await screen.findByTestId("cx-switch-cn-primary-cta");

    expect(shell).toHaveStyle({ backgroundColor: "rgb(245, 239, 234)" });
    expect(primaryCta).toHaveStyle({
      backgroundColor: "rgb(18, 46, 138)",
      color: "rgb(245, 239, 234)",
    });
  });

  it("renders ccswitch-style branded recommended cards", async () => {
    renderPage();

    const providersSection = await screen.findByTestId(
      "cx-switch-cn-recommended",
    );
    const accentRail = await screen.findByTestId("cx-switch-cn-card-rail");

    expect(providersSection).toBeInTheDocument();
    expect(accentRail).toHaveStyle({ backgroundColor: "rgb(18, 46, 138)" });
    expect(screen.getByText("模型矩阵")).toBeInTheDocument();
  });

  it("renders recommended providers and starts the wizard from a card", async () => {
    renderPage();

    expect(await screen.findByText("国内供应商接入")).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { name: "DeepSeek", level: 3 }),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "接入 DeepSeek" }));

    expect(await screen.findByText("接入向导")).toBeInTheDocument();
    expect(screen.getByDisplayValue("DeepSeek 官方源")).toBeInTheDocument();
  });

  it("creates, tests and activates a provider through the wizard", async () => {
    renderPage();

    expect(await screen.findByDisplayValue("DeepSeek 官方源")).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText("API Key"), {
      target: { value: "deepseek-test-key" },
    });

    fireEvent.click(screen.getByRole("button", { name: "测试并激活" }));

    await waitFor(() => {
      expect(screen.getByText("连接测试通过")).toBeInTheDocument();
    });

    await waitFor(() => {
      expect(toastSuccessMock).toHaveBeenCalledWith(
        "Claude 已切换到当前供应商",
      );
    });

    expect(toastErrorMock).not.toHaveBeenCalled();
  });
});
