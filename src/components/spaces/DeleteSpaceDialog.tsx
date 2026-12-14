import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { SpaceDeletePlan, SpaceSummary } from "../../types";
import { Button, Select } from "../ui";

export function DeleteSpaceDialog({
  space,
  spaces,
  onClose,
  onConfirm,
}: {
  space: SpaceSummary;
  spaces: SpaceSummary[];
  onClose: () => void;
  onConfirm: (strategy: string, moveItemsTo: string | null) => Promise<void>;
}) {
  const [plan, setPlan] = useState<SpaceDeletePlan | null>(null);
  const [loading, setLoading] = useState(true);
  const [strategy, setStrategy] = useState<string>("promote_children");
  const [moveTo, setMoveTo] = useState<string>("");
  const [cascadeConfirm, setCascadeConfirm] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setLoading(true);
    void api
      .spacesDeletePlan(space.id)
      .then((p) => {
        setPlan(p);
        if (p.child_count === 0 && p.item_count === 0) setStrategy("require_empty");
        else setStrategy("promote_children");
      })
      .catch((e) => setError(String(e)))
      .finally(() => setLoading(false));
  }, [space.id]);

  const destinations = spaces.filter((s) => s.id !== space.id);
  const needsDest =
    strategy === "promote_children" && plan && plan.item_count > 0;

  const canSubmit =
    !loading &&
    plan &&
    (strategy !== "delete_cascade" || cascadeConfirm === "DELETE") &&
    (!needsDest || moveTo);

  if (!space) return null;

  return (
    <div
      className="vf-modal-backdrop"
      role="presentation"
      style={{
        position: "fixed",
        inset: 0,
        background: "rgba(0,0,0,0.35)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        zIndex: 300,
      }}
      onClick={onClose}
    >
      <div
        className="vf-modal-card"
        role="dialog"
        aria-labelledby="delete-space-title"
        aria-modal="true"
        style={{
          width: 420,
          maxWidth: "92vw",
          padding: 16,
          borderRadius: 10,
          background: "var(--color-surface)",
          border: "1px solid var(--color-border)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
      <h2 id="delete-space-title">Delete “{space.name}”</h2>
      {loading && <p>Loading deletion plan…</p>}
      {error && <p className="vf-error">{error}</p>}
      {plan && (
        <>
          <ul className="delete-space-stats">
            <li>Direct child Spaces: {plan.child_count}</li>
            <li>Nested descendant Spaces: {plan.descendant_space_count}</li>
            <li>Research objects in this Space: {plan.item_count}</li>
            <li>Research objects in nested Spaces: {plan.descendant_item_count - plan.item_count}</li>
          </ul>
          <label className="vf-label" htmlFor="delete-strategy">
            Strategy
          </label>
          <Select
            id="delete-strategy"
            value={strategy}
            onChange={(e) => setStrategy(e.target.value)}
          >
            <option value="promote_children">Preserve children (promote); move captures if needed</option>
            <option value="require_empty">Delete only if empty</option>
            <option value="delete_cascade">Delete this Space and all descendants (destructive)</option>
          </Select>
          {strategy === "promote_children" && plan.item_count > 0 && (
            <>
              <label className="vf-label" htmlFor="move-items-to">
                Move captures from this Space to
              </label>
              <Select id="move-items-to" value={moveTo} onChange={(e) => setMoveTo(e.target.value)}>
                <option value="">Select destination…</option>
                {destinations.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name}
                  </option>
                ))}
              </Select>
              {!moveTo && (
                <p className="vf-hint">Required when this Space still has captures.</p>
              )}
            </>
          )}
          {strategy === "delete_cascade" && (
            <>
              <p className="vf-warning">
                This permanently deletes {plan.descendant_space_count + 1} Spaces and{" "}
                {plan.descendant_item_count} research objects.
              </p>
              <label className="vf-label" htmlFor="cascade-confirm">
                Type DELETE to confirm
              </label>
              <input
                id="cascade-confirm"
                className="vf-input"
                value={cascadeConfirm}
                onChange={(e) => setCascadeConfirm(e.target.value)}
                autoComplete="off"
              />
            </>
          )}
        </>
      )}
      <div className="modal-card__actions">
        <Button variant="ghost" onClick={onClose} disabled={busy}>
          Cancel
        </Button>
        <Button
          variant="primary"
          className="danger"
          disabled={!canSubmit || busy}
          onClick={() => {
            if (!plan) return;
            setBusy(true);
            void onConfirm(strategy, needsDest ? moveTo : null)
              .then(() => onClose())
              .catch((e) => setError(String(e)))
              .finally(() => setBusy(false));
          }}
        >
          Delete Space
        </Button>
      </div>
      </div>
    </div>
  );
}