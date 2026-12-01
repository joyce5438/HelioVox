import React from "react";
import { X } from "lucide-react";
import type { CostEstimate } from "../types";

interface CostEstimateModalProps {
  t: (key: string, vars?: Record<string, string | number>) => string;
  costEst: CostEstimate;
  onClose: () => void;
  onConfirm: () => void;
}

export const CostEstimateModal = React.memo(function CostEstimateModal({
  t,
  costEst,
  onClose,
  onConfirm,
}: CostEstimateModalProps) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="glass-strong modal-box" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <span>{t("cost.title")}</span>
          <button className="btn btn-icon" onClick={onClose}>
            <X size={14} />
          </button>
        </div>
        <div className="inspector-card" style={{ fontSize: 13 }}>
          <div>
            {t("cost.model")} <strong>{costEst.model}</strong>
          </div>
          <div>
            {t("cost.lines", { count: costEst.line_count, chars: costEst.total_chars })}
          </div>
          <div>{t("cost.duration", { sec: costEst.est_seconds.toFixed(1) })}</div>
          <div>
            <strong>{t("cost.estCost", { usd: costEst.est_usd.toFixed(4) })}</strong>
          </div>
        </div>
        <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={onConfirm}>
            {t("cost.confirm")}
          </button>
        </div>
      </div>
    </div>
  );
});
