import React, { useRef, useState } from 'react';
import { GripHorizontal, Lock, MapPin } from 'lucide-react';
import type { PrayerKey, SalahDeskSettings } from '../types/settings';
import {
  formatCountdown,
  formatMinutes,
  PRAYER_META,
  type CalculatedSchedule,
} from '../utils/prayerTimes';

export function PrayerWidgetPreview({
  settings,
  schedule,
  onUpdatePosition,
}: {
  settings: SalahDeskSettings;
  schedule: CalculatedSchedule;
  onUpdatePosition: (pos: { x: number; y: number } | null) => void;
}) {
  const dragRef = useRef<{ startX: number; startY: number; origX: number; origY: number } | null>(null);
  const widgetRef = useRef<HTMLDivElement>(null);
  const [dragging, setDragging] = useState(false);

  if (!settings.showWidgetPreview || settings.displayMode === 'tray') {
    return null;
  }

  const prayerKeys: PrayerKey[] = settings.showSunriseOnWidget
    ? ['fajr', 'sunrise', 'dhuhr', 'asr', 'maghrib', 'isha']
    : ['fajr', 'dhuhr', 'asr', 'maghrib', 'isha'];

  const scale = settings.widgetTextScale / 100;
  const opacity = settings.widgetOpacity / 100;
  const margin = settings.edgeMarginPx;

  const anchorStyle: React.CSSProperties = settings.widgetCustomPos
    ? {
        left: `${settings.widgetCustomPos.x}px`,
        top: `${settings.widgetCustomPos.y}px`,
      }
    : {
        top: settings.screenCorner.startsWith('top') ? `${margin}px` : undefined,
        bottom: settings.screenCorner.startsWith('bottom') ? `${margin}px` : undefined,
        left: settings.screenCorner.endsWith('left') ? `${margin}px` : undefined,
        right: settings.screenCorner.endsWith('right') ? `${margin}px` : undefined,
      };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (settings.lockPosition || settings.clickThrough) return;
    const el = widgetRef.current;
    const parent = el?.offsetParent as HTMLElement | null;
    if (!el || !parent) return;

    const elRect = el.getBoundingClientRect();
    const pRect = parent.getBoundingClientRect();

    dragRef.current = {
      startX: e.clientX,
      startY: e.clientY,
      origX: elRect.left - pRect.left,
      origY: elRect.top - pRect.top,
    };
    setDragging(true);
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragRef.current) return;
    const el = widgetRef.current;
    const parent = el?.offsetParent as HTMLElement | null;
    if (!el || !parent) return;

    const dx = e.clientX - dragRef.current.startX;
    const dy = e.clientY - dragRef.current.startY;
    let nx = dragRef.current.origX + dx;
    let ny = dragRef.current.origY + dy;

    const maxX = Math.max(0, parent.clientWidth - el.offsetWidth);
    const maxY = Math.max(0, parent.clientHeight - el.offsetHeight);

    nx = Math.max(0, Math.min(maxX, nx));
    ny = Math.max(0, Math.min(maxY, ny));

    if (settings.snapToEdges) {
      const snap = 18;
      if (nx < snap + margin) nx = margin;
      if (maxX - nx < snap + margin) nx = Math.max(0, maxX - margin);
      if (ny < snap + margin) ny = margin;
      if (maxY - ny < snap + margin) ny = Math.max(0, maxY - margin);
    }

    onUpdatePosition({ x: Math.round(nx), y: Math.round(ny) });
  };

  const handlePointerUp = () => {
    dragRef.current = null;
    setDragging(false);
  };

  const nextMeta = PRAYER_META[schedule.nextPrayer];
  const countdownText = formatCountdown(schedule.countdownSeconds, settings.showSeconds);

  if (settings.displayMode === 'ticker') {
    return (
      <div
        ref={widgetRef}
        style={{
          ...anchorStyle,
          opacity,
          borderRadius: 'var(--card-radius)',
          fontSize: `${12 * scale}px`,
        }}
        className={`hidden xl:flex absolute z-20 items-center gap-3 px-3.5 py-2 bg-[#14171c]/95 border border-white/[0.12] shadow-[0_12px_32px_rgba(0,0,0,0.45)] backdrop-blur-md select-none ${
          settings.clickThrough ? 'pointer-events-none' : ''
        }`}
      >
        <div
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          className={`flex items-center gap-1.5 text-[#9ca3af] ${
            settings.lockPosition ? 'cursor-default' : dragging ? 'cursor-grabbing' : 'cursor-grab'
          }`}
          title={settings.lockPosition ? 'Position locked' : 'Drag ticker'}
        >
          {settings.lockPosition ? (
            <Lock className="w-3 h-3" />
          ) : (
            <GripHorizontal className="w-3.5 h-3.5" />
          )}
        </div>
        <span className="font-semibold text-white whitespace-nowrap">
          {nextMeta.name}
          {settings.showArabicNames && (
            <span className="ml-1.5 font-normal text-white/65">{nextMeta.arabic}</span>
          )}
        </span>
        <span className="font-mono-tabular font-medium whitespace-nowrap" style={{ color: 'var(--accent)' }}>
          {formatMinutes(schedule.timesMinutes[schedule.nextPrayer], settings.clockFormat)}
        </span>
        <span className="text-white/25">·</span>
        <span className="font-mono-tabular text-[#b4b7bf] whitespace-nowrap">
          in {countdownText}
        </span>
      </div>
    );
  }

  return (
    <div
      ref={widgetRef}
      style={{
        ...anchorStyle,
        opacity,
        borderRadius: '14px',
        transform: `scale(${scale})`,
        transformOrigin: `${settings.screenCorner.startsWith('top') ? 'top' : 'bottom'} ${
          settings.screenCorner.endsWith('left') ? 'left' : 'right'
        }`,
      }}
      className={`hidden xl:block absolute z-20 w-[252px] overflow-hidden border border-white/[0.11] shadow-[0_20px_50px_rgba(0,0,0,0.5)] backdrop-blur-xl select-none transition-shadow ${
        settings.displayMode === 'pinned'
          ? 'bg-[#16181c]/80'
          : 'bg-gradient-to-b from-[#171c24]/95 to-[#12151a]/95'
      } ${settings.clickThrough ? 'pointer-events-none' : ''}`}
    >
      {/* Subtle drag header */}
      <div
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        className={`flex items-center justify-between px-3.5 py-2.5 border-b border-white/[0.06] ${
          settings.lockPosition ? 'cursor-default' : dragging ? 'cursor-grabbing' : 'cursor-grab'
        }`}
      >
        <div className="flex items-center gap-1.5 text-[11px] text-[#aeb3be] min-w-0">
          <MapPin className="w-3 h-3 shrink-0" style={{ color: 'var(--accent)' }} />
          <span className="truncate font-medium">{settings.cityName}</span>
        </div>
        <div className="text-[#6d7380]">
          {settings.lockPosition ? (
            <Lock className="w-3 h-3" />
          ) : (
            <GripHorizontal className="w-3.5 h-3.5" />
          )}
        </div>
      </div>

      {/* Next prayer hero */}
      <div className="px-3.5 pt-3 pb-2.5">
        <div className="flex items-baseline justify-between gap-2">
          <span className="text-[11px] text-[#9aa0ab]">Next prayer</span>
          {settings.showHijriDate && schedule.hijriDateLabel && (
            <span className="text-[10px] text-[#7e8490] truncate">
              {schedule.hijriDateLabel}
            </span>
          )}
        </div>
        <div className="mt-1 flex items-baseline justify-between">
          <div className="flex items-baseline gap-2">
            <span className="text-[18px] font-semibold tracking-[-0.02em] text-white">
              {nextMeta.name}
            </span>
            {settings.showArabicNames && (
              <span className="text-[13px] text-white/55">{nextMeta.arabic}</span>
            )}
          </div>
          <span className="text-[13px] font-mono-tabular font-medium" style={{ color: 'var(--accent)' }}>
            {countdownText}
          </span>
        </div>
        <div className="mt-2 h-[3px] w-full rounded-full bg-white/[0.08] overflow-hidden">
          <div
            className="h-full rounded-full transition-all duration-300"
            style={{
              width: `${schedule.progressPercent}%`,
              backgroundColor: 'var(--accent)',
            }}
          />
        </div>
      </div>

      {/* Prayer rows */}
      <div className="px-2 pb-2.5 space-y-0.5">
        {prayerKeys.map((key) => {
          const isNext = key === schedule.nextPrayer;
          const meta = PRAYER_META[key];
          return (
            <div
              key={key}
              className="flex items-center justify-between px-2 py-[5px] rounded-[7px] text-[12px]"
              style={{
                backgroundColor: isNext ? 'var(--accent-soft)' : 'transparent',
              }}
            >
              <div className="flex items-center gap-2 min-w-0">
                <span
                  className={isNext ? 'font-semibold text-white' : 'text-[#c9cdd6]'}
                >
                  {meta.name}
                </span>
                {settings.showArabicNames && (
                  <span className="text-[11px] text-white/40">{meta.arabic}</span>
                )}
              </div>
              <span
                className={`font-mono-tabular ${
                  isNext ? 'font-medium text-white' : 'text-[#9ea4b0]'
                }`}
              >
                {formatMinutes(schedule.timesMinutes[key], settings.clockFormat)}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
