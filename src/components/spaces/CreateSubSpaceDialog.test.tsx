import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CreateSubSpaceDialog } from "./CreateSubSpaceDialog";
import type { SpaceSummary } from "../../types";

const parent: SpaceSummary = {
  id: "elisha-id",
  name: "Elisha",
  parent_id: "chars-id",
  sort_order: 0,
  description: null,
  icon: null,
  color: null,
  is_expanded: true,
  item_count: 0,
  note: null,
  updated_at: "2026-01-01T00:00:00Z",
};

describe("CreateSubSpaceDialog", () => {
  it("submits name and description on Create", () => {
    const onCreate = vi.fn();
    render(<CreateSubSpaceDialog parent={parent} onClose={() => {}} onCreate={onCreate} />);

    fireEvent.change(screen.getByLabelText(/name/i), { target: { value: "Dothan" } });
    fireEvent.change(screen.getByLabelText(/description/i), { target: { value: "Valley town" } });
    fireEvent.click(screen.getByRole("button", { name: /^create$/i }));

    expect(onCreate).toHaveBeenCalledWith("Dothan", "Valley town");
  });

  it("calls onClose on Escape", () => {
    const onClose = vi.fn();
    render(<CreateSubSpaceDialog parent={parent} onClose={onClose} onCreate={() => {}} />);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).toHaveBeenCalled();
  });
});