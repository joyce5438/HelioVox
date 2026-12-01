import React from "react";

interface WaveformBarsProps {
  peaks: number[];
}

export const WaveformBars = React.memo(function WaveformBars({ peaks }: WaveformBarsProps) {
  return (
    <div className="clip-waveform">
      {peaks.map((pk, idx) => (
        <div
          key={idx}
          className="wave-bar"
          style={{ height: `${Math.max(12, Math.round(pk * 100))}%` }}
        />
      ))}
    </div>
  );
});
