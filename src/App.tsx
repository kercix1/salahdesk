import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { AppWindow } from 'lucide-react';
import { NAV_ITEMS } from './data/navigation';
import {
  DEFAULT_SETTINGS,
  type PageId,
  type SalahDeskSettings,
} from './types/settings';
import { calculatePrayerSchedule } from './utils/prayerTimes';
import { TitleBar } from './components/TitleBar';
import { Sidebar } from './components/Sidebar';
import { PrayerWidgetPreview } from './components/PrayerWidgetPreview';
import { ActionButton, ConfirmModal } from './components/Controls';
import { GeneralPage } from './components/pages/GeneralPage';
import { PrayerTimesPage } from './components/pages/PrayerTimesPage';
import { AppearancePage } from './components/pages/AppearancePage';
import { LocationPage } from './components/pages/LocationPage';
import { DesktopModePage } from './components/pages/DesktopModePage';
import { NotificationsPage } from './components/pages/NotificationsPage';
import { AdvancedPage } from './components/pages/AdvancedPage';

const STORAGE_KEY = 'salahdesk.settings.v1';

function loadSettings(): SalahDeskSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_SETTINGS;
    const parsed = JSON.parse(raw);
    return {
      ...DEFAULT_SETTINGS,
      ...parsed,
      prayerOffsets: {
        ...DEFAULT_SETTINGS.prayerOffsets,
        ...(parsed?.prayerOffsets ?? {}),
      },
      prayerAlerts: {
        ...DEFAULT_SETTINGS.prayerAlerts,
        ...(parsed?.prayerAlerts ?? {}),
      },
    };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

function hexToRgba(hex: string, alpha: number): string {
  const clean = /^#[0-9a-fA-F]{6}$/.test(hex) ? hex : '#0078d4';
  const r = parseInt(clean.slice(1, 3), 16);
  const g = parseInt(clean.slice(3, 5), 16);
  const b = parseInt(clean.slice(5, 7), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

export default function App() {
  const [settings, setSettings] = useState<SalahDeskSettings>(loadSettings);
  const [history, setHistory] = useState<PageId[]>(['general']);
  const [historyIndex, setHistoryIndex] = useState(0);
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [searchQuery, setSearchQuery] = useState('');
  const [highlightedId, setHighlightedId] = useState<string | null>(null);
  const [maximized, setMaximized] = useState(true);
  const [windowState, setWindowState] = useState<'open' | 'minimized' | 'closed'>('open');
  const [resetModalOpen, setResetModalOpen] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [now, setNow] = useState(() => new Date());

  const searchInputRef = useRef<HTMLInputElement>(null);
  const scrollPaneRef = useRef<HTMLDivElement>(null);
  const toastTimerRef = useRef<number | null>(null);
  const highlightTimerRef = useRef<number | null>(null);

  const activePage = history[historyIndex];
  const activeNav = NAV_ITEMS.find((n) => n.id === activePage) ?? NAV_ITEMS[0];

  const notify = useCallback((message: string) => {
    setToast(message);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2600);
  }, []);

  // Persist every change immediately to localStorage
  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
    } catch {
      // Ignore quota errors
    }
  }, [settings]);

  // Apply CSS custom properties for accent, corners, and backdrop material
  useEffect(() => {
    const root = document.documentElement;
    root.style.setProperty('--accent', settings.accentColor);
    root.style.setProperty('--accent-soft', hexToRgba(settings.accentColor, 0.2));

    if (settings.cornerStyle === 'sharp') {
      root.style.setProperty('--card-radius', '3px');
      root.style.setProperty('--control-radius', '2px');
    } else if (settings.cornerStyle === 'compact') {
      root.style.setProperty('--card-radius', '6px');
      root.style.setProperty('--control-radius', '4px');
    } else {
      root.style.setProperty('--card-radius', '10px');
      root.style.setProperty('--control-radius', '6px');
    }

    if (settings.backdropMaterial === 'solid') {
      root.style.setProperty('--app-bg', '#1c1c1e');
      root.style.setProperty('--sidebar-bg', '#212123');
      root.style.setProperty('--topbar-bg', '#212123');
      root.style.setProperty('--card-bg', '#262629');
    } else if (settings.backdropMaterial === 'acrylic') {
      root.style.setProperty('--app-bg', 'rgba(26, 28, 33, 0.94)');
      root.style.setProperty('--sidebar-bg', 'rgba(32, 34, 40, 0.88)');
      root.style.setProperty('--topbar-bg', 'rgba(32, 34, 40, 0.92)');
      root.style.setProperty('--card-bg', 'rgba(42, 44, 50, 0.78)');
    } else {
      root.style.setProperty('--app-bg', '#1e1e20');
      root.style.setProperty('--sidebar-bg', '#232326');
      root.style.setProperty('--topbar-bg', '#232326');
      root.style.setProperty('--card-bg', '#28282b');
    }
  }, [settings.accentColor, settings.cornerStyle, settings.backdropMaterial]);

  // Live clock tick for countdown accuracy
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(id);
  }, []);

  const schedule = useMemo(() => calculatePrayerSchedule(settings, now), [settings, now]);

  const update = useCallback(
    <K extends keyof SalahDeskSettings>(key: K, value: SalahDeskSettings[K]) => {
      setSettings((prev) => ({ ...prev, [key]: value }));
    },
    []
  );

  const navigateTo = useCallback(
    (page: PageId) => {
      if (page === activePage) return;
      setHistory((prev) => {
        const sliced = prev.slice(0, historyIndex + 1);
        return [...sliced, page];
      });
      setHistoryIndex((prev) => prev + 1);
      scrollPaneRef.current?.scrollTo({ top: 0, behavior: 'auto' });
    },
    [activePage, historyIndex]
  );

  const goBack = useCallback(() => {
    if (historyIndex > 0) {
      setHistoryIndex((i) => i - 1);
      scrollPaneRef.current?.scrollTo({ top: 0, behavior: 'auto' });
    }
  }, [historyIndex]);

  const goForward = useCallback(() => {
    if (historyIndex < history.length - 1) {
      setHistoryIndex((i) => i + 1);
      scrollPaneRef.current?.scrollTo({ top: 0, behavior: 'auto' });
    }
  }, [historyIndex, history.length]);

  const handleSearchResult = useCallback(
    (pageId: PageId, settingId: string) => {
      if (pageId !== activePage) {
        setHistory((prev) => [...prev.slice(0, historyIndex + 1), pageId]);
        setHistoryIndex((i) => i + 1);
      }
      setSearchQuery('');
      setHighlightedId(settingId);
      if (highlightTimerRef.current) window.clearTimeout(highlightTimerRef.current);
      highlightTimerRef.current = window.setTimeout(() => setHighlightedId(null), 1900);

      window.setTimeout(() => {
        const target = document.getElementById(settingId);
        target?.scrollIntoView({ behavior: 'smooth', block: 'center' });
      }, 60);
    },
    [activePage, historyIndex]
  );

  // Global keyboard shortcuts (Ctrl/Cmd+K for search, Alt+Left/Right for history)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        if (!sidebarOpen) setSidebarOpen(true);
        window.setTimeout(() => searchInputRef.current?.focus(), 20);
      } else if (e.altKey && e.key === 'ArrowLeft') {
        e.preventDefault();
        goBack();
      } else if (e.altKey && e.key === 'ArrowRight') {
        e.preventDefault();
        goForward();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [sidebarOpen, goBack, goForward]);

  const handleConfirmReset = () => {
    setSettings(DEFAULT_SETTINGS);
    setResetModalOpen(false);
    notify('All settings restored to factory defaults');
  };

  if (windowState !== 'open') {
    return (
      <div className="h-screen w-screen bg-[#141416] flex flex-col items-center justify-center p-6 text-center select-none">
        <div className="w-[44px] h-[44px] rounded-[10px] flex items-center justify-center mb-4" style={{ backgroundColor: 'var(--accent)' }}>
          <AppWindow className="w-5 h-5 text-white" />
        </div>
        <h2 className="text-[15px] font-semibold text-white">
          {windowState === 'minimized' ? 'SalahDesk Settings minimized' : 'SalahDesk Settings closed'}
        </h2>
        <p className="text-[12.5px] text-[var(--text-secondary)] mt-1.5 max-w-[320px]">
          {windowState === 'minimized'
            ? 'Your preferences remain active in the system tray.'
            : 'All settings are saved locally and will persist on reopen.'}
        </p>
        <div className="mt-5">
          <ActionButton variant="primary" onClick={() => setWindowState('open')}>
            Reopen Settings
          </ActionButton>
        </div>
      </div>
    );
  }

  return (
    <div
      className={`h-screen w-screen bg-[#131315] flex items-center justify-center ${
        maximized ? 'p-0' : 'p-4 sm:p-8'
      }`}
    >
      {/* Native desktop window container */}
      <div
        className={`w-full h-full flex flex-col overflow-hidden bg-[var(--app-bg)] transition-all duration-200 ${
          maximized
            ? 'rounded-none border-0'
            : 'max-w-[1440px] max-h-[900px] border border-white/[0.11] shadow-[0_28px_80px_rgba(0,0,0,0.68)]'
        }`}
        style={{
          borderRadius: maximized
            ? 0
            : settings.dwmRoundedCorners
              ? '10px'
              : '0px',
          backdropFilter: settings.backdropMaterial === 'acrylic' ? 'blur(20px)' : undefined,
        }}
      >
        <TitleBar
          title={activeNav.label}
          sidebarOpen={sidebarOpen}
          onToggleSidebar={() => setSidebarOpen((o) => !o)}
          canGoBack={historyIndex > 0}
          canGoForward={historyIndex < history.length - 1}
          onBack={goBack}
          onForward={goForward}
          maximized={maximized}
          onMinimize={() => setWindowState('minimized')}
          onToggleMaximize={() => setMaximized((m) => !m)}
          onClose={() => setWindowState('closed')}
        />

        <div className="flex-1 min-h-0 flex overflow-hidden relative">
          {sidebarOpen && (
            <Sidebar
              activePage={activePage}
              onSelectPage={navigateTo}
              searchQuery={searchQuery}
              onSearchChange={setSearchQuery}
              onSelectSearchResult={handleSearchResult}
              searchInputRef={searchInputRef}
            />
          )}

          {/* Main canvas wrapper: strictly left-aligned ~665px column preserving large quiet space on the right */}
          <div className="relative flex-1 min-w-0 h-full overflow-hidden">
            <main
              ref={scrollPaneRef}
              className="desktop-scroll w-full h-full overflow-y-auto"
            >
              <div
                className="px-6 sm:px-9 pt-6 pb-14"
                style={{
                  zoom: settings.uiScale / 100,
                }}
              >
                {/* Content column locked to ~665px wide */}
                <div className="w-full max-w-[665px]">
                  <div className="mb-5">
                    <h2 className="text-[20px] font-semibold tracking-[-0.015em] text-[#f5f5f7]">
                      {activeNav.label}
                    </h2>
                    <p className="text-[12.5px] text-[var(--text-secondary)] mt-0.5">
                      {activeNav.description}
                    </p>
                  </div>

                  {activePage === 'general' && (
                    <GeneralPage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                      onRequestReset={() => setResetModalOpen(true)}
                    />
                  )}
                  {activePage === 'prayer-times' && (
                    <PrayerTimesPage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                      schedule={schedule}
                    />
                  )}
                  {activePage === 'appearance' && (
                    <AppearancePage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                    />
                  )}
                  {activePage === 'location' && (
                    <LocationPage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                    />
                  )}
                  {activePage === 'desktop-mode' && (
                    <DesktopModePage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                    />
                  )}
                  {activePage === 'notifications' && (
                    <NotificationsPage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                    />
                  )}
                  {activePage === 'advanced' && (
                    <AdvancedPage
                      settings={settings}
                      update={update}
                      highlightedId={highlightedId}
                      notify={notify}
                      onImportSettings={(next) => setSettings(next)}
                      onRequestReset={() => setResetModalOpen(true)}
                    />
                  )}
                </div>
              </div>
            </main>

            {/* Optional floating Prayer Widget preview bounded to the quiet right-hand area */}
            <div className="hidden xl:block pointer-events-none absolute top-0 bottom-0 right-0 left-[737px]">
              <div className="relative w-full h-full pointer-events-none [&>*]:pointer-events-auto">
                <PrayerWidgetPreview
                  settings={settings}
                  schedule={schedule}
                  onUpdatePosition={(pos) => update('widgetCustomPos', pos)}
                />
              </div>
            </div>
          </div>
        </div>

        {/* Transient bottom toast feedback */}
        {toast && (
          <div
            role="status"
            aria-live="polite"
            className="fixed bottom-5 left-1/2 -translate-x-1/2 z-[90] px-4 py-2 bg-[#2d2d32] border border-white/[0.14] text-[12px] text-white shadow-[0_12px_32px_rgba(0,0,0,0.5)] whitespace-nowrap"
            style={{ borderRadius: 'var(--control-radius)' }}
          >
            {toast}
          </div>
        )}
      </div>

      <ConfirmModal
        open={resetModalOpen}
        title="Restore factory defaults?"
        message="This will reset all SalahDesk settings, prayer offsets, accent colors, and widget placement back to their initial values."
        confirmLabel="Restore defaults"
        danger
        onConfirm={handleConfirmReset}
        onCancel={() => setResetModalOpen(false)}
      />
    </div>
  );
}
