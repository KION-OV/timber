# KIONOV.timber

**Holzbau und Werkplanung** · Entwicklungsstand 0.1.0

Den Anschluss H-08 in Einbaulage, Explosion und Schnitt prüfen, Blechrevisionen vergleichen und eine Rückfrage vorbereiten.

[Arbeitsablauf](#ausprobieren) · [Produktziel](docs/Produkt.md) · [Websitetext](docs/Website.md) · [Arbeitspakete](docs/Arbeitspakete.md) · [Design](docs/Design.md) · [PLAN und Astra](docs/Anbindung.md)

[Früherer Arbeitsplatz mit statischer Darstellung](docs/Arbeitsplatz.png)

## Starten

Benötigt werden ein aktuelles stabiles Rust mit Cargo, ein C-Compiler für das mitgelieferte SQLite und eine grafische Umgebung mit OpenGL. Unter Windows ist eine vollständige MSVC- oder GNU-Werkzeugkette möglich. Unter Linux sind die Entwicklungsdateien der verwendeten X11- oder Wayland-Umgebung nötig.

```sh
git clone https://github.com/KION-OV/timber.git
cd timber
cargo run --locked
```

Der erste Build kann Pakete von crates.io laden. Mit vorhandenem Cargo-Cache lässt sich `--offline` ergänzen. Das Programm startet direkt mit Beispieldaten. Ein weiterer Checkout, ein Server und ein API-Schlüssel sind für diesen Stand entbehrlich.

## Ausprobieren

1. Öffne H-08 im Beispiel P27. Unter **Einbaulage und Herkunft** stehen Maße, lokale Achsen und der Prüfwert der Einbaulage. Wechsle zwischen Einbaulage, Explosion und Schnitt. Wähle einen Stift im Bild, per Schaltfläche oder über Strg+K und ST-04.
2. Vier Stifte sind im Träger zugeordnet. Im Schlitzblech fehlen die Daten zu allen vier Gegenbohrungen. Lass Astra einen Prüftext vorbereiten. Unter **Rückgabe an PLAN** kannst du ihn bearbeiten, als lokalen Entwurf übernehmen, ansehen und zurücknehmen.
3. Wähle **Neue Blechrevision vorbereiten**, dann **Drei Treffer**. Vergleiche die vier Zeilen und übernimm die Revision. ST-04 bleibt offen. Bereite die nächste Revision vor und ergänze die vierte Bohrung. Mit Achse X bleibt sie widersprüchlich. Mit Achse Y und den Sollmaßen passt sie. Ändere zum Toleranztest bei ST-02 den lokalen X-Wert von 140 auf 138 mm. Bei ±1 mm bleibt die Achse offen, bei ±2 mm passt sie.
4. Übernimm die Korrektur. Der frühere Blechstand bleibt im Vergleich erhalten. Erstelle den Prüftext neu. Bei vier Treffern kannst du mit Namen und Prüfvermerk einen Testauszug festschreiben. Strg+S sichert den gesamten lokalen Stand einschließlich früherer Revisionen. Die reale Werkstatt bleibt gesperrt.

**Entwicklungsgrenze**

Der Pilot verwendet synthetische Detailmaße. Die geometrische Prüfung umfasst die vier vorgesehenen Stifte am Träger und am Blech. Statik, Randabstände, Schlitzbearbeitung und Fertigungsdaten benötigen eigene Nachweise. [Datenvertrag und Grenzen](docs/Anbindung.md)

Astra verwendet hier lokale Regeln. Vorschläge lassen sich prüfen, übernehmen und zurücknehmen. Ein KI-Dienst ist noch nicht angebunden. Der [Produktentwurf](docs/Produkt.md) beschreibt den geplanten Ausbau.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Geometrie für die Anschlussplanung“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

- **Strg+K** sucht Bereiche und Bauteile. Pfeiltasten wechseln den Treffer. Eingabe öffnet ihn, Esc führt zurück.
- **Strg+S** schreibt den Entwurf in eine neue JSON-Datei. Ein bestehender Dateiname wird abgewiesen. Zum Wiederöffnen zuerst denselben PLAN-Stand laden.
- **Strg+Z** und **Strg+Y** nehmen Änderungen zurück oder wiederholen sie. Im Textfeld gilt die lokale Textbearbeitung.
- **F1** öffnet die Hilfe. Bei schmalem Fenster liegen Auswahl und Astra unter **Details**.

Beispieldaten und reale Projekte bleiben getrennt. Der Import erschließt die gespeicherten Zeichenobjekte. Er liefert noch keine vollständige semantische Übergabe zwischen den Programmen.

## Entwickeln und prüfen

```sh
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
cargo run --locked -- --check
cargo run --locked -- --check "Projekt.kplan"
cargo run --locked -- --capture Sichtprobe.png --size 1440x900
cargo run --locked -- --grat
```

`--check` gibt lokal eine JSON-Zusammenfassung aus. Bei echten Projekten kann sie Projektangaben enthalten. Für Screenshots einen freien Dateinamen wählen. `--grat` zeigt den App-Rahmen ohne zweite Wortmarke. Eine Integration in die Systemleiste wird dadurch nicht simuliert.

Die [Entwicklungsanleitung](docs/Entwicklung.md) beschreibt die Codebereiche, den optionalen Windows-Build und die Testdaten. [Design.html](docs/Design.html) nach dem Klonen direkt im Browser öffnen. Die Galerie enthält den früheren Arbeitsplatz und 2 Entwurfsansichten. Die Anzeige auf GitHub funktioniert über [Design.md](docs/Design.md).

Internes KIONOV-Projekt. Die mitgelieferten Schriften und Symbole behalten ihre jeweiligen [Lizenzhinweise](assets/).
