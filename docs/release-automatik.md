# Automatischer Alpha-Release

Jeder Push auf `main` startet den Workflow **Alpha Release**
(`.github/workflows/alpha.yml`). Ein eigener Dispatch ist nur für den ersten
Lauf oder eine Wiederholung nötig.

## Ablauf

1. Der Workflow liest `VERSION`.
2. Ist der Tag `v<VERSION>` schon vorhanden, erhöht
   `scripts/next_alpha.py` auf die nächste Alpha: `0.k` → `0.l`, `0.z` → `1.a`.
3. Er schreibt `VERSION`, die Tauri-Kompatibilitätsdateien und
   `web/js/version.js`, committet als Meralchen und schiebt den Commit auf
   `main`. Der Commit beginnt mit `Alpha v`; der Workflow überspringt ihn, damit
   keine Endlosschleife entsteht.
4. Er baut die native Windows-App ohne und mit Konsole.
5. Er erstellt das Release mit beiden EXEs, dem Handbuch und den Bildern der
   Objekttabelle und Kanalansicht.
6. Er stößt den Workflow **Web-App** an.

## Voraussetzungen

- Der Workflow braucht `contents: write` und `actions: write`.
- Die Version kommt immer aus `VERSION` im Repository, nicht aus einem
  Quellpaket.
- Ein Release-Tag wird nur einmal vergeben. Für eine Wiederholung muss der
  fehlgeschlagene Lauf mit **Re-run failed jobs** wiederholt werden; der
  Versionsschritt erkennt den vorhandenen Tag und ändert die Version nicht.
