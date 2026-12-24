//! RMengine – Welteditor
//!
//! Aufruf:
//!   rmeditor               zeigt die Weltauswahl (oder sucht ./daten bzw. daten/ neben dem Programm)
//!   rmeditor <datenordner> öffnet den angegebenen Ordner

#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod befehle;
mod bereiche;
#[allow(dead_code)]
#[path = "../../src/befehlsliste.rs"]
mod befehlsliste;
mod fenster;
mod fernwartung;
mod inhalte;
mod kontext;
mod schema;
mod skripte;
#[path = "../../src/sprache.rs"]
mod sprache;
#[allow(dead_code)]
#[path = "../../src/darstellung.rs"]
mod darstellung;
#[allow(dead_code)]
#[path = "../../src/fernwartung_protokoll.rs"]
mod fernwartung_protokoll;
#[allow(dead_code)]
#[path = "../../src/update.rs"]
mod update;
mod welt;
mod weltliste;
#[path = "../../src/neue_welt.rs"]
mod neue_welt;

fn main() -> eframe::Result {
    update::aufraeumen();
    sprache::setzen(&weltliste::Weltliste::laden().sprache);
    let ordner = std::env::args().nth(1).map(std::path::PathBuf::from);
    let optionen = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(sprache_makro::t!("RMengine – Welteditor"))
            .with_inner_size([1400.0, 850.0])
            .with_min_inner_size([800.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "rmeditor",
        optionen,
        Box::new(move |cc| Ok(Box::new(app::App::neu(cc, ordner)))),
    )
}
