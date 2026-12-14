import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ModalFrame } from "./ModalFrame";

describe("ModalFrame", () => {
  it("renders opaque modal surface classes", () => {
    const { container } = render(
      <ModalFrame title="Test" titleId="t1" onClose={() => {}}>
        Body
      </ModalFrame>,
    );
    expect(container.querySelector(".vf-modal-backdrop")).toBeTruthy();
    expect(container.querySelector(".vf-modal-card")).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});