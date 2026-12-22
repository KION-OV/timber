//! Eigenständiger Einstieg. Kein lokaler PLAN-Checkout und kein Server erforderlich.
mod anschluss;
mod ansicht;
mod anzeige;
mod app;
mod assistenz;
mod ausgabe;
mod auswertung;
mod bericht;
mod design;
mod detail;
mod dialog;
mod entwurf;
mod fach;
mod kontur;
mod kplan;
mod plan;
mod profil;
mod werk;
mod werk_ui;
mod werkzeug;
mod zeichnung;

use eframe::egui;
use std::{path::PathBuf, sync::atomic::AtomicBool};
fn main() -> Result<(), String> {
    let mut raum = false;
    let mut args = std::env::args_os().skip(1);
    let mut pfad = None;
    let mut entwurf = None;
    let mut beispiel = false;
    let mut pruefen = false;
    let mut grat = false;
    let mut bild = None;
    let mut size = [1440., 900.];
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--beispiel") => beispiel = true,
            Some("--check") => pruefen = true,
            Some("--grat") => grat = true,
            Some("--plan-3d") => raum = true,
            Some("--cpu") => {}
            Some("--capture") => {
                bild = Some(PathBuf::from(
                    args.next().ok_or("Dateiname für Sichtprobe fehlt.")?,
                ))
            }
            Some("--size") => {
                let size_arg = args.next().ok_or("Fenstergröße fehlt.")?;
                let (w, h) = size_arg
                    .to_str()
                    .and_then(|s| s.split_once('x'))
                    .ok_or("Erwartet wird Breite x Höhe.")?;
                let w: u32 = w.parse().map_err(|_| "Breite ungültig.")?;
                let h: u32 = h.parse().map_err(|_| "Höhe ungültig.")?;
                if !(720..=4096).contains(&w) || !(620..=2400).contains(&h) {
                    return Err("Unterstützte Größe 720×620 bis 4096×2400.".into());
                }
                size = [w as f32, h as f32]
            }
            Some("--help" | "-h") => {
                println!("{} [Projekt.kplan] [Entwurf.json] [--beispiel] [--check] [--grat] [--size 1440x900] [--plan-3d] [--cpu] [--capture Ausgabe.png]",profil::NAME);
                return Ok(());
            }
            _ if entwurf.is_none()
                && PathBuf::from(&a)
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("json")) =>
            {
                entwurf = Some(PathBuf::from(a))
            }
            _ if pfad.is_none()
                && PathBuf::from(&a)
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("kplan")) =>
            {
                pfad = Some(PathBuf::from(a))
            }
            _ => return Err("Unbekannter Parameter. --help zeigt die Optionen.".into()),
        }
    }
    let quelle = if let Some(datei) = pfad {
        plan::Plan::oeffnen(&datei, &AtomicBool::new(false))?
    } else if beispiel {
        plan::Plan::beispiel()
    } else if let Some(path) = &entwurf {
        entwurf::eigen(path)?.ok_or("Passenden PLAN-Stand oder --beispiel angeben.")?
    } else {
        plan::Plan::neu()
    };
    let stand = entwurf
        .as_ref()
        .map(|path| entwurf::lesen(path, &quelle))
        .transpose()?;
    if raum {
        let b = &quelle.bezug;
        let g = quelle.raummodell.abgleichen(
            &b.projekt_id,
            &quelle.raumkennung,
            &b.revision,
            &b.digest,
        )?;
        if pruefen {
            println!("{}", g.pruefbericht()?);
            return Ok(());
        }
    }
    if pruefen {
        if let Some(s) = &stand {
            if !quelle.bezug.beispiel {
                println!(
                    "{}",
                    serde_json::json!({"module":"timber","source":quelle.bezug,"groups":s.werk.projekt.gruppen.len(),"toolChecks":s.werk.projekt.werkzeugpruefung(),"findings":s.werk.projekt.funde(),"open":s.werk.projekt.sperren(&quelle)})
                );
                return Ok(());
            }
        }
        let d = stand
            .as_ref()
            .and_then(|s| s.fach.clone())
            .unwrap_or_default();
        if quelle.bezug.beispiel && !d.vorschlag().pruefe_stand(&quelle) {
            return Err("Fachbeispiel ungültig.".into());
        }
        println!(
            "{}",
            serde_json::json!({"module":profil::ID,"plan":quelle.bezug,"levels":quelle.ebenen.len(),"objects":quelle.teile.len(),
            "summary":(!quelle.bezug.beispiel).then(||serde_json::json!({"columns":auswertung::SPALTEN,"levels":auswertung::gruppieren(&quelle)})),"hint":fach::pruefe(&quelle),"preview":quelle.bezug.beispiel.then(||d.vorschlag().rueckgabe(&quelle).ok())})
        );
        return Ok(());
    }
    let capture = bild.is_some();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([720., 620.])
        .with_icon(
            eframe::icon_data::from_png_bytes(include_bytes!("../assets/KIONOV-128.png"))
                .map_err(|e| e.to_string())?,
        );
    if capture {
        viewport = viewport
            .with_active(false)
            .with_position([-8192., 0.])
            .with_taskbar(false)
            .with_decorations(false)
    }
    let config = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    ansicht3d::nativ::starten(
        profil::NAME,
        config,
        std::env::args_os().any(|a| a == "--cpu"),
        Box::new(move |cc| {
            if capture {
                cc.egui_ctx.set_pixels_per_point(1.)
            }
            let mut app = app::App::neu(&cc.egui_ctx, quelle, grat, bild);
            if let Some(s) = stand {
                app.start_entwurf(s);
            }
            if raum {
                app.plan_3d();
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}
mod planauftrag;
