import React, { useMemo } from 'react';
import { Search, X } from 'lucide-react';
import { NAV_ITEMS, SEARCHABLE_SETTINGS } from '../data/navigation';
import type { PageId } from '../types/settings';

export function Sidebar({
  activePage,
  onSelectPage,
  searchQuery,
  onSearchChange,
  onSelectSearchResult,
  searchInputRef,
}: {
  activePage: PageId;
  onSelectPage: (page: PageId) => void;
  searchQuery: string;
  onSearchChange: (val: string) => void;
  onSelectSearchResult: (pageId: PageId, settingId: string) => void;
  searchInputRef: React.RefObject<HTMLInputElement | null>;
}) {
  const trimmed = searchQuery.trim().toLowerCase();

  const searchResults = useMemo(() => {
    if (!trimmed) return [];
    return SEARCHABLE_SETTINGS.filter((item) => {
      const pageLabel = NAV_ITEMS.find((n) => n.id === item.pageId)?.label.toLowerCase() ?? '';
      return (
        item.title.toLowerCase().includes(trimmed) ||
        item.section.toLowerCase().includes(trimmed) ||
        item.keywords.toLowerCase().includes(trimmed) ||
        pageLabel.includes(trimmed)
      );
    }).slice(0, 9);
  }, [trimmed]);

  const handleNavKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    e.preventDefault();
    const currentIndex = NAV_ITEMS.findIndex((i) => i.id === activePage);
    if (currentIndex < 0) return;
    const nextIndex =
      e.key === 'ArrowDown'
        ? (currentIndex + 1) % NAV_ITEMS.length
        : (currentIndex - 1 + NAV_ITEMS.length) % NAV_ITEMS.length;
    onSelectPage(NAV_ITEMS[nextIndex].id);
  };

  return (
    <aside
      aria-label="Settings navigation"
      className="w-[252px] shrink-0 h-full bg-[var(--sidebar-bg)] border-r border-white/[0.06] flex flex-col select-none"
    >
      {/* App mark */}
      <div className="px-3.5 pt-3.5 pb-2 flex items-center gap-2.5">
        <div
          className="w-[22px] h-[22px] rounded-[6px] flex items-center justify-center shrink-0"
          style={{ backgroundColor: 'var(--accent)' }}
        >
          <svg
            viewBox="0 0 24 24"
            className="w-3.5 h-3.5 text-white"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
          </svg>
        </div>
        <span className="text-[13px] font-semibold tracking-[-0.01em] text-[#f2f2f3]">
          salahdesk
        </span>
      </div>

      {/* Search settings input */}
      <div className="px-3 pb-3">
        <div
          className="relative flex items-center bg-[#18181a] border border-white/[0.09] focus-within:border-[var(--accent)] transition-colors"
          style={{ borderRadius: 'var(--control-radius)' }}
        >
          <Search className="w-[13.5px] h-[13.5px] text-[#8d8d95] ml-2.5 shrink-0 pointer-events-none" />
          <input
            ref={searchInputRef}
            type="text"
            value={searchQuery}
            onChange={(e) => onSearchChange(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                onSearchChange('');
              } else if (e.key === 'Enter' && searchResults.length > 0) {
                const first = searchResults[0];
                onSelectSearchResult(first.pageId, first.id);
              }
            }}
            placeholder="Search settings"
            aria-label="Search settings"
            className="w-full bg-transparent px-2 py-[6px] text-[12px] text-[var(--text-primary)] placeholder:text-[#7e7e86] outline-none"
          />
          {searchQuery ? (
            <button
              type="button"
              onClick={() => onSearchChange('')}
              aria-label="Clear search"
              className="mr-1.5 p-0.5 rounded text-[#8d8d95] hover:text-white cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          ) : (
            <span className="mr-2 text-[10px] text-[#6d6d75] font-mono-tabular shrink-0 pointer-events-none">
              ⌘K
            </span>
          )}
        </div>
      </div>

      {/* Navigation items or live search results */}
      <div className="desktop-scroll flex-1 overflow-y-auto px-2.5 pb-3">
        {trimmed ? (
          <div>
            <div className="px-2 pb-1.5 text-[11px] font-medium text-[var(--text-muted)]">
              {searchResults.length > 0
                ? `${searchResults.length} matching setting${searchResults.length === 1 ? '' : 's'}`
                : 'No matching settings'}
            </div>
            {searchResults.length > 0 ? (
              <div className="flex flex-col gap-0.5">
                {searchResults.map((res) => {
                  const nav = NAV_ITEMS.find((n) => n.id === res.pageId);
                  if (!nav) return null;
                  const Icon = nav.icon;
                  return (
                    <button
                      key={res.id}
                      type="button"
                      onClick={() => onSelectSearchResult(res.pageId, res.id)}
                      className="focus-ring w-full flex items-center gap-2.5 px-2 py-2 text-left rounded-[6px] hover:bg-white/[0.06] transition-colors cursor-pointer"
                    >
                      <span
                        className="w-[22px] h-[22px] rounded-[5px] flex items-center justify-center shrink-0"
                        style={{ backgroundColor: nav.iconBg }}
                      >
                        <Icon className="w-[12.5px] h-[12.5px] text-white" />
                      </span>
                      <div className="min-w-0 flex-1">
                        <div className="text-[12px] font-medium text-[#f2f2f3] truncate">
                          {res.title}
                        </div>
                        <div className="text-[10.5px] text-[var(--text-secondary)] truncate">
                          {nav.label} · {res.section}
                        </div>
                      </div>
                    </button>
                  );
                })}
              </div>
            ) : (
              <p className="px-2 pt-2 text-[11.5px] text-[var(--text-secondary)] leading-relaxed">
                Try searching for &ldquo;Makkah&rdquo;, &ldquo;accent&rdquo;, &ldquo;Qibla&rdquo;, or &ldquo;adhan&rdquo;.
              </p>
            )}
          </div>
        ) : (
          <nav
            role="tablist"
            aria-orientation="vertical"
            onKeyDown={handleNavKeyDown}
            className="flex flex-col gap-[3px]"
          >
            {NAV_ITEMS.map((item) => {
              const Icon = item.icon;
              const isActive = item.id === activePage;
              return (
                <button
                  key={item.id}
                  type="button"
                  role="tab"
                  aria-selected={isActive}
                  onClick={() => onSelectPage(item.id)}
                  className={`focus-ring w-full flex items-center gap-2.5 px-2.5 py-[7px] text-left transition-colors duration-100 cursor-pointer ${
                    isActive
                      ? 'text-white'
                      : 'text-[#d8d8de] hover:bg-white/[0.055] hover:text-white'
                  }`}
                  style={{
                    borderRadius: 'var(--control-radius)',
                    backgroundColor: isActive ? 'var(--accent)' : 'transparent',
                  }}
                >
                  <span
                    className="w-[22px] h-[22px] rounded-[5px] flex items-center justify-center shrink-0 shadow-[inset_0_0_0_1px_rgba(255,255,255,0.14)]"
                    style={{
                      backgroundColor: isActive ? 'rgba(255,255,255,0.18)' : item.iconBg,
                    }}
                  >
                    <Icon className="w-[13px] h-[13px] text-white stroke-[2]" />
                  </span>
                  <span className="text-[12.5px] font-medium truncate whitespace-nowrap">
                    {item.label}
                  </span>
                </button>
              );
            })}
          </nav>
        )}
      </div>

      {/* Quiet footer caption */}
      <div className="px-4 py-2.5 border-t border-white/[0.05] text-[11px] text-[#7a7a82] flex items-center justify-between">
        <span>Settings</span>
        <span className="font-mono-tabular">v1.0.0</span>
      </div>
    </aside>
  );
}
