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

Die Ebene am Datum beginnt am gespeicherten Offset (ohne Offset bei 0 m). Von dort addiert timber je Stufe die lichte Höhe unten und die Dicke der oberen Decke einschließlich Aufbau. Unterhalb des Datums werden dieselben Schritte abgezogen. Die Objektbasis liegt für Decken an der Unterseite, beim Bodenaufbau auf der Rohdecke und beim Dach an der Oberkante des lichten Raumes. Fenster und Türen verwenden zusätzlich die gespeicherte Brüstungshöhe. Fehlende Höhen bleiben offen. Eine manuelle Ersatzhöhe ist ausdrücklich zu kennzeichnen.

Der Entwurf hält den Quellbezug in `planraum` in Metern fest. Bei gebundenen Teilen ist `ursprung` der Versatz in Projektachsen in mm. Die Einbaulage ist Bezug plus Versatz. Bei freien Teilen ist der Ursprung absolut. Ältere gebundene Teile ohne räumliche Angaben vor der Prüfung neu verknüpfen. Platten werden mit der Dicke entlang der lokalen X-Achse übernommen, das YZ-Profil entspricht dem XY-Umriss. Das Treppenloch gehört zur Platte und zum Aufbau über dem Treppenantritt. Originaltokens werden aus dem Projektregister aufgelöst. Bei fehlendem Register entstehen keine erfundenen Plattenkennungen.

Bei einem Revisionswechsel prüfe die neue Lage und den Anschluss neu. Der lokale Versatz bleibt erhalten. Manuell geänderte Maße werden nicht ungefragt ersetzt. **Maße und Orientierung erneut aus PLAN holen** übernimmt die neue Geometrie einschließlich Plattenprofil. Bestätige erst nach Kontrolle die Lage und das Bohrbild. Die Freigabe erfordert einen neuen geprüften Stand.

Ein unter **Baustelle → Fachmodule** erteilter persönlicher Auftrag lässt sich unter **Austausch** suchen, ansehen und ausdrücklich verknüpfen. Der gemeinsame Adapter liest das Register schreibgeschützt und prüft das Modul, Projekt, Modell, Revision, Digest und Fokus. Die Auswahl ergänzt fehlende Teile in der aktiven Gruppe. Die Rückgabe ist ein lokaler `timber.check`-Entwurf mit Befunden und offenen Punkten. Kontrolliere den Text und die Vorschau und wähle einen neuen JSON-Pfad. Vor der Ausgabe werden Datei und aktiver Auftrag erneut geprüft. Im persönlichen Verzeichnis neben dem Register merkt sich `timber-ergebnisse.sqlite` die Bindung der Vorgangskennung an den Inhalt. Ein neuer Inhalt erfordert einen neuen Auftrag. Eine lokale Rücknahme holt exportierte Kopien nicht zurück.

Ein fehlender oder zurückgezogener Auftrag sperrt die PLAN-Rückgabe. Lokale Bearbeitung ist weiterhin möglich. Bei einer neuen PLAN-Revision öffne zuerst die neue Datei und lies den früheren Fachentwurf unter **Austausch** zur Neuzuordnung. Die Projektkennung muss übereinstimmen und die referenzierten Objekte müssen noch existieren. Prüfe die Geometrie erneut und bestätige die Lagen. Geänderte Kennungen erfordern eine manuelle Zuordnung.

## Astra

Die lokalen Regeln können einen Prüftext oder eine Durchgangs- oder Sackbohrung entlang einer fehlenden Stiftzuordnung vorschlagen. Kontrolliere Quelle, Maße und Begründung. **In den Entwurf übernehmen** schreibt die Änderung. Rücknahme und Wiederholung laufen über den Verlauf. Eine veränderte Grundlage sperrt die alte Vorschau.

Schreibe direkt ins Astra-Feld und drücke Eingabe. Das Gespräch verwendet das lokale Modell und den Kontext der aktiven Gruppe. Die Auswahl, Stift- und Lochdaten, aktuelle Befunde und die letzten acht Gesprächsbeiträge helfen bei der Zuordnung. Antworte bei Mehrdeutigkeit im selben Feld oder korrigiere einen Vorschlag vor der Übernahme. Ortsangaben beziehen sich für Bohrungen auf lokale Teilachsen, für Teil- und Stiftversätze auf Projektachsen. Eine geänderte Auswahl oder ein Projektwechsel verwirft den vorigen Gesprächsbezug.

Astra kann Befunde prüfen, Rückfragen formulieren, Bohrungen vorschlagen oder verschieben, Durchmesser, Tiefe und Toleranz verändern sowie Teile und Stifte versetzen. Die Vorschau zeigt Maßänderungen und Prüfergebnisse. Das Gespräch berücksichtigt bis zu 100 Befunde. Bei mehr als 40 Teilen, 60 Bohrungen pro Teil, 60 Stiften oder 24.000 Byte Gruppenkontext wähle eine kleinere Gruppe oder bearbeite die Werte manuell. Keine Freigabe und kein Versand über das Gespräch.

Unter **Lokales Modell** sind Port und Modellname editierbar. Der Start übernimmt `KIONOV_ASTRA_PORT` und `KIONOV_ASTRA_MODEL` oder verwendet 18473 und grat. Der Alias grat nutzt JSON-Schema, andere Modelle benötigen OpenAI-kompatible Werkzeugaufrufe. Die Anwendung ruft per curl nur 127.0.0.1 auf, ohne Proxy oder Weiterleitung. Verwende ausschließlich einen lokalen Server ohne externe Weiterleitung. Ein verworfener Aufruf kann bis zum Zeitlimit weiterlaufen. Ohne Dienst bleiben Fachwerte und lokale Regeln bedienbar.

### Mehrschichtige Decken und Wandformen aus PLAN

BIM-12 ist eine eigene Decke. Ohne PLAN-Token trägt sie die lokale Fachreferenz `Projektkennung/decke/ID`. Sie kann keinen CAD-Fokus im PLAN-Auftrag ersetzen. Bei einer einzelnen ebenen Tragschicht übernimmt timber deren Stoffschlüssel, Dicke und Unterkante einschließlich der darunterliegenden Schichten. Rechteckige, achsparallele Öffnungen werden nur übernommen, wenn sie die Tragschicht betreffen. Die anderen Schichten bleiben Quelldaten. Bei möglichen räumlichen Überschneidungen mit einfachen Platten prüfe die Auswahl und entferne doppelte Teile. Der Entwurfs-CSV weist für widersprüchliche Positionen keine Mengen aus. Wenn du allein die einfache Platte verwendest, erfasse ihre Geometrie und den Nachweis der Abgrenzung.

Bei Gefälle, Randanschlüssen, freien Öffnungen, oder unklarer Tragschicht zeigt **PLAN-Quelldaten in Metern** die Originaldaten. Die Übernahme lässt die Werkstückmaße offen. Erfasse nur nachweislich darstellbare Ersatzgeometrie mit Versatz, Profil, Bearbeitungen und Beleg. Eine nicht abbildbare gekrümmte Wand bleibt offen. Beim Wechsel der Quellgeometrie entfällt der alte Formbeleg. Prüfe eigene Maße und Aufspannungen erneut.

### Wandzuschnitt aus BIM-10

Wähle unter **Bearbeiten → Wand aus PLAN auswählen** die Wand anhand von Geschoss, Kennung und Eckhöhen. Die Übernahme bezieht sich auf den ganzen Wandkörper. Ein Oberflächenfinish sagt nichts über den tragenden Werkstoff aus. Prüfe deshalb, ob der Körper tatsächlich ein einzelnes Holzwerkstück darstellt. Erfasse Werkstoff, Holz und Faserrichtung am Teil. Übernimm eine zusammengesetzte Wand nur mit belegter Ersatzgeometrie für das konkrete Werkstück.

Der lokale Ursprung liegt auf Fußbodenhöhe an der äußeren Ecke des umschließenden Rohlings am Achsanfang. X zeigt nach oben, Y vom Anfang zum Ende der Wand und Z von außen nach innen. In der Maßzeile steht deshalb zuerst die größte Höhe, dann die Wandlänge und zuletzt die größte Dicke. Die halbe Rohdicke ist bereits im Bezug enthalten. Zusätzliche Versätze liegen in Projektachsen. Eine gerade Wand mit verschiedenen Enddicken hat einen trapezförmigen Grundriss.

Ohne Dachbindung verläuft die Oberkante linear von der Anfangs- zur Endhöhe. Bei Dachbindung muss die Kennung genau einen Dachkörper mit geklärtem Höhenbezug treffen. Von der Dachoberseite gehen die senkrecht umgerechnete Dicke und der Anschlussabstand ab. Der Zuschnitt verwendet die daraus berechneten Außen- und Innenhöhen beider Wandenden. Die Werkstattunterlagen nennen Längs- und Querneigung als vorzeichenbehaftete Winkel der Oberkante längs und quer zur Wand. Das sind keine Einstellwerte für eine Säge.

Rechteckige Fenster und Türen der Wand werden mit Originalkennung als durchgehende Ausschnitte übernommen. X beginnt an der Brüstung, Y an der linken Laibung. Z durchläuft die Rohdicke. Prüfe Werkzeug, Aufspannung und Zugangsfläche für jeden Ausschnitt. Bei Bogen, geneigter Wandachse, schräger Laibung, widersprüchlicher Dachzuordnung, Dach mit Durchbrüchen oder einem First im Wandquerschnitt zeigt timber die Ursache und die Quelldaten. Bei fehlender eindeutiger Ableitung bleiben die Maße offen. Trage eine nachweislich darstellbare Ersatzgeometrie samt Beleg ein oder kläre die Modellgrundlage in PLAN.

Nach Kontrolle der Einbaulage wähle **Holzwerkstück, Zuschnitt und Öffnungen geprüft**. Die Bestätigung gilt für den angezeigten Stand der Quelle und des Werkstücks. Eine geänderte Geometrie, Werkzeugangabe am Ausschnitt oder Teilrevision braucht einen neuen Abgleich. Diese Kontrolle lässt die Werkstattfreigabe gesperrt, bis alle weiteren Prüfungen und die gesonderte Signatur vorliegen.

Beim Revisionsimport bleibt der frühere Stand im Vergleich erhalten. Vergleiche den neuen Sollzuschnitt mit den eigenen Maßen. **Vergleichsstand sichern und PLAN-Zuschnitt einsetzen** ersetzt Profil, Maße, Drehung und sämtliche Abträge. Unveränderte Öffnungen behalten ihr Werkzeug. Prüfe die weiterhin vorhandenen lokalen Bohrungen und Versätze neu. Die Druckausgabe zeigt die projizierten Wandkanten und Ausschnitte, die CSV eine eigene Zuschnittzeile ohne zusätzliche Stückzahl und das Werkstattpaket die Eckpunkte unter `wallCuts`.

## Werkzeugzugang prüfen

Öffne unter **Bearbeiten** eine Bohrung oder unter **Profil, Stirnschnitte und Abträge** einen Schlitz oder eine Ausklinkung. Aktiviere **Werkzeug und Zugang erfassen**. Trage die Werkzeugkennung, Schneidendurchmesser, Ausladung bis zum Halter, Halterdurchmesser und -länge, Anfahrweg und Mindestabstand in mm ein. Alle Maße müssen positiv sein. Fehlende Angaben sperren das Werkstattpaket. Sie lassen sich auch nach dem Wiederöffnen ergänzen.

Wähle die tatsächliche Arbeitsphase. **Einzelteil vor Montage** prüft die Bearbeitungen des Werkstücks und den Halter am Werkstück. **In Einbaulage** berücksichtigt zusätzlich alle anderen erfassten Teile im Projekt, auch aus anderen Gruppen. Durchgangsbohrungen können von beiden Enden angefahren werden, Sacklöcher nur vom Start. Beim Abtrag bezeichnet −X die Fläche bei X = 0, +X die gegenüberliegende Fläche. Dasselbe gilt für Y und Z. Die gewählte Fläche muss offen und der Fräser schmal genug sein.

Die Ansicht zeigt die Anfahrt bis zum Ziel und markiert offene Stellen rot. Im Befund stehen Projektkoordinaten, betroffene Positionen und der geforderte Abstand. Bei zwei Bearbeitungen gilt für den Materialsteg der größere Mindestabstand. Die Prüfung umfasst alle erfassten Bearbeitungen unabhängig von der Reihenfolge. Ändere Werkzeug, Lage oder Zugang und kontrolliere das aktualisierte Ergebnis. Stückliste und Bericht enthalten die Werkzeugprüfung. Prüfzeilen zählen keine zusätzlichen Teile.

Die Hüllprüfung modelliert gerade zylindrische Bohrer mit ebenen Enden, den Halter als Zylinder und Fräswege als umschließende Quader. Für Nachbarteile gilt die konvexe Außenhülle des Profils einschließlich Stirnschnitten. Aussparungen, konkave Bereiche und freie Bohrwege im Nachbarteil zählen vorsorglich als belegt. Bei nicht nachgewiesener Trennung bleibt die Stelle offen. Die zusätzliche Bewegungsprüfung ist unten beschrieben. Werkzeugspitzen, Schneidenlängen, Innenradien und statische Randabstände brauchen eigene Nachweise. Sie erteilt keine Maschinenfreigabe.

Beim JSON-Import kann jede Bohrung und jeder Abtrag ein Objekt `werkzeug` enthalten. Für `zugang` sind `Start` und `Ende` oder bei Abträgen `-X`, `+X`, `-Y`, `+Y`, `-Z`, `+Z` vorgesehen. Ein synthetisches Eingabebeispiel für einen Bohrer folgt.

```json
{"kennung":"D8","durchmesser":8,"ausladung":28,"halter_d":16,"halter_l":30,"anfahrt":10,"abstand":1,"zugang":"Start","vor_montage":true}
```

## Aufspannungen und Maschinenbewegung

1. Öffne am Teil **Aufspannungen und Maschinenlage**. Erfasse je Rüstung eine eindeutige Kennung, Maschine, Rüstplanrevision und Beleg. Werkstücknullpunkt und Drehung legen das lokale Teil im Maschinenraum fest. Es gilt zuerst X, dann Y, dann Z in Grad. Die Einbaulage im Bauwerk bleibt unverändert.
2. Trage die belegten unteren und oberen Verfahrgrenzen der Werkzeugspitze in Maschinen-XYZ, den Parkpunkt und die feste Zustellrichtung zum Werkstück ein. Der zylindrische Maschinenkopf schließt direkt an den Halter an. Gib seine einhüllende Länge und seinen Durchmesser in mm an.
3. Erfasse jede Spannzone als achsparallelen Quader im Maschinenraum mit kleinster Ecke und drei positiven Maßen. Mindestens eine Flächenmitte muss auf einer äußeren Stützebene des Werkstücks im verbleibenden Material anliegen. Verwende weitere Zonen für störende Teile der Vorrichtung. Bestätige vollständige Geometrie und Grenzen anhand des Belegs. Bei einer Änderung entfällt diese Bestätigung.
4. Aktiviere am Werkzeug **Arbeitsfolge und Rückzug erfassen**. Trage die Aufspannungskennung und eine eindeutige positive Schrittnummer je Teil ein. Die Reihenfolge darf Lücken haben. Einzelteilarbeiten liegen vor Montagearbeiten. Unterschiedliche Phasen benötigen getrennte Aufspannungen. Rückzug und Anfahrweg sind positive Abstände von der Eintrittsfläche. Für Umfahrungen ergänze Zwischenpunkte in Maschinen-XYZ in Fahrtrichtung.
5. Unter **Prüfen** stehen die Wege vom Parkpunkt über Anfahrt und Bearbeitung bis zum Rückzug und zurück zum Parkpunkt. Jeder Schritt beginnt und endet dort. Die Prüfung umfasst die vollständigen linearen Bewegungen des Werkzeugs, Halters und Maschinenkopfs. Bei Fräsungen deckt die Prüfung zusätzlich die gesamte rechteckige Fläche der Fräsermittelpunkte beim Zustellen und Abheben ab. Die seitlichen Wege zur Mitte auf Anfahr- und Rückzugshöhe liegen in dieser Hülle. Der Befund markiert die erste nicht sicher trennbare Position der Werkzeugspitze pro Wegsegment und Objekt. Bei Fräshüllen ist dies die Mittelbahn der betroffenen Ebene. Die Koordinaten beschreiben die Werkzeugposition, keinen gemessenen Kontaktpunkt.
6. Speichere einen Vergleichsstand vor der Korrektur. Prüfe unter **Revisionen** die veränderten Befunde und speichere den Fachentwurf. Bericht, Stückliste und signierbarer Prüfstand verwenden dieselbe Folge. Unvollständige Altstände lassen sich ergänzen. Unbekannte Geometrie, fehlende Bestätigung, unzureichende Abstände und unzulässige Wege sperren das Werkstattpaket.

Beim freien JSON-Import steht `aufspannungen` je Teil und `schritt` im jeweiligen Werkzeug. Die folgenden Werte sind synthetisch und bilden keinen Maschinenbeleg.

```json
{"aufspannungen":[{"id":"A","maschine":"XYZ","revision":"R1","beleg":"","nullpunkt":[0,0,0],"drehung":[0,0,0],"min":[-200,-200,-200],"max":[200,200,200],"park":[10,10,-50],"zustellung":[0,0,1],"kopf_d":20,"kopf_l":30,"zonen":[{"id":"Backe","min":[-10,10,5],"mass":[10,10,10]}],"bestaetigt":false}]}
```

```json
{"schritt":{"nummer":10,"aufspannung":"A","rueckzug":12,"hin":[],"zurueck":[]}}
```

Die Prüfung gilt für eine feste Spindelrichtung je Aufspannung. Umspannen, Werkzeugwechsel am Parkpunkt, Drehachsen, Spannkräfte und Maschinensteuerung liegen außerhalb der Berechnung. Für abweichende Kinematik oder unvollständige Hüllen die Bestätigung offen lassen. Die Anwendung prüft die Belegreferenz auf Vorhandensein. Die inhaltliche Prüfung des Belegs obliegt der verantwortlichen Person.

## Ausgaben und Berechtigung

Die Prüfliste als CSV enthält Einzelpositionen, Werkstoffe, Teilrevisionen, Koordinaten und Bearbeitungen. HTML erzeugt einen lokal druckbaren Bericht mit Bohrbild und Rückfrage. Beide Ausgaben sind Entwürfe. Der JSON-Prüfbericht enthält zusätzlich die strukturierten Befunde.

Die Werkstattfreigabe verwendet eine getrennte, projektbezogene Signatur. Dieser Mechanismus ist unabhängig vom PLAN-Entwurfsauftrag. Die Organisation verantwortet die Berechtigung der signierenden Stelle und den Zugriffsschutz für die öffentlichen Schlüssel.

1. Alle geometrischen Sperren klären, vollständige Bohrbilder bestätigen, Nachweisreferenzen und Prüfperson angeben. Projekt sichern.
2. **Prüfstand zur Signatur speichern** erzeugt die exakten zu signierenden JSON-Bytes. Darin stehen Projekt, Quellbezug, Zuordnungen und Stückliste. Die berechtigte Stelle prüft den Inhalt und erstellt eine separate binäre SHA-256-Signatur, kompatibel mit OpenSSL dgst. Ein privater Schlüssel wird weder importiert noch in timber gespeichert.
3. Die Administration hinterlegt den öffentlichen PEM-Schlüssel im angezeigten projektbezogenen Pfad unter `C:/Program Files/KIONOV/timber/freigaben` oder `/etc/kionov/timber/freigaben`. Das Verzeichnis und der Prüfer müssen gegen unberechtigte Änderungen geschützt sein. Die Anwendung nutzt `C:/Program Files/Git/usr/bin/openssl.exe` unter Windows oder `/usr/bin/openssl` unter Linux.
4. Signatur auswählen, neuen JSON-Zielpfad angeben, Prüfung bestätigen und **Signatur prüfen und JSON oder CSV ausgeben** wählen. Über einen weiteren freien .csv-Pfad kann die signierte Stückliste separat ausgegeben werden. Für die spätere Prüfung ist das JSON-Paket erforderlich. Nur bei erfolgreicher Prüfung des aktuellen Stands entsteht die neue Datei. Der signierte Originaltext steht in `signedUtf8`, die Signatur in `signatureHex` und die CSV im signierten Feld `partsCsv`. Der Empfänger muss die Signatur vor Verwendung gegen den autorisierten Schlüssel prüfen. Eine Änderung erfordert eine neue Signatur. Das Paket wird weder verschickt noch automatisch publiziert.

Das persönliche Register `.kionov/timber/werkstatt.sqlite` unter LOCALAPPDATA beziehungsweise HOME speichert bei der Ausgabe das signierte Paket und die Prüfsummen der Gruppen-, Teil- und Stiftrevisionen. Wird eine bereits ausgegebene Revision für abweichende Daten verwendet, ist die Ausgabe gesperrt. Ändere die Revision der korrigierten Position und der betroffenen Gruppe. Rückgängig wirkt auf den Entwurf. Frühere Ausgaben bleiben erhalten. Diese Prüfung ist lokal und ersetzt kein organisationsweites, manipulationsgeschütztes Archiv.
