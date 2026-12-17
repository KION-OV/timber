# Werkplanung im Projekt

## Einstieg

Ohne Startparameter öffnet sich ein eigenes, leeres Projekt. Gib ihm einen Namen. **Neue Baugruppe** öffnet die Eingabe für einen Anschluss. Eine Baugruppe enthält die tatsächlich verbauten Einzelteile, Stifte und ihre räumlichen Bezüge. Vergib je Gruppe eine eindeutige Kennung und Revision. Lege den zulässigen Achsabstand in mm bewusst fest. Ein fehlender Wert bleibt offen. Der Wert 0 verlangt deckungsgleiche Achsen bis auf numerische Rundung.

Mit **Strg+S** schreibst du eine neue Entwurfsdatei. Über **Öffnen → Fachentwurf** oder durch Ziehen ins Fenster lädst du ein eigenes Projekt direkt. Für ein PLAN-Projekt zuerst die passende .kplan öffnen. Die Beispielrechnung bleibt getrennt und ist über **Öffnen → Campus Lindenhof** oder `--beispiel` erreichbar.

## Von den Teilen zur Prüfung

1. Lege unter **Bearbeiten** mindestens zwei Teile an. Jedes Teil hat eine Marke, Revision, Materialbezeichnung, Maße und eine Einbaulage. Bei Holz zusätzlich die lokale Faserrichtung angeben. Ein Richtungsvektor braucht keine Normierung.
2. Das lokale Teil reicht von der Ursprungsecke bis Länge, Breite und Höhe. Alle Maße und Koordinaten stehen in mm. Drehungen erfolgen erst um X, dann Y, dann Z der festen Achsen, jeweils in Grad. Die Verschiebung folgt danach. Bestätige die Einbaulage nach der Kontrolle.
3. Erfasse Bohrungen in lokalen Teilkoordinaten mit eigener Kennung und Quelle. Gib je Stift Start und Richtung im gemeinsamen System, Länge, Durchmesser, Typ, Revision und alle durchdrungenen Teile an. Die Auswahl der Teile ist unabhängig von der Reihenfolge der Bohrungen.
4. **Prüfen** stellt Einbaulage, Explosion und das normal zur Stiftachse projizierte Bohrbild dar. Ziehen dreht die räumliche Ansicht. Die Auswahl einer Prüfzeile zeigt die zugehörigen Ein- und Austrittspunkte. Nur die Kamera ändert sich. Der Schnitt ist eine orthogonale Bohrbildprojektion.
5. Die Prüfung schneidet jede Stiftgerade mit dem gedrehten Profilkörper und zieht Schlitze und Ausklinkungen ab. Die Prüfzeile zeigt die verbleibenden Materialabschnitte als Abstände vom Stiftanfang. Ein im Material endender Stift erfordert eine passende Sackbohrung. Jede Bohrung dieses Teils ist ein möglicher Treffer. Gegenläufige Richtungen sind zulässig. Die Prüfung verlangt parallele Achsen, ausreichende Tiefe, gleichen Nenndurchmesser und einen Achsabstand innerhalb der Gruppentoleranz. Der größere radiale Abstand an Eintritt oder Austritt zählt. Numerische Grenzen sind 0,000001 für den Sinus des Winkels und höchstens 0,000001 mm für die Längenvergleiche.
6. Mehrere Treffer, eine doppelt belegte Bohrung oder ein zusätzlich durchdrungenes Teil sperren die Ausgabe. Bei fehlendem Treffer zeigt die Anwendung den nächstliegenden Konflikt. Für parallele Achsen jenseits eines Stiftdurchmessers und außerhalb der Toleranz bleibt die Zuordnung offen. Die Bestätigung des vollständigen Bohrbilds unterscheidet fehlende Daten von einer fehlenden Gegenbohrung.
7. Sichere unter **Revisionen** einen Vergleichsstand vor der Bearbeitung. Nach der Korrektur werden die Befunde neu berechnet. Frühere Stände lassen sich vergleichen und wiederherstellen. Der Entwurf enthält höchstens 40 Vergleichsstände und 16 MiB. Eine Korrektur an der Baugruppe setzt die Prüfperson und Nachweisreferenzen zurück.

## Profile und Bearbeitungen

Unter **Bearbeiten → Teil → Profil, Stirnschnitte und Abträge** ein YZ-Polygon in Umlaufrichtung eingeben. Die letzte Kante schließt automatisch. Zulässig sind auch konkave Umrisse mit bis zu 128 Ecken. Kreuzungen, kollineare Nachbarkanten und Punkte außerhalb des Rohmaßes werden abgewiesen. Eine leere Punktliste verwendet das Rechteck. Die Extrusionsrichtung ist X.

Jede Stirnseite hat einen Grundabtrag in mm und zwei dimensionslose Steigungen. Der Abtrag an einem Punkt beträgt Grundmaß + Y × Steigung Y + Z × Steigung Z. Er wird an der Anfangsseite von X = 0 aus gemessen, an der Endseite rückwärts ab Rohteillänge. Die Restlänge muss an jeder Ecke positiv sein.

Schlitze und Ausklinkungen sind achsparallele rechteckige Abträge in lokalen Koordinaten. Beginn und Abmessungen beschreiben den abzuziehenden Bereich. Die Eingabe muss am Rohteilrand beginnen oder enden und die Profilfläche im Bereich der Abtragsmitte erreichen. Die Drahtansicht zeigt die Abtragsgrenzen in Ocker. Die Schnittprüfung wertet die Materialabschnitte auf der tatsächlichen Achse aus. Eine Durchgangsbohrung kann mehrere Holzabschnitte durchqueren. Eine Sackbohrung beginnt am Materialrand und endet vor dem ersten Austritt. Gegenläufige Ansätze sind zulässig.

Das Verfahren prüft Achsen und Bohrtiefen. Es prüft keine beliebigen gekrümmten CAD-Flächen, Werkzeugkollisionen, statischen Nachweise oder Randabstände. Die Fachplanung prüft diese Punkte eigenständig. Automatische CNC-Befehle sind ausgeschlossen.

## Daten übernehmen und korrigieren

**Austausch** liest eine Fachdatei als Vorschau. Die Struktur entspricht genau der Ausgabe **Fachdaten als JSON speichern**. Ein leeres Projekt ergibt folgende Struktur.

```json
{"name":"","gruppen":[],"nachweis":"","pruefer":""}
```

- Eine Gruppe enthält `id`, `revision`, `toleranz` als Zahl oder null, `teile` und `stifte`.
- Ein Teil enthält `id`, `revision`, `plan_id`, `material`, `holz`, `faser`, `mass`, `ursprung`, `drehung`, `lage_bestaetigt`, `bohrbild_vollstaendig` und `bohrungen`. Vektoren sind Zahlenfelder mit drei Einträgen. Freie Teile tragen `plan_id: null`.
- Ein Stift enthält `id`, `revision`, `typ`, `achse` und `teile` als Liste der Marken. Eine Bohrung enthält `id`, `quelle` und `achse`. Jede Achse enthält `start`, `richtung`, `laenge` und `durchmesser`.

Das optionale Teilfeld `form` enthält `yz` als Liste von Punkten [Y, Z], `anfang` und `ende` als [Grundmaß, Steigung Y, Steigung Z] und `abtrag` als Liste mit `id`, `schlitz` (false für Ausklinkung), `start` und `mass`. Bohrungen können `sack: true` tragen. Ältere Dateien ohne diese Felder behalten die bisherige Rechteck- und Durchgangsgeometrie.

Unter **Austausch** lassen sich auch einzelne Baugruppen im Format `timber.group/1` exportieren und einlesen. Bei gleicher Kennung ist eine neue Revision erforderlich. Verknüpfte PLAN-Teile müssen zum aktuellen Quellstand passen. Vor der Übernahme werden die Befunde verglichen.

Freie Fachdaten werden ohne PLAN-Verweise eingelesen. Für eine Einzelkorrektur das Teil der aktuellen Gruppe separat ausgeben. Die neue Datei braucht dieselbe Marke und denselben PLAN-Bezug sowie eine neue Teilrevision. **Einzelteil als Revisionsvorschau lesen** vergleicht die Zuordnungen vor der Übernahme. Die Stifte bleiben erhalten. Die Übernahme sichert den bisherigen Stand. Kontrolliere anschließend das Bohrbild erneut.

## PLAN

Öffne die .kplan schreibgeschützt. Wähle im Grundriss oder in der Objektliste ein Teil und übernimm es unter **Bearbeiten**. PLAN-Zeichnungsachsen und vorhandene Abmessungen werden von m in mm umgerechnet. Prüfe Bezugsecke, Vorzeichen, Z-Lage, Querschnitt und Orientierung. Material und lokale Bearbeitungen müssen ergänzt werden.

Ein unter **Baustelle → Fachmodule** erteilter persönlicher Auftrag lässt sich unter **Austausch** suchen, ansehen und ausdrücklich verknüpfen. Der gemeinsame Adapter liest das Register schreibgeschützt und prüft das Modul, Projekt, Modell, Revision, Digest und Fokus. Die Auswahl ergänzt fehlende Teile in der aktiven Gruppe. Die Rückgabe ist ein lokaler `timber.check`-Entwurf mit Befunden und offenen Punkten. Kontrolliere den Text und die Vorschau und wähle einen neuen JSON-Pfad. Vor der Ausgabe werden Datei und aktiver Auftrag erneut geprüft. Im persönlichen Verzeichnis neben dem Register merkt sich `timber-ergebnisse.sqlite` die Bindung der Vorgangskennung an den Inhalt. Ein neuer Inhalt erfordert einen neuen Auftrag. Eine lokale Rücknahme holt exportierte Kopien nicht zurück.

Ein fehlender oder zurückgezogener Auftrag sperrt die PLAN-Rückgabe. Lokale Bearbeitung ist weiterhin möglich. Bei einer neuen PLAN-Revision öffne zuerst die neue Datei und lies den früheren Fachentwurf unter **Austausch** zur Neuzuordnung. Die Projektkennung muss übereinstimmen und die referenzierten Objekte müssen noch existieren. Prüfe die Geometrie erneut und bestätige die Lagen. Geänderte Kennungen erfordern eine manuelle Zuordnung.

## Astra

Die lokalen Regeln können einen Prüftext oder eine Durchgangs- oder Sackbohrung entlang einer fehlenden Stiftzuordnung vorschlagen. Kontrolliere Quelle, Maße und Begründung. **In den Entwurf übernehmen** schreibt die Änderung. Rücknahme und Wiederholung laufen über den Verlauf. Eine veränderte Grundlage sperrt die alte Vorschau.

Für KI-Unterstützung ist ein lokal betriebenes, werkzeugfähiges Modell mit OpenAI-kompatibler Chat-Completions-Schnittstelle nötig. Unter **KI auf diesem Rechner** Port, Modellkennung und Anweisung eintragen. Der Programmstart kann die editierbaren Felder mit `KIONOV_ASTRA_PORT` und `KIONOV_ASTRA_MODEL` vorbelegen. Manuelle Änderungen bleiben beim Projektwechsel bestehen. Erst die Schaltfläche startet den Aufruf. Der Modellalias `grat` liefert eine strukturierte JSON-Werkzeugwahl. Andere Modelle verwenden native Werkzeugaufrufe. Das Modell muss genau einen Aufruf von `rueckfrage` oder `bohrung_vorschlagen` liefern. Die Anwendung verwendet curl über HTTP ausschließlich auf 127.0.0.1, ohne Proxy oder Weiterleitungsverfolgung. Sie übergibt die Anweisung und die geordneten Befundarten. Der Modellserver darf keine Anfragen weiterleiten. Projektkennungen, Geometrie und Dateipfade werden nicht automatisch übermittelt. Verwende keine vertraulichen Angaben in der Anweisung. Das Verwerfen einer Antwort beendet ihre Verwendung, ein bereits gestarteter lokaler Aufruf kann bis zum Zeitlimit weiterlaufen. Der Fachcode berechnet die vorgeschlagenen Maße selbst.

## Ausgaben und Berechtigung

Die Prüfliste als CSV enthält Einzelpositionen, Werkstoffe, Teilrevisionen, Koordinaten und Bearbeitungen. HTML erzeugt einen lokal druckbaren Bericht mit Bohrbild und Rückfrage. Beide Ausgaben sind Entwürfe. Der JSON-Prüfbericht enthält zusätzlich die strukturierten Befunde.

Die Werkstattfreigabe verwendet eine getrennte, projektbezogene Signatur. Dieser Mechanismus ist unabhängig vom PLAN-Entwurfsauftrag. Die Organisation verantwortet die Berechtigung der signierenden Stelle und den Zugriffsschutz für die öffentlichen Schlüssel.

1. Alle geometrischen Sperren klären, vollständige Bohrbilder bestätigen, Nachweisreferenzen und Prüfperson angeben. Projekt sichern.
2. **Prüfstand zur Signatur speichern** erzeugt die exakten zu signierenden JSON-Bytes. Darin stehen Projekt, Quellbezug, Zuordnungen und Stückliste. Die berechtigte Stelle prüft den Inhalt und erstellt eine separate binäre SHA-256-Signatur, kompatibel mit OpenSSL dgst. Ein privater Schlüssel wird weder importiert noch in timber gespeichert.
3. Die Administration hinterlegt den öffentlichen PEM-Schlüssel im angezeigten projektbezogenen Pfad unter `C:/Program Files/KIONOV/timber/freigaben` oder `/etc/kionov/timber/freigaben`. Das Verzeichnis und der Prüfer müssen gegen unberechtigte Änderungen geschützt sein. Die Anwendung nutzt `C:/Program Files/Git/usr/bin/openssl.exe` unter Windows oder `/usr/bin/openssl` unter Linux.
4. Signatur auswählen, neuen JSON-Zielpfad angeben, Prüfung bestätigen und **Signatur prüfen und JSON oder CSV ausgeben** wählen. Über einen weiteren freien .csv-Pfad kann die signierte Stückliste separat ausgegeben werden. Für die spätere Prüfung ist das JSON-Paket erforderlich. Nur bei erfolgreicher Prüfung des aktuellen Stands entsteht die neue Datei. Der signierte Originaltext steht in `signedUtf8`, die Signatur in `signatureHex` und die CSV im signierten Feld `partsCsv`. Der Empfänger muss die Signatur vor Verwendung gegen den autorisierten Schlüssel prüfen. Eine Änderung erfordert eine neue Signatur. Das Paket wird weder verschickt noch automatisch publiziert.

Das persönliche Register `.kionov/timber/werkstatt.sqlite` unter LOCALAPPDATA beziehungsweise HOME speichert bei der Ausgabe das signierte Paket und die Prüfsummen der Gruppen-, Teil- und Stiftrevisionen. Wird eine bereits ausgegebene Revision für abweichende Daten verwendet, ist die Ausgabe gesperrt. Ändere die Revision der korrigierten Position und der betroffenen Gruppe. Rückgängig wirkt auf den Entwurf. Frühere Ausgaben bleiben erhalten. Diese Prüfung ist lokal und ersetzt kein organisationsweites, manipulationsgeschütztes Archiv.
