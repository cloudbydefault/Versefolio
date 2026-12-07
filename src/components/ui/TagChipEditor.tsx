import { X } from "lucide-react";
import { useMemo, useState } from "react";
import { Input } from "./index";

export function TagChipEditor({
  value,
  suggestions,
  onChange,
  placeholder = "Add tag…",
}: {
  value: string[];
  suggestions: string[];
  onChange: (tags: string[]) => void;
  placeholder?: string;
}) {
  const [draft, setDraft] = useState("");
  const [open, setOpen] = useState(false);

  const filtered = useMemo(() => {
    const q = draft.trim().toLowerCase();
    if (q.length < 1) return [];
    return suggestions
      .filter((s) => s.toLowerCase().includes(q) && !value.some((v) => v.toLowerCase() === s.toLowerCase()))
      .slice(0, 8);
  }, [draft, suggestions, value]);

  const commit = (tag: string) => {
    const t = tag.trim();
    if (!t) return;
    if (value.some((v) => v.toLowerCase() === t.toLowerCase())) {
      setDraft("");
      return;
    }
    onChange([...value, t]);
    setDraft("");
    setOpen(false);
  };

  return (
    <div className="tag-chip-editor">
      <div className="tag-chip-editor__chips">
        {value.map((t) => (
          <span key={t} className="vf-chip">
            {t}
            <button
              type="button"
              aria-label={`Remove tag ${t}`}
              onClick={() => onChange(value.filter((x) => x !== t))}
            >
              <X size={12} />
            </button>
          </span>
        ))}
      </div>
      <div className="tag-chip-editor__input-wrap">
        <Input
          value={draft}
          placeholder={placeholder}
          onChange={(e) => {
            setDraft(e.target.value);
            setOpen(true);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              commit(draft);
            }
            if (e.key === "Backspace" && !draft && value.length > 0) {
              onChange(value.slice(0, -1));
            }
          }}
          onFocus={() => setOpen(true)}
          onBlur={() => setTimeout(() => setOpen(false), 150)}
        />
        {open && filtered.length > 0 && (
          <ul className="tag-chip-editor__suggestions" role="listbox">
            {filtered.map((s) => (
              <li key={s}>
                <button type="button" onMouseDown={() => commit(s)}>
                  {s}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}