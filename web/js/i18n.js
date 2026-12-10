// Central UI language for the browser app. German stays the default.
(function (global) {
  const STORAGE_KEY = 'analizez-language';

  const DE = {
    'page.title': 'analizez · Fettkugeln messen',
    'page.description': 'analizez misst Fettkugeln und Partikel in Mikroskopbildern. Lokal, ohne Cloud.',
    'lang.label': 'Sprache',
    'brand.subtitle': 'Fettkugeln und Partikel in Mikroskopbildern messen',
    'nav.windows': 'Windows-App ↓',
    'action.exportPng': 'Bild als PNG',
    'action.exportCsv': 'Messwerte als CSV',
    'section.image': 'Bild',
    'drop.title': 'Bild hier ablegen',
    'drop.sub': 'JPEG, PNG oder WebP · Klick zum Auswählen',
    'action.demoImage': 'Beispielbild laden',
    'action.reset': 'Zurücksetzen',
    'section.scale': 'Maßstab',
    'scale.none': 'kein Maßstab',
    'scale.help.none': 'Ohne Maßstab rechnet das Programm in Pixeln. Der Maßstab kommt aus den Bilddetails oder aus einer gezeichneten Strecke.',
    'scale.help.set': '1 Pixel = {value} µm. Alle Längen sind in µm.',
    'scale.umPerPx': 'µm pro Pixel',
    'scale.placeholder': 'z. B. 0,45',
    'scale.placeholder.en': 'e.g. 0.45',
    'action.apply': 'Übernehmen',
    'action.drawScale': 'Maßstab zeichnen',
    'calib.help': 'Zwei Punkte auf einer bekannten Strecke setzen.',
    'calib.length': 'Strecke in µm',
    'calib.lengthPlaceholder': 'z. B. 50',
    'action.setScale': 'Maßstab setzen',
    'action.cancel': 'Abbruch',
    'meta.summary': 'Bilddetails',
    'meta.none': 'Noch kein Bild geladen.',
    'section.detection': 'Erkennung',
    'action.defaults': 'Standard',
    'detection.contrast': 'Kontrast',
    'polarity.auto': 'Automatisch',
    'polarity.dark': 'Dunkle Kügelchen auf hell',
    'polarity.bright': 'Helle Kügelchen auf dunkel',
    'detection.threshold': 'Schwelle',
    'detection.minSize': 'Min. Größe',
    'detection.maxSize': 'Max. Größe',
    'detection.unlimited': 'unbegrenzt',
    'detection.roundness': 'Rundheit min.',
    'detection.split': 'Zusammenklebende Kügelchen trennen',
    'detection.flatten': 'Unruhigen Hintergrund ausgleichen',
    'detection.border': 'Angeschnittene Kügelchen am Rand auslassen',
    'section.view': 'Ansicht',
    'view.mask': 'Schwellenfläche (gelb)',
    'view.cloud': 'Wolkenkarte (blau)',
    'view.ids': 'Nummern anzeigen',
    'view.zoom': 'Zoom',
    'section.app': 'App',
    'app.detected': 'Windows-App erkannt.',
    'app.check': 'Nach Update suchen',
    'app.status': 'Windows-App · prüft automatisch auf Updates.',
    'app.windows': 'Windows-App',
    'update.title': 'Neue Version verfügbar',
    'update.install': 'Jetzt installieren',
    'action.later': 'Später',
    'update.available': 'Version {version} ist verfügbar. Die App startet nach der Installation neu.',
    'update.available.short': 'Version {version} ist verfügbar.',
    'update.latest': 'Du hast die neueste Version.',
    'update.current': 'Auf dem neuesten Stand.',
    'update.searching': 'Suche nach Updates …',
    'update.downloading': 'Die neue Version wird heruntergeladen. Die App schließt sich danach selbst.',
    'update.loading': 'Wird geladen …',
    'stage.noImage': 'Kein Bild',
    'stage.demoName': 'Beispielbild',
    'stage.zoomOut': 'Verkleinern',
    'stage.zoomIn': 'Vergrößern',
    'stage.emptyTitle': 'Mikroskopbild hier ablegen',
    'stage.emptyText': 'Das Programm findet runde Kügelchen, misst sie und zeigt die Wolkenstruktur.',
    'action.pick': 'Bild wählen',
    'action.viewDemo': 'Beispiel ansehen',
    'stage.emptyNote': 'JPEG, PNG oder WebP · bleibt lokal im Browser',
    'stage.start': 'Bild laden, um zu starten.',
    'stage.exampleSuffix': '· Beispiel',
    'legend.area': 'Fläche',
    'legend.droplet': 'Kügelchen',
    'legend.cloud': 'Wolke',
    'metric.count': 'Kügelchen',
    'metric.mean': 'Ø Durchmesser',
    'metric.median': 'Median',
    'metric.coverage': 'Bedeckung',
    'results.histogram': 'Größenverteilung',
    'hist.note': 'n = {n} · Median {median} {unit} · Klasse {class} {unit}',
    'results.cloud': 'Wolkenstruktur',
    'cloud.tag.few': 'zu wenige',
    'cloud.tag.clustered': 'geklumpt',
    'cloud.tag.random': 'zufällig',
    'cloud.tag.uniform': 'gleichmäßig',
    'cloud.groups': 'Gruppen',
    'cloud.largest': 'Größte Gruppe',
    'cloud.spread': 'Streuung 8×8',
    'table.title': 'Messwerte',
    'table.no': 'Nr.',
    'table.diameter': 'Durchmesser',
    'table.area': 'Fläche',
    'table.roundness': 'Rundheit',
    'table.group': 'Gruppe',
    'table.rows': '{n} Zeilen',
    'table.limited': '300 von {n}',
    'table.hint': '≈ bedeutet: Das Kügelchen steckte in einem Klumpen. Der Durchmesser ist geschätzt.',
    'note': 'analizez ist aus dem Fiji-Makro meiner Schwester entstanden. Ein Lichtmikroskop zeigt Fetttröpfchen und Partikel, keine einzelnen Moleküle. „Wolkenstruktur“ heißt hier: wie die Kügelchen gruppiert sind. Alle Berechnungen laufen auf diesem Gerät, die Bilder bleiben lokal.',
    'noscript': 'Dieses Programm braucht JavaScript.',
    'status.invalidScale': 'Bitte einen gültigen Wert für µm pro Pixel eintragen.',
    'status.loading': 'Bild wird geladen …',
    'status.wrongFile': 'Bitte eine Bilddatei wählen: JPEG, PNG oder WebP.',
    'status.unreadableFormat': 'Dieses Format kann der Browser nicht lesen. Bitte JPEG oder PNG verwenden.',
    'status.loaded': 'Bild geladen. Suche Kügelchen …',
    'status.demo': 'Beispielbild mit Wolken. Analyse läuft …',
    'status.noImage': 'Bitte zuerst ein Bild laden.',
    'status.analysisError': 'Das Bild kann nicht gelesen werden.',
    'status.lowContrast': 'Zu wenig Kontrast. Bitte ein anderes Bild oder eine andere Schwelle probieren.',
    'status.noExport': 'Keine Messwerte zum Exportieren.',
    'status.saved': 'Gespeichert: {path}',
    'status.saveError': 'Speichern fehlgeschlagen: {error}',
    'status.needPoints': 'Bitte zuerst zwei Punkte setzen.',
    'status.needLength': 'Bitte eine Länge in µm eintragen.',
    'status.tooShort': 'Die Strecke ist zu kurz. Bitte weiter auseinander klicken.',
    'status.point1': 'Punkt 1 von 2 setzen.',
    'status.point1Set': 'Punkt 1 gesetzt. Jetzt Punkt 2 setzen.',
    'status.distance': 'Strecke: {value} px. Jetzt die Länge in µm eintragen.',
    'status.scaleInstruction': 'Maßstab: zwei Punkte auf einer bekannten Strecke anklicken.',
    'status.polarity.dark': 'dunkle',
    'status.polarity.bright': 'helle',
    'status.analyzing': '{n} Kügelchen · Schwelle {threshold} · {polarity} Objekte · {unit}{split}',
    'status.split': ' · {n} Klumpen getrennt',
    'status.selected': 'Nr. {id} · Ø {diameter} {unit}',
    'status.estimated': ' · geschätzt',
    'status.area': 'Fläche {area} {unit}² · Rundheit {roundness}',
    'status.analysis.empty': 'Keine Werte. Schwelle oder Mindestgröße ändern.',
    'status.cloud.mean': 'Mittlerer Abstand {value} {unit}.',
    'status.cloud.rule': 'R < 0,95 = Wolken, R ≈ 1 = Zufall, R > 1,1 = gleichmäßig.',
    'status.cloud.spread': 'Streuung = Unterschied der Belegung im 8×8-Raster.',
    'status.cloud.clusters': '{groups} Gruppen, größte mit {n} Kügelchen.',
    'status.noDetails': 'Keine Bilddetails gefunden.',
    'status.autoScale': 'aus Text',
    'status.checkScale': 'bitte prüfen',
    'status.magnification': 'Vergrößerung {value}× gefunden. Die Zoomstufe allein reicht nicht für µm. Nötig ist die Pixelgröße oder ein Maßstab im Bild.',
    'status.noScaleCandidate': 'Kein µm/px-Wert in den Details. Bitte Maßstab eintragen oder eine Strecke zeichnen.',
    'status.lowConfidence': 'Die Datei-Auflösung ist oft nur Druckauflösung. Bitte mit einem bekannten Maßstab prüfen.',
    'status.errorFallback': 'Das hat nicht geklappt. Bitte später noch einmal versuchen.',
    'csv.header': 'Nr;X;Y;Durchmesser;Flaeche;Rundheit;Soliditaet;Gruppe;Schaetzung;Einheit',
    'source.manual': 'manuell',
    'source.demoScale': 'Beispiel-Maßstab',
    'source.drawn': 'aus gezeichneter Strecke',
    'source.fromText': 'aus Text',
    'meta.file': 'Datei',
    'meta.size': 'Maße',
    'meta.fileSize': 'Dateigröße',
    'meta.description': 'Beschreibung',
    'meta.camera': 'Kamera',
    'meta.model': 'Modell',
    'meta.software': 'Software',
    'meta.taken': 'Aufgenommen',
    'meta.lens': 'Objektiv',
    'meta.comment': 'Kommentar',
    'meta.copyright': 'Copyright',
    'meta.resolution': 'Auflösung',
    'meta.pixelSize': 'Pixelmaße',
    'meta.pngResolution': 'PNG-Auflösung',
    'meta.imageDetails': 'Bilddetails',
    'meta.pixelSizeTag': 'Pixelgröße',
    'meta.width': 'Breite',
    'meta.height': 'Höhe',
    'meta.channels': 'Kanäle',
    'theme.dark': 'Dunkles Design',
    'theme.light': 'Helles Design'
  };

  const EN = {
    'page.title': 'analizez · Measuring fat droplets',
    'page.description': 'analizez measures fat droplets and particles in microscopy images. Local, no cloud.',
    'lang.label': 'Language',
    'brand.subtitle': 'Measuring fat droplets and particles in microscopy images',
    'nav.windows': 'Windows app ↓',
    'action.exportPng': 'Image as PNG',
    'action.exportCsv': 'Measurements as CSV',
    'section.image': 'Image',
    'drop.title': 'Drop an image here',
    'drop.sub': 'JPEG, PNG or WebP · click to choose',
    'action.demoImage': 'Load demo image',
    'action.reset': 'Reset',
    'section.scale': 'Scale',
    'scale.none': 'no scale',
    'scale.help.none': 'Without a scale the program calculates in pixels. The scale comes from image details or from a drawn line.',
    'scale.help.set': '1 pixel = {value} µm. All lengths are in µm.',
    'scale.umPerPx': 'µm per pixel',
    'scale.placeholder': 'e.g. 0.45',
    'scale.placeholder.en': 'e.g. 0.45',
    'action.apply': 'Apply',
    'action.drawScale': 'Draw scale',
    'calib.help': 'Place two points on a known distance.',
    'calib.length': 'Distance in µm',
    'calib.lengthPlaceholder': 'e.g. 50',
    'action.setScale': 'Set scale',
    'action.cancel': 'Cancel',
    'meta.summary': 'Image details',
    'meta.none': 'No image loaded yet.',
    'section.detection': 'Detection',
    'action.defaults': 'Defaults',
    'detection.contrast': 'Contrast',
    'polarity.auto': 'Automatic',
    'polarity.dark': 'Dark droplets on light',
    'polarity.bright': 'Bright droplets on dark',
    'detection.threshold': 'Threshold',
    'detection.minSize': 'Min. size',
    'detection.maxSize': 'Max. size',
    'detection.unlimited': 'unlimited',
    'detection.roundness': 'Min. roundness',
    'detection.split': 'Separate touching droplets',
    'detection.flatten': 'Correct uneven background',
    'detection.border': 'Skip cut droplets at the edge',
    'section.view': 'View',
    'view.mask': 'Threshold area (yellow)',
    'view.cloud': 'Cloud map (blue)',
    'view.ids': 'Show numbers',
    'view.zoom': 'Zoom',
    'section.app': 'App',
    'app.detected': 'Windows app detected.',
    'app.check': 'Check for updates',
    'app.status': 'Windows app · checks for updates automatically.',
    'app.windows': 'Windows app',
    'update.title': 'New version available',
    'update.install': 'Install now',
    'action.later': 'Later',
    'update.available': 'Version {version} is available. The app restarts after installation.',
    'update.available.short': 'Version {version} is available.',
    'update.latest': 'You have the latest version.',
    'update.current': 'Up to date.',
    'update.searching': 'Checking for updates …',
    'update.downloading': 'The new version is downloading. The app closes afterwards.',
    'update.loading': 'Loading …',
    'stage.noImage': 'No image',
    'stage.demoName': 'Demo image',
    'stage.zoomOut': 'Zoom out',
    'stage.zoomIn': 'Zoom in',
    'stage.emptyTitle': 'Drop a microscopy image here',
    'stage.emptyText': 'The program finds round droplets, measures them and shows the cloud structure.',
    'action.pick': 'Choose image',
    'action.viewDemo': 'View demo',
    'stage.emptyNote': 'JPEG, PNG or WebP · stays local in the browser',
    'stage.start': 'Load an image to start.',
    'stage.exampleSuffix': '· demo',
    'legend.area': 'Area',
    'legend.droplet': 'Droplet',
    'legend.cloud': 'Cloud',
    'metric.count': 'Droplets',
    'metric.mean': 'Mean diameter',
    'metric.median': 'Median',
    'metric.coverage': 'Coverage',
    'results.histogram': 'Size distribution',
    'hist.note': 'n = {n} · median {median} {unit} · class {class} {unit}',
    'results.cloud': 'Cloud structure',
    'cloud.tag.few': 'too few',
    'cloud.tag.clustered': 'clustered',
    'cloud.tag.random': 'random',
    'cloud.tag.uniform': 'uniform',
    'cloud.groups': 'Groups',
    'cloud.largest': 'Largest group',
    'cloud.spread': 'Spread 8×8',
    'table.title': 'Measurements',
    'table.no': 'No.',
    'table.diameter': 'Diameter',
    'table.area': 'Area',
    'table.roundness': 'Roundness',
    'table.group': 'Group',
    'table.rows': '{n} rows',
    'table.limited': '300 of {n}',
    'table.hint': '≈ means: the droplet was part of a cluster. The diameter is estimated.',
    'note': 'analizez grew from my sister’s Fiji macro. A light microscope shows fat droplets and particles, not single molecules. “Cloud structure” here means how the droplets are grouped. All calculations run on this device; the images stay local.',
    'noscript': 'This program needs JavaScript.',
    'status.invalidScale': 'Please enter a valid value for µm per pixel.',
    'status.loading': 'Loading image …',
    'status.wrongFile': 'Please choose an image file: JPEG, PNG or WebP.',
    'status.unreadableFormat': 'The browser cannot read this format. Please use JPEG or PNG.',
    'status.loaded': 'Image loaded. Looking for droplets …',
    'status.demo': 'Demo image with clouds. Analysis is running …',
    'status.noImage': 'Please load an image first.',
    'status.analysisError': 'The image cannot be read.',
    'status.lowContrast': 'Too little contrast. Please try another image or another threshold.',
    'status.noExport': 'No measurements to export.',
    'status.saved': 'Saved: {path}',
    'status.saveError': 'Save failed: {error}',
    'status.needPoints': 'Please place two points first.',
    'status.needLength': 'Please enter a length in µm.',
    'status.tooShort': 'The line is too short. Please click farther apart.',
    'status.point1': 'Place point 1 of 2.',
    'status.point1Set': 'Point 1 is set. Now place point 2.',
    'status.distance': 'Distance: {value} px. Now enter the length in µm.',
    'status.scaleInstruction': 'Scale: click two points on a known distance.',
    'status.polarity.dark': 'dark',
    'status.polarity.bright': 'bright',
    'status.analyzing': '{n} droplets · threshold {threshold} · {polarity} objects · {unit}{split}',
    'status.split': ' · {n} clusters separated',
    'status.selected': 'No. {id} · Ø {diameter} {unit}',
    'status.estimated': ' · estimated',
    'status.area': 'Area {area} {unit}² · roundness {roundness}',
    'status.analysis.empty': 'No values. Change the threshold or minimum size.',
    'status.cloud.mean': 'Mean distance {value} {unit}.',
    'status.cloud.rule': 'R < 0.95 = clustered, R ≈ 1 = random, R > 1.1 = uniform.',
    'status.cloud.spread': 'Spread = difference in coverage in the 8×8 grid.',
    'status.cloud.clusters': '{groups} groups, largest with {n} droplets.',
    'status.noDetails': 'No image details found.',
    'status.autoScale': 'from text',
    'status.checkScale': 'please check',
    'status.magnification': 'Magnification {value}× found. The zoom level alone is not enough for µm. The pixel size or a scale in the image is needed.',
    'status.noScaleCandidate': 'No µm/px value in the details. Please enter a scale or draw a line.',
    'status.lowConfidence': 'File resolution is often only print resolution. Please check with a known scale.',
    'status.errorFallback': 'That did not work. Please try again later.',
    'csv.header': 'No;X;Y;Diameter;Area;Roundness;Solidity;Group;Estimated;Unit',
    'source.manual': 'manual',
    'source.demoScale': 'demo scale',
    'source.drawn': 'drawn line',
    'source.fromText': 'from text',
    'meta.file': 'File',
    'meta.size': 'Size',
    'meta.fileSize': 'File size',
    'meta.description': 'Description',
    'meta.camera': 'Camera',
    'meta.model': 'Model',
    'meta.software': 'Software',
    'meta.taken': 'Taken',
    'meta.lens': 'Lens',
    'meta.comment': 'Comment',
    'meta.copyright': 'Copyright',
    'meta.resolution': 'Resolution',
    'meta.pixelSize': 'Pixel size',
    'meta.pngResolution': 'PNG resolution',
    'meta.imageDetails': 'Image details',
    'meta.pixelSizeTag': 'Pixel size',
    'meta.width': 'Width',
    'meta.height': 'Height',
    'meta.channels': 'Channels',
    'theme.dark': 'Dark theme',
    'theme.light': 'Light theme'
  };

  const DICTS = { de: DE, en: EN };
  const LABELS = {
    de: {},
    en: {
      'Datei': 'File',
      'Maße': 'Size',
      'Dateigröße': 'File size',
      'Beschreibung': 'Description',
      'Kamera': 'Camera',
      'Modell': 'Model',
      'Software': 'Software',
      'Aufgenommen': 'Taken',
      'Objektiv': 'Lens',
      'Kommentar': 'Comment',
      'Copyright': 'Copyright',
      'Auflösung': 'Resolution',
      'Pixelmaße': 'Pixel size',
      'PNG-Auflösung': 'PNG resolution',
      'Bilddetails': 'Image details',
      'Pixelgröße': 'Pixel size',
      'Breite': 'Width',
      'Höhe': 'Height',
      'Kanäle': 'Channels'
    }
  };

  let current = 'de';
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'en' || saved === 'de') current = saved;
  } catch (error) {
    // Storage can be blocked; German remains the default.
  }

  function t(key, vars) {
    let text = DICTS[current][key];
    if (text === undefined) text = DE[key];
    if (text === undefined) return key;
    if (vars) {
      text = text.replace(/\{(\w+)\}/g, (match, name) =>
        Object.prototype.hasOwnProperty.call(vars, name) ? String(vars[name]) : match
      );
    }
    return text;
  }

  function label(text) {
    return (LABELS[current] && LABELS[current][text]) || text;
  }

  function source(text) {
    if (current !== 'en' || !text) return text;
    return String(text)
      .replace(/^Datei-Auflösung:/, 'File resolution:')
      .replace(/^PNG-Auflösung:/, 'PNG resolution:')
      .replace(/^Bilddetails:/, 'Image details:')
      .replace(/ px\/Meter/g, ' px/m')
      .replace(/ px pro Meter/g, ' px per meter')
      .replace(/ px pro cm/g, ' px per cm')
      .replace(/ px pro inch/g, ' px per inch');
  }

  function setText(node, value) {
    if (node && node.textContent !== value) node.textContent = value;
  }

  function apply(root) {
    const scope = root || document;
    document.documentElement.lang = current;
    document.title = t('page.title');
    const description = document.querySelector('meta[name="description"]');
    if (description) description.content = t('page.description');

    scope.querySelectorAll('[data-i18n]').forEach((node) => {
      node.textContent = t(node.dataset.i18n);
    });
    scope.querySelectorAll('[data-i18n-placeholder]').forEach((node) => {
      node.setAttribute('placeholder', t(node.dataset.i18nPlaceholder));
    });
    scope.querySelectorAll('[data-i18n-title]').forEach((node) => {
      node.title = t(node.dataset.i18nTitle);
    });
    scope.querySelectorAll('[data-i18n-aria-label]').forEach((node) => {
      node.setAttribute('aria-label', t(node.dataset.i18nAriaLabel));
    });
    scope.querySelectorAll('[data-i18n-content]').forEach((node) => {
      node.setAttribute('content', t(node.dataset.i18nContent));
    });
    const scaleInput = document.getElementById('scaleInput');
    if (scaleInput) {
      scaleInput.placeholder =
        current === 'en' ? t('scale.placeholder.en') : t('scale.placeholder');
    }
    const calibLength = document.getElementById('calibLength');
    if (calibLength) {
      calibLength.placeholder =
        current === 'en' ? 'e.g. 50' : t('calib.lengthPlaceholder');
    }
    document.querySelectorAll('[data-lang]').forEach((button) => {
      const active = button.dataset.lang === current;
      button.classList.toggle('active', active);
      button.setAttribute('aria-pressed', String(active));
    });
  }

  function setLang(next, save) {
    const chosen = next === 'en' ? 'en' : 'de';
    if (chosen === current) {
      apply();
      return;
    }
    current = chosen;
    if (save !== false) {
      try {
        localStorage.setItem(STORAGE_KEY, current);
      } catch (error) {
        // The switch still works for this page.
      }
    }
    apply();
    window.dispatchEvent(
      new CustomEvent('analizez-language-changed', { detail: { lang: current } })
    );
  }

  document.querySelectorAll('[data-lang]').forEach((button) => {
    button.addEventListener('click', () => setLang(button.dataset.lang));
  });

  apply();

  global.AnalizezI18n = {
    t,
    label,
    source,
    setLang,
    apply,
    get lang() {
      return current;
    }
  };
})(window);
