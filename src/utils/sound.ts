import type { SalahDeskSettings } from '../types/settings';

let audioCtx: AudioContext | null = null;

function getAudioContext(): AudioContext | null {
  if (typeof window === 'undefined') return null;
  const Ctx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  if (!Ctx) return null;
  if (!audioCtx) {
    audioCtx = new Ctx();
  }
  if (audioCtx.state === 'suspended') {
    void audioCtx.resume();
  }
  return audioCtx;
}

export function playPreviewTone(
  tone: SalahDeskSettings['adhanTone'],
  volumePercent: number
): boolean {
  const ctx = getAudioContext();
  if (!ctx) return false;

  const master = ctx.createGain();
  const level = Math.max(0.02, Math.min(0.45, (volumePercent / 100) * 0.32));
  master.gain.setValueAtTime(level, ctx.currentTime);
  master.connect(ctx.destination);

  const notes =
    tone === 'makkah-chime'
      ? [
          { freq: 440, start: 0, dur: 0.9 },
          { freq: 493.88, start: 0.35, dur: 0.85 },
          { freq: 587.33, start: 0.72, dur: 1.1 },
          { freq: 493.88, start: 1.22, dur: 1.3 },
        ]
      : tone === 'soft-bell'
        ? [
            { freq: 659.25, start: 0, dur: 1.0 },
            { freq: 523.25, start: 0.32, dur: 1.2 },
          ]
        : [
            { freq: 329.63, start: 0, dur: 1.5 },
            { freq: 493.88, start: 0.14, dur: 1.45 },
            { freq: 659.25, start: 0.28, dur: 1.4 },
          ];

  const t0 = ctx.currentTime + 0.02;
  for (const n of notes) {
    const osc = ctx.createOscillator();
    const env = ctx.createGain();
    osc.type = tone === 'warm-chord' ? 'triangle' : 'sine';
    osc.frequency.setValueAtTime(n.freq, t0 + n.start);
    env.gain.setValueAtTime(0.0001, t0 + n.start);
    env.gain.linearRampToValueAtTime(0.8, t0 + n.start + 0.04);
    env.gain.exponentialRampToValueAtTime(0.0001, t0 + n.start + n.dur);
    osc.connect(env);
    env.connect(master);
    osc.start(t0 + n.start);
    osc.stop(t0 + n.start + n.dur + 0.05);
  }

  return true;
}
