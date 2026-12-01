import { render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ViewErrorBoundary } from "../components/ViewErrorBoundary";

function BrokenView(): never {
  throw new Error("render failed");
}

describe("ViewErrorBoundary", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("keeps a recovery surface mounted when a workspace view throws", () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);

    render(
      <ViewErrorBoundary fallback={<button type="button">Return home</button>}>
        <BrokenView />
      </ViewErrorBoundary>,
    );

    expect(screen.getByRole("button", { name: "Return home" })).toBeInTheDocument();
  });
});
