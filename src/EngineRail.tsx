import { useEffect, useRef, useState } from "react";
import { ChevronLeft, ChevronRight } from "lucide-react";
import "./EngineRail.css";

type EngineOption = { id: string; name: string; disabled?: boolean };

type EngineRailProps = {
  engines: EngineOption[];
  value: string;
  onChange: (value: string) => void;
  label: string;
  previousLabel: string;
  nextLabel: string;
};

/** Keeps horizontal trackpad gestures native and reveals navigation only on overflow. */
export function EngineRail({
  engines,
  value,
  onChange,
  label,
  previousLabel,
  nextLabel,
}: EngineRailProps) {
  const railRef = useRef<HTMLDivElement>(null);
  const [edges, setEdges] = useState({ left: false, right: false });

  useEffect(() => {
    const rail = railRef.current;
    if (!rail) return;
    const update = () =>
      setEdges({
        left: rail.scrollLeft > 4,
        right: rail.scrollLeft < rail.scrollWidth - rail.clientWidth - 4,
      });
    const observer = new ResizeObserver(update);
    observer.observe(rail);
    for (const child of rail.children) observer.observe(child);
    const wheel = (event: WheelEvent) => {
      if (
        event.ctrlKey ||
        event.metaKey ||
        Math.abs(event.deltaY) <= Math.abs(event.deltaX)
      )
        return;
      const delta =
        event.deltaY *
        (event.deltaMode === 1
          ? 16
          : event.deltaMode === 2
            ? rail.clientWidth
            : 1);
      const max = rail.scrollWidth - rail.clientWidth;
      const next = Math.max(0, Math.min(max, rail.scrollLeft + delta));
      if (Math.abs(next - rail.scrollLeft) < 0.5) return;
      event.preventDefault();
      rail.scrollLeft = next;
    };
    rail.addEventListener("wheel", wheel, { passive: false });
    rail.addEventListener("scroll", update, { passive: true });
    update();
    return () => {
      observer.disconnect();
      rail.removeEventListener("wheel", wheel);
      rail.removeEventListener("scroll", update);
    };
  }, [engines]);

  useEffect(() => {
    const selected = Array.from(
      railRef.current?.querySelectorAll<HTMLButtonElement>("button") || [],
    ).find((button) => button.dataset.engine === value);
    selected?.scrollIntoView({
      block: "nearest",
      inline: "center",
      behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches
        ? "instant"
        : "smooth",
    });
  }, [value]);

  const scroll = (direction: number) => {
    const rail = railRef.current;
    if (!rail) return;
    rail.scrollBy({
      left: direction * 140,
      behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches
        ? "instant"
        : "smooth",
    });
  };

  return (
    <div className="engine-rail-shell">
      <div
        ref={railRef}
        className="engine-rail"
        role="group"
        aria-label={label}
      >
        {engines.map((engine) => (
          <button
            key={engine.id}
            type="button"
            data-engine={engine.id}
            className={`engine-rail-option ${engine.id === value ? "is-selected" : ""}`}
            aria-pressed={engine.id === value}
            disabled={engine.disabled}
            title={engine.name}
            onFocus={(event) =>
              event.currentTarget.scrollIntoView({
                block: "nearest",
                inline: "nearest",
              })
            }
            onClick={() => onChange(engine.id)}
          >
            {engine.name}
          </button>
        ))}
      </div>
      <div
        className={`engine-rail-edge is-left ${edges.left ? "" : "is-hidden"}`}
        aria-hidden={!edges.left}
      >
        <button
          type="button"
          className="engine-rail-arrow"
          aria-label={previousLabel}
          tabIndex={edges.left ? 0 : -1}
          onClick={() => scroll(-1)}
        >
          <ChevronLeft size={14} aria-hidden="true" />
        </button>
      </div>
      <div
        className={`engine-rail-edge is-right ${edges.right ? "" : "is-hidden"}`}
        aria-hidden={!edges.right}
      >
        <button
          type="button"
          className="engine-rail-arrow"
          aria-label={nextLabel}
          tabIndex={edges.right ? 0 : -1}
          onClick={() => scroll(1)}
        >
          <ChevronRight size={14} aria-hidden="true" />
        </button>
      </div>
    </div>
  );
}
