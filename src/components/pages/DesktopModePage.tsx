import { RotateCcw } from 'lucide-react';
import {
  ActionButton,
  DropdownSelect,
  SectionHeading,
  SegmentedControl,
  SettingRow,
  SettingsCard,
  SliderControl,
  ToggleSwitch,
} from '../Controls';
import type { PageProps } from './GeneralPage';
import type { DisplayMode, ScreenCorner, TargetMonitor } from '../../types/settings';

const CORNER_OPTIONS: { value: ScreenCorner; label: string }[] = [
  { value: 'top-left', label: 'Top left' },
  { value: 'top-right', label: 'Top right' },
  { value: 'bottom-left', label: 'Bottom left' },
  { value: 'bottom-right', label: 'Bottom right' },
];

const MONITOR_OPTIONS: { value: TargetMonitor; label: string; sublabel: string }[] = [
  { value: 'primary', label: 'Primary display', sublabel: 'Main monitor configured in Windows' },
  { value: 'secondary', label: 'Secondary display', sublabel: 'Extend to second monitor when attached' },
  { value: 'active', label: 'Follow active window', sublabel: 'Move with current focused monitor' },
];

export function DesktopModePage({ settings, update, highlightedId, notify }: PageProps) {
  const compact = settings.density === 'compact';

  return (
    <div>
      <SectionHeading title="Placement" />
      <SettingsCard>
        <SettingRow
          id="dm-preview"
          highlighted={highlightedId === 'dm-preview'}
          compact={compact}
          label="Show desktop widget preview"
          description="Render the live SalahDesk prayer widget on the right side of this workspace on wide screens."
        >
          <ToggleSwitch
            label="Show desktop widget preview"
            checked={settings.showWidgetPreview}
            onChange={(v) => update('showWidgetPreview', v)}
          />
        </SettingRow>
        <SettingRow
          id="dm-mode"
          highlighted={highlightedId === 'dm-mode'}
          compact={compact}
          label="Display mode"
          description="Choose how the prayer widget integrates with the Windows desktop."
        >
          <SegmentedControl<DisplayMode>
            label="Display mode"
            value={settings.displayMode}
            onChange={(v) => update('displayMode', v)}
            options={[
              { value: 'floating', label: 'Floating' },
              { value: 'pinned', label: 'Pinned' },
              { value: 'ticker', label: 'Ticker' },
              { value: 'tray', label: 'Tray only' },
            ]}
          />
        </SettingRow>
        <SettingRow
          id="dm-corner"
          highlighted={highlightedId === 'dm-corner'}
          compact={compact}
          label="Screen anchor corner"
          description="Default corner where the prayer widget rests when reset or resized."
        >
          <DropdownSelect
            label="Screen anchor corner"
            value={settings.screenCorner}
            options={CORNER_OPTIONS}
            minWidthClass="min-w-[148px]"
            onChange={(v) => {
              update('screenCorner', v);
              update('widgetCustomPos', null);
            }}
          />
        </SettingRow>
        <SettingRow
          id="dm-monitor"
          highlighted={highlightedId === 'dm-monitor'}
          compact={compact}
          label="Target monitor"
          description="Choose which display hosts the desktop widget."
        >
          <DropdownSelect
            label="Target monitor"
            value={settings.targetMonitor}
            options={MONITOR_OPTIONS}
            onChange={(v) => update('targetMonitor', v)}
          />
        </SettingRow>
        <SettingRow
          id="dm-margin"
          highlighted={highlightedId === 'dm-margin'}
          compact={compact}
          label="Edge margin offset"
          description="Distance kept between the widget frame and the screen edges."
        >
          <SliderControl
            label="Edge margin offset"
            value={settings.edgeMarginPx}
            min={8}
            max={64}
            step={2}
            unit="px"
            onChange={(v) => {
              update('edgeMarginPx', v);
              update('widgetCustomPos', null);
            }}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Window Behavior" />
      <SettingsCard>
        <SettingRow
          id="dm-top"
          highlighted={highlightedId === 'dm-top'}
          compact={compact}
          label="Always on top"
          description="Keep the floating widget above standard application windows."
        >
          <ToggleSwitch
            label="Always on top"
            checked={settings.alwaysOnTop}
            onChange={(v) => update('alwaysOnTop', v)}
          />
        </SettingRow>
        <SettingRow
          id="dm-click-through"
          highlighted={highlightedId === 'dm-click-through'}
          compact={compact}
          label="Click-through mode"
          description="Let mouse clicks pass straight through the widget to windows beneath it."
        >
          <ToggleSwitch
            label="Click-through mode"
            checked={settings.clickThrough}
            onChange={(v) => update('clickThrough', v)}
          />
        </SettingRow>
        <SettingRow
          id="dm-snap"
          highlighted={highlightedId === 'dm-snap'}
          compact={compact}
          label="Snap to screen edges"
          description="Magnetically align the widget when dragged near a window or monitor edge."
        >
          <ToggleSwitch
            label="Snap to screen edges"
            checked={settings.snapToEdges}
            onChange={(v) => update('snapToEdges', v)}
          />
        </SettingRow>
        <SettingRow
          id="dm-lock"
          highlighted={highlightedId === 'dm-lock'}
          compact={compact}
          label="Lock widget position"
          description="Prevent accidental dragging while interacting with nearby windows."
        >
          <ToggleSwitch
            label="Lock widget position"
            checked={settings.lockPosition}
            onChange={(v) => update('lockPosition', v)}
          />
        </SettingRow>
        <SettingRow
          compact={compact}
          label="Reset custom position"
          description="Snap the widget back to the selected anchor corner and margin."
        >
          <ActionButton
            onClick={() => {
              update('widgetCustomPos', null);
              notify('Widget position reset to anchor corner');
            }}
          >
            <RotateCcw className="w-3.5 h-3.5" />
            Reset position
          </ActionButton>
        </SettingRow>
      </SettingsCard>
    </div>
  );
}
