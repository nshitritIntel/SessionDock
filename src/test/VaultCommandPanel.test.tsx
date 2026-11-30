import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { VaultCommandPanel } from "../components/terminal/VaultCommandPanel";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), addToast: vi.fn() }));

vi.mock("../api/native", () => ({ nativeInvoke: mocks.invoke }));
vi.mock("../stores/toastStore", () => ({
  useToastStore: (selector: (state: { addToast: typeof mocks.addToast }) => unknown) => selector({ addToast: mocks.addToast }),
}));
vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

describe("VaultCommandPanel", () => {
  beforeEach(() => {
    mocks.invoke.mockReset();
    mocks.addToast.mockReset();
  });

  it("requires explicit exposure acknowledgement before executing password references", async () => {
    mocks.invoke.mockImplementation(async (command: string) => command === "inspect_vault_command"
      ? { referenceCount: 2, usesPassword: true }
      : { status: "completed", exitCode: 0, truncated: false });
    render(<VaultCommandPanel tabId="tab-1" onClose={vi.fn()} />);

    fireEvent.change(screen.getByLabelText("vaultCommand.template"), {
      target: { value: "tool -U $(vault hls3.username) -P $(vault hls3.password)" },
    });
    fireEvent.click(screen.getByRole("button", { name: "vaultCommand.review" }));
    const execute = await screen.findByRole("button", { name: "vaultCommand.execute" });
    expect(execute).toBeDisabled();

    fireEvent.click(screen.getByText("vaultCommand.remoteExposureWarning").closest("label")!.querySelector("input")!);
    expect(execute).toBeEnabled();
    fireEvent.click(execute);

    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("execute_vault_command", {
      request: {
        tabId: "tab-1",
        template: "tool -U $(vault hls3.username) -P $(vault hls3.password)",
        acknowledgeRemoteArgumentExposure: true,
      },
    }));
    expect(mocks.addToast).toHaveBeenCalledWith("success", "vaultCommand.completed", 2500);
  });

  it("stops safely when inspection fails", async () => {
    mocks.invoke.mockRejectedValueOnce(new Error("Credential profile was not found"));
    render(<VaultCommandPanel tabId="tab-1" onClose={vi.fn()} />);
    fireEvent.change(screen.getByLabelText("vaultCommand.template"), {
      target: { value: "tool $(vault missing.password)" },
    });
    fireEvent.click(screen.getByRole("button", { name: "vaultCommand.review" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Credential profile was not found");
    expect(mocks.invoke).toHaveBeenCalledTimes(1);
  });

  it("uses the same protected execution flow in the inline terminal composer", async () => {
    mocks.invoke.mockImplementation(async (command: string) => command === "inspect_vault_command"
      ? { referenceCount: 1, usesPassword: false }
      : { status: "completed", exitCode: 0, truncated: false });
    render(<VaultCommandPanel tabId="tab-2" onClose={vi.fn()} inline />);

    fireEvent.change(screen.getByLabelText("vaultCommand.template"), {
      target: { value: "tool --user $(vault lab.username)" },
    });
    fireEvent.keyDown(screen.getByLabelText("vaultCommand.template"), { key: "Enter" });
    fireEvent.click(await screen.findByRole("button", { name: "vaultCommand.execute" }));

    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("execute_vault_command", {
      request: {
        tabId: "tab-2",
        template: "tool --user $(vault lab.username)",
        acknowledgeRemoteArgumentExposure: false,
      },
    }));
  });
});