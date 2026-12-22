# KIONOV.timber

[PLAN-Modell in 3D öffnen, schneiden und messen](docs/Ansicht3D.md)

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
3. Lege am Teil unter **Aufspannungen und Maschinenlage** den belegten Rüstplan mit Spannzonen und Verfahrgrenzen an. Ergänze für jede Bearbeitung unter **Werkzeug und Zugang erfassen** Werkzeugmaße, Arbeitsphase, Zugang, Mindestabstand, Schrittnummer, Aufspannungskennung und Rückzug. Prüfe die räumlichen Befunde. Über **Ausgabe** Stückliste, Druckbericht oder Prüfstand speichern. Eine Werkstattfassung erfordert die separate Signatur der berechtigten Stelle.
4. Mit **Strg+S** als neue JSON-Datei sichern und über **Öffnen → Fachentwurf** wieder öffnen. Die [Anleitung](docs/Werkplanung.md) erklärt Eingabefelder, Import, Korrekturlauf und Ausgabe.

## Mit Astra arbeiten

Schreibe in der rechten Seitenleiste eine normale Nachricht und drücke Eingabe. Zum Beispiel „Setz das Loch am Riegel einen halben Zentimeter weiter in positiver lokaler X-Richtung.“ Die lokale KI erhält die aktuelle Gruppe, Auswahl und den Gesprächskontext. Bei unklarer Zuordnung antworte im selben Feld. Prüfe die Änderung und ihre Folgen für die Stiftachsen vor der Übernahme. Strg+Z nimmt die Übernahme zurück.

## Getrenntes Beispiel

**Öffnen → Campus Lindenhof** oder `--beispiel` zeigt den synthetischen H-08 mit vier Stiften und lokalen Regeln. Die Anzahl ist nur in diesem Übungsfall festgelegt. Für eigene Baugruppen und das freie Astra-Gespräch mit leerem Projekt starten oder einen eigenen Entwurf öffnen.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Geometrie für die Anschlussplanung“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

- **Strg+K** sucht Bereiche und Bauteile. Pfeiltasten wechseln den Treffer. Eingabe öffnet ihn, Esc führt zurück.
- **Strg+S** schreibt den Entwurf in eine neue JSON-Datei. Ein bestehender Dateiname wird abgewiesen. Zum Wiederöffnen zuerst denselben PLAN-Stand laden.
- **Strg+Z** und **Strg+Y** nehmen Änderungen zurück oder wiederholen sie. Im Textfeld gilt die lokale Textbearbeitung.
- **F1** öffnet die Hilfe. Bei schmalem Fenster liegen Auswahl und Astra unter **Details**.

Unter **Bearbeiten → Wand aus PLAN auswählen** stehen BIM-10-Wände mit Zuschnitt und Öffnungen zur Wahl. Prüfe Werkstoff, Faserrichtung, Dachanschluss und Einbaulage vor der Bestätigung. [Wandzuschnitt bearbeiten](docs/Werkplanung.md#wandzuschnitt-aus-bim-10)

Bei Format 2 übernimmt timber vorhandene Geschosshöhen, Plattenumrisse, Treppenöffnungen und dauerhafte Objektkennungen. Bezugshöhe und eigene Versätze sind getrennt. Unter **Austausch** kannst du den persönlichen Auftrag aus PLAN auswählen. Die tatsächlichen Zeichenobjekte liefern die Modellgrundlage. Ergänze fehlende Fachangaben unter **Bearbeiten**.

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

## Lizenz

Für den [Quellcode von KIONOV.timber](https://github.com/KION-OV/timber) gilt die [GNU Affero General Public License](LICENSE) ausschließlich in Version 3 (`AGPL-3.0-only`). Die [gemeinsame 3D-Engine](https://github.com/KION-OV/ansicht3d) verwendet [dieselbe Lizenz](module/ansicht3d/LICENSE).

Für die mitgelieferten Schriften [Inter](assets/Inter-Lizenz.txt) und [Montserrat](assets/Montserrat-Lizenz.txt) sowie die [Lucide-Symbole](assets/Lucide-Lizenz.txt) gelten die jeweils verlinkten Lizenzen. Weitere Abhängigkeiten behalten ihre eigenen Lizenzen.
