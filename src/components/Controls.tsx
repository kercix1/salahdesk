import React, { useEffect, useRef, useState } from 'react';
import { Check, ChevronDown, Minus, Plus } from 'lucide-react';
import { ACCENT_SWATCHES } from '../types/settings';

export function SectionHeading({
  title,
  description,
}: {
  title: string;
  description?: string;
}) {
  return (
    <div className="mb-2 mt-6 first:mt-0 px-0.5">
      <h2 className="text-[12.5px] font-semibold tracking-[0.01em] text-[#e5e5e8]">
        {title}
      </h2>
      {description && (
        <p className="text-[11.5px] text-[var(--text-secondary)] mt-0.5 leading-snug">
          {description}
        </p>
      )}
    </div>
  );
}

export function SettingsCard({
  children,
  className = '',
}: {
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <div
      className={`bg-[var(--card-bg)] border border-[var(--card-border)] divide-y divide-[var(--divider)] ${className}`}
      style={{ borderRadius: 'var(--card-radius)' }}
    >
      {children}
    </div>
  );
}

export function SettingRow({
  id,
  label,
  description,
  children,
  highlighted = false,
  compact = false,
  alignTop = false,
  className = '',
}: {
  id?: string;
  label: string;
  description?: string;
  children: React.ReactNode;
  highlighted?: boolean;
  compact?: boolean;
  alignTop?: boolean;
  className?: string;
}) {
  return (
    <div
      id={id}
      data-setting-id={id}
      className={`flex flex-col sm:flex-row sm:justify-between gap-3 ${
        alignTop ? 'sm:items-start' : 'sm:items-center'
      } ${compact ? 'px-4 py-2.5' : 'px-4 py-3.5'} transition-colors duration-150 hover:bg-white/[0.022] ${
        highlighted ? 'animate-setting-highlight' : ''
      } ${className}`}
    >
      <div className="min-w-0 flex-1 pr-2">
        <div className="text-[13px] font-medium text-[var(--text-primary)] leading-tight">
          {label}
        </div>
        {description && (
          <div className="text-[11.5px] text-[var(--text-secondary)] mt-1 leading-[1.35]">
            {description}
          </div>
        )}
      </div>
      <div className="shrink-0 flex items-center gap-2 self-start sm:self-center">
        {children}
      </div>
    </div>
  );
}

export function ToggleSwitch({
  checked,
  onChange,
  label,
  disabled = false,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`focus-ring relative inline-flex h-[20px] w-[38px] shrink-0 items-center rounded-full border transition-colors duration-150 ${
        disabled ? 'opacity-45 cursor-not-allowed' : 'cursor-pointer'
      }`}
      style={{
        backgroundColor: checked ? 'var(--accent)' : 'rgba(255,255,255,0.06)',
        borderColor: checked ? 'transparent' : 'rgba(255,255,255,0.28)',
      }}
    >
      <span
        className={`inline-block h-[12px] w-[12px] rounded-full transition-transform duration-150 ease-out ${
          checked ? 'translate-x-[21px] bg-white' : 'translate-x-[3px] bg-[#c9c9cf]'
        }`}
      />
    </button>
  );
}

export function SliderControl({
  value,
  min,
  max,
  step = 1,
  onChange,
  unit = '',
  widthClass = 'w-[144px]',
  label,
  disabled = false,
}: {
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (val: number) => void;
  unit?: string;
  widthClass?: string;
  label: string;
  disabled?: boolean;
}) {
  const pct = max > min ? ((value - min) / (max - min)) * 100 : 0;
  return (
    <div className={`flex items-center gap-3 ${disabled ? 'opacity-45' : ''}`}>
      <input
        type="range"
        aria-label={label}
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(Number(e.target.value))}
        className={`sd-slider ${widthClass}`}
        style={{
          background: `linear-gradient(to right, var(--accent) 0%, var(--accent) ${pct}%, rgba(255,255,255,0.16) ${pct}%, rgba(255,255,255,0.16) 100%)`,
        }}
      />
      <span className="min-w-[42px] text-right text-[12px] text-[var(--text-primary)] tabular-nums">
        {value}
        {unit}
      </span>
    </div>
  );
}

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

export function SegmentedControl<T extends string>({
  options,
  value,
  onChange,
  label,
}: {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (val: T) => void;
  label: string;
}) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="inline-flex items-center bg-[#1c1c1e] border border-[var(--control-border)] p-[3px]"
      style={{ borderRadius: 'var(--control-radius)' }}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            role="radio"
            aria-checked={active}
            onClick={() => onChange(opt.value)}
            className={`focus-ring whitespace-nowrap shrink-0 px-2.5 py-[4px] text-[11.5px] font-medium transition-colors duration-150 cursor-pointer ${
              active
                ? 'text-white shadow-sm'
                : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
            }`}
            style={{
              borderRadius: 'calc(var(--control-radius) - 2px)',
              backgroundColor: active ? 'var(--accent)' : 'transparent',
            }}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

export interface DropdownOption<T extends string | number> {
  value: T;
  label: string;
  sublabel?: string;
}

export function DropdownSelect<T extends string | number>({
  options,
  value,
  onChange,
  label,
  minWidthClass = 'min-w-[184px]',
}: {
  options: DropdownOption<T>[];
  value: T;
  onChange: (val: T) => void;
  label: string;
  minWidthClass?: string;
}) {
  const [open, setOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState(0);
  const containerRef = useRef<HTMLDivElement>(null);

  const selected = options.find((o) => o.value === value) ?? options[0];

  useEffect(() => {
    if (!open) return;
    const idx = options.findIndex((o) => o.value === value);
    setActiveIndex(idx >= 0 ? idx : 0);

    const onMouseDown = (e: MouseEvent) => {
      if (containerRef.current && !containerRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setOpen(false);
      } else if (e.key === 'ArrowDown') {
        e.preventDefault();
        setActiveIndex((prev) => (prev + 1) % options.length);
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setActiveIndex((prev) => (prev - 1 + options.length) % options.length);
      } else if (e.key === 'Enter') {
        e.preventDefault();
        const choice = options[activeIndex];
        if (choice) {
          onChange(choice.value);
          setOpen(false);
        }
      }
    };
    document.addEventListener('mousedown', onMouseDown);
    document.addEventListener('keydown', onKeyDown);
    return () => {
      document.removeEventListener('mousedown', onMouseDown);
      document.removeEventListener('keydown', onKeyDown);
    };
  }, [open, options, value, activeIndex, onChange]);

  return (
    <div ref={containerRef} className="relative">
      <button
        type="button"
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        className={`focus-ring ${minWidthClass} flex items-center justify-between gap-2.5 bg-[var(--control-bg)] hover:bg-[var(--control-hover)] border border-[var(--control-border)] px-3 py-[5.5px] text-[12px] font-medium text-[var(--text-primary)] transition-colors duration-150 cursor-pointer`}
        style={{ borderRadius: 'var(--control-radius)' }}
      >
        <span className="truncate">{selected?.label}</span>
        <ChevronDown
          className={`w-3.5 h-3.5 text-[var(--text-secondary)] shrink-0 transition-transform duration-150 ${
            open ? 'rotate-180' : ''
          }`}
        />
      </button>

      {open && (
        <div
          role="listbox"
          aria-label={label}
          className="desktop-scroll absolute right-0 z-50 mt-1.5 w-full min-w-[216px] max-h-[260px] overflow-y-auto bg-[#2c2c30] border border-white/[0.12] p-1 shadow-[0_12px_32px_rgba(0,0,0,0.55)]"
          style={{ borderRadius: 'var(--card-radius)' }}
        >
          {options.map((opt, idx) => {
            const isSelected = opt.value === value;
            const isFocused = idx === activeIndex;
            return (
              <button
                key={String(opt.value)}
                type="button"
                role="option"
                aria-selected={isSelected}
                onMouseEnter={() => setActiveIndex(idx)}
                onClick={() => {
                  onChange(opt.value);
                  setOpen(false);
                }}
                className={`w-full flex items-center justify-between gap-2 px-2.5 py-[6.5px] text-left transition-colors duration-100 cursor-pointer ${
                  isSelected
                    ? 'bg-[var(--accent-soft)] text-white'
                    : isFocused
                      ? 'bg-white/[0.08] text-white'
                      : 'text-[var(--text-primary)]'
                }`}
                style={{ borderRadius: 'calc(var(--control-radius) - 1px)' }}
              >
                <div className="min-w-0">
                  <div className="text-[12px] font-medium truncate">{opt.label}</div>
                  {opt.sublabel && (
                    <div className="text-[10.5px] text-[var(--text-secondary)] truncate mt-0.5">
                      {opt.sublabel}
                    </div>
                  )}
                </div>
                {isSelected && (
                  <Check className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--accent)' }} />
                )}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

export function NumberStepper({
  value,
  min,
  max,
  step = 1,
  onChange,
  suffix = 'm',
  signed = false,
  label,
}: {
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (val: number) => void;
  suffix?: string;
  signed?: boolean;
  label: string;
}) {
  const clamp = (v: number) => Math.max(min, Math.min(max, v));
  const formatted = `${signed && value > 0 ? '+' : ''}${value}${suffix}`;
  return (
    <div
      className="inline-flex items-center bg-[#1c1c1e] border border-[var(--control-border)] p-[2px]"
      style={{ borderRadius: 'var(--control-radius)' }}
    >
      <button
        type="button"
        aria-label={`Decrease ${label}`}
        disabled={value <= min}
        onClick={() => onChange(clamp(value - step))}
        className="focus-ring w-[24px] h-[22px] flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-white/[0.08] disabled:opacity-35 transition-colors cursor-pointer"
        style={{ borderRadius: 'calc(var(--control-radius) - 2px)' }}
      >
        <Minus className="w-3 h-3" />
      </button>
      <span className="min-w-[46px] text-center text-[12px] font-medium text-[var(--text-primary)] tabular-nums select-none">
        {formatted}
      </span>
      <button
        type="button"
        aria-label={`Increase ${label}`}
        disabled={value >= max}
        onClick={() => onChange(clamp(value + step))}
        className="focus-ring w-[24px] h-[22px] flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-white/[0.08] disabled:opacity-35 transition-colors cursor-pointer"
        style={{ borderRadius: 'calc(var(--control-radius) - 2px)' }}
      >
        <Plus className="w-3 h-3" />
      </button>
    </div>
  );
}

export function ColorPickerControl({
  value,
  onChange,
}: {
  value: string;
  onChange: (hex: string) => void;
}) {
  const [hexDraft, setHexDraft] = useState(value);

  useEffect(() => {
    setHexDraft(value);
  }, [value]);

  const commitHex = (raw: string) => {
    const cleaned = raw.trim();
    if (/^#[0-9a-fA-F]{6}$/.test(cleaned)) {
      onChange(cleaned.toLowerCase());
    } else {
      setHexDraft(value);
    }
  };

  return (
    <div className="flex flex-wrap items-center gap-2">
      <div className="flex items-center gap-1.5">
        {ACCENT_SWATCHES.map((sw) => {
          const active = value.toLowerCase() === sw.value.toLowerCase();
          return (
            <button
              key={sw.value}
              type="button"
              title={sw.name}
              aria-label={`Accent color ${sw.name}`}
              onClick={() => onChange(sw.value)}
              className="focus-ring relative w-[20px] h-[20px] rounded-full cursor-pointer transition-transform duration-150 hover:scale-110"
              style={{
                backgroundColor: sw.value,
                boxShadow: active ? `0 0 0 2px #28282a, 0 0 0 3.5px ${sw.value}` : 'inset 0 0 0 1px rgba(255,255,255,0.2)',
              }}
            >
              {active && <Check className="w-2.5 h-2.5 text-white mx-auto stroke-[3]" />}
            </button>
          );
        })}
      </div>
      <div
        className="flex items-center gap-1.5 bg-[#1c1c1e] border border-[var(--control-border)] px-2 py-[3px]"
        style={{ borderRadius: 'var(--control-radius)' }}
      >
        <input
          type="color"
          aria-label="Custom accent color picker"
          value={/^#[0-9a-fA-F]{6}$/.test(value) ? value : '#0078d4'}
          onChange={(e) => onChange(e.target.value)}
          className="w-4 h-4 rounded-sm bg-transparent border-0 cursor-pointer p-0"
        />
        <input
          type="text"
          aria-label="Custom accent color hex"
          value={hexDraft}
          onChange={(e) => {
            setHexDraft(e.target.value);
            if (/^#[0-9a-fA-F]{6}$/.test(e.target.value.trim())) {
              onChange(e.target.value.trim().toLowerCase());
            }
          }}
          onBlur={() => commitHex(hexDraft)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') commitHex(hexDraft);
          }}
          className="w-[62px] bg-transparent text-[11.5px] font-mono-tabular text-[var(--text-primary)] outline-none"
        />
      </div>
    </div>
  );
}

export function ActionButton({
  children,
  onClick,
  variant = 'secondary',
  disabled = false,
  className = '',
  type = 'button',
}: {
  children: React.ReactNode;
  onClick?: () => void;
  variant?: 'primary' | 'secondary' | 'danger';
  disabled?: boolean;
  className?: string;
  type?: 'button' | 'submit';
}) {
  const styles =
    variant === 'primary'
      ? 'text-white border-transparent hover:brightness-110 active:brightness-95'
      : variant === 'danger'
        ? 'bg-[#3a2325] hover:bg-[#49292c] text-[#fca5a5] border-[#f87171]/25'
        : 'bg-[var(--control-bg)] hover:bg-[var(--control-hover)] text-[var(--text-primary)] border-[var(--control-border)]';

  return (
    <button
      type={type}
      disabled={disabled}
      onClick={onClick}
      className={`focus-ring whitespace-nowrap shrink-0 inline-flex items-center justify-center gap-1.5 px-3 py-[5.5px] text-[12px] font-medium border transition-all duration-150 disabled:opacity-45 disabled:cursor-not-allowed cursor-pointer ${styles} ${className}`}
      style={{
        borderRadius: 'var(--control-radius)',
        backgroundColor: variant === 'primary' ? 'var(--accent)' : undefined,
      }}
    >
      {children}
    </button>
  );
}

export function ConfirmModal({
  open,
  title,
  message,
  confirmLabel,
  onConfirm,
  onCancel,
  danger = false,
}: {
  open: boolean;
  title: string;
  message: string;
  confirmLabel: string;
  onConfirm: () => void;
  onCancel: () => void;
  danger?: boolean;
}) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onCancel();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onCancel]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-[100] flex items-center justify-center bg-black/55 backdrop-blur-[2px] p-4"
      onClick={onCancel}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="modal-title"
        onClick={(e) => e.stopPropagation()}
        className="w-full max-w-[380px] bg-[#2a2a2e] border border-white/[0.12] p-5 shadow-[0_24px_64px_rgba(0,0,0,0.65)]"
        style={{ borderRadius: 'var(--card-radius)' }}
      >
        <h3 id="modal-title" className="text-[14.5px] font-semibold text-white">
          {title}
        </h3>
        <p className="text-[12.5px] text-[var(--text-secondary)] mt-2 leading-relaxed">
          {message}
        </p>
        <div className="flex items-center justify-end gap-2 mt-5">
          <ActionButton variant="secondary" onClick={onCancel}>
            Cancel
          </ActionButton>
          <ActionButton variant={danger ? 'danger' : 'primary'} onClick={onConfirm}>
            {confirmLabel}
          </ActionButton>
        </div>
      </div>
    </div>
  );
}
