//! Ein einfacher Abgleich der Stiftachsen mit dem Bohrbild des Beispielanschlusses.
use crate::{anzeige::*, design::*, plan::Plan};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fach {
    vorhanden: [bool; 4],
    versatz: [i32; 4],
    toleranz: i32,
    markiert: bool,
}
impl Default for Fach {
    fn default() -> Self {
        Self {
            vorhanden: [true, true, true, false],
            versatz: [0, 0, 1, 0],
            toleranz: 1,
            markiert: false,
        }
    }
}
impl Fach {
    fn passend(&self, i: usize) -> bool {
        self.vorhanden[i] && self.versatz[i].abs() <= self.toleranz
    }
    fn offen(&self) -> Vec<usize> {
        (0..4).filter(|i| !self.passend(*i)).collect()
    }
    pub fn gueltig(&self) -> bool {
        self.versatz.iter().all(|n| (-40..=40).contains(n)) && (0..=10).contains(&self.toleranz)
    }
    pub fn vorschlag(&self) -> Self {
        Self {
            markiert: !self.offen().is_empty(),
            ..self.clone()
        }
    }
    pub fn empfehlung(&self) -> String {
        let offen = self.offen();
        if offen.is_empty() {
            return "Für jede Achse ist im eingestellten Bereich eine Bohrung erfasst. Anschluss und Randabstände separat prüfen.".into();
        }
        let ids = offen
            .iter()
            .map(|i| format!("S{}", i + 1))
            .collect::<Vec<_>>()
            .join(", ");
        format!("Bei {ids} fehlt eine passende Bohrung im gewählten Toleranzbereich. Ich markiere diese Positionen für die Werkstattprüfung.")
    }
    pub fn fakten(&self) -> Vec<(&'static str, String)> {
        vec![
            ("Stiftachsen", "4".into()),
            (
                "Bohrungen",
                self.vorhanden.iter().filter(|v| **v).count().to_string(),
            ),
            ("Passend", (4 - self.offen().len()).to_string()),
            ("Offen", self.offen().len().to_string()),
        ]
    }
    pub fn zeigen(&mut self, ui: &mut Ui, _: &Plan) {
        let _ = motiv(
            ui,
            include_bytes!("../assets/timber.png"),
            "timber",
            (flaechenhoehe(ui) - 65.).max(200.),
        );
        ui.label(txt("Prinzipdarstellung · Die Prüfung unten verwendet ein eigenes Bohrbild mit vier Achsen."));
        let alt = self.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label("Bohrbild T-08");
            ui.label("Toleranz ±");
            ui.add(
                DragValue::new(&mut self.toleranz)
                    .range(0..=10)
                    .suffix(" mm"),
            );
            if ui.button("Alle vier Bohrungen").clicked() {
                self.vorhanden = [true; 4];
            }
        });
        Grid::new("bohrbild")
            .num_columns(4)
            .min_col_width(68.)
            .spacing(vec2(14., 5.))
            .striped(true)
            .show(ui, |ui| {
                for n in ["Achse", "Erfasst", "Versatz", "Vergleich"] {
                    ui.label(txt(n));
                }
                ui.end_row();
                for i in 0..4 {
                    ui.label(bold(format!("S{}", i + 1), 14.));
                    ui.checkbox(&mut self.vorhanden[i], "Ja");
                    ui.add_enabled(
                        self.vorhanden[i],
                        DragValue::new(&mut self.versatz[i])
                            .range(-40..=40)
                            .suffix(" mm"),
                    );
                    let ok = self.passend(i);
                    ui.colored_label(
                        if ok {
                            GUT
                        } else if self.markiert {
                            RED
                        } else {
                            WARNUNG
                        },
                        if ok {
                            "Passt"
                        } else if self.markiert {
                            "Prüfen"
                        } else if !self.vorhanden[i] {
                            "Fehlt"
                        } else {
                            "Versetzt"
                        },
                    );
                    ui.end_row();
                }
            });
        if *self != alt {
            self.markiert = false;
        }
    }
}
pub fn pruefe(p: &Plan) -> String {
    format!("PLAN liefert {} Zeichenobjekte auf {} Geschossen. Vor der Anschlussprüfung Material, lokale Achsen und Bohrbilder aus der Detailplanung ergänzen.",p.teile.len(),p.ebenen.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loch_fehlt_oder_ist_versetzt() {
        let mut f = Fach::default();
        assert_eq!(f.offen(), [3]);
        f.vorhanden[3] = true;
        assert!(f.offen().is_empty());
        f.versatz[1] = -2;
        assert_eq!(f.offen(), [1]);
        f.toleranz = 2;
        assert!(!f.vorschlag().markiert);
        f.versatz[2] = i32::MIN;
        assert!(!f.gueltig());
    }
}
