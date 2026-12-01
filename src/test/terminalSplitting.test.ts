import { describe, expect, it } from "vitest";
import {
  closeTerminalPane,
  countTerminalPanes,
  findFirstTerminalPane,
  resizeTerminalSplit,
  splitTerminalPane,
  type TerminalPaneNode,
} from "../stores/appStore";

const root: TerminalPaneNode = { type: "pane", id: "root" };

describe("terminal pane layout", () => {
  it("splits a pane in the requested direction", () => {
    const layout = splitTerminalPane(root, "root", "horizontal", "second", "split-1");

    expect(layout).toEqual({
      type: "split",
      id: "split-1",
      direction: "horizontal",
      children: [root, { type: "pane", id: "second" }],
    });
    expect(countTerminalPanes(layout)).toBe(2);
  });

  it("supports nested layouts up to the store-enforced pane limit", () => {
    const two = splitTerminalPane(root, "root", "horizontal", "second", "split-1");
    const three = splitTerminalPane(two, "second", "vertical", "third", "split-2");
    const four = splitTerminalPane(three, "third", "horizontal", "fourth", "split-3");

    expect(countTerminalPanes(four)).toBe(4);
    expect(findFirstTerminalPane(four)).toBe("root");
  });

  it("resizes one nested split without changing pane identity", () => {
    const two = splitTerminalPane(root, "root", "horizontal", "second", "split-1");
    const three = splitTerminalPane(two, "second", "vertical", "third", "split-2");
    const resized = resizeTerminalSplit(three, "split-2", 0.7);

    expect(resized).toMatchObject({
      type: "split",
      id: "split-1",
      children: [
        { type: "pane", id: "root" },
        {
          type: "split",
          id: "split-2",
          ratio: 0.7,
          children: [{ id: "second" }, { id: "third" }],
        },
      ],
    });
    expect(countTerminalPanes(resized)).toBe(3);
  });

  it("bounds stored split ratios", () => {
    const layout = splitTerminalPane(root, "root", "horizontal", "second", "split-1");

    expect(resizeTerminalSplit(layout, "split-1", -1)).toMatchObject({ ratio: 0.1 });
    expect(resizeTerminalSplit(layout, "split-1", 4)).toMatchObject({ ratio: 0.9 });
  });

  it("collapses a split when one pane closes", () => {
    const layout = splitTerminalPane(root, "root", "horizontal", "second", "split-1");

    expect(closeTerminalPane(layout, "root")).toEqual({ type: "pane", id: "second" });
    expect(closeTerminalPane(root, "root")).toBeNull();
  });
});