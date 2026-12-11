import React, { useEffect, useRef } from "react";

export const WaveformCanvas = React.memo(function WaveformCanvas({
  peaks,
  width,
}: {
  peaks: number[];
  width: number;
}) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const ratio = window.devicePixelRatio || 1;
    const height = 30;
    const cssW = Math.max(1, width);
    // Clamp backing texture width to 4096px so ultra-long BGM clips never exceed WebKit/WebView2 GPU limits.
    const backingW = Math.min(4096, Math.max(1, Math.ceil(cssW * ratio)));
    const backingH = Math.ceil(height * ratio);
    canvas.width = backingW;
    canvas.height = backingH;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const drawW = backingW / ratio;
    ctx.scale(ratio, ratio);
    ctx.clearRect(0, 0, drawW, height);
    ctx.fillStyle = "rgba(255, 245, 230, 0.68)";
    const count = Math.max(1, Math.floor(drawW / 4.5));
    const step = drawW / count;
    const hasRoundRect = typeof ctx.roundRect === "function";
    for (let i = 0; i < (peaks.length ? count : 0); i++) {
      const pos = count === 1 ? 0 : i * (peaks.length - 1) / (count - 1);
      const lo = Math.floor(pos);
      const peak = peaks[lo] + (peaks[Math.min(lo + 1, peaks.length - 1)] - peaks[lo]) * (pos - lo);
      const h = Math.max(3.6, Math.min(height, peak * height));
      const w = Math.min(2.5, step);
      const x = i * step;
      const y = (height - h) / 2;
      if (hasRoundRect) {
        ctx.beginPath();
        ctx.roundRect(x, y, w, h, Math.min(2, w / 2));
        ctx.fill();
      } else {
        ctx.fillRect(x, y, w, h);
      }
    }
  }, [peaks, width]);
  return <canvas ref={ref} className="clip-waveform" style={{ width: "100%", height: 30 }} />;
});
