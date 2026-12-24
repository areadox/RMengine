//! Zweisprachige Texte: Im Quelltext steht Deutsch, die englischen Texte stehen in `en.txt`
//! (im Hauptordner). Die Makros setzen beim Bauen beide Fassungen ein, zur
//! Laufzeit entscheidet `crate::sprache::en()`.
//!
//! * `t!("Text")`            wie der Text selbst (`&'static str`)
//! * `tf!("Text {x}", …)`    wie `format!`
//! * `tw!(ziel, "Text", …)`  wie `write!`
//! * `zw!("Text")`           `(deutsch, englisch)` für Konstanten, Ausgabe mit `sprache::w`
//!
//! `en.txt`, eine Zeile je Text: `deutsch => englisch`. Verglichen werden ganze Textstücke zwischen
//! HTML-Tags und die Attribute title, placeholder, alt und aria-label. Leerraum zählt wie ein Leerzeichen.
//! Schlüssel, die selbst Tags enthalten, gehen vor. Zeilen mit `!` am Anfang ersetzen das Stück
//! überall im Text (für JavaScript). Fehlt eine Übersetzung, bleibt der Text deutsch.
//! Mit `SPRACHE_STRENG=1` bricht der Bau dann ab und nennt den Text.

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Default)]
struct Tabelle {
    stuecke: HashMap<String, String>,
    /// überall ersetzen, längste zuerst
    roh: Vec<(String, String)>,
}

fn tabelle() -> &'static Tabelle {
    static T: OnceLock<Tabelle> = OnceLock::new();
    T.get_or_init(|| {
        let ordner = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        // Der Welteditor (editor/) benutzt dieselbe Tabelle wie die Engine
        let ordner = std::path::Path::new(&ordner);
        let pfad = [ordner.join("en.txt"), ordner.join("../en.txt")]
            .into_iter()
            .find(|p| p.exists())
            .unwrap_or_else(|| panic!("en.txt fehlt in {}", ordner.display()));
        let text = std::fs::read_to_string(&pfad)
            .unwrap_or_else(|e| panic!("{} nicht lesbar: {e}", pfad.display()));
        lies(&text)
    })
}

fn lies(text: &str) -> Tabelle {
    let mut t = Tabelle::default();
    for zeile in text.lines() {
        if zeile.starts_with('#') {
            continue;
        }
        let Some((de, en)) = zeile.split_once(" => ") else {
            continue;
        };
        // "\n" in der Tabelle steht für einen Zeilenumbruch
        let en = en.replace("\\n", "\n");
        if let Some(de) = de.strip_prefix('!') {
            t.roh.push((de.replace("\\n", "\n"), en));
        } else if de.contains('<') {
            t.roh.push((de.replace("\\n", "\n"), en));
        } else {
            t.stuecke.insert(eng(&de.replace("\\n", "\n")), en);
        }
    }
    t.roh.sort_by_key(|(de, _)| std::cmp::Reverse(de.len()));
    t
}

/// Leerraum zusammenziehen
fn eng(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Enthält das Stück außerhalb von `{…}`, `&…;` und schon Übersetztem ein Wort?
fn hat_wort(s: &str) -> bool {
    let (mut tiefe, mut lang) = (0, 0);
    for c in s.chars() {
        match c {
            '{' | '&' | '\u{1}' => tiefe += 1,
            '}' | ';' | '\u{2}' => tiefe = (tiefe - 1).max(0),
            // „&“ allein ist kein Zeichenname wie &nbsp;
            ' ' => tiefe = 0,
            _ if tiefe <= 0 && c.is_alphabetic() => {
                lang += 1;
                if lang > 1 {
                    return true;
                }
                continue;
            }
            _ => {}
        }
        lang = 0;
    }
    false
}

fn stueck(s: &str, t: &Tabelle, fehlt: &mut Vec<String>) -> String {
    let kern = eng(s);
    match t.stuecke.get(&kern) {
        Some(en) => {
            let vorn = &s[..s.len() - s.trim_start().len()];
            let hinten = &s[s.trim_end().len()..];
            format!("{vorn}{en}{hinten}")
        }
        None => {
            if hat_wort(s) && !s.contains("=\"") && !s.contains("='") {
                fehlt.push(kern);
            }
            s.to_string()
        }
    }
}

const ATTRIBUTE: [&str; 4] = ["title", "placeholder", "alt", "aria-label"];

fn tag(s: &str, t: &Tabelle, fehlt: &mut Vec<String>) -> String {
    let mut aus = String::new();
    let mut rest = s;
    loop {
        let naechstes = ATTRIBUTE
            .iter()
            .flat_map(|a| [format!(" {a}=\""), format!(" {a}='")])
            .filter_map(|a| rest.find(&a).map(|i| i + a.len()))
            .min();
        let Some(i) = naechstes else { break };
        let Some(ende) = rest[i..].find(&rest[i - 1..i]) else {
            break;
        };
        aus.push_str(&rest[..i]);
        aus.push_str(&stueck(&rest[i..i + ende], t, fehlt));
        rest = &rest[i + ende..];
    }
    aus + rest
}

fn uebersetze(s: &str, t: &Tabelle, fehlt: &mut Vec<String>) -> String {
    // rohe Stücke zuerst; Platzhalter verhindern, dass Übersetztes noch einmal übersetzt wird
    let mut text = s.to_string();
    let mut fertig: Vec<&str> = Vec::new();
    for (de, en) in &t.roh {
        if text.contains(de.as_str()) {
            text = text.replace(de.as_str(), &format!("\u{1}{}\u{2}", fertig.len()));
            fertig.push(en);
        }
    }
    let mut aus = String::new();
    let mut rest = text.as_str();
    // Das Stück kann mitten in einem Tag beginnen
    if let Some(i) = rest.find('>') {
        let vorn = &rest[..i];
        if !vorn.contains('<') && (vorn.is_empty() || vorn.contains(['"', '\'']) || vorn.starts_with(' ')) {
            aus.push_str(&tag(&rest[..=i], t, fehlt));
            rest = &rest[i + 1..];
        }
    }
    while !rest.is_empty() {
        let ab = rest
            .match_indices(['<', '\u{1}'])
            .find(|(i, z)| {
                *z != "<"
                    || rest[i + 1..]
                        .starts_with(|c: char| c.is_ascii_alphabetic() || "/!{".contains(c))
            })
            .map(|(i, _)| i);
        let Some(i) = ab else {
            aus.push_str(&stueck(rest, t, fehlt));
            break;
        };
        aus.push_str(&stueck(&rest[..i], t, fehlt));
        rest = &rest[i..];
        if let Some(e) = rest.starts_with('\u{1}').then(|| rest.find('\u{2}')).flatten() {
            // schon übersetzt
            aus.push_str(&rest[..=e]);
            rest = &rest[e + 1..];
            continue;
        }
        let mut ende = rest.find('>').map_or(rest.len(), |e| e + 1);
        for (auf, zu) in [("<script", "</script>"), ("<style", "</style>")] {
            if rest.starts_with(auf) {
                ende = rest.find(zu).map_or(rest.len(), |e| e + zu.len());
            }
        }
        aus.push_str(&tag(&rest[..ende], t, fehlt));
        rest = &rest[ende..];
    }
    for (i, en) in fertig.iter().enumerate() {
        aus = aus.replace(&format!("\u{1}{i}\u{2}"), en);
    }
    aus
}

/// Quelltext eines Zeichenketten-Literals in seinen Inhalt umwandeln
fn inhalt(quelle: &str) -> Option<String> {
    if let Some(r) = quelle.strip_prefix('r') {
        let kern = r.trim_start_matches('#');
        let rauten = r.len() - kern.len();
        return Some(kern[1..kern.len() - 1 - rauten].to_string());
    }
    let s = quelle.strip_prefix('"')?.strip_suffix('"')?;
    let mut aus = String::new();
    let mut z = s.chars().peekable();
    while let Some(c) = z.next() {
        if c != '\\' {
            aus.push(c);
            continue;
        }
        match z.next()? {
            'n' => aus.push('\n'),
            't' => aus.push('\t'),
            'r' => aus.push('\r'),
            '0' => aus.push('\0'),
            'x' => {
                let h: String = [z.next()?, z.next()?].iter().collect();
                aus.push(u8::from_str_radix(&h, 16).ok()? as char);
            }
            'u' => {
                let h: String = z.by_ref().skip(1).take_while(|c| *c != '}').collect();
                aus.push(char::from_u32(u32::from_str_radix(&h.replace('_', ""), 16).ok()?)?);
            }
            '\n' | '\r' => {
                while z.peek().is_some_and(|c| c.is_whitespace()) {
                    z.next();
                }
            }
            c => aus.push(c),
        }
    }
    Some(aus)
}

fn englisch(de: &TokenTree) -> TokenTree {
    // Literale aus anderen Makros stecken in einer unsichtbaren Gruppe
    if let TokenTree::Group(g) = de {
        if let Some(innen) = g.stream().into_iter().next() {
            return englisch(&innen);
        }
    }
    let quelle = de.to_string();
    let text = inhalt(&quelle).unwrap_or_else(|| panic!("Zeichenkette erwartet, nicht {quelle}"));
    let mut fehlt = Vec::new();
    let en = uebersetze(&text, tabelle(), &mut fehlt);
    if !fehlt.is_empty() && std::env::var_os("SPRACHE_STRENG").is_some() {
        panic!("en.txt: Übersetzung fehlt für {fehlt:?}");
    }
    let mut l = Literal::string(&en);
    l.set_span(de.span());
    l.into()
}

fn gruppe(d: Delimiter, s: TokenStream) -> TokenTree {
    Group::new(d, s).into()
}

/// `{ if crate::sprache::en() { … } else { … } }`
fn weiche(en: TokenStream, de: TokenStream) -> TokenStream {
    let mut s: TokenStream = "if crate::sprache::en()".parse().expect("fester Text");
    s.extend([
        gruppe(Delimiter::Brace, en),
        Ident::new("else", Span::call_site()).into(),
        gruppe(Delimiter::Brace, de),
    ]);
    gruppe(Delimiter::Brace, s).into()
}

/// `name!(vor, literal, nach)`
fn aufruf(name: &str, vor: &[TokenTree], text: TokenTree, nach: &[TokenTree]) -> TokenStream {
    let innen: TokenStream = vor.iter().cloned().chain([text]).chain(nach.iter().cloned()).collect();
    let mut s: TokenStream = format!("::std::{name}!").parse().expect("fester Text");
    s.extend([gruppe(Delimiter::Parenthesis, innen)]);
    s
}

#[proc_macro]
pub fn t(e: TokenStream) -> TokenStream {
    let de = e.into_iter().next().expect("t!(\"Text\")");
    weiche(englisch(&de).into(), de.into())
}

#[proc_macro]
pub fn tf(e: TokenStream) -> TokenStream {
    let alle: Vec<TokenTree> = e.into_iter().collect();
    let (de, nach) = alle.split_first().expect("tf!(\"Text\", …)");
    weiche(
        aufruf("format", &[], englisch(de), nach),
        aufruf("format", &[], de.clone(), nach),
    )
}

#[proc_macro]
pub fn tw(e: TokenStream) -> TokenStream {
    let alle: Vec<TokenTree> = e.into_iter().collect();
    let komma = alle
        .iter()
        .position(|x| matches!(x, TokenTree::Punct(p) if p.as_char() == ','))
        .expect("tw!(ziel, \"Text\", …)");
    let (vor, rest) = alle.split_at(komma + 1);
    let (de, nach) = rest.split_first().expect("tw!(ziel, \"Text\", …)");
    weiche(
        aufruf("write", vor, englisch(de), nach),
        aufruf("write", vor, de.clone(), nach),
    )
}

#[proc_macro]
pub fn zw(e: TokenStream) -> TokenStream {
    let de = e.into_iter().next().expect("zw!(\"Text\")");
    let en = englisch(&de);
    let innen: TokenStream = [de, Punct::new(',', Spacing::Alone).into(), en].into_iter().collect();
    gruppe(Delimiter::Parenthesis, innen).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(s: &str, tab: &str) -> (String, Vec<String>) {
        let mut f = Vec::new();
        let e = uebersetze(s, &lies(tab), &mut f);
        (e, f)
    }

    #[test]
    fn stuecke_und_attribute() {
        let tab = "Name => Name\nSpeichern => Save\nz.B. {x} => e.g. {x}\nLöschen? => Delete?";
        assert_eq!(en("<a title='Speichern'>", tab).0, "<a title='Save'>");
        let (e, f) = en(
            "<a title=\"Speichern\" class=\"Speichern\">Speichern</a> <i placeholder=\"z.B. {x}\">\n Löschen?\n</i>",
            tab,
        );
        assert_eq!(
            e,
            "<a title=\"Save\" class=\"Speichern\">Save</a> <i placeholder=\"e.g. {x}\">\n Delete?\n</i>"
        );
        assert!(f.is_empty());
        assert_eq!(en("\" checked> Name {}", tab).1, ["Name {}"]);
    }

    #[test]
    fn rohe_stuecke_und_script() {
        let tab = "!\"Ort: \" => \"Place: \"\nEs <b>ist</b> so => It <b>is</b> so\nPlace => FALSCH";
        assert_eq!(
            en("<script>var Name=\"Ort: \"</script><p>Es <b>ist</b> so</p>", tab),
            ("<script>var Name=\"Place: \"</script><p>It <b>is</b> so</p>".into(), vec![])
        );
    }

    #[test]
    fn literale() {
        assert_eq!(inhalt("\"a\\n\\\"b\\\"\\u{e4}\\\n   c\"").unwrap(), "a\n\"b\"äc");
        assert_eq!(inhalt("r#\"a\"b\"#").unwrap(), "a\"b");
    }
}
