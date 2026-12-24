//! RMengine – eine Engine, mit der man ein MUD bauen kann, ohne zu programmieren.
//!
//! Aufruf:
//!   rmengine [datenordner]            Server starten (Standard: ./daten oder daten/ neben dem Programm)
//!   rmengine [datenordner] --pruefen  Nur die Weltdaten prüfen
//!   rmengine --update                 Auf die neueste Version aktualisieren
//!   rmengine --version                Version anzeigen
//!   rmengine --fernwartung            Fernwartung für den Welteditor einrichten

mod befehle;
mod behaelter;
mod befehlskonfig;
mod befehlsliste;
mod beschreibung;
mod bereitschaft;
mod clientdaten;
mod daten;
mod darstellung;
mod fernwartung;
mod fernwartung_protokoll;
mod gespraech;
mod kampf;
mod karte;
mod konsole;
mod netz;
mod oberwelt;
mod spieler;
mod sprache;
mod telnet;
mod text;
mod update;
mod gemeinschaft;
mod handel;
mod tueren;
mod skripte;
#[cfg(test)]
mod spieltest;
mod zeit;
mod koerper;
mod leichen;
mod ernaehrung;
mod neue_welt;
mod eigene;
mod quests;
mod welt;
mod wirkung;

use sprache_makro::{t, tf};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const HILFE: &str = "RMengine – MUD-Treiber

Benutzung:
  rmengine [datenordner]             Server starten
  rmengine [datenordner] --pruefen   Weltdaten nur prüfen
  rmengine --update                  Neueste Version installieren
  rmengine --version                 Version anzeigen
  rmengine --fernwartung             Fernwartung für den Welteditor einrichten
                                     (erzeugt einen neuen Zugangsschlüssel)
  rmengine --fernwartung-aus         Fernwartung abschalten
  rmengine --keine-updatepruefung    Beim Start nicht nach Updates suchen
  rmengine [datenordner] --neue-welt Eine leere Welt zum Selberbauen anlegen
                                     (nur wenn es dort noch keine Welt gibt)

Ohne Angabe wird der Ordner 'daten' im aktuellen Verzeichnis benutzt,
sonst der Ordner 'daten' neben dem Programm.

  --sprache de|en                    Sprache dieser Meldungen (im Spiel: sprache in welt.toml)";

const HILFE_ENGLISCH: &str = "RMengine – MUD driver

Usage:
  rmengine [data folder]             Start the server
  rmengine [data folder] --check     Only check the world data
  rmengine --update                  Install the latest version
  rmengine --version                 Show the version
  rmengine --remote                  Set up remote maintenance for the world editor
                                     (creates a new access key)
  rmengine --remote-off              Switch remote maintenance off
  rmengine --no-update-check         Do not look for updates at startup
  rmengine [data folder] --new-world Create an empty world to build yourself
                                     (only if there is no world yet)

Without a data folder, 'daten' in the current directory is used,
otherwise the folder 'daten' next to the program.

  --sprache de|en                    Language of these messages (in the game: sprache in welt.toml)";

#[tokio::main]
async fn main() {
    update::aufraeumen();
    konsole::fenster_vorbereiten(&format!("RMengine {}", update::VERSION));
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // --sprache de|en: Sprache der Meldungen, bis eine Welt geladen ist (sonst wie das System)
    let mut wahl = String::new();
    if let Some(i) = args.iter().position(|a| a == "--sprache" || a == "--language") {
        args.remove(i);
        if i < args.len() {
            wahl = args.remove(i);
        }
    }
    sprache::setzen(&wahl);
    let hat = |namen: &[&str]| args.iter().any(|a| namen.contains(&a.as_str()));

    if hat(&["--version", "-V"]) {
        println!("RMengine {}", update::VERSION);
        return;
    }
    if hat(&["--hilfe", "--help", "-h"]) {
        println!("{}", if sprache::en() { HILFE_ENGLISCH } else { HILFE });
        return;
    }
    if hat(&["--update", "--aktualisieren"]) {
        match tokio::task::spawn_blocking(update::aktualisieren).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                eprintln!("{}", tf!("Update fehlgeschlagen: {e}"));
                warten_und_beenden(1);
            }
            Err(e) => {
                eprintln!("{}", tf!("Update fehlgeschlagen: {e}"));
                warten_und_beenden(1);
            }
        }
        warten_und_beenden(0);
    }
    let nur_pruefen = hat(&["--pruefen", "--check"]);
    let ordner = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .unwrap_or_else(datenordner_suchen);

    if hat(&["--neue-welt", "--new-world"]) {
        let ordner = args.iter().find(|a| !a.starts_with("--")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("daten"));
        match neue_welt::anlegen(&ordner) {
            Ok(true) => println!("{}", tf!("Leere Welt in '{}' angelegt.", ordner.display())),
            Ok(false) => println!("{}", tf!("In '{}' gibt es schon eine Welt – nichts verändert.", ordner.display())),
            Err(e) => {
                eprintln!("{}", tf!("Die Welt konnte nicht angelegt werden: {e}"));
                std::process::exit(1);
            }
        }
        std::process::exit(0);
    }
    if hat(&["--fernwartung", "--remote"]) {
        match fernwartung::einrichten(&ordner) {
            Ok(()) => warten_und_beenden(0),
            Err(e) => {
                eprintln!("{}", tf!("Fernwartung konnte nicht eingerichtet werden: {e}"));
                warten_und_beenden(1);
            }
        }
    }
    if hat(&["--fernwartung-aus", "--remote-off"]) {
        match fernwartung::abschalten(&ordner) {
            Ok(true) => println!("{}", t!("Fernwartung abgeschaltet (wirkt nach dem nächsten Start).")),
            Ok(false) => println!("{}", t!("Die Fernwartung war nicht eingerichtet.")),
            Err(e) => eprintln!("{}", tf!("Fernwartung: {e}")),
        }
        warten_und_beenden(0);
    }

    println!("RMengine {}", update::VERSION);
    println!("{}", tf!("Lade Weltdaten aus '{}' ...", ordner.display()));
    let d = match daten::laden(&ordner) {
        Ok(d) => d,
        Err(fehler) => {
            eprintln!("{}", tf!("\nDie Weltdaten enthalten {} Fehler:\n", fehler.len()));
            for f in fehler {
                eprintln!("  ✗ {f}\n");
            }
            warten_und_beenden(1);
        }
    };
    // Ab hier gilt die Sprache der Welt
    sprache::setzen(if d.welt.sprache == "en" { "en" } else { "de" });
    for w in &d.warnungen {
        println!("{}", tf!("  ! Warnung: {w}"));
    }
    println!("{}", tf!("'{}': {} Räume, {} Gegenstände, {} Monster, {} Fertigkeiten, {} Zauber{}.",
        d.welt.name,
        d.raeume.len(),
        d.gegenstaende.keys().filter(|k| !k.starts_with("leiche:")).count(),
        d.monster.len(),
        d.fertigkeiten.len(),
        d.zauber.len(),
        if d.oberwelt.is_some() { t!(", mit Oberwelt") } else { "" }));
    if nur_pruefen {
        println!("{}", t!("Alles in Ordnung."));
        warten_und_beenden(0);
    }
    if !hat(&["--keine-updatepruefung", "--no-update-check"]) {
        update::beim_start_pruefen();
    }

    let welt = Arc::new(Mutex::new(welt::Welt::neu(d, &ordner)));

    let w = welt.clone();
    let beenden = |w: &netz::GeteilteWelt| {
        println!("{}", t!("\nServer wird beendet, alle Spieler werden gespeichert ..."));
        let w = netz::sperren(w);
        w.sende_alle(t!("{rot}Der Server wird heruntergefahren. Bis bald!{/}"), &[]);
        w.alle_speichern();
        // Sofort beenden: das Lesen der Konsole würde das Herunterfahren sonst aufhalten
        std::process::exit(0);
    };
    tokio::select! {
        ergebnis = netz::starten(welt) => {
            if let Err(e) = ergebnis {
                eprintln!("{}", tf!("Der Server konnte nicht starten: {e}"));
                eprintln!("{}", t!("(Läuft er vielleicht schon? Oder ist der Port in welt.toml belegt?)"));
                warten_und_beenden(1);
            }
        }
        _ = tokio::signal::ctrl_c() => beenden(&w),
        // Windows: Konsolenfenster wird mit dem X geschlossen – vorher noch speichern
        _ = fenster_geschlossen() => beenden(&w),
    }
}

#[cfg(windows)]
async fn fenster_geschlossen() {
    match tokio::signal::windows::ctrl_close() {
        Ok(mut s) => {
            s.recv().await;
        }
        Err(_) => std::future::pending::<()>().await,
    }
}

#[cfg(not(windows))]
async fn fenster_geschlossen() {
    std::future::pending::<()>().await
}

/// ./daten, wenn es den Ordner gibt – sonst daten/ neben dem Programm
/// (so findet ein installiertes Programm seine Welt auch per Doppelklick).
fn datenordner_suchen() -> PathBuf {
    let hier = PathBuf::from("daten");
    if hier.join("welt.toml").exists() {
        return hier;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|o| o.join("daten")))
        .filter(|p| p.join("welt.toml").exists())
        .unwrap_or(hier)
}

/// Unter Windows schließt sich das Fenster sonst sofort und man kann nichts lesen.
fn warten_und_beenden(code: i32) -> ! {
    if cfg!(windows) && std::env::var_os("PROMPT").is_none() {
        println!("{}", t!("\nDrücke Enter zum Schließen ..."));
        let mut s = String::new();
        let _ = std::io::stdin().read_line(&mut s);
    }
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    #[test]
    fn leere_welt_laedt_fehlerfrei() {
        let ordner = std::env::temp_dir().join(format!("rmengine_leer_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&ordner);
        assert!(crate::neue_welt::anlegen(&ordner).unwrap());
        assert!(!crate::neue_welt::anlegen(&ordner).unwrap(), "vorhandene Welt darf nicht überschrieben werden");
        let d = crate::daten::laden(&ordner).unwrap_or_else(|f| panic!("{f:?}"));
        assert!(d.warnungen.is_empty(), "{:?}", d.warnungen);
        assert_eq!(d.raeume.len(), 1);
        let _ = std::fs::remove_dir_all(&ordner);
    }
}
