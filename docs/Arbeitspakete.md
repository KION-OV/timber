# Arbeitspakete für KIONOV.timber

Die folgenden Pakete beschreiben den geplanten Ausbau. Ein Paket bleibt offen, bis sein Abnahmekriterium an der integrierten Anwendung geprüft wurde.

## Zuerst umsetzen

Bauteilkoordinaten, Faserrichtung, Anschlussmittel und Bohrungen aus zwei beteiligten Werkstücken in einem lokalen Bezugssystem abgleichen.

## TIMBER-01 · Bauteile zusammenführen

Lokale Koordinaten, Faserorientierung, Geometrie und Einbaulage pro Teil erfassen. Explosionsversatz getrennt speichern.

**Abnahme**

Umschalten zwischen drei Ansichten verändert weder Transformationshash noch Länge, Stückzahl oder Prüfergebnis.

**Datenbezug**

PLAN · selectionWithContext

## TIMBER-02 · Bohrungen abgleichen

Jede Achse gegen zugehörige Gegenstücke prüfen. Fehlende Bearbeitungsdaten von bestätigten geometrischen Abweichungen trennen.

**Abnahme**

H-08 enthält vier Stifte ohne zugeordnete Gegenbohrung im gelieferten Blechmodell. Vier offene Achsen ergeben eine gebündelte Rückfrage. Die Werkstattfreigabe bleibt blockiert.

**Datenbezug**

PLAN · selectionWithContext

## TIMBER-03 · Astra und Korrekturlauf

Referenzierte Rückfrage mit Schnitt und Teileliste erzeugen. Neues Blech mit alter Revision vergleichen.

**Abnahme**

Drei passende Bohrungen ergeben einen offenen Punkt. Eine vierte Bohrung mit falscher Achse gilt nicht als Treffer. Nur vier passende Zuordnungen schließen diese geometrische Prüfung ab.

**Datenbezug**

PLAN · selectionWithContext

## TIMBER-04 · Stückliste und Freigabe

Kennungen und Teilrevisionen in einem Auszug erhalten. Fehlende Freigaben als Sperre ausgeben.

**Abnahme**

Ein vollständig zugeordnetes Bohrbild gibt die Fertigung nicht selbst frei. Nach expliziter Prüfung erzeugt die verantwortliche Rolle den bezeichneten Stand.

**Datenbezug**

PLAN · selectionWithContext
