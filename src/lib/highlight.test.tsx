import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { highlightLatinText } from "./highlight";

describe("highlightLatinText", () => {
  it("wraps a simple match", () => {
    render(<span>{highlightLatinText("For God so loved", "loved")}</span>);
    expect(screen.getByText("loved").tagName).toBe("MARK");
  });

  it("returns plain text for references", () => {
    const { container } = render(
      <span>{highlightLatinText("John 3:16", "John 3:16")}</span>,
    );
    expect(container.querySelector("mark")).toBeNull();
  });
});