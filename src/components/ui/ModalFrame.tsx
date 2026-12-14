import { useEffect, useRef, type ReactNode } from "react";

export function ModalFrame({
  title,
  titleId,
  children,
  footer,
  onClose,
  className,
}: {
  title?: string;
  titleId?: string;
  children: ReactNode;
  footer?: ReactNode;
  onClose: () => void;
  className?: string;
}) {
  const cardRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const prev = document.activeElement as HTMLElement | null;
    cardRef.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      prev?.focus();
    };
  }, [onClose]);

  return (
    <div
      className="vf-modal-backdrop"
      role="presentation"
      onClick={onClose}
    >
      <div
        ref={cardRef}
        className={`vf-modal-card ${className ?? ""}`.trim()}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        tabIndex={-1}
        onClick={(e) => e.stopPropagation()}
      >
        {title && (
          <header className="vf-modal-card__header">
            <h2 id={titleId} className="vf-modal-card__title">
              {title}
            </h2>
          </header>
        )}
        <div className="vf-modal-card__body">{children}</div>
        {footer && <footer className="vf-modal-card__footer">{footer}</footer>}
      </div>
    </div>
  );
}