# KIONOV.timber

**Holzbau und Werkplanung** · Entwicklungsstand 0.1.0

Holzanschlüsse in eigenen Projekten und auf Basis von KIONOV.plan bearbeiten, Bohrungen räumlich prüfen und Teilelisten, Rückfragen und signierte Werkstattpakete ausgeben.

[Arbeitsablauf](#ausprobieren) · [Produktziel](docs/Produkt.md) · [Websitetext](docs/Website.md) · [Arbeitspakete](docs/Arbeitspakete.md) · [Design](docs/Design.md) · [PLAN und Astra](docs/Anbindung.md)

[Früherer Arbeitsplatz mit statischer Darstellung](docs/Arbeitsplatz.png)

## Starten

Benötigt werden ein aktuelles stabiles Rust mit Cargo, ein C-Compiler für das mitgelieferte SQLite und eine grafische Umgebung mit OpenGL. Unter Windows ist eine vollständige MSVC- oder GNU-Werkzeugkette möglich. Unter Linux sind die Entwicklungsdateien der verwendeten X11- oder Wayland-Umgebung nötig.

```sh
git clone https://github.com/KION-OV/timber.git
cd timber
cargo run --locked
```

Der erste Build kann Pakete von crates.io laden. Mit vorhandenem Cargo-Cache lässt sich `--offline` ergänzen. Die Anwendung startet mit einem eigenen leeren Projekt. Die lokale Fachprüfung läuft ohne Server oder weiteres Repository. Die optionale KI-Anbindung und die getrennte Signaturprüfung sind in der [Anleitung zur Werkplanung](docs/Werkplanung.md) beschrieben.

## Ausprobieren

1. Projekt benennen und **Neue Baugruppe** wählen. Unter **Bearbeiten** Teile, Stifte und lokale Bohrungen erfassen oder unter **Austausch** einen Fachstand importieren.
2. Unter **Prüfen** zwischen Einbaulage, Explosion und Schnitt wechseln. Astra kann einen korrigierbaren Prüftext oder eine Bohrung vorschlagen. Unter **Revisionen** einen Vergleichsstand sichern.
3. Über **Ausgabe** Stückliste, Druckbericht oder Prüfstand speichern. Eine Werkstattfassung erfordert die separate Signatur der berechtigten Stelle.
4. Mit **Strg+S** als neue JSON-Datei sichern und über **Öffnen → Fachentwurf** wieder öffnen. Die [Anleitung](docs/Werkplanung.md) erklärt Eingabefelder, Import, Korrekturlauf und Ausgabe.

## Getrenntes Beispiel

Wähle **Öffnen → Campus Lindenhof** oder starte mit `--beispiel`.

1. Öffne H-08 im Beispiel P27. Unter **Einbaulage und Herkunft** stehen Maße, lokale Achsen und der Prüfwert der Einbaulage. Wechsle zwischen Einbaulage, Explosion und Schnitt. Wähle einen Stift im Bild, per Schaltfläche oder über Strg+K und ST-04.
2. Vier Stifte sind im Träger zugeordnet. Im Schlitzblech fehlen die Daten zu allen vier Gegenbohrungen. Lass Astra einen Prüftext vorbereiten. Unter **Rückgabe an PLAN** kannst du ihn bearbeiten, als lokalen Entwurf übernehmen, ansehen und zurücknehmen.
3. Wähle **Neue Blechrevision vorbereiten**, dann **Drei Treffer**. Vergleiche die vier Zeilen und übernimm die Revision. ST-04 bleibt offen. Bereite die nächste Revision vor und ergänze die vierte Bohrung. Mit Achse X bleibt sie widersprüchlich. Mit Achse Y und den Sollmaßen passt sie. Ändere zum Toleranztest bei ST-02 den lokalen X-Wert von 140 auf 138 mm. Bei ±1 mm bleibt die Achse offen, bei ±2 mm passt sie.
4. Übernimm die Korrektur. Der frühere Blechstand bleibt im Vergleich erhalten. Erstelle den Prüftext neu. Bei vier Treffern kannst du mit Namen und Prüfvermerk einen Testauszug festschreiben. Strg+S sichert den gesamten lokalen Stand einschließlich früherer Revisionen. Die reale Werkstatt bleibt gesperrt.

**Entwicklungsgrenze**

Das Beispiel verwendet synthetische Detailmaße. Die geometrische Prüfung umfasst die vier vorgesehenen Stifte am Träger und am Blech. Statik, Randabstände, Schlitzbearbeitung und Fertigungsdaten benötigen eigene Nachweise. [Datenvertrag und Grenzen](docs/Anbindung.md)

Das Beispiel verwendet lokale Regeln. In eigenen Projekten kann zusätzlich ein lokales Modell konfiguriert werden.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Geometrie für die Anschlussplanung“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

- **Strg+K** sucht Bereiche und Bauteile. Pfeiltasten wechseln den Treffer. Eingabe öffnet ihn, Esc führt zurück.
- **Strg+S** schreibt den Entwurf in eine neue JSON-Datei. Ein bestehender Dateiname wird abgewiesen. Zum Wiederöffnen zuerst denselben PLAN-Stand laden.
- **Strg+Z** und **Strg+Y** nehmen Änderungen zurück oder wiederholen sie. Im Textfeld gilt die lokale Textbearbeitung.
- **F1** öffnet die Hilfe. Bei schmalem Fenster liegen Auswahl und Astra unter **Details**.

Unter **Austausch** kannst du den persönlichen Auftrag aus PLAN auswählen. Die tatsächlichen Zeichenobjekte liefern die Modellgrundlage. Ergänze fehlende Fachangaben unter **Bearbeiten**.

## Entwickeln und prüfen

```sh
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
cargo run --locked -- --check
cargo run --locked -- --check "Projekt.kplan"
cargo run --locked -- --check "Entwurf.json"
cargo run --locked -- --capture Sichtprobe.png --size 1440x900
cargo run --locked -- --grat
```

`--check` gibt lokal eine JSON-Zusammenfassung aus. Bei echten Projekten kann sie Projektangaben enthalten. Für Screenshots einen freien Dateinamen wählen. `--grat` zeigt den App-Rahmen ohne zweite Wortmarke. Eine Integration in die Systemleiste wird dadurch nicht simuliert.

Die [Entwicklungsanleitung](docs/Entwicklung.md) beschreibt die Codebereiche, den optionalen Windows-Build und die Testdaten. [Design.html](docs/Design.html) nach dem Klonen direkt im Browser öffnen. Die Galerie enthält den früheren Arbeitsplatz und 2 Entwurfsansichten. Die Anzeige auf GitHub funktioniert über [Design.md](docs/Design.md).

Internes KIONOV-Projekt. Die mitgelieferten Schriften und Symbole behalten ihre jeweiligen [Lizenzhinweise](assets/).
