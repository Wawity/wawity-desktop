export function followSavedUiStyle() {
  const apply = () => {
    let style = 'wawity';
    try {
      const raw = localStorage.getItem('wawity_settings');
      if (raw) style = (JSON.parse(raw) as { ui_style?: string }).ui_style ?? 'wawity';
    } catch {}
    const root = document.documentElement;
    root.classList.add('win-popup');
    root.classList.toggle('theme-material', style === 'material');
    root.classList.toggle('theme-developer', style === 'developer');
  };
  apply();
  window.addEventListener('storage', (e) => {
    if (e.key === null || e.key === 'wawity_settings') apply();
  });
}
