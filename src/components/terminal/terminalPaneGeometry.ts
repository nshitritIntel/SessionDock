import type { TerminalPaneNode, TerminalSplitDirection } from "../../stores/appStore";

const MINIMUM_PANE_WIDTH = 220;
const MINIMUM_PANE_HEIGHT = 140;

export interface PaneFrame {
  paneId: string;
  sessionTabId?: string;
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface DividerFrame {
  splitId: string;
  direction: TerminalSplitDirection;
  ratio: number;
  left: number;
  top: number;
  width: number;
  height: number;
  firstMinimumWidth: number;
  firstMinimumHeight: number;
  secondMinimumWidth: number;
  secondMinimumHeight: number;
}

interface PaneGeometry {
  panes: PaneFrame[];
  dividers: DividerFrame[];
}

export function getPaneGeometry(
  node: TerminalPaneNode,
  left = 0,
  top = 0,
  width = 100,
  height = 100,
): PaneGeometry {
  if (node.type === "pane") {
    return {
      panes: [{ paneId: node.id, sessionTabId: node.sessionTabId, left, top, width, height }],
      dividers: [],
    };
  }
  const ratio = node.ratio ?? 0.5;
  const divider: DividerFrame = {
    splitId: node.id,
    direction: node.direction,
    ratio,
    left,
    top,
    width,
    height,
    firstMinimumWidth: minimumPaneSpan(node.children[0], "horizontal"),
    firstMinimumHeight: minimumPaneSpan(node.children[0], "vertical"),
    secondMinimumWidth: minimumPaneSpan(node.children[1], "horizontal"),
    secondMinimumHeight: minimumPaneSpan(node.children[1], "vertical"),
  };
  if (node.direction === "horizontal") {
    const first = getPaneGeometry(node.children[0], left, top, width * ratio, height);
    const second = getPaneGeometry(node.children[1], left + width * ratio, top, width * (1 - ratio), height);
    return [first, second].reduce<PaneGeometry>((geometry, child) => ({
      panes: [...geometry.panes, ...child.panes],
      dividers: [...geometry.dividers, ...child.dividers],
    }), { panes: [], dividers: [divider] });
  }
  const first = getPaneGeometry(node.children[0], left, top, width, height * ratio);
  const second = getPaneGeometry(node.children[1], left, top + height * ratio, width, height * (1 - ratio));
  return {
    panes: [...first.panes, ...second.panes],
    dividers: [divider, ...first.dividers, ...second.dividers],
  };
}

function minimumPaneSpan(node: TerminalPaneNode, direction: TerminalSplitDirection): number {
  if (node.type === "pane") return direction === "horizontal" ? MINIMUM_PANE_WIDTH : MINIMUM_PANE_HEIGHT;
  const first = minimumPaneSpan(node.children[0], direction);
  const second = minimumPaneSpan(node.children[1], direction);
  return node.direction === direction ? first + second : Math.max(first, second);
}
