import { useEffect, useState } from "react";
import type { RelatedStudyItem } from "../../types";
import { Button } from "../ui";

export function RelatedStudiesPanel({
  title,
  load,
  onOpen,
}: {
  title: string;
  load: () => Promise<RelatedStudyItem[]>;
  onOpen: (item: RelatedStudyItem) => void;
}) {
  const [items, setItems] = useState<RelatedStudyItem[]>([]);
  const [busy, setBusy] = useState(true);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void load()
      .then((rows) => {
        if (!cancelled) setItems(rows);
      })
      .catch(() => {
        if (!cancelled) setItems([]);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [load]);

  if (busy) {
    return (
      <section className="related-studies" aria-label={title}>
        <h4>{title}</h4>
        <p className="vf-muted" style={{ fontSize: 12 }}>
          Loading…
        </p>
      </section>
    );
  }

  if (items.length === 0) return null;

  return (
    <section className="related-studies" aria-label={title}>
      <h4>{title}</h4>
      <ul className="related-studies__list">
        {items.map((item, idx) => (
          <li key={`${item.kind}-${item.item_id ?? item.highlight_id ?? idx}`}>
            <Button
              variant="ghost"
              size="sm"
              style={{ width: "100%", justifyContent: "flex-start", textAlign: "left" }}
              onClick={() => onOpen(item)}
              disabled={item.deleted}
            >
              <span className="vf-badge" style={{ marginRight: 6 }}>
                {item.kind}
              </span>
              {item.deleted ? `${item.title} (removed)` : item.title}
            </Button>
          </li>
        ))}
      </ul>
    </section>
  );
}