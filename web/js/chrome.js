// Theme switch, matching logo and the alpha version badge.
(function () {
  const root = document.documentElement;
  const key = 'analizez-theme';
  const meta = document.getElementById('metaThemeColor');
  const logo = document.getElementById('brandLogo');
  const toggle = document.getElementById('themeToggle');
  const versionTag = document.getElementById('versionTag');
  const version = window.ANALIZEZ_VERSION || '0.a';

  if (versionTag) versionTag.textContent = `Alpha v${version}`;

  const tr = (key) =>
    window.AnalizezI18n ? window.AnalizezI18n.t(key) : key;

  function apply(theme) {
    const dark = theme === 'dark';
    root.dataset.theme = dark ? 'dark' : 'light';
    if (logo) logo.src = dark ? 'logo-dark.svg' : 'logo-light.svg';
    if (meta) meta.content = dark ? '#0e1110' : '#f2f0e9';
    if (toggle) {
      toggle.textContent = dark ? '☀' : '☾';
      toggle.title = dark ? tr('theme.light') : tr('theme.dark');
      toggle.setAttribute('aria-label', toggle.title);
      toggle.setAttribute('aria-pressed', String(dark));
    }
  }

  let saved = null;
  try {
    saved = localStorage.getItem(key);
  } catch (error) {
    // A blocked storage must not stop the app.
  }
  apply(saved === 'dark' ? 'dark' : 'light');

  window.addEventListener('analizez-language-changed', () => {
    apply(root.dataset.theme === 'dark' ? 'dark' : 'light');
  });

  if (toggle) {
    toggle.addEventListener('click', () => {
      const next = root.dataset.theme === 'dark' ? 'light' : 'dark';
      apply(next);
      try {
        localStorage.setItem(key, next);
      } catch (error) {
        // The theme still works for this page.
      }
    });
  }
})();
