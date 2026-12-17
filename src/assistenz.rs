//! Lokaler OpenAI-kompatibler Endpunkt. Nur anonymisierte Werkzeugargumente.
use crate::{anschluss::hash, design::*, plan::Plan, werk::*};
use eframe::egui::*;
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
};

#[derive(Default)]
pub struct Assistent {
    modell: String,
    port: String,
    frage: String,
    auftrag: Option<(String, Receiver<Result<Value, String>>)>,
    vorschlag: Option<Vorschlag>,
    meldung: String,
}
struct Vorschlag {
    stand: String,
    text: String,
    bohren: Option<(usize, usize, Bohrung)>,
    quelle: String,
}
fn anfrage(port: u16, modell: String, frage: String, status: Vec<String>) -> Result<Value, String> {
    let werkzeuge=["rueckfrage","bohrung_vorschlagen"].map(|name|{
 let beschreibung=if name=="rueckfrage"{"Prüfbefunde für Rückfrage erklären"}else{"Für eine offene Zeile einen Bohrentwurf vorschlagen"};
 json!({"type":"function","function":{
 "name":name,"description":beschreibung,
 "parameters":{"type":"object","properties":{"index":{"type":"integer"},"begruendung":{"type":"string"}},"required":["index","begruendung"]}
 }})
 });
    let body = json!({"model":modell,"messages":[
 {"role":"system","content":"Du bist Astra für Holzanschlüsse. Nutze genau ein Werkzeug. Bei fehlenden Gegenbohrungen darfst du eine einzelne Position zur Prüfung vorschlagen. Keine Freigabe und keine erfundenen Maße. Antworte auf Deutsch."},
 {"role":"user","content":format!("Aufgabe: {frage}\nPrüfzeilen ab Index 0: {status:?}")}],
 "tools":werkzeuge,
 "tool_choice":"required","stream":false});
    let mut c = Command::new(if cfg!(windows) {
        "C:/Windows/System32/curl.exe"
    } else {
        "/usr/bin/curl"
    });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    let mut child = c
        .args([
            "-q",
            "--noproxy",
            "*",
            "--proto",
            "=http",
            "--max-time",
            "60",
            "--max-filesize",
            "1048576",
            "--fail",
            "--silent",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .arg(format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(body.to_string().as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("Lokales Modell nicht erreichbar oder Werkzeugaufruf abgelehnt.".into());
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let tools = v["choices"][0]["message"]["tool_calls"]
        .as_array()
        .filter(|x| x.len() == 1)
        .ok_or("Das Modell muss genau ein Werkzeug wählen.")?;
    let f = &tools[0]["function"];
    let a: Value =
        serde_json::from_str(f["arguments"].as_str().ok_or("Werkzeugargumente fehlen.")?)
            .map_err(|e| e.to_string())?;
    Ok(json!({"name":f["name"],"index":a["index"],"begruendung":a["begruendung"]}))
}
fn stand(w: &Werk, p: &Plan) -> String {
    hash(&(&p.bezug, &w.projekt, &w.auftrag, &w.text))
}
fn werkzeug(w: &Werk, p: &Plan, wert: &Value, quelle: &str) -> Result<Vorschlag, String> {
    let m = &w.projekt;
    let grund = wert["begruendung"]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() < 4000)
        .ok_or("Begründung fehlt.")?;
    let mut v = Vorschlag {
        stand: stand(w, p),
        text: format!("{grund}\n{}", m.bericht(p)),
        bohren: None,
        quelle: quelle.into(),
    };
    match wert["name"].as_str() {
        Some("rueckfrage") => {}
        Some("bohrung_vorschlagen") => {
            let n = wert["index"].as_u64().ok_or("Ungültige Position.")? as usize;
            let funde = m.funde();
            let f = funde.get(n).ok_or("Position fehlt.")?;
            if !matches!(
                f.status.as_str(),
                "Bohrdaten offen" | "Versatz" | "Achse falsch" | "Keine passende Gegenbohrung"
            ) {
                return Err("Diese Position braucht eine manuelle Prüfung.".into());
            }
            let i = m
                .gruppen
                .iter()
                .position(|g| g.id == f.gruppe)
                .ok_or("Gruppe fehlt")?;
            let g = &m.gruppen[i];
            let j = g
                .teile
                .iter()
                .position(|t| t.id == f.teil)
                .ok_or("Teil fehlt")?;
            let s = g
                .stifte
                .iter()
                .find(|s| s.id == f.stift)
                .ok_or("Stift fehlt")?;
            let t = &g.teile[j];
            let (lo, hi, a) = t.schnitt(&s.achse).ok_or("Kein gültiger Durchgang.")?;
            if lo < -1e-6 || hi > s.achse.laenge + 1e-6 {
                return Err("Stift ist zu kurz.".into());
            }
            v.text=format!("{grund}\n{} / {} / {} · Neue Durchgangsbohrung entlang der Stiftachse. Annahme gleicher Nenndurchmesser. Bestehende Bearbeitungen, Abstände und Tragfähigkeit separat prüfen.",f.gruppe,f.teil,f.stift);
            v.bohren = Some((
                i,
                j,
                Bohrung {
                    id: format!("B-{}", s.id),
                    quelle: quelle.into(),
                    achse: a,
                },
            ));
        }
        _ => return Err("Nicht unterstütztes Werkzeug.".into()),
    }
    Ok(v)
}
impl Assistent {
    pub fn startwerte(&mut self) {
        if self.modell.is_empty() {
            self.modell = std::env::var("KIONOV_ASTRA_MODEL")
                .unwrap_or_default()
                .trim()
                .to_owned();
        }
        if self.port.is_empty() {
            self.port = std::env::var("KIONOV_ASTRA_PORT")
                .ok()
                .and_then(|v| v.trim().parse::<u16>().ok())
                .filter(|n| *n != 0)
                .map(|n| n.to_string())
                .unwrap_or_default();
        }
    }
    pub fn ohne_kontext(&self) -> Self {
        Self {
            modell: self.modell.clone(),
            port: self.port.clone(),
            ..Self::default()
        }
    }
    pub fn ui(&mut self, ui: &mut Ui, w: &mut Werk, p: &Plan) {
        let m = &w.projekt;
        let e = m.fehler(p);
        ui.label(txt(format!(
            "{} Baugruppen · {} offene Punkte",
            m.gruppen.len(),
            e.len()
        )));
        ui.label(txt("Lokale Regeln · Achsen, Tiefen und Durchmesser"));
        if ui.button("Prüftext vorbereiten").clicked() {
            self.vorschlag = werkzeug(
                w,
                p,
                &json!({"name":"rueckfrage","begruendung":"Prüfstand für die Werkplanung"}),
                "Lokale Regel",
            )
            .ok();
        }
        let funde = m.funde();
        for (i, f) in funde.iter().enumerate().filter(|(_, f)| {
            matches!(
                f.status.as_str(),
                "Bohrdaten offen" | "Keine passende Gegenbohrung"
            )
        }) {
            if ui
                .button(format!(
                    "{} / {} / {} · Bohrung vorschlagen",
                    f.gruppe, f.stift, f.teil
                ))
                .clicked()
            {
                match werkzeug(
                    w,
                    p,
                    &json!({"name":"bohrung_vorschlagen","index":i,"begruendung":"Keine Bohrdaten hinterlegt."}),
                    "Lokale Regel",
                ) {
                    Ok(v) => self.vorschlag = Some(v),
                    Err(e) => self.meldung = e,
                }
            }
        }
        ui.collapsing("KI auf diesem Rechner",|ui|{
 ui.label(txt("Nur 127.0.0.1 · Lokaler Server ohne Weiterleitung. Gesendet werden Befundarten und deine Anweisung. Keine vertraulichen Angaben eingeben."));
 for (t,x) in [("Port",&mut self.port),("Modellkennung",&mut self.modell),("Anweisung",&mut self.frage)]{ui.add(TextEdit::singleline(x).hint_text(t));}
 if self.auftrag.is_none()&&ui.button("KI-Vorschlag anfordern").clicked(){
 if let Some(port)=self.port.parse::<u16>().ok().filter(|n|*n>0){
 if !self.modell.trim().is_empty()&&!self.frage.trim().is_empty(){
 let (tx,rx)=mpsc::channel();self.auftrag=Some((stand(w,p),rx));self.vorschlag=None;self.meldung.clear();
 let (modell,q,ctx)=(self.modell.clone(),self.frage.clone(),ui.ctx().clone());
 std::thread::spawn(move||{let _=tx.send(anfrage(port,modell,q,funde.into_iter().map(|f|f.status).collect()));ctx.request_repaint();});
 }else{self.meldung="Modell und Anweisung angeben.".into()}
 }else{self.meldung="Gültigen lokalen Port angeben.".into()}
 }
 });
        if let Some((id, rx)) = &self.auftrag {
            if let Ok(result) = rx.try_recv() {
                match result.and_then(|v| {
                    if *id == stand(w, p) {
                        werkzeug(w, p, &v, "Lokale KI")
                    } else {
                        Err("Projekt geändert. Antwort verworfen.".into())
                    }
                }) {
                    Ok(v) => self.vorschlag = Some(v),
                    Err(e) => self.meldung = e,
                }
                self.auftrag = None;
            } else if ui.button("KI-Antwort verwerfen").clicked() {
                self.auftrag = None;
                self.meldung = "Antwort verworfen.".into()
            }
        }
        if let Some(v) = &mut self.vorschlag {
            ui.label(bold(format!("Vorschau · {}", v.quelle), 14.));
            ui.add(
                TextEdit::multiline(&mut v.text)
                    .desired_rows(5)
                    .desired_width(f32::INFINITY),
            );
            let mut ok = !v.text.trim().is_empty() && v.stand == stand(w, p);
            if let Some((i, j, b)) = &mut v.bohren {
                crate::werk_ui::bohrung(ui, b);
                ok &= b.achse.ok()
                    && !b.id.trim().is_empty()
                    && m.gruppen
                        .get(*i)
                        .and_then(|g| g.teile.get(*j))
                        .is_some_and(|t| !t.bohrungen.iter().any(|a| a.id == b.id));
            }
            if !ok {
                ui.colored_label(WARNUNG, "Stand geändert oder Eingaben prüfen.");
            }
            if ui
                .add_enabled(ok, Button::new("In den Entwurf übernehmen"))
                .clicked()
            {
                match p.aktuell() {
                    Ok(()) => {
                        if let Some((i, j, b)) = &v.bohren {
                            w.projekt.gruppen[*i].teile[*j].bohrungen.push(b.clone());
                            w.projekt.gruppen[*i].teile[*j].bohrbild_vollstaendig = false;
                            w.projekt.pruefer.clear();
                            w.projekt.nachweis.clear();
                        }
                        w.text = v.text.clone();
                        w.rueckgabe = None;
                        self.vorschlag = None;
                        self.meldung = "Lokal übernommen. Keine Freigabe.".into()
                    }
                    Err(e) => self.meldung = e,
                }
            } else if ui.button("Vorschlag verwerfen").clicked() {
                self.vorschlag = None;
            }
        }
        if !self.meldung.is_empty() {
            ui.label(txt(&self.meldung));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lokale_werkzeugantwort() {
        use std::{
            io::{BufRead, BufReader, Read},
            net::TcpListener,
        };
        if !std::path::Path::new(if cfg!(windows) {
            "C:/Windows/System32/curl.exe"
        } else {
            "/usr/bin/curl"
        })
        .is_file()
        {
            return;
        }
        let srv = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = srv.local_addr().unwrap().port();
        let job = std::thread::spawn(move || {
            let (mut client, _) = srv.accept().unwrap();
            let mut stream = BufReader::new(&client);
            let mut len = 0;
            loop {
                let mut line = String::new();
                if stream.read_line(&mut line).unwrap() == 0 || line.trim().is_empty() {
                    break;
                }
                if let Some(v) = line.to_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
            }
            let mut buf = vec![0; len];
            stream.read_exact(&mut buf).unwrap();
            let body: Value = serde_json::from_slice(&buf).unwrap();
            assert_eq!(body["tools"][0]["function"]["name"], "rueckfrage");
            let r=json!({"choices":[{"message":{"tool_calls":[{"function":{"name":"rueckfrage","arguments":json!({"index":0,"begruendung":"Test"}).to_string()}}]}}]}).to_string();
            write!(
                client,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                r.len(),
                r
            )
            .unwrap();
        });
        let v = anfrage(port, "test".into(), "Prüfung".into(), vec!["offen".into()]).unwrap();
        job.join().unwrap();
        let p = Plan::neu();
        let w = Werk::default();
        assert!(werkzeug(&w, &p, &v, "Test").is_ok());
        assert!(werkzeug(
            &w,
            &p,
            &json!({"name":"freigabe","begruendung":"Test"}),
            "Test"
        )
        .is_err());
    }
}
