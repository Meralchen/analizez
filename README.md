<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="web/logo-dark.svg">
    <img src="web/logo-light.svg" alt="analizez" width="96" height="96">
  </picture>
</p>

<h1 align="center">analizez</h1>

<p align="center">Fetttröpfchen in Mikroskopbildern finden, messen und prüfen.</p>

---

## Wofür es gedacht ist

analizez misst Fetttröpfchen und andere helle oder dunkle Partikel in Mikroskopbildern. Das Programm findet die Objekte, misst Durchmesser und Fläche und rechnet mit dem Maßstab in Mikrometer um. Gemessen wird immer auf dem Originalbild.

Entstanden ist es aus dem Fiji-Makro, das für dieselbe Aufgabe geschrieben wurde. Das Makro zeigt Kandidaten und schreibt Tabellen. analizez zählt und misst sie und lässt jede Zahl prüfen.

## Was anders ist als beim Makro

- **Berührende Tröpfchen werden getrennt.** Ein Klumpen ergibt mehrere Messwerte. Ist die Trennstelle unsicher, bleibt bewusst ein Objekt stehen und wird als „berührt Nachbar“ markiert. Lieber ein offenes Objekt als zwei falsche.
- **Ungleichmäßige Beleuchtung wird vorher geehnet.** Die Intensitäten für die Messung bleiben die Originalwerte.
- **Die Schwelle wird vorgeschlagen.** Otsu und Triangle werden berechnet, der wirksame Wert steht im Bericht und lässt sich von Hand verschieben.
- **Jedes Objekt weiß, warum es unsicher ist.** Geteilt, am Rand, zu klein, zu groß, Formgrenze, schwacher Kontrast.
- **Unsichere Objekte werden nicht gezählt.** Sie kommen in die Prüfliste und warten dort auf eine Entscheidung.

## Installation

1. Neueste Version auf der [Release-Seite](https://github.com/Meralchen/analizez/releases/latest) öffnen.
2. `analizez-windows-x86_64.exe` herunterladen und starten. Eine Installation ist nicht nötig, das Programm ist portabel.
3. Windows zeigt beim ersten Start vielleicht einen SmartScreen-Hinweis, weil die Datei nicht signiert ist. Über **Weitere Informationen → Trotzdem ausführen** startet sie.

## In fünf Schritten messen

1. **Bild laden.** Datei ins Fenster ziehen oder ein Beispielbild laden. Das Beispielbild hat eine bekannte Tröpfchenzahl, daran lässt sich die Messung prüfen.
2. **Maßstab prüfen.** Der Maßstab steht oft schon in den Bilddetails. Sonst Mikrometer pro Pixel eintragen oder eine Strecke ins Bild zeichnen. Fehlt der Maßstab, fragt das Programm danach.
3. **Messen.** Die erkannte Fläche wird im Bild eingeblendet. Größe, Rundheit und Trennschärfe lassen sich nachziehen.
4. **Prüfliste durchgehen.** Jedes unsichere Objekt steht mit seinem Grund in der Liste, die unsichersten zuerst. Bestätigen oder aussortieren, mit Zoom auf das Objekt.
5. **Ergebnis lesen und exportieren.** Anzahl, mittlere Größe, Fläche und Anteil stehen groß in der Ergebnisleiste. Details, Verteilung und Bericht liegen darunter.

## Oberfläche

Beim ersten Start führt ein kurzer Durchlauf in vier Schritten vom Bild bis zum Ergebnis. Er lässt sich überspringen und später wiederholen. Der Hilfe-Bereich erklärt alle Begriffe und jede Aufgabe in normaler Sprache. Der Einfach-Modus zeigt nur die Regler, die man wirklich braucht; der Schalter **Alle Parameter** zeigt alles. Nichts wird entfernt, nur versteckt.

## Zahlen, Bericht und Auswertung

- CSV für Excel, echtes Excel, kontrolliertes Bild als PNG und ein PDF-Bericht mit Prüfzahlen, Maßstab, Schwellenwert und den Gründen für jedes offene Objekt.
- **Methoden-Absatz** auf Deutsch und Englisch, direkt aus den Einstellungen der Messung. Kopierbar und als Datei.
- **Reproduzierbarkeits-Protokoll:** alle Einstellungen, Version und Prüfsumme. Beim erneuten Laden zeigt das Programm, ob die Messung übereinstimmt.
- **Verteilung mit Kontrolle:** Histogramm, Median und Perzentile, Vergleich mit einer zweiten Messung samt Effektgröße und Test.
- **Fiji-Abgleich:** Ergebnis-CSV aus Fiji laden und die Zahlen beider Programme nebeneinander sehen.

## Was es bewusst nicht macht

- Es ist kein Medizinprodukt und trifft keine biologische Aussage.
- Es zählt nicht stillschweigend alles. Was unsicher ist, landet in der Prüfliste und nicht in der Statistik.
- Bilder und Entscheidungen bleiben auf dem Rechner. Es gibt keine Cloud, keine Anmeldung und keine Telemetrie.

## Handbuch

Das deutsche Handbuch liegt als PDF am selben Release (`analizez-handbuch.pdf`). Es beschreibt den ersten Start, die Messung, die Prüfliste und die Auswertung mit Bildern.

## Für die Entwicklung

Rust mit egui, kein WebView. Der Kern liegt in `native/core`, die Oberfläche in `native/app`, das ursprüngliche Fiji-Makro unverändert in `legacy/`.

```bash
cargo run --manifest-path native/Cargo.toml -p analizez
cargo test --manifest-path native/Cargo.toml
```

Der Code steht unter der [MIT-Lizenz](LICENSE).
