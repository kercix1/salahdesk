import {
  ColorPickerControl,
  SectionHeading,
  SegmentedControl,
  SettingRow,
  SettingsCard,
  SliderControl,
  ToggleSwitch,
} from '../Controls';
import type { PageProps } from './GeneralPage';
import type { BackdropMaterial, CornerStyle, DensityMode } from '../../types/settings';

export function AppearancePage({ settings, update, highlightedId }: PageProps) {
  const compact = settings.density === 'compact';

  return (
    <div>
      <SectionHeading title="Theme & Material" />
      <SettingsCard>
        <SettingRow
          id="app-accent"
          highlighted={highlightedId === 'app-accent'}
          compact={compact}
          alignTop
          label="Accent color"
          description="Highlight color for the active navigation item, toggles, sliders, and widget countdown."
        >
          <ColorPickerControl
            value={settings.accentColor}
            onChange={(hex) => update('accentColor', hex)}
          />
        </SettingRow>
        <SettingRow
          id="app-material"
          highlighted={highlightedId === 'app-material'}
          compact={compact}
          label="Window material"
          description="Backdrop surface treatment simulating DWM Mica, Acrylic, or solid charcoal."
        >
          <SegmentedControl<BackdropMaterial>
            label="Window material"
            value={settings.backdropMaterial}
            onChange={(v) => update('backdropMaterial', v)}
            options={[
              { value: 'mica', label: 'Mica' },
              { value: 'acrylic', label: 'Acrylic' },
              { value: 'solid', label: 'Solid' },
            ]}
          />
        </SettingRow>
        <SettingRow
          id="app-corners"
          highlighted={highlightedId === 'app-corners'}
          compact={compact}
          label="Corner radius"
          description="Adjust roundness on cards, controls, and active sidebar highlights."
        >
          <SegmentedControl<CornerStyle>
            label="Corner radius"
            value={settings.cornerStyle}
            onChange={(v) => update('cornerStyle', v)}
            options={[
              { value: 'rounded', label: 'Rounded' },
              { value: 'compact', label: 'Compact' },
              { value: 'sharp', label: 'Sharp' },
            ]}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Layout & Typography" />
      <SettingsCard>
        <SettingRow
          id="app-density"
          highlighted={highlightedId === 'app-density'}
          compact={compact}
          label="Interface density"
          description="Choose vertical padding for settings cards and control rows."
        >
          <SegmentedControl<DensityMode>
            label="Interface density"
            value={settings.density}
            onChange={(v) => update('density', v)}
            options={[
              { value: 'comfortable', label: 'Comfortable' },
              { value: 'compact', label: 'Compact' },
            ]}
          />
        </SettingRow>
        <SettingRow
          id="app-ui-scale"
          highlighted={highlightedId === 'app-ui-scale'}
          compact={compact}
          label="Settings text scale"
          description="Scale typography inside the settings pane for high-DPI displays."
        >
          <SliderControl
            label="Settings text scale"
            value={settings.uiScale}
            min={90}
            max={120}
            step={5}
            unit="%"
            onChange={(v) => update('uiScale', v)}
          />
        </SettingRow>
      </SettingsCard>

      <SectionHeading title="Prayer Widget" />
      <SettingsCard>
        <SettingRow
          id="app-widget-opacity"
          highlighted={highlightedId === 'app-widget-opacity'}
          compact={compact}
          label="Widget opacity"
          description="Adjust translucency of the floating desktop prayer widget."
        >
          <SliderControl
            label="Widget opacity"
            value={settings.widgetOpacity}
            min={45}
            max={100}
            step={1}
            unit="%"
            onChange={(v) => update('widgetOpacity', v)}
          />
        </SettingRow>
        <SettingRow
          id="app-widget-scale"
          highlighted={highlightedId === 'app-widget-scale'}
          compact={compact}
          label="Widget text scale"
          description="Resize the desktop prayer widget independently of the settings window."
        >
          <SliderControl
            label="Widget text scale"
            value={settings.widgetTextScale}
            min={85}
            max={120}
            step={5}
            unit="%"
            onChange={(v) => update('widgetTextScale', v)}
          />
        </SettingRow>
        <SettingRow
          id="app-arabic-names"
          highlighted={highlightedId === 'app-arabic-names'}
          compact={compact}
          label="Show Arabic prayer names"
          description="Display Arabic script labels beside English prayer names on the widget."
        >
          <ToggleSwitch
            label="Show Arabic prayer names"
            checked={settings.showArabicNames}
            onChange={(v) => update('showArabicNames', v)}
          />
        </SettingRow>
        <SettingRow
          id="app-sunrise-widget"
          highlighted={highlightedId === 'app-sunrise-widget'}
          compact={compact}
          label="Show Sunrise row on widget"
          description="Include Shuruq / Sunrise between Fajr and Dhuhr on the prayer widget."
        >
          <ToggleSwitch
            label="Show Sunrise row on widget"
            checked={settings.showSunriseOnWidget}
            onChange={(v) => update('showSunriseOnWidget', v)}
          />
        </SettingRow>
      </SettingsCard>
    </div>
  );
}
