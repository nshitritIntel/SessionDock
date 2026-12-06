import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { InventoryView } from "../components/views/InventoryView";
import { useSessionStore } from "../stores/sessionStore";

const api = vi.hoisted(() => ({
  configureInventorySource: vi.fn(),
  createSession: vi.fn(),
  deleteInventorySource: vi.fn(),
  getInventoryDevices: vi.fn(),
  getInventorySources: vi.fn(),
  testInventorySource: vi.fn(),
}));
const i18n = vi.hoisted(() => ({
  t: (key: string, values?: { name?: string; count?: number }) => values?.name ?? values?.count?.toString() ?? key,
}));

vi.mock("react-i18next", () => ({ useTranslation: () => i18n }));
vi.mock("../api/commands", async (importOriginal) => ({
  ...await importOriginal<typeof import("../api/commands")>(),
  ...api,
}));

const source = {
  id: "f4af6978-58fc-459c-92aa-f738d22370a4",
  providerId: "netbox" as const,
  name: "Lab NetBox",
  baseUrl: "https://netbox.example.test/",
  tokenConfigured: true,
  createdAt: "2026-07-12T00:00:00Z",
  updatedAt: "2026-07-12T00:00:00Z",
};

const device = {
  providerId: "netbox" as const,
  externalId: "17",
  name: "leaf-01",
  host: "192.0.2.17",
  status: "Active",
  role: "Leaf",
  deviceType: "DCS-7050SX3",
  vendor: "Arista",
  model: "DCS-7050SX3",
  site: "DC1",
  rack: "R01",
  tags: ["production"],
};

async function renderInventory(onConnect = vi.fn()) {
  await act(async () => { render(<InventoryView onConnect={onConnect} />); });
}

describe("InventoryView", () => {
  beforeEach(() => {
    api.getInventorySources.mockResolvedValue([]);
    api.getInventoryDevices.mockResolvedValue({ devices: [], total: 0, truncated: false });
    useSessionStore.setState({ sessions: [] });
  });

  afterEach(() => {
    vi.clearAllMocks();
  });

  it("submits a NetBox token without retaining or rendering it after save", async () => {
    const secret = "0123456789012345678901234567890123456789";
    api.configureInventorySource.mockResolvedValue(source);
    await renderInventory();

    await screen.findByRole("button", { name: "inventory.noSources" });
    fireEvent.click(screen.getByRole("button", { name: "inventory.addSource" }));
    fireEvent.change(screen.getByLabelText("inventory.sourceName"), { target: { value: "Lab NetBox" } });
    fireEvent.change(screen.getByLabelText("inventory.baseUrl"), { target: { value: source.baseUrl } });
    fireEvent.change(screen.getByLabelText(/^inventory\.apiToken/), { target: { value: secret } });
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "inventory.save" })); });

    await waitFor(() => expect(api.configureInventorySource).toHaveBeenCalledWith({
      id: undefined,
      name: "Lab NetBox",
      baseUrl: source.baseUrl,
      token: secret,
    }));
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
    await screen.findByText("inventory.noDevices");
    expect(screen.queryByDisplayValue(secret)).not.toBeInTheDocument();
    expect(JSON.stringify(localStorage)).not.toContain(secret);
  });

  it("routes devices to Quick Connect and imports only into local sessions", async () => {
    const onConnect = vi.fn();
    api.getInventorySources.mockResolvedValue([source]);
    api.getInventoryDevices.mockResolvedValue({ devices: [device], total: 1, truncated: false });
    api.createSession.mockResolvedValue({
      id: "db64562d-7cae-423e-a727-b1a840976f12",
      name: device.name,
      host: device.host,
      port: 22,
      protocol: "ssh",
      authentication_method: "manual",
      jump_host_ids: [],
      favorite: false,
      connection_timeout: 30,
      keepalive_interval: 60,
      connection_count: 0,
    });
    await renderInventory(onConnect);

    await screen.findByText(device.name);
  await waitFor(() => expect(screen.queryByText("inventory.loadingDevices")).not.toBeInTheDocument());
    fireEvent.click(screen.getByRole("button", { name: "inventory.connect" }));
    expect(onConnect).toHaveBeenCalledWith(device);

    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "inventory.import" })); });
    await waitFor(() => expect(api.createSession).toHaveBeenCalledWith(expect.objectContaining({
      name: device.name,
      host: device.host,
      authentication_method: "manual",
      vendor: "Arista",
      tags: ["production"],
    })));
    await screen.findByRole("button", { name: "inventory.importedAlready" });
    expect(api.configureInventorySource).not.toHaveBeenCalled();
  });

  it("shows open priorities and passes the unimported device identity to Quick Connect", async () => {
    api.getInventoryDevices.mockResolvedValueOnce({ devices: [device], total: 1, truncated: false, targets: [{ id: "target-1", inventory_source_id: source.id, inventory_external_id: device.externalId, host: device.host }], notePriorities: { "17": ["high", "normal"] } });
    api.getInventorySources.mockResolvedValue([source]);
    const onConnect = vi.fn();
    await renderInventory(onConnect);
    expect(await screen.findByText("notes.priorities.high")).toHaveClass("bg-red-700");
    expect(screen.getByText("notes.priorities.normal")).toHaveClass("bg-blue-700");
    fireEvent.click(screen.getByRole("button", { name: "inventory.connect" }));
    expect(onConnect).toHaveBeenCalledWith({ ...device, workspaceTargetId: "target-1" });
    expect(screen.getByRole("button", { name: "inventory.import" })).toBeEnabled();
  });

  it("searches the selected source and disables connection without a host", async () => {
    const deviceWithoutHost = { ...device, externalId: "18", name: "leaf-unaddressed", host: undefined };
    api.getInventorySources.mockResolvedValue([source]);
    api.getInventoryDevices.mockResolvedValue({ devices: [deviceWithoutHost], total: 1, truncated: false });
    await renderInventory();

    await screen.findByText(deviceWithoutHost.name);
    expect(screen.getByRole("button", { name: "inventory.connect" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "inventory.import" })).toBeDisabled();

    await act(async () => {
      fireEvent.change(screen.getByRole("textbox", { name: "inventory.search" }), { target: { value: "leaf" } });
    });
    await waitFor(() => expect(api.getInventoryDevices).toHaveBeenLastCalledWith(source.id, "leaf"));
  });
});
