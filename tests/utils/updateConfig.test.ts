import { describe, expect, it, vi } from "vitest";

vi.mock("@/lib/platform", () => ({
  isWindows: () => true,
}));

describe("app update isolation", () => {
  it("disables in-app updates by default for the isolated CX-SWITCH-CN build", async () => {
    const { isAppUpdateEnabled, getReleaseNotesUrl } = await import(
      "@/lib/updateConfig"
    );

    expect(isAppUpdateEnabled()).toBe(false);
    expect(getReleaseNotesUrl()).toBeNull();
    expect(getReleaseNotesUrl("3.15.0")).toBeNull();
  });
});
