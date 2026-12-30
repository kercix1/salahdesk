import { ChevronLeft, ChevronRight, Copy, Minus, PanelLeft, Square, X } from 'lucide-react';

export function TitleBar({
  title,
  sidebarOpen,
  onToggleSidebar,
  canGoBack,
  canGoForward,
  onBack,
  onForward,
  maximized,
  onMinimize,
  onToggleMaximize,
  onClose,
}: {
  title: string;
  sidebarOpen: boolean;
  onToggleSidebar: () => void;
  canGoBack: boolean;
  canGoForward: boolean;
  onBack: () => void;
  onForward: () => void;
  maximized: boolean;
  onMinimize: () => void;
  onToggleMaximize: () => void;
  onClose: () => void;
}) {
  return (
    <header className="h-[42px] shrink-0 flex items-center justify-between bg-[var(--topbar-bg)] border-b border-white/[0.06] select-none">
      {/* Left chrome controls: sidebar toggle, back, forward, page title */}
      <div className="flex items-center gap-1 pl-2 min-w-0">
        <button
          type="button"
          onClick={onToggleSidebar}
          aria-label={sidebarOpen ? 'Collapse navigation sidebar' : 'Expand navigation sidebar'}
          aria-expanded={sidebarOpen}
          title={sidebarOpen ? 'Hide sidebar' : 'Show sidebar'}
          className="focus-ring w-[32px] h-[28px] flex items-center justify-center rounded-[5px] text-[#c5c5cb] hover:text-white hover:bg-white/[0.07] transition-colors cursor-pointer"
        >
          <PanelLeft className="w-[15px] h-[15px]" />
        </button>

        <div className="flex items-center gap-0.5 ml-0.5">
          <button
            type="button"
            onClick={onBack}
            disabled={!canGoBack}
            aria-label="Navigate back"
            title="Back (Alt+Left)"
            className="focus-ring w-[28px] h-[28px] flex items-center justify-center rounded-[5px] text-[#c5c5cb] hover:text-white hover:bg-white/[0.07] disabled:opacity-30 disabled:hover:bg-transparent disabled:cursor-default transition-colors cursor-pointer"
          >
            <ChevronLeft className="w-[15px] h-[15px]" />
          </button>
          <button
            type="button"
            onClick={onForward}
            disabled={!canGoForward}
            aria-label="Navigate forward"
            title="Forward (Alt+Right)"
            className="focus-ring w-[28px] h-[28px] flex items-center justify-center rounded-[5px] text-[#c5c5cb] hover:text-white hover:bg-white/[0.07] disabled:opacity-30 disabled:hover:bg-transparent disabled:cursor-default transition-colors cursor-pointer"
          >
            <ChevronRight className="w-[15px] h-[15px]" />
          </button>
        </div>

        <h1 className="ml-2.5 text-[13px] font-semibold text-[#f2f2f3] truncate whitespace-nowrap">
          {title}
        </h1>
      </div>

      {/* Right native Windows-style caption buttons */}
      <div className="flex items-center h-full shrink-0">
        <button
          type="button"
          onClick={onMinimize}
          aria-label="Minimize window"
          title="Minimize"
          className="focus-ring h-full w-[46px] flex items-center justify-center text-[#cfcfd4] hover:text-white hover:bg-white/[0.08] transition-colors cursor-pointer"
        >
          <Minus className="w-[13px] h-[13px]" />
        </button>
        <button
          type="button"
          onClick={onToggleMaximize}
          aria-label={maximized ? 'Restore window' : 'Maximize window'}
          title={maximized ? 'Restore' : 'Maximize'}
          className="focus-ring h-full w-[46px] flex items-center justify-center text-[#cfcfd4] hover:text-white hover:bg-white/[0.08] transition-colors cursor-pointer"
        >
          {maximized ? (
            <Copy className="w-[11px] h-[11px] -scale-x-100" />
          ) : (
            <Square className="w-[10.5px] h-[10.5px]" />
          )}
        </button>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close window"
          title="Close"
          className="focus-ring h-full w-[46px] flex items-center justify-center text-[#cfcfd4] hover:text-white hover:bg-[#c42b1c] active:bg-[#a92215] transition-colors cursor-pointer"
        >
          <X className="w-[14px] h-[14px]" />
        </button>
      </div>
    </header>
  );
}
