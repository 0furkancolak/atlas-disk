<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Atlas Disk Logo">

<h1>Atlas Disk</h1>

Zeigt als Karte im Fenster oder im Terminal, was auf Ihrem Datenträger Platz belegt.

[Website](https://atlas-disk.nafru.com/en/) | [Download](https://github.com/0furkancolak/atlas-disk/releases/latest) | [Unterstützen](https://github.com/sponsors/nafrucom)

[English](README.md) | [Türkçe](README.tr.md) | Deutsch

[![Version](https://img.shields.io/github/v/release/0furkancolak/atlas-disk)](https://github.com/0furkancolak/atlas-disk/releases/latest)
[![CI](https://github.com/0furkancolak/atlas-disk/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/atlas-disk/actions/workflows/ci.yml)
[![Lizenz: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="Das Fenster von Atlas Disk: links die Ordner nach Größe, in der Mitte eine Karte aus verschachtelten Feldern, darunter die Details des ausgewählten Ordners. Der Ordner ist erfunden.">
</picture>

## Wobei es hilft

Der Speicher ist fast voll, und jeden Ordner einzeln zu öffnen, um seine Größe zu sehen, dauert Stunden. Der Platz steckt meist dort, wo man ihn nicht vermutet: in `node_modules` alter Projekte, in einem doppelt heruntergeladenen Video, in einer virtuellen Maschine, die seit einem Jahr niemand geöffnet hat.

Atlas Disk durchsucht einen Ordner und zeichnet alles im Verhältnis zu seiner Größe, sodass große Teile sofort auffallen. Danach hilft es beim Aufräumen: Es zeigt, was gefahrlos gelöscht werden kann, was Sie vorher ansehen sollten und was bleiben muss. Ohne Ihre Bestätigung wird nichts gelöscht. Dateinamen und Größen bleiben auf Ihrem Computer, solange Sie keinen Assistenten verbinden.

## Funktionen

- **Karte oder Ringe.** Ordner erscheinen als verschachtelte Felder oder als Ringe, gefärbt nach Dateityp, Alter oder Tiefe.
- **Tatsächliche Größe.** Gezählt wird wie bei `du` der belegte Platz. Hardlinks zählen nur einmal.
- **Dateien mit gleichem Inhalt.** Verglichen wird zuerst die Größe, dann ein Hash des Inhalts.
- **Große Dateien, die niemand mehr anfasst.** Die größten seit einem Jahr unveränderten Dateien haben eine eigene Liste.
- **Aufräumen.** Caches, Build-Ordner, alte Installationsdateien und Programme stehen in drei Gruppen: gefahrlos löschbar, erst ansehen, nicht löschen. Was Sie ankreuzen, kommt in den Papierkorb und lässt sich zurücklegen.
- **Externe Laufwerke.** Angeschlossene Laufwerke stehen mit ihrem freien Platz in einer Liste, ein Klick durchsucht eines davon. Aufräumen funktioniert auch dort, Backups darauf bleiben geschützt.
- **Funktioniert mit Claude.** Claude Desktop und Claude Code können Atlas Disk nach einem Bericht fragen und Vorschläge zum Aufräumen machen. Diese Verbindung liest nur.
- **Geschützte Daten.** Systemordner, Passwörter, E-Mails, Fotomediathek und Projektverläufe lassen sich im Fenster nicht löschen, auch wenn sie ausgewählt sind.
- **Vergleich mit einem früheren Stand.** Sie können einen Scan speichern und später sehen, was seitdem gewachsen ist.
- **Filter und Suche.** Das Ergebnis lässt sich nach Größe, Alter und Typ eingrenzen und nach Namen durchsuchen.
- **Aktualisierungen.** Das Fenster meldet eine neue Version und installiert sie, wenn Sie klicken. Unter Linux öffnet es die Download-Seite. Die tägliche Anfrage bei GitHub lässt sich im Menü abschalten.
- **Terminal und Skripte.** Die Karte gibt es auch im Terminal, etwa auf einem Server ohne Fenster. Ausgegeben wird Text, JSON oder CSV.

## Installation

**macOS** (ab Version 13, Apple Silicon und Intel) mit [Homebrew](https://brew.sh). Der Befehl für das Terminal wird mit der App installiert:

```sh
brew install --cask 0furkancolak/tap/atlas-disk
```

**Windows** (x86_64) mit [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install atlas-disk
```

**Installationsdateien** finden Sie auf der [Seite der neuesten Version](https://github.com/0furkancolak/atlas-disk/releases/latest): `.dmg` für macOS, `setup.exe` für Windows und `.deb` für Debian und Ubuntu (x86_64). Dort liegen auch ein `.tar.gz` für andere Linux-Distributionen und `SHA256SUMS`. Das Mac-Paket ist signiert und von Apple freigegeben. Die Windows-Dateien sind nicht signiert, deshalb warnt Windows beim Öffnen einer selbst heruntergeladenen Kopie.

**Aus dem Quellcode** mit einem aktuellen stabilen Rust:

```sh
git clone https://github.com/0furkancolak/atlas-disk
cd atlas-disk
cargo install --path . --locked                  # nur Terminal
cargo install --path . --locked --features gui   # mit Fenster
```

Unter Linux braucht das Fenster zum Kompilieren `libfontconfig-dev`, `libxkbcommon-x11-dev` und `libwayland-dev`.

## Schnellstart

```sh
atlas-disk ~/Projects                       # Karte im Terminal
atlas-disk --gui ~/Projects                 # derselbe Ordner im Fenster
atlas-disk --show duplicates ~              # Dateien mit gleichem Inhalt
atlas-disk --show files --older-than 365 ~  # größte seit einem Jahr unveränderte Dateien
atlas-disk --save januar.atlas ~            # Scan speichern
atlas-disk --compare januar.atlas ~         # was seitdem gewachsen ist
```

Nach dem Öffnen zeigt die App Ihre Laufwerke, und Sie können auch einen Ordner wählen. Nach dem Scan steht in der untersten Zeile, wie viel sich gefahrlos löschen lässt. Ein Klick auf einen Ordner in der Karte zoomt hinein. Über die Schaltflächen oberhalb der Liste wechseln Sie zu den größten Dateien, alten Dateien, Duplikaten und den übrigen Listen. Die nützlichsten Tasten:

| Taste | Wirkung |
| --- | --- |
| Pfeiltasten, `Enter`, `Backspace` | Auswählen, Ordner öffnen, zurück zum übergeordneten Ordner |
| `Cmd+O`, `Cmd+R` | Ordner wählen, erneut durchsuchen |
| `Cmd+F` | Nach Namen suchen |
| `1` bis `8` | Eine der Listen öffnen |
| `V`, `C` | Zwischen Karte und Ringen wechseln, Bedeutung der Farben ändern |
| `Leertaste`, `Cmd+Backspace` | In der Aufräumliste ankreuzen, in den Papierkorb legen |
| `Cmd+S`, `Cmd+D` | Scan speichern, mit einem gespeicherten vergleichen |

Unter Linux und Windows gilt `Ctrl` statt `Cmd`. Im Terminal sucht `/`, und `q` beendet das Programm.

## Claude verbinden

Für Claude Code genügt ein Befehl:

```sh
claude mcp add --scope user atlas-disk -- atlas-disk --mcp
```

In Claude Desktop öffnen Sie Settings, Developer, Edit Config, fügen diesen Eintrag hinzu und starten Claude neu. Unter Windows und Linux ist `command` der Pfad, den `where atlas-disk` oder `which atlas-disk` ausgibt:

```json
{
  "mcpServers": {
    "atlas-disk": {
      "command": "/Applications/Atlas Disk.app/Contents/MacOS/atlas-disk",
      "args": ["--mcp"]
    }
  }
}
```

Danach können Sie zum Beispiel fragen: "Was kann ich auf meinem externen Laufwerk aufräumen?" Claude sieht Namen, Größen und Daten der Dateien, nicht ihren Inhalt. Löschen kann es über diese Verbindung nichts, in den Papierkorb verschieben Sie selbst im Fenster. Die Verbindung funktioniert auch mit anderen Assistenten, die das Model Context Protocol (MCP) unterstützen.

## Grenzen

- Die Gruppen beim Aufräumen sind ein Hinweis anhand von Name und Ort. Der Platz wird erst frei, wenn Sie den Papierkorb leeren. Im Terminal wird die Liste nur angezeigt.
- Ein gespeicherter Scan enthält alle Dateinamen und ist nicht verschlüsselt.
- Kopien mit gemeinsamen Blöcken (APFS, Btrfs) zählen in voller Größe. Eine davon zu löschen, schafft möglicherweise keinen Platz. Die Suche nach gleichen Dateien überspringt Dateien unter 1 MiB.
- Der gesamte Verzeichnisbaum liegt im Arbeitsspeicher.

Die [vollständige Liste](docs/usage.md#limits) steht in der englischen Referenz.

## Dokumentation

- [Vollständige Referenz](docs/usage.md) (auf Englisch): alle Optionen und Tasten, Funktionsweise und sämtliche Grenzen
- [Änderungen](CHANGELOG.md)
- `atlas-disk --help` zeigt die Optionen im Terminal (auf Englisch)

## Mitwirken

Fehler und Ideen können Sie als [Issue](https://github.com/0furkancolak/atlas-disk/issues) melden. Vor einem Pull Request führt `cargo test --locked` die Tests aus. Die Tests des Fensters brauchen zusätzlich `--features gui`. Sicherheitsprobleme melden Sie bitte vertraulich, wie in [SECURITY.md](SECURITY.md) beschrieben. Für alles andere gibt es die [Kontaktseite von Nafru](https://nafru.com/de/kontakt).

## Unterstützung

Wenn Atlas Disk Ihnen Zeit spart, können Sie die Entwicklung über [GitHub Sponsors](https://github.com/sponsors/nafrucom) unterstützen. Alle Funktionen bleiben in jedem Fall kostenlos.

## Lizenz

[Apache-2.0](LICENSE). Die Lizenzen der Software von Dritten stehen in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Entwickelt von [Nafru](https://nafru.com/de).
