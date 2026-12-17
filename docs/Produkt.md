# KIONOV.timber · Holzbau und Werkplanung

[Start](../README.md) · [PLAN und Astra](Anbindung.md) · [Ansichten](Design.md) · [Übergabe](../beispiele/uebergabe.json) · [Arbeitspakete](Arbeitspakete.md)

Interner Entwicklungsentwurf · 17.12.2026 · Die Bilder zeigen beabsichtigte Arbeitsschritte mit Beispieldaten.

> Dieses Dokument beschreibt das Produktziel. Den heute ausführbaren Umfang und die Grenzen der Entwicklungsversion zeigt die [Startanleitung](../README.md).

## Ziel und Nutzer

Einen verdeckten Anschluss in Einbaulage und Explosionsansicht prüfen. Jeder vorgesehene Stift braucht eine nachvollziehbare räumliche Zuordnung zu den betroffenen Bauteilen und Bearbeitungen.

Holzbauplanung modelliert die Baugruppe. Arbeitsvorbereitung prüft Bearbeitungen und Teilkennungen. Die Werkstatt erhält ausschließlich freigegebene Fertigungsdaten.

## Entwurfsansicht

![Schematisches Fehlerbeispiel eines zerlegten Holzanschlusses mit Stütze, Träger, Schlitzblech und fehlenden Gegenbohrungen.](Bilder/KIONOV.timber.webp)

## Erste fachlich nutzbare Version

Ein Stützen-Träger-Anschluss mit eingeschlitztem Blech als Referenz. Die grafische Illustration ist bewusst ein Fehlerbeispiel. Die Prüfung arbeitet mit parametrischen Achsen und Volumen, nicht mit den Pixeln des Bildes.

## Daten aus KIONOV.plan

### Übernehmen

Holzbauteile, Achsen, lokale Orientierung, Querschnitte, Bearbeitungsgrenzen, Anschlusslagen und benachbarte Geometrie.

### Fachdaten ergänzen

TIMBER ergänzt Verbindertypen, Detailbearbeitungen, Teilekennungen und Fertigungsstatus.

### Neue PLAN-Revision prüfen

Ändert sich eine Stützenlage, Anschlussbezug und Gegenstücke neu prüfen. Eine freigegebene Stückliste bleibt als historischer Stand eingefroren.

### An PLAN zurückgeben

Baugruppen, Detailverweise, Fehlstellen und vorgeschlagene Bauteiländerungen.

Der Einstieg bindet selectionWithContext an die PLAN-Revision. Die aktive Auswahl (S-03, T-08) ist der Startpunkt der Ansicht. Den inhaltlichen Umfang legt der Fachauftrag fest. Der Quelldatensatz bleibt unverändert. Eine bestätigte Rückgabe erzeugt eine eigene PLAN-Operation.

## Gemeinsame Arbeit mit Astra

> Prüfe vor der Werkplanung, ob die Bohrungen zum Schlitzblech passen.

Astra zerlegt die ausgewählte Baugruppe visuell und lässt jede Stiftachse in der Einbaulage durch Holz und Blech verfolgen. Das Prüfwerkzeug sucht zugehörige Gegenbohrungen und vergleicht die Werte mit dem hinterlegten Projektprofil. Fehlende Daten führen zu einer Rückfrage. Das Anlegen einer Bohrung ist ein eigener, kontrollierter Entwurf.

### Korrektur im laufenden Auftrag

Die Werkplanung liefert ein neues Blech und behält die Stifte bei. Astra wiederholt nur die abhängigen Prüfungen. Eine manuelle Drehung der Explosionsansicht beeinflusst weder das Ergebnis noch die Stückliste.

### Arbeitsstände und Entscheidungsrechte

Baugruppe eingelesen → Bearbeitungen zugeordnet → vollständig, ungeklärt oder geometrisch widersprüchlich → korrigiert → erneut geprüft → Werkplanung freigegeben. Die Darstellung „explodiert“ ändert keine Koordinaten in der Einbaulage.

Auswahl und Vorschau funktionieren auch per Tastatur und ohne Sprachdienst. Astra meldet den Abschluss erst nach Rückgabe des Fachwerkzeugs. Abbruch, Konflikt, Fehler und gesperrte Ausgabe sind getrennte Zustände. Für Rechte, Freigaben, Rücknahme und Modellwechsel gilt der [gemeinsame Vertrag](Anbindung.md).

## Fachobjekte und Schnittstellen

| Objekt | Vorgeschlagene Felder |
|---|---|
| Assembly | id, rev, memberIds, jointFrame, installedTransforms |
| Part | id, material, grainAxis, section, length, geometryRev, mark |
| Machining | id, partId, kind, axis, depth, diameter, localFrame, source |
| Connector | id, size, axis, connectedParts, requiredFeatures |
| FitCheck | connector, member, counterpart, offset, ruleRev, result, evidence |

inspectJoint(assemblyRev, rulesRev) → findingsByConnector, unchecked, partChanges. partsList(snapshot) → Mengen mit Markierung und Teilenummer. VIEW kann den Prüfstand anzeigen. Keine direkte Maschinenansteuerung im Pilot.

## Umsetzungsreihenfolge und Abnahme

### TIMBER-01 · Bauteile zusammenführen

Lokale Koordinaten, Faserorientierung, Geometrie und Einbaulage pro Teil erfassen. Explosionsversatz getrennt speichern.

**Abnahmetest**

Umschalten zwischen drei Ansichten verändert weder Transformationshash noch Länge, Stückzahl oder Prüfergebnis.

### TIMBER-02 · Bohrungen abgleichen

Jede Achse gegen zugehörige Gegenstücke prüfen. Fehlende Bearbeitungsdaten von bestätigten geometrischen Abweichungen trennen.

**Abnahmetest**

H-08 enthält vier Stifte ohne zugeordnete Gegenbohrung im gelieferten Blechmodell. Vier offene Achsen ergeben eine gebündelte Rückfrage. Die Werkstattfreigabe bleibt blockiert.

### TIMBER-03 · Astra und Korrekturlauf

Referenzierte Rückfrage mit Schnitt und Teileliste erzeugen. Neues Blech mit alter Revision vergleichen.

**Abnahmetest**

Drei passende Bohrungen ergeben einen offenen Punkt. Eine vierte Bohrung mit falscher Achse gilt nicht als Treffer. Nur vier passende Zuordnungen schließen diese geometrische Prüfung ab.

### TIMBER-04 · Stückliste und Freigabe

Kennungen und Teilrevisionen in einem Auszug erhalten. Fehlende Freigaben als Sperre ausgeben.

**Abnahmetest**

Ein vollständig zugeordnetes Bohrbild gibt die Fertigung nicht selbst frei. Nach expliziter Prüfung erzeugt die verantwortliche Rolle den bezeichneten Stand.

## Ansichten und Agentenaufträge

Die Bilder sind Zielbilder. Der erste Lieferumfang ist oben abgegrenzt. Auch spätere Funktionen sind hier visualisiert.

### [Explosionsansicht](Bilder/KIONOV.timber.webp)

**Anschluss H-08** · Stütze S-03 · Träger T-08 · Prüfen

> Prüfe vor der Werkplanung, ob die Bohrungen zum Schlitzblech passen.

Ich habe den Anschluss zerlegt. Für vier Stifte fehlen die Gegenbohrungen im Blechmodell. Die Werkstattliste bleibt bis zur Klärung gesperrt.

Nächste Handlung im Entwurf ist „Bohrbild vergleichen“.

### [Bohrbild](Bilder/KIONOV.timber-detail.webp)

**Stift 04** · H-08 · Korrekturlauf C · Offen

> Prüfe das korrigierte Blech und lass die erledigten Punkte im Verlauf.

Ich habe drei passende Gegenbohrungen gefunden. Nur die Achse von Stift 04 ist im neuen Blech noch offen. Die Ausgabe bleibt gesperrt.

Nächste Handlung im Entwurf ist „Achse untersuchen“.

## Pilot und Ausbau

**Im Pilot messen**

Korrekt erkannte unvollständige Verbindungen, unbeabsichtigt geänderte Teile und stabile Nummern bei kleinen Revisionen.

**Grenzen**

Geometrische Passung ist kein statischer Verbindungsnachweis. Der Pilot liefert keine CNC-Befehle und keine automatische Produktionsfreigabe.

**Weitere Entwicklung**

Weitere Verbindungstypen, Elementierung und Abbunddaten erst mit Beispielen aus einer Partnerwerkstatt ergänzen. Maschinenexport je Zielsystem im unabhängigen Simulator und mit freigegebenen Probestücken prüfen.
