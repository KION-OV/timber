# KIONOV.plan und Astra in KIONOV.timber

## Im aktuellen Programm

Der lokale Leser öffnet einen gespeicherten Stand im SQLite-Format 2. Die Verbindung ist schreibgeschützt. Header, Schema, Revision und SHA-256-Prüfwerte der Daten werden geprüft. Die Objektverweise müssen mit den Ebenen und den zugehörigen Wänden übereinstimmen. Ein fremdes Format, eine unvollständige Zuordnung oder beschädigte Prüfdaten führen zu einer Fehlermeldung. Der bisher geöffnete Stand bleibt verfügbar.

Je Ebene zeigt die Fachansicht „Geometrie für die Anschlussplanung“. Grundlage sind die übernommenen Zeichenobjekte und die im Projektkopf registrierten Geschossplatten, Bodenaufbauten und Dachplatten. Die Höhen folgen dem PLAN-Datum. Treppenöffnungen betreffen die Platte über dem Antritt. Quelle und lokaler Versatz sind getrennt. Material und Anschlüsse liegen noch nicht vor. Die Anzeige macht keine Annahmen zu unbekannten fachlichen Eigenschaften.

Der Arbeitsentwurf im Format `kionov.fach/1` enthält Modul, Projekt, Revision, Prüfwert und Bearbeitungszustand. Ein anderer Quellstand wird beim Laden abgewiesen. Speichern verwendet einen neuen Namen und prüft das Ergebnis durch Wiederlesen. Die Quelle bleibt unverändert. Zwischenstände sind lokal. Eine Serververbindung ist nicht erforderlich.

## Aktiver PLAN-Auftrag

Die Anwendung nutzt den eingebetteten [Registeradapter](../src/planauftrag.rs). Nach der Auswahl unter **Austausch** prüft sie vor der Verknüpfung und vor der Rückgabe den aktuellen Quellstand und den persönlichen Entwurfsauftrag. Die gewählten Objektkennungen müssen im gelesenen Modell vorkommen. [Anleitung für Projekte, Astra und signierte Ausgaben](Werkplanung.md).

## Beispielübergabe

Die beiden eingecheckten JSON-Dateien enthalten ein synthetisches Modell und die erwartete Übergabe für dieses Modul. Sie sind Entwicklungsbeispiele und keine direkt in PLAN zu öffnenden Projektdateien.

- [Synthetischer Quellstand P27](../beispiele/PLAN-P27.json)
- [Auftrag und erwartetes Ergebnis](../beispiele/uebergabe.json)
- Modulkennung timber im Vertrag kionov.plan-handoff/1
- Fachaktion inspectJoint mit Fokus auf S-03, T-08

### Daten aus PLAN

Holzbauteile, Achsen, lokale Orientierung, Querschnitte, Bearbeitungsgrenzen, Anschlusslagen und benachbarte Geometrie.

### Fachdaten ergänzen

TIMBER ergänzt Verbindertypen, Detailbearbeitungen, Teilekennungen und Fertigungsstatus.

### Bei neuer Revision

Ändert sich eine Stützenlage, Anschlussbezug und Gegenstücke neu prüfen. Eine freigegebene Stückliste bleibt als historischer Stand eingefroren.

### Rückgabe an PLAN

Baugruppen, Detailverweise, Fehlstellen und vorgeschlagene Bauteiländerungen.

## Astra anbinden

1. Für den gewählten Bereich nur zulässige Daten aus dem bestätigten Quellstand lesen. Den Umfang und fehlende Werte sichtbar machen.
2. Einen typisierten Auftrag mit Projekt, Revision, Prüfwert und eindeutiger Vorgangskennung erstellen. Den Auftrag fachlich validieren, bevor ein Werkzeug läuft.
3. Das Werkzeug erzeugt einen Entwurf mit Quellen und Annahmen. Änderungen am Quellstand während des Laufs führen zu einem sichtbaren Konflikt.
4. Betroffene Objekte markieren, die vorgeschlagene Änderung erklären und Korrekturen zulassen. Übernehmen und Rücknahme protokollieren.
5. Nur eine berechtigte Person entscheidet über die Weitergabe. Das Ergebnis muss erneut gegen den Ausgangsstand geprüft werden. Einen identischen Auftrag höchstens einmal anwenden.

In eigenen Projekten verarbeitet [dialog.rs](../src/dialog.rs) die lokal erkannten Absichten aus dem Gespräch. [assistenz.rs](../src/assistenz.rs) trennt lokale Regeln und Modellaufrufe und zeigt die Vorschau vor der Übernahme. Es gibt keine automatische Weitergabe.


## Katalogbeispiel H-08 · TIMBER-01 bis TIMBER-04

Es gelten [Koordination](Koordination.md) und [Schema](plan-handoff-v1.schema.json). Der lokale Einstieg liest den eingebetteten Beispielauftrag. Er prüft S-03 als Stütze und T-08 als Träger im Objektbestand von lindenhof / schule / P27 mit Objektversion 1. Gleichlautende Kennungen in anderen Modellen ergeben keine Zuordnung. Bei echten Dateien stammen Modell-ID und Auftrag aus dem persönlichen Register. Der gemeinsame Adapter bestimmt den Snapshot-Hash. Der interne Digest bleibt beim lokalen Entwurf.

Das synthetische Anschlussmodell arbeitet in ganzen Millimetern mit Z nach oben. Der PLAN-Ursprung in Metern und die Nordrichtung des Beispiels bleiben in der Rückgabe erhalten. Eine vermessene Position des Anschlusses im Gesamtgebäude ist offen. Die drei lokalen Basisvektoren und der Ursprung bilden Punkte in die Einbaulage ab. Die Stütze hat eine senkrechte Faser. Die vier Stifte durchdringen den Träger T-08 und das Blech B-08. Die Verbindung des Blechs zur Stütze ist außerhalb dieser Prüfung. Der Schnitt zeigt die Projektion auf die Blechebene. Die Explosion verschiebt nur die Darstellung.

Die Zuordnung folgt festen Positionen ST-01 bis ST-04. Für die positive Y-Achse prüft das Modul die Richtung, den radialen Abstand in XZ einschließlich Toleranzgrenze, gleichen Nenndurchmesser und ausreichende Durchgangstiefe im Testprofil. Ohne Bohrdaten bleibt die Position offen. Eine neue Blechrevision übernimmt die vorhandenen Stifte und vergleicht alle vier Positionen. Änderungen an Revision oder Toleranz verwerfen den überholten Prüftext. Testauszüge halten Geometrie, Revision, Prüfperson und Prüfwert fest. Je Entwurf gelten maximal 32 frühere Blechstände, 32 Testauszüge und 16 MiB. Alte Entwürfe mit reiner Prüftabelle werden ausdrücklich abgewiesen.

Der lokale Entwurf enthält höchstens eine aktive Rückgabe. Die manuelle JSON-Kopie enthält request und result mit timber.check, unveränderter Einbaulage, Schnittbezug, Ergebnissen, Teileliste und bearbeiteter Rückfrage. Erneutes Kopieren desselben Inhalts ist möglich. Nach der ersten Kopie sperrt der Entwurf abweichende Inhalte für dieselbe operationId. Eine Rücknahme löscht keine externen Kopien. Die Beispieldaten dürfen nicht produktiv übergeben oder freigegeben werden. Der Parameter --check zeigt für P27 eine Vorschau ohne Übernahme.
