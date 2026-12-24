; Inno-Setup-Skript für den Windows-Installer von RMengine.
; Wird von .github/workflows/release.yml gebaut:
;   iscc /DAppVersion=0.1.0 installer\windows\rmengine.iss
;
; Installiert wird ohne Administratorrechte in "Dokumente\RMengine",
; damit man die Weltdaten bequem bearbeiten kann.
; Bei einem erneuten Installieren (Update) werden vorhandene Weltdaten
; NICHT überschrieben, und beim Deinstallieren bleiben sie erhalten.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#define Root "..\.."

[Setup]
AppId={{730155F5-ACE6-4808-B2C0-789C7B0CFF72}
AppName=RMengine
AppVersion={#AppVersion}
AppVerName=RMengine {#AppVersion}
AppPublisherURL=https://github.com/areadox/RMengine
AppSupportURL=https://github.com/areadox/RMengine/issues
AppUpdatesURL=https://github.com/areadox/RMengine/releases
DefaultDirName={userdocs}\RMengine
DefaultGroupName=RMengine
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#Root}\dist
OutputBaseFilename=RMengine-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Sprache nach Windows; gefragt wird nur, wenn Windows weder deutsch noch englisch ist
ShowLanguageDialog=auto
UninstallDisplayIcon={app}\rmengine.exe
UninstallDisplayName=RMengine

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[CustomMessages]
german.Beispielwelt=Beispielwelt „Eichenhain“ (Dorf, Wald, Händler, Gilden, Quests – zum Ausprobieren)
english.Beispielwelt=Example world “Eichenhain” (village, forest, traders, guilds, quests – for trying out, in German)
german.LeereWelt=Leere Welt (nur ein Startraum – zum Selberbauen)
english.LeereWelt=Empty world (just one starting room – for building your own)
german.Welt=Welt:
english.Welt=World:
german.DesktopSymbol=Verknüpfung auf dem Desktop anlegen
english.DesktopSymbol=Create a desktop shortcut
german.Zusaetzlich=Zusätzlich:
english.Zusaetzlich=Additional:
german.Starten=RMengine starten
english.Starten=Start RMengine
german.Welteditor=Welteditor
english.Welteditor=World editor
german.Weltdaten=Weltdaten bearbeiten (Ordner öffnen)
english.Weltdaten=Edit world data (open folder)
german.Pruefen=Weltdaten prüfen
english.Pruefen=Check world data
german.Updates=Nach Updates suchen
english.Updates=Check for updates
german.Deinstallieren=RMengine deinstallieren
english.Deinstallieren=Uninstall RMengine
german.JetztStarten=RMengine jetzt starten
english.JetztStarten=Start RMengine now

[Tasks]
; Nur bei der ersten Installation: Beispielwelt oder leere Welt? Bei einem Update
; (es gibt schon daten\welt.toml) erscheint die Frage nicht.
Name: "beispielwelt"; Description: "{cm:Beispielwelt}"; GroupDescription: "{cm:Welt}"; Flags: exclusive; Check: KeineWeltDa
Name: "leerewelt"; Description: "{cm:LeereWelt}"; GroupDescription: "{cm:Welt}"; Flags: exclusive unchecked; Check: KeineWeltDa
Name: "desktopicon"; Description: "{cm:DesktopSymbol}"; GroupDescription: "{cm:Zusaetzlich}"; Flags: unchecked

[Files]
Source: "{#Root}\dist\windows\rmengine.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\dist\windows\rmeditor.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\ANLEITUNG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\ANLEITUNG.en.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\README.en.md"; DestDir: "{app}"; Flags: ignoreversion
; Die Beispielwelt nur bei der ersten Installation kopieren. Gibt es schon eine Welt
; (daten\welt.toml), bleibt sie unberührt – auch neue Beispieldateien kommen nicht hinzu.
Source: "{#Root}\daten\*"; DestDir: "{app}\daten"; Flags: onlyifdoesntexist uninsneveruninstall recursesubdirs createallsubdirs; Tasks: beispielwelt; Check: BeispielweltNoetig

[Icons]
Name: "{group}\{cm:Starten}"; Filename: "{app}\rmengine.exe"; WorkingDir: "{app}"
Name: "{group}\{cm:Welteditor}"; Filename: "{app}\rmeditor.exe"; Parameters: """{app}\daten"""; WorkingDir: "{app}"
Name: "{group}\{cm:Weltdaten}"; Filename: "{app}\daten"
Name: "{group}\{cm:Pruefen}"; Filename: "{cmd}"; Parameters: "/k chcp 65001 >nul & ""{app}\rmengine.exe"" --pruefen"; WorkingDir: "{app}"
Name: "{group}\{cm:Updates}"; Filename: "{cmd}"; Parameters: "/k chcp 65001 >nul & ""{app}\rmengine.exe"" --update"; WorkingDir: "{app}"
Name: "{group}\Anleitung"; Filename: "{win}\notepad.exe"; Parameters: """{app}\ANLEITUNG.md"""
Name: "{group}\Guide (English)"; Filename: "{win}\notepad.exe"; Parameters: """{app}\ANLEITUNG.en.md"""
Name: "{group}\{cm:Deinstallieren}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\RMengine"; Filename: "{app}\rmengine.exe"; WorkingDir: "{app}"; Tasks: desktopicon
Name: "{userdesktop}\RMengine {cm:Welteditor}"; Filename: "{app}\rmeditor.exe"; Parameters: """{app}\daten"""; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
; Leere Welt anlegen (rmengine legt nichts an, wenn es schon eine Welt gibt)
Filename: "{app}\rmengine.exe"; Parameters: """{app}\daten"" --neue-welt"; WorkingDir: "{app}"; Flags: runhidden waituntilterminated; Tasks: leerewelt
Filename: "{app}\rmengine.exe"; Description: "{cm:JetztStarten}"; WorkingDir: "{app}"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\rmengine.exe.alt"
Type: files; Name: "{app}\rmengine.exe.neu"
Type: files; Name: "{app}\rmeditor.exe.alt"
Type: files; Name: "{app}\rmeditor.exe.neu"

[Code]
var
  WeltGeprueft: Boolean;
  WeltDa: Boolean;

{ Für die Auswahl Beispielwelt/leere Welt: gibt es im gewählten Ordner schon eine Welt? }
function KeineWeltDa: Boolean;
begin
  Result := not FileExists(ExpandConstant('{app}\daten\welt.toml'));
end;

{ Einmal vor dem Kopieren nachsehen, ob es schon eine Welt gibt (danach würde
  welt.toml ja durch das Kopieren selbst existieren). }
function BeispielweltNoetig: Boolean;
begin
  if not WeltGeprueft then
  begin
    WeltDa := FileExists(ExpandConstant('{app}\daten\welt.toml'));
    WeltGeprueft := True;
  end;
  Result := not WeltDa;
end;

