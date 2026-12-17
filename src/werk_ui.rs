use crate::{
    anschluss::hash, anzeige::band, assistenz::Assistent, ausgabe::*, design::*, plan::Plan,
    werk::*, zeichnung::Kamera,
};
use eframe::egui::*;
use std::path::{Path, PathBuf};
#[derive(Default)]
pub struct Editor {
    pub gruppe: usize,
    kamera: Kamera,
    pub assist: Assistent,
    tab: usize,
    pfad: String,
    sig: String,
    meldung: String,
    import: Option<Projekt>,
    auswahl: Option<serde_json::Value>,
    bestaetigt: Option<String>,
    aktuell: usize,
}
fn feld(ui: &mut Ui, t: &str, x: &mut String) {
    ui.horizontal_wrapped(|ui| {
        ui.label(t);
        ui.add(TextEdit::singleline(x).desired_width(159.).char_limit(250));
    });
}
fn zahl(ui: &mut Ui, s: &str, x: &mut f64) {
    ui.label(s);
    ui.add(
        DragValue::new(x)
            .range(-1e9..=1e9)
            .speed(0.1)
            .max_decimals(8),
    );
}
fn vektor(ui: &mut Ui, t: &str, a: &mut V) {
    ui.horizontal_wrapped(|ui| {
        ui.label(txt(t));
        for (n, x) in ["X", "Y", "Z"].iter().zip(a) {
            zahl(ui, n, x);
        }
    });
}
fn achse(ui: &mut Ui, a: &mut Achse) {
    vektor(ui, "Start", &mut a.start);
    vektor(ui, "Richtung", &mut a.richtung);
    ui.horizontal_wrapped(|ui| {
        zahl(ui, "Länge / Tiefe", &mut a.laenge);
        zahl(ui, "Ø", &mut a.durchmesser);
    });
}
pub fn bohrung(ui: &mut Ui, b: &mut Bohrung) {
    feld(ui, "Kennung", &mut b.id);
    feld(ui, "Quelle", &mut b.quelle);
    achse(ui, &mut b.achse)
}
fn teil(ui: &mut Ui, t: &mut Teil) {
    let old = t.id.clone();
    let vor = t.bohrungen.clone();
    feld(ui, "Teil / Marke", &mut t.id);
    if let Some(id) = &t.plan_id {
        ui.label(txt(format!("PLAN · {id}")));
    }
    feld(ui, "Teilrevision", &mut t.revision);
    feld(ui, "Material", &mut t.material);
    ui.checkbox(&mut t.holz, "Holz");
    if t.holz {
        vektor(ui, "Faser lokal", &mut t.faser);
    }
    vektor(ui, "Länge / Breite / Höhe", &mut t.mass);
    vektor(ui, "Ursprung", &mut t.ursprung);
    vektor(ui, "Drehung °", &mut t.drehung);
    ui.checkbox(&mut t.lage_bestaetigt, "Einbaulage bestätigt");
    ui.label(txt("Bohrungen im lokalen Teilkoordinatensystem · mm"));
    let mut del = None;
    for (i, b) in t.bohrungen.iter_mut().enumerate() {
        CollapsingHeader::new(format!("Bohrung {} · {}", i + 1, b.id))
            .id_salt(("loch", i))
            .show(ui, |ui| {
                bohrung(ui, b);
                if ui.button("Bohrung entfernen").clicked() {
                    del = Some(i)
                }
            });
    }
    if let Some(i) = del {
        t.bohrungen.remove(i);
    }
    if ui
        .add_enabled(t.bohrungen.len() < 5000, Button::new("Bohrung hinzufügen"))
        .clicked()
    {
        t.bohrungen.push(Bohrung {
            quelle: "Manuelle Eingabe".into(),
            ..Default::default()
        })
    }
    if t.bohrungen != vor {
        t.bohrbild_vollstaendig = false;
    }
    ui.checkbox(&mut t.bohrbild_vollstaendig, "Bohrbild vollständig geprüft");
    if t.id != old {
        ui.label(txt("Zuordnung der Stifte prüfen."));
    }
}
fn stift(ui: &mut Ui, s: &mut Stift, teile: &[Teil]) {
    feld(ui, "Stift", &mut s.id);
    feld(ui, "Revision", &mut s.revision);
    feld(ui, "Typ / Werkstoff", &mut s.typ);
    achse(ui, &mut s.achse);
    ui.label(txt("Durchdrungene Teile · mindestens zwei"));
    ui.horizontal_wrapped(|ui| {
        for t in teile.iter().filter(|t| !t.id.trim().is_empty()) {
            let mut v = s.teile.contains(&t.id);
            if ui.checkbox(&mut v, &t.id).changed() {
                if v {
                    s.teile.push(t.id.clone())
                } else {
                    s.teile.retain(|id| *id != t.id)
                }
            }
        }
    });
    s.teile.retain(|id| {
        teile.iter().any(|t| t.id == *id)
            || !ui.button(format!("Offenen Bezug {id} entfernen")).clicked()
    });
}
fn aus_plan(p: &Plan, id: &str) -> Result<Teil, String> {
    let t = &p.teile[p.index(id).ok_or("PLAN-Objekt fehlt.")?];
    let mut teil = Teil {
        id: id.into(),
        plan_id: Some(id.into()),
        revision: p.bezug.revision.clone(),
        ..Default::default()
    };
    if t.laenge() > 0. {
        teil.mass = [t.laenge() * 1000., t.dicke * 1000., t.hoehe * 1000.];
        teil.ursprung = [t.a.x * 1000., t.a.y * 1000., 0.];
        teil.drehung[2] = (t.b.y - t.a.y).atan2(t.b.x - t.a.x).to_degrees();
    }
    Ok(teil)
}
fn teile(ui: &mut Ui, g: &mut Gruppe, p: &Plan, wahl: Option<&str>) {
    ui.label(txt(
        "Maße in mm · Bezug XYZ, Z nach oben · Nullmaße und unbestätigte Lagen bleiben offen.",
    ));
    let mut del = None;
    for i in 0..g.teile.len() {
        let old = g.teile[i].id.clone();
        let unique = !old.is_empty() && g.teile.iter().filter(|x| x.id == old).count() == 1;
        let t = &mut g.teile[i];
        CollapsingHeader::new(format!("Teil {}   {}   ·   {}", i + 1, t.id, t.material))
            .id_salt(("teil", i))
            .show(ui, |ui| {
                if let Some(id) = wahl {
                    if ui
                        .button(format!("Mit PLAN-Objekt {id} verknüpfen"))
                        .clicked()
                    {
                        t.plan_id = Some(id.into());
                        t.lage_bestaetigt = false;
                    }
                }
                teil(ui, t);
                if ui.button("Teil entfernen").clicked() {
                    del = Some(i)
                }
            });
        if unique && old != t.id {
            for s in &mut g.stifte {
                for x in &mut s.teile {
                    if *x == old {
                        *x = t.id.clone();
                    }
                }
            }
        }
    }
    if let Some(i) = del {
        g.teile.remove(i);
    }
    if ui
        .add_enabled(g.teile.len() < 500, Button::new("Teil hinzufügen"))
        .clicked()
    {
        g.teile.push(Teil::default());
    }
    if let Some(id) = wahl {
        if ui
            .add_enabled(
                g.teile.len() < 500 && !g.teile.iter().any(|x| x.plan_id.as_deref() == Some(id)),
                Button::new(format!("PLAN-Auswahl {id} übernehmen")),
            )
            .clicked()
        {
            if let Ok(t) = aus_plan(p, id) {
                g.teile.push(t);
            }
        }
        ui.label(txt("PLAN liefert Zeichnungsachsen in m. Bezugsecke, Höhe, Z-Lage, Drehsinn und Material vor Bestätigung ergänzen."));
    }
    ui.separator();
    del = None;
    for (i, s) in g.stifte.iter_mut().enumerate() {
        CollapsingHeader::new(format!("Stift {}   {}   ·   {}", i + 1, s.id, s.typ))
            .id_salt(("stift", i))
            .show(ui, |ui| {
                stift(ui, s, &g.teile);
                if ui.button("Stift entfernen").clicked() {
                    del = Some(i)
                }
            });
    }
    if let Some(i) = del {
        g.stifte.remove(i);
    }
    if ui
        .add_enabled(g.stifte.len() < 500, Button::new("Stift hinzufügen"))
        .clicked()
    {
        g.stifte.push(Stift::default())
    }
}
fn pfad(ui: &mut Ui, s: &mut String, t: &str, save: bool) {
    ui.label(txt(t));
    ui.horizontal_wrapped(|ui| {
        ui.add(
            TextEdit::singleline(s)
                .desired_width((ui.available_width() - 100.).max(122.))
                .hint_text("Dateipfad"),
        );
        #[cfg(windows)]
        if ui.button("Wählen …").clicked() {
            let d = rfd::FileDialog::new();
            if let Some(p) = if save { d.save_file() } else { d.pick_file() } {
                *s = p.display().to_string()
            }
        }
        #[cfg(not(windows))]
        let _ = save;
    });
}
fn meldung(e: Result<(), String>) -> String {
    match e {
        Ok(()) => "Datei gespeichert und wieder eingelesen.".into(),
        Err(e) => format!("Gesperrt · {e}"),
    }
}
impl Editor {
    pub fn projektwechsel(&mut self) {
        *self = Self {
            assist: self.assist.ohne_kontext(),
            ..Default::default()
        };
    }
    pub fn bearbeiten(&mut self) {
        self.tab = 1;
    }
    fn sichern(&mut self, w: &mut Werk) -> bool {
        if w.verlauf.last() == Some(&w.projekt) {
            return true;
        }
        if w.verlauf.len() >= 40 {
            self.meldung =
                "40 Vergleichsstände erreicht. Projekt als eigene Datei archivieren.".into();
            return false;
        }
        w.verlauf.push(w.projekt.clone());
        self.aktuell = w.verlauf.len() - 1;
        true
    }
    pub fn suchen(&mut self, i: usize) {
        self.gruppe = i;
        self.tab = 0;
        self.kamera = Kamera::default();
    }
    pub fn ui(&mut self, ui: &mut Ui, w: &mut Werk, p: &Plan, wahl: Option<&str>) {
        let alt = w.projekt.clone();
        let text = w.text.clone();
        let request = w.auftrag.clone();
        feld(ui, "Projekt", &mut w.projekt.name);
        ui.horizontal_wrapped(|ui| {
            for (i, t) in ["Prüfen", "Bearbeiten", "Revisionen", "Austausch", "Ausgabe"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.tab, i, *t);
            }
        });
        ui.separator();
        self.gruppe = self.gruppe.min(w.projekt.gruppen.len().saturating_sub(1));
        if self.tab < 2 {
            ui.horizontal_wrapped(|ui| {
                if let Some(g) = w.projekt.gruppen.get(self.gruppe) {
                    ComboBox::from_id_salt("gruppe")
                        .selected_text(format!("{} · {}", g.id, g.revision))
                        .show_ui(ui, |ui| {
                            for (i, g) in w.projekt.gruppen.iter().enumerate() {
                                ui.selectable_value(
                                    &mut self.gruppe,
                                    i,
                                    format!("{} · {}", i + 1, g.id),
                                );
                            }
                        });
                }
                if ui
                    .add_enabled(w.projekt.gruppen.len() < 256, Button::new("Neue Baugruppe"))
                    .clicked()
                {
                    self.gruppe = w.projekt.gruppen.len();
                    w.projekt.gruppen.push(Gruppe::default());
                    self.tab = 1;
                }
            });
            if let Some(g) = w.projekt.gruppen.get_mut(self.gruppe) {
                let mut del = false;
                ui.push_id(self.gruppe,|ui|{
 if self.tab==1{
 feld(ui,"Anschluss",&mut g.id);feld(ui,"Revision",&mut g.revision);
 let mut aktiv=g.toleranz.is_some();
 if ui.checkbox(&mut aktiv,"Achsabstand festlegen · maximal in mm").changed(){g.toleranz=aktiv.then_some(0.);}
 if let Some(t)=&mut g.toleranz{ui.add(DragValue::new(t).speed(0.05).range(0.0..=1_000_000.0).suffix(" mm"));}
 teile(ui,g,p,wahl);
 ui.separator();del=ui.button("Baugruppe entfernen").clicked();
 }else{
 self.kamera.bild(ui,g);
 for e in g.fehler(p){ui.colored_label(WARNUNG,e);}
 let funde=g.funde();
 for f in &funde{
 let d=f.versatz_mm.map(|v|format!(" · Δ {v:.3} mm")).unwrap_or_default();
 let label=format!("{} / {} / {}   {}{}",f.stift,f.teil,f.bohrung,f.status,d);
 if ui.selectable_label(g.stifte.get(self.kamera.stift).is_some_and(|s|s.id==f.stift),RichText::new(label).color(if f.status=="Passt"{GUT}else{RED})).clicked(){self.kamera.stift=g.stifte.iter().position(|s|s.id==f.stift).unwrap_or_default();}
 if g.stifte.get(self.kamera.stift).is_some_and(|s|s.id==f.stift){if let (Some(a),Some(b))=(f.eintritt,f.austritt){ui.label(txt(format!("Eintritt {a:.2?} → Austritt {b:.2?} mm")));}}
 }
 ui.label(txt("Prüfung der Achsen und Durchgangsbohrungen. Statik und Randabstände separat nachweisen."));
 }
 });
                if del {
                    w.projekt.gruppen.remove(self.gruppe);
                }
            } else {
                ui.label("Lege eine Baugruppe an oder importiere Fachdaten über Austausch.");
            }
        } else if self.tab == 2 {
            if ui.button("Vergleichsstand sichern").clicked() && self.sichern(w) {
                self.meldung = "Vergleichsstand im Entwurf. Mit Strg+S als Datei sichern.".into();
            }
            if !w.verlauf.is_empty() && ui.button("Ältesten Vergleichsstand entfernen").clicked() {
                w.verlauf.remove(0);
                self.aktuell = 0;
            }
            for (i, a) in w.verlauf.iter().enumerate() {
                if ui
                    .selectable_label(
                        i == self.aktuell,
                        format!("Stand {} · {} · {}", i + 1, a.name, &hash(a)[..12]),
                    )
                    .clicked()
                {
                    self.aktuell = i
                }
            }
            if let Some(a) = w.verlauf.get(self.aktuell) {
                let neu = w.projekt.funde();
                let alt = a.funde();
                for f in &alt {
                    let next = neu
                        .iter()
                        .find(|x| x.gruppe == f.gruppe && x.stift == f.stift && x.teil == f.teil);
                    ui.label(format!(
                        "{}/{}/{} · {} → {}",
                        f.gruppe,
                        f.stift,
                        f.teil,
                        f.status,
                        next.map_or("entfernt", |x| x.status.as_str())
                    ));
                }
                for f in &neu {
                    if !alt
                        .iter()
                        .any(|x| x.gruppe == f.gruppe && x.stift == f.stift && x.teil == f.teil)
                    {
                        ui.label(format!(
                            "Neu · {} / {} / {} · {}",
                            f.gruppe, f.stift, f.teil, f.status
                        ));
                    }
                }
                for g in &w.projekt.gruppen {
                    for t in &g.teile {
                        if let Some(v) = a
                            .gruppen
                            .iter()
                            .find(|x| x.id == g.id)
                            .and_then(|x| x.teile.iter().find(|x| x.id == t.id))
                        {
                            if v != t {
                                ui.label(format!(
                                    "{} / {} geändert · {} → {}",
                                    g.id, t.id, v.revision, t.revision
                                ));
                            }
                        }
                    }
                }
                if ui.button("Diesen Stand wiederherstellen").clicked() {
                    w.projekt = a.clone();
                }
            }
        } else if self.tab == 3 {
            self.austausch(ui, w, p)
        } else {
            self.ausgabe(ui, w, p)
        }
        if alt != w.projekt {
            self.import = None;
        }
        if alt.gruppen != w.projekt.gruppen {
            w.projekt.nachweis.clear();
            w.projekt.pruefer.clear();
        }
        if alt != w.projekt || request != w.auftrag {
            if text == w.text {
                w.text.clear()
            }
            self.bestaetigt = None;
        }
        if alt != w.projekt || request != w.auftrag || text != w.text {
            w.rueckgabe = None;
        }
        if !self.meldung.is_empty() {
            ui.label(&self.meldung);
        }
    }
    fn austausch(&mut self, ui: &mut Ui, w: &mut Werk, p: &Plan) {
        band(ui, "Fachdaten · JSON");
        pfad(
            ui,
            &mut self.pfad,
            "Quelldatei oder neuer Ausgabepfad",
            false,
        );
        #[cfg(windows)]
        if ui.button("Neues JSON-Ziel wählen").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .save_file()
            {
                self.pfad = p.display().to_string()
            }
        }
        let path = PathBuf::from(self.pfad.trim());
        if ui.button("Projektdatei als Vorschau lesen").clicked() {
            self.import = None;
            match daten(&path).and_then(|b|serde_json::from_slice::<Projekt>(&b).map_err(|e|e.to_string())){
 Ok(a) if a.begrenzt() && a.gruppen.iter().flat_map(|x|&x.teile).all(|t|t.plan_id.is_none())=>{self.import=Some(a);self.meldung.clear();}
 Ok(_)=>self.meldung="Umfang oder PLAN-Verweise ungültig. Freie Fachdaten ohne PLAN-Kennungen importieren.".into(),
 Err(e)=>self.meldung=e}
        }
        if ui
            .button("Einzelteil als Revisionsvorschau lesen")
            .clicked()
        {
            self.import = None;
            let result = daten(&path)
                .and_then(|b| serde_json::from_slice::<Teil>(&b).map_err(|e| e.to_string()))
                .and_then(|mut t| {
                    let mut a = w.projekt.clone();
                    let g = a
                        .gruppen
                        .get_mut(self.gruppe)
                        .ok_or("Erst die Baugruppe auswählen.")?;
                    if g.teile.iter().filter(|x| x.id == t.id).count() != 1 {
                        return Err("Teil nicht eindeutig in der aktuellen Gruppe.".into());
                    }
                    let alt = g.teile.iter_mut().find(|x| x.id == t.id).unwrap();
                    if alt.plan_id != t.plan_id
                        || t.revision.trim().is_empty()
                        || t.revision == alt.revision
                    {
                        return Err("Gleicher Objektbezug und neue Revision erforderlich.".into());
                    }
                    t.bohrbild_vollstaendig = false;
                    *alt = t;
                    if !a.begrenzt() {
                        return Err("Zu viele Bearbeitungen.".into());
                    }
                    Ok(a)
                });
            match result {
                Ok(a) => {
                    self.import = Some(a);
                    self.meldung.clear()
                }
                Err(e) => self.meldung = e,
            }
        }
        if let Some(g) = w.projekt.gruppen.get(self.gruppe) {
            ui.collapsing("Teil für Korrektur ausgeben", |ui| {
                for t in &g.teile {
                    if ui.button(format!("{} als JSON speichern", t.id)).clicked() {
                        self.meldung = meldung(schreiben(
                            &path,
                            "json",
                            &serde_json::to_vec_pretty(t).unwrap(),
                        ));
                    }
                }
            });
        }
        if let Some(a) = &self.import {
            ui.label(format!(
                "{} · {} Gruppen · {} offene Punkte",
                a.name,
                a.gruppen.len(),
                a.fehler(p).len()
            ));
            let vorher = w.projekt.funde();
            for f in a.funde() {
                let status = vorher
                    .iter()
                    .find(|x| x.gruppe == f.gruppe && x.teil == f.teil && x.stift == f.stift)
                    .map_or("Neu", |x| x.status.as_str());
                ui.label(format!(
                    "{}/{}/{} · {} → {}",
                    f.gruppe, f.teil, f.stift, status, f.status
                ));
            }
            if ui
                .button("Vorschau nach Sicherung des Vergleichsstands übernehmen")
                .clicked()
                && self.sichern(w)
            {
                w.projekt = self.import.take().unwrap();
                self.tab = 0;
            } else if ui.button("Import abbrechen").clicked() {
                self.import = None
            }
        }
        if p.datei.is_some()
            && ui
                .button("Früheren PLAN-Entwurf zur Neuzuordnung lesen")
                .clicked()
        {
            self.import = None;
            match crate::entwurf::revision(&path, p) {
                Ok(a) => {
                    self.import = Some(a);
                    self.meldung =
                        "Früherer Stand · Lagen aller PLAN-Teile erneut bestätigen.".into()
                }
                Err(e) => self.meldung = e,
            }
        }
        if ui.button("Fachdaten als JSON speichern").clicked() {
            self.meldung = meldung(schreiben(
                &path,
                "json",
                &serde_json::to_vec_pretty(&w.projekt).unwrap(),
            ))
        }
        if p.datei.is_some() {
            band(ui, "PLAN · lokaler Entwurfsauftrag");
            if ui.button("Aktiven Auftrag suchen").clicked() {
                self.auswahl = None;
                match auftrag(p) {
                    Ok(r) => self.auswahl = Some(r),
                    Err(e) => self.meldung = e,
                }
            }
            if let Some(r) = &self.auswahl {
                ui.label(format!(
                    "Modell {} · {} · Auswahl {}",
                    r["modelId"], r["revisionId"], r["focus"]
                ));
                if ui
                    .button("Auftrag verknüpfen und Auswahl ergänzen")
                    .clicked()
                {
                    if auftrag(p).as_ref() == Ok(r) {
                        let mut teile = vec![];
                        for id in r["focus"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .filter_map(|v| v.as_str())
                        {
                            if !w
                                .projekt
                                .gruppen
                                .iter()
                                .flat_map(|g| &g.teile)
                                .any(|t| t.plan_id.as_deref() == Some(id))
                            {
                                if let Ok(t) = aus_plan(p, id) {
                                    teile.push(t)
                                }
                            }
                        }
                        if w.projekt.gruppen.is_empty() {
                            w.projekt.gruppen.push(Gruppe::default());
                        }
                        w.projekt.gruppen[self.gruppe].teile.extend(teile);
                        w.auftrag = self.auswahl.take();
                        self.meldung = "Auswahl übernommen. Räumliche Angaben prüfen.".into();
                    } else {
                        self.meldung = "Auftrag geändert.".into()
                    }
                }
            }
            if let Some(r) = &w.auftrag {
                ui.label(format!(
                    "Gebunden · {} / {} / {}",
                    r["modelId"], r["revisionId"], r["operationId"]
                ));
                if ui.button("Verknüpfung lösen").clicked() {
                    w.auftrag = None;
                }
            }
        }
        band(ui, "Prüftext und Rückfrage");
        if ui.button("Aus Befunden erstellen").clicked() {
            w.text = w.projekt.bericht(p);
        }
        ui.add(
            TextEdit::multiline(&mut w.text)
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        );
        if w.auftrag.is_some() {
            if ui.button("Rückgabe zur Prüfung vorbereiten").clicked() {
                match rueckgabe(w, p) {
                    Ok(v) => w.rueckgabe = Some(v),
                    Err(e) => self.meldung = e,
                }
            }
            if let Some(v) = &w.rueckgabe {
                ui.collapsing("timber.check ansehen", |ui| {
                    ui.monospace(serde_json::to_string_pretty(v).unwrap());
                });
                if ui
                    .button("PLAN-Entwurf als neue JSON-Datei speichern")
                    .clicked()
                {
                    self.meldung = meldung(export(w, p, &path));
                }
                if ui.button("Lokale Rückgabe zurücknehmen").clicked() {
                    w.rueckgabe = None;
                }
            }
        }
    }
    fn ausgabe(&mut self, ui: &mut Ui, w: &mut Werk, p: &Plan) {
        let m = &w.projekt;
        let e = m.sperren(p);
        band(ui, "Stückliste und Bearbeitungen");
        for g in &m.gruppen {
            ui.label(bold(format!("{} · {}", g.id, g.revision), 14.));
            for t in &g.teile {
                ui.label(format!(
                    "1 × {} · {} · {} · {:?} mm · {} Bohrungen",
                    t.id,
                    t.revision,
                    t.material,
                    t.mass,
                    t.bohrungen.len()
                ));
            }
            for s in &g.stifte {
                ui.label(format!(
                    "1 × {} · {} · {} · Ø {} × {} mm",
                    s.id, s.revision, s.typ, s.achse.durchmesser, s.achse.laenge
                ));
            }
        }
        pfad(
            ui,
            &mut self.pfad,
            "Neuer Dateiname · .csv, .html oder .json",
            true,
        );
        let path = Path::new(self.pfad.trim());
        if ui.button("Prüfliste als CSV speichern").clicked() {
            self.meldung = meldung(schreiben(
                path,
                "csv",
                csv(m, "Entwurf · gesperrt").as_bytes(),
            ))
        }
        if ui.button("Druckbericht mit Bohrbild speichern").clicked() {
            self.meldung = meldung(schreiben(
                path,
                "html",
                crate::bericht::bericht(w, p).as_bytes(),
            ));
        }
        if ui.button("Prüfbericht mit Rückfrage speichern").clicked() {
            self.meldung=meldung(schreiben(path,"json",&serde_json::to_vec_pretty(&serde_json::json!({"status":"Entwurf","quelle":p.bezug,"projekt":m,"befunde":m.funde(),"offen":e,"rueckfrage":w.text,"einheit":"mm"})).unwrap()))
        }
        band(ui, "Werkstattfreigabe");
        if !e.is_empty() {
            for x in &e {
                ui.colored_label(WARNUNG, x);
            }
            return;
        }
        let m = &mut w.projekt;
        feld(ui, "Nachweisreferenzen", &mut m.nachweis);
        feld(ui, "Prüfperson", &mut m.pruefer);
        ui.label(txt(format!("Für die Freigabe den unveränderten Prüfstand durch die berechtigte Stelle signieren lassen. Öffentlicher Projektschlüssel unter {}",key(p))));
        if ui.button("Prüfstand zur Signatur speichern").clicked() {
            self.meldung = meldung(pruefpaket(w, p).and_then(|b| schreiben(path, "json", &b)))
        }
        pfad(ui, &mut self.sig, "Separate Signatur", false);
        let id = hash(&w.projekt);
        let mut ok = self.bestaetigt.as_ref() == Some(&id);
        if ui
            .checkbox(&mut ok, "Nachweise und bezeichneten Stand geprüft")
            .changed()
        {
            self.bestaetigt = ok.then_some(id)
        }
        if ui
            .add_enabled(
                ok,
                Button::new("Signatur prüfen und JSON oder CSV ausgeben"),
            )
            .clicked()
        {
            match freigabe(w, p, Path::new(&self.sig), path) {
                Ok(id) => {
                    w.ausgaben.push(id);
                    self.bestaetigt = None;
                    self.meldung =
                        "Signatur bestätigt. Ausgabe gespeichert und wieder eingelesen.".into()
                }
                Err(e) => self.meldung = e,
            }
        }
        for a in &w.ausgaben {
            ui.label(txt(format!("Ausgabevermerk · {a}")));
        }
    }
}
